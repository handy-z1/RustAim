//! Pictures that move: reading GIF, WebP and PNG animations, and keeping them small.
//!
//! RustAim keeps them as animated PNG files, which hold every color and half-clear edges.

use std::{io::Cursor, time::Duration};

use anyhow::Result;
use image::{
    AnimationDecoder as _, Frames, ImageDecoder as _, ImageFormat, Limits,
    codecs::{gif::GifDecoder, png::PngDecoder, webp::WebPDecoder},
};

/// Red, green, blue and alpha, not premultiplied.
pub type Pixels = Vec<[u8; 4]>;

/// The most frames of one film, and the most pixels in all of them: 16 MB.
const MOST_FRAMES: usize = 240;
pub const MOST_PIXELS: usize = 1 << 22;
/// How many pixels are read at most, so that a file made to be slow ends at some point.
const MOST_READ: u64 = 1 << 30;
/// Frames without a real time of their own take this long, as in every browser.
const USUAL_TIME: u32 = 100;

type Size = (i32, i32);

/// Something to show, and for how many milliseconds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame<T> {
    pub shown: T,
    pub time: u32,
}

/// The frame that shows `time` after the first one began. After the last comes the first.
pub fn at<T>(frames: &[Frame<T>], time: Duration) -> usize {
    let mut left = match length(frames).as_millis() {
        0 => return 0,
        length => time.as_millis() % length,
    };
    let ends = |frame: &Frame<T>| {
        let ends = left < u128::from(frame.time);
        left = left.saturating_sub(u128::from(frame.time));
        ends
    };
    frames.iter().position(ends).unwrap_or(0)
}

/// How long all frames take together.
pub fn length<T>(frames: &[Frame<T>]) -> Duration {
    let times = frames.iter().map(|frame| u64::from(frame.time));
    Duration::from_millis(times.sum())
}

/// Takes in any number of frames and keeps at most as many as there is room for. When it is
/// full it drops every second one, and the frame before each takes over its time.
pub struct Reel<T> {
    frames: Vec<Frame<T>>,
    most: usize,
    /// Keeps one frame out of this many.
    step: usize,
    seen: usize,
}

impl<T> Reel<T> {
    /// For frames of `size`.
    pub fn new((width, height): Size) -> Self {
        let pixels = (width.max(1) as usize) * (height.max(1) as usize);
        Self {
            frames: Vec::new(),
            most: (MOST_PIXELS / pixels).clamp(1, MOST_FRAMES),
            step: 1,
            seen: 0,
        }
    }

    pub fn push(&mut self, time: u32, frame: impl FnOnce() -> T) {
        if self.frames.len() == self.most && self.seen.is_multiple_of(self.step) {
            self.step *= 2;
            let mut kept: Vec<Frame<T>> = Vec::with_capacity(self.most);
            for (index, frame) in std::mem::take(&mut self.frames).into_iter().enumerate() {
                match kept.last_mut() {
                    Some(last) if index % 2 == 1 => last.time += frame.time,
                    _ => kept.push(frame),
                }
            }
            self.frames = kept;
        }
        let keep = self.seen.is_multiple_of(self.step) && self.frames.len() < self.most;
        self.seen += 1;
        match self.frames.last_mut() {
            Some(last) if !keep => last.time = last.time.saturating_add(time),
            _ => self.frames.push(Frame {
                shown: frame(),
                time,
            }),
        }
    }

    pub fn into_frames(self) -> Vec<Frame<T>> {
        self.frames
    }
}

/// The frames of an animation at the size that `kept` makes of its own, which `scale` brings
/// them to, and that size. `None` for a picture that doesn't move. A file with a damaged end
/// gives what comes before it.
pub fn read(
    bytes: &[u8],
    most_memory: u64,
    kept: impl FnOnce(Size) -> Size,
    scale: impl Fn(&[[u8; 4]], Size, Size) -> Pixels,
) -> Option<(Vec<Frame<Pixels>>, Size)> {
    let (frames, size) = open(bytes, most_memory).ok()??;
    let kept = kept(size);
    let mut reel = Reel::new(kept);
    let mut read = 0;
    for frame in frames {
        let Ok(frame) = frame else {
            break;
        };
        let (top, bottom) = frame.delay().numer_denom_ms();
        let time = match top / bottom.max(1) {
            0..=10 => USUAL_TIME,
            time => time,
        };
        let picture = frame.into_buffer();
        if (picture.width() as i32, picture.height() as i32) != size {
            break;
        }
        reel.push(time, || {
            let pixels: Pixels = picture.pixels().map(|pixel| pixel.0).collect();
            if kept == size {
                pixels
            } else {
                scale(&pixels, size, kept)
            }
        });
        read += size.0 as u64 * size.1 as u64;
        if read > MOST_READ {
            break;
        }
    }
    let frames = reel.into_frames();
    (frames.len() > 1).then_some((frames, kept))
}

