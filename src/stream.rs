//! A picture of the crosshair for streaming programs such as OBS, which capture the game but
//! not what is over it.
//!
//! It is a transparent PNG as big as the screen, with the crosshair at its place. OBS loads a
//! picture again when its file changes, so it follows every edit.

use std::{
    io::{self, Write},
    path::{Path, PathBuf},
    sync::{
        OnceLock,
        mpsc::{self, Receiver, RecvTimeoutError, Sender},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use anyhow::{Context as _, Result};

use crate::{
    config::Crosshair,
    crosshair::Rect,
    log,
    monitor::Screen,
    raster::{self, Bitmap},
    storage,
};

/// OBS only sees in which second a file changed, and looks once a second. Two changes in the
/// same one would leave it with the first.
const PAUSE: Duration = Duration::from_millis(1100);
/// How often writing is tried again, such as while a virus scanner holds the file.
const TRIES: u32 = 10;

static FILE: OnceLock<PathBuf> = OnceLock::new();

/// Sets where the picture goes: next to the config file.
pub fn set_folder(config: &Path) {
    let _ = FILE.set(config.with_file_name("crosshair-for-obs.png"));
}

/// Where the picture is.
pub fn file() -> &'static Path {
    FILE.get().map_or(Path::new(""), PathBuf::as_path)
}

/// Keeps the picture up to date, on a thread of its own that sleeps in between.
pub struct Stream {
    pictures: Option<Sender<Picture>>,
    writer: Option<JoinHandle<()>>,
    /// What the last picture shows, if anything, and on how big a screen.
    last: Option<(Option<Crosshair>, (i32, i32))>,
}

/// The screen's size and what is on it.
struct Picture {
    size: (i32, i32),
    /// Relative to the middle of the screen.
    aim: (i32, i32),
    bitmap: Option<Bitmap>,
}

impl Stream {
    pub fn new() -> Result<Self> {
        Self::to(file().to_path_buf())
    }

    fn to(path: PathBuf) -> Result<Self> {
        let (pictures, queue) = mpsc::channel();
        let writer = thread::Builder::new()
            .name("stream".into())
            .spawn(move || write_all(&path, &queue))
            .context("starting the picture for OBS")?;
        Ok(Self {
            pictures: Some(pictures),
            writer: Some(writer),
            last: None,
        })
    }

    /// Whether nothing was shown yet.
    pub fn is_empty(&self) -> bool {
        self.last.is_none()
    }

    /// Shows `crosshair` on a screen like `screen`, or nothing.
    pub fn show(&mut self, crosshair: Option<&Crosshair>, screen: &Screen) {
        let size = (screen.width(), screen.height());
        let same =
            |(shown, on): &(Option<Crosshair>, _)| shown.as_ref() == crosshair && *on == size;
        if self.last.as_ref().is_some_and(same) {
            return;
        }
        let aim = crosshair.map_or((0, 0), |it| (it.offset_x, it.offset_y));
        let bitmap = crosshair.and_then(|it| Bitmap::of_within(it, around(size, aim)));
        self.last = Some((crosshair.cloned(), size));
        if let Some(pictures) = &self.pictures {
            // Fails if the thread is gone, and then there is nothing to do about it.
            let _ = pictures.send(Picture { size, aim, bitmap });
        }
    }
}

impl Drop for Stream {
    /// Leaves an empty picture: a missing one would make OBS ask about it when it starts.
    fn drop(&mut self) {
        self.pictures = None;
        if let Some(writer) = self.writer.take() {
            let _ = writer.join();
        }
    }
}

/// The screen, relative to an aim point that is `aim` away from its middle.
fn around((width, height): (i32, i32), aim: (i32, i32)) -> Rect {
    let (left, top) = (-width / 2 - aim.0, -height / 2 - aim.1);
    Rect {
        left,
        top,
        right: left + width,
        bottom: top + height,
    }
}

/// Writes the pictures that arrive, but only the newest one in a while.
fn write_all(path: &Path, queue: &Receiver<Picture>) {
    let mut size = (1, 1);
    while let Ok(mut picture) = queue.recv() {
        let mut failures = 0;
        loop {
            size = picture.size;
            let written = write(path, &picture);
            let again = match &written {
                Ok(()) => false,
                Err(error) => {
                    failures += 1;
                    if failures == 1 {
                        log::write(&format!("The picture for OBS isn't up to date: {error:#}"));
                    }
                    failures < TRIES
                }
            };
            match newest(queue, PAUSE) {
                Ok(Some(newer)) => picture = newer,
                Ok(None) if again => {}
                Ok(None) => break,
                Err(_) => return clear(path, size),
            }
        }
    }
    clear(path, size);
}

/// Waits for `pause`, or less if there won't be any more pictures.
fn newest(queue: &Receiver<Picture>, pause: Duration) -> Result<Option<Picture>, RecvTimeoutError> {
    let end = Instant::now() + pause;
    let mut newest = None;
    loop {
        match queue.recv_timeout(end.saturating_duration_since(Instant::now())) {
            Ok(picture) => newest = Some(picture),
            Err(RecvTimeoutError::Timeout) => return Ok(newest),
            Err(error) => return Err(error),
        }
    }
}

fn clear(path: &Path, size: (i32, i32)) {
    let nothing = Picture {
        size,
        aim: (0, 0),
        bitmap: None,
    };
    if let Err(error) = write(path, &nothing) {
        log::write(&format!(
            "The picture for OBS still shows a crosshair: {error:#}"
        ));
    }
}

fn write(path: &Path, picture: &Picture) -> Result<()> {
    storage::replace(path, |file| {
        let mut file = io::BufWriter::new(file);
        encode(picture, &mut file).map_err(io::Error::other)?;
        file.flush()
    })
}

/// Row by row, because a whole 4K picture would take 33 MB for a moment.
fn encode(picture: &Picture, file: impl Write) -> Result<(), png::EncodingError> {
    let (width, height) = picture.size;
    let mut encoder = png::Encoder::new(file, width as u32, height as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    let mut writer = encoder.write_header()?;
    let mut rows = writer.stream_writer_with_size(width as usize * 4)?;
    let screen = around(picture.size, picture.aim);
    let empty = vec![0; width as usize * 4];
    let mut row = empty.clone();
    for y in screen.top..screen.bottom {
        let drawn = picture
            .bitmap
            .as_ref()
            .filter(|it| (it.bounds.top..it.bounds.bottom).contains(&y));
        let Some(bitmap) = drawn else {
            rows.write_all(&empty)?;
            continue;
        };
        row.copy_from_slice(&empty);
        let bounds = bitmap.bounds;
        let start = ((y - bounds.top) * bounds.width()) as usize;
        let pixels = &bitmap.pixels[start..start + bounds.width() as usize];
        for (x, pixel) in (bounds.left..).zip(pixels) {
            if (screen.left..screen.right).contains(&x) {
                let at = (x - screen.left) as usize * 4;
                row[at..at + 4].copy_from_slice(&raster::straight(*pixel));
            }
        }
        rows.write_all(&row)?;
    }
    rows.finish()?;
    writer.finish()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use image::RgbaImage;

    use super::*;

    const SCREEN: Screen = Screen {
        left: -300,
        top: 0,
        right: 0,
        bottom: 201,
        primary: false,
        foreground: true,
    };

    fn read(path: &Path) -> Option<RgbaImage> {
        Some(image::open(path).ok()?.into_rgba8())
    }

    /// Waits for the thread, but not forever.
    fn shown(path: &Path, is_right: impl Fn(&RgbaImage) -> bool) -> bool {
        (0..100).any(|_| {
            thread::sleep(Duration::from_millis(50));
            read(path).is_some_and(|picture| is_right(&picture))
        })
    }

    #[test]
    fn the_picture_follows_the_crosshair_and_ends_empty() {
        let folder = std::env::temp_dir().join(format!("rustaim-obs-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let path = folder.join("crosshair.png");
        let mut crosshair = Crosshair::default();
        crosshair.lines.top = false;
        let green = |picture: &RgbaImage, x, y| picture.get_pixel(x, y).0 == [0, 255, 0, 255];

        let mut stream = Stream::to(path.clone()).unwrap();
        stream.show(Some(&crosshair), &SCREEN);
        assert!(shown(&path, |it| green(it, 150, 108)
            && it.dimensions() == (300, 201)));
        // Many edits at once end with the last one.
        for offset in 1..=60 {
            crosshair.offset_x = offset;
            stream.show(Some(&crosshair), &SCREEN);
        }
        assert!(shown(&path, |it| green(it, 210, 108) && !green(it, 150, 108)));
        // Partly off the screen.
        crosshair.offset_x = -150;
        stream.show(Some(&crosshair), &SCREEN);
        assert!(shown(&path, |it| green(it, 8, 100) && !green(it, 291, 100)));
        drop(stream);
        let last = read(&path).unwrap();
        assert!(last.pixels().all(|pixel| pixel.0 == [0; 4]));
        fs::remove_dir_all(folder).unwrap();
    }
}