/// `None` if it isn't an animation.
fn open(bytes: &[u8], most_memory: u64) -> Result<Option<(Frames<'_>, Size)>> {
    let mut limits = Limits::default();
    limits.max_alloc = Some(most_memory);
    let file = Cursor::new(bytes);
    let size = |(width, height): (u32, u32)| (width as i32, height as i32);
    Ok(match image::guess_format(bytes)? {
        ImageFormat::Gif => {
            let mut decoder = GifDecoder::new(file)?;
            decoder.set_limits(limits)?;
            let size = size(decoder.dimensions());
            Some((decoder.into_frames(), size))
        }
        ImageFormat::WebP => {
            let mut decoder = WebPDecoder::new(file)?;
            decoder.set_limits(limits)?;
            let size = size(decoder.dimensions());
            let moves = decoder.has_animation();
            moves.then(|| (decoder.into_frames(), size))
        }
        ImageFormat::Png => {
            let decoder = PngDecoder::with_limits(file, limits)?;
            let size = size(decoder.dimensions());
            if decoder.is_apng()? {
                Some((decoder.apng()?.into_frames(), size))
            } else {
                None
            }
        }
        _ => None,
    })
}

/// The frames as an animated PNG file that repeats forever.
pub fn write(
    frames: &[Frame<Pixels>],
    (width, height): Size,
) -> Result<Vec<u8>, png::EncodingError> {
    let mut file = Vec::new();
    let mut encoder = png::Encoder::new(&mut file, width as u32, height as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_animated(frames.len() as u32, 0)?;
    let mut writer = encoder.write_header()?;
    for frame in frames {
        let time = u16::try_from(frame.time).unwrap_or(u16::MAX);
        writer.set_frame_delay(time, 1000)?;
        writer.write_image_data(frame.shown.as_flattened())?;
    }
    writer.finish()?;
    Ok(file)
}

#[cfg(test)]
pub mod tests {
    use image::{Delay, Rgba, RgbaImage, codecs::gif::GifEncoder};

    use super::*;

    /// A GIF whose frames are all of one color, each with its time in milliseconds.
    pub fn gif(size: (u32, u32), frames: &[([u8; 4], u32)]) -> Vec<u8> {
        let mut file = Vec::new();
        let mut encoder = GifEncoder::new(&mut file);
        for (color, time) in frames {
            let picture = RgbaImage::from_pixel(size.0, size.1, Rgba(*color));
            let delay = Delay::from_numer_denom_ms(*time, 1);
            let frame = image::Frame::from_parts(picture, 0, 0, delay);
            encoder.encode_frame(frame).unwrap();
        }
        drop(encoder);
        file
    }

    fn read_all(bytes: &[u8]) -> Vec<Frame<Pixels>> {
        let film = read(bytes, 1 << 24, |size| size, |pixels, _, _| pixels.into());
        film.map(|(frames, _)| frames).unwrap_or_default()
    }

    const RED: [u8; 4] = [255, 0, 0, 255];
    const BLUE: [u8; 4] = [0, 0, 255, 255];

    #[test]
    fn films_can_be_read_and_written() {
        let film = read_all(&gif((3, 2), &[(RED, 50), (BLUE, 0), (RED, 200)]));
        let times: Vec<_> = film.iter().map(|frame| frame.time).collect();
        assert_eq!(times, [50, USUAL_TIME, 200]);
        assert_eq!(film[1].shown, [BLUE; 6]);
        let file = write(&film, (3, 2)).unwrap();
        assert_eq!(read_all(&file), film);
        // Half of it still plays.
        let half = read_all(&file[..file.len() - 30]);
        assert_eq!(half, film[..half.len()]);
        assert!(read_all(&gif((3, 2), &[(RED, 50)])).is_empty());
        assert!(read_all(b"GIF89a").is_empty() && read_all(b"").is_empty());
    }

    #[test]
    fn frames_follow_each_other() {
        let film = [30, 100, 20].map(|time| Frame { shown: (), time });
        for (ms, frame) in [(0, 0), (29, 0), (30, 1), (129, 1), (130, 2), (150, 0)] {
            assert_eq!(at(&film, Duration::from_millis(ms)), frame, "{ms}");
        }
        assert_eq!(at::<()>(&[], Duration::from_secs(1)), 0);
    }

    #[test]
    fn long_films_lose_frames_but_no_time() {
        let mut reel = Reel::new((1, 1));
        for index in 0..1000 {
            reel.push(20, || index);
        }
        let film = reel.into_frames();
        assert!((MOST_FRAMES / 2..=MOST_FRAMES).contains(&film.len()));
        assert_eq!(length(&film), Duration::from_secs(20));
        let shown = film.iter().map(|frame| frame.shown);
        assert!(shown.eq((0..1000).step_by(8)));
        // One huge frame is all there is room for.
        let mut reel = Reel::new((4096, 1024));
        (0..5).for_each(|index| reel.push(20, || index));
        assert_eq!(
            reel.into_frames(),
            [Frame {
                shown: 0,
                time: 100
            }]
        );
    }
}
