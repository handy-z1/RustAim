//! Pictures used as crosshairs. They are copied into a folder next to the config file, so
//! that moving or deleting the original changes nothing.

use std::{
    fs::{self, File},
    hash::{DefaultHasher, Hash, Hasher},
    io::{Cursor, Read as _},
    path::{Component, Path, PathBuf, Prefix},
    sync::{Arc, Mutex, OnceLock},
    time::Duration,
};

use crate::{
    config,
    film::{self, Frame, Pixels, Reel},
};
use anyhow::{Context as _, Result, bail};
use image::{
    DynamicImage, ImageDecoder as _, ImageFormat, ImageReader, Limits, imageops::FilterType,
};

/// Larger pictures are made smaller when they are added; a crosshair needs no more.
const LARGEST: u32 = 512;
/// The same for pictures that move, which take this much for every frame.
const LARGEST_MOVING: i32 = 256;
/// Anything larger than this is not meant to be a crosshair.
const MOST: u32 = 12_000;
const LARGEST_FILE: u64 = 64 * 1024 * 1024;
/// The most memory decoding one picture may take.
const LARGEST_DECODED: u64 = 256 * 1024 * 1024;
/// How many pixels of pictures made ready to show are kept, all together.
const SHOWN_PIXELS: usize = film::MOST_PIXELS;
/// How different a background pixel can be from the corner, for each channel.
const TOLERANCE: u8 = 28;

static FOLDER: OnceLock<PathBuf> = OnceLock::new();
/// The pictures in use while the editor is open.
static LOADED: Mutex<Vec<(Source, Option<Arc<Picture>>)>> = Mutex::new(Vec::new());

/// Pictures made ready to show. Unlike [`LOADED`], these stay while playing: they are small,
/// and a crosshair that moves or comes back when aiming needs them again at once.
static SHOWN: Mutex<Vec<(Look, Arc<Shown>)>> = Mutex::new(Vec::new());

/// A file, and whether its background is taken away.
type Source = (String, bool);

/// How a picture is shown: its file, background, size and turn.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Look {
    source: Source,
    size: i32,
    rotation: i32,
}

/// A picture at its size on the screen, and turned.
#[derive(Debug, PartialEq)]
pub struct Shown {
    pub width: i32,
    pub height: i32,
    /// At least one.
    frames: Vec<Frame<Pixels>>,
    /// The brightness of its brightest pixel, for [`recolored`].
    pub brightest: f32,
}

impl Shown {
    pub fn moves(&self) -> bool {
        self.frames.len() > 1
    }

    pub fn pixels(&self, frame: usize) -> &[[u8; 4]] {
        &self.frames[frame.min(self.frames.len() - 1)].shown
    }

    pub fn frame_count(&self) -> usize {
        self.frames.len()
    }

    /// The frame that shows after `time`.
    pub fn frame_at(&self, time: Duration) -> usize {
        film::at(&self.frames, time)
    }

    /// How long it takes until it starts over.
    pub fn length(&self) -> Duration {
        film::length(&self.frames)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Picture {
    pub width: i32,
    pub height: i32,
    /// At least one.
    frames: Vec<Frame<Pixels>>,
}

/// Sets where pictures are kept: in `images`, next to the config file.
pub fn set_folder(config: &Path) {
    let _ = FOLDER.set(config.with_file_name("images"));
}

/// `None` if the file is missing or not a picture.
pub fn load(file: &str, without_background: bool) -> Option<Arc<Picture>> {
    if file.is_empty() {
        return None;
    }
    let source = (file.to_string(), without_background);
    let mut loaded = LOADED.lock().ok()?;
    if let Some((_, picture)) = loaded.iter().find(|(known, _)| *known == source) {
        return picture.clone();
    }
    let read = || Picture::decode(&read_file(&place(file)?).ok()?).ok();
    let picture = read().map(|mut picture| {
        if without_background {
            picture.remove_background();
        }
        Arc::new(picture)
    });
    if loaded.len() >= 8 {
        loaded.remove(0);
    }
    loaded.push((source, picture.clone()));
    picture
}

/// What the picture layer of a crosshair shows. `None` if it is hidden, or if the file is
/// missing or not a picture.
pub fn shown_by(image: &config::Image) -> Option<Arc<Shown>> {
    if !image.enabled || image.size <= 0 {
        return None;
    }
    let (size, rotation) = (image.size, image.rotation);
    shown(&image.file, image.remove_background, size, rotation)
}

/// The picture `file` with its longer side `size`, turned clockwise by `rotation` degrees.
/// `None` if the file is missing or not a picture.
fn shown(file: &str, without_background: bool, size: i32, rotation: i32) -> Option<Arc<Shown>> {
    let look = Look {
        source: (file.to_string(), without_background),
        size,
        rotation,
    };
    let known = SHOWN
        .lock()
        .ok()?
        .iter()
        .find(|(it, _)| *it == look)
        .cloned();
    if let Some((_, shown)) = known {
        return Some(shown);
    }
    let picture = load(file, without_background)?;
    let fitted = picture.fitted(size);
    let (width, height) = turned_size(fitted, rotation);
    // Large films lose frames here, so that they don't take more and more memory.
    let mut reel = Reel::new((width, height));
    for frame in &picture.frames {
        reel.push(frame.time, || {
            let pixels = scaled(&frame.shown, (picture.width, picture.height), fitted);
            if rotation == 0 {
                pixels
            } else {
                turned(&pixels, fitted, rotation)
            }
        });
    }
    let frames = reel.into_frames();
    let visible = frames.iter().flat_map(|frame| &frame.shown);
    let brightest = visible
        .filter(|pixel| pixel[3] > 0)
        .map(|pixel| brightness(*pixel))
        .fold(0.0, f32::max);
    let shown = Arc::new(Shown {
        width,
        height,
        frames,
        brightest,
    });
    let mut kept = SHOWN.lock().ok()?;
    // The newest one is always kept, then as many earlier ones as fit.
    let pixels = |it: &Shown| {
        it.frames
            .iter()
            .map(|frame| frame.shown.len())
            .sum::<usize>()
    };
    let mut room = SHOWN_PIXELS.saturating_sub(pixels(&shown));
    let mut newest_first = std::mem::take(&mut *kept);
    newest_first.reverse();
    newest_first.retain(|(_, it)| {
        let needed = pixels(it);
        let fits = needed <= room;
        if fits {
            room -= needed;
        }
        fits
    });
    newest_first.truncate(7);
    newest_first.reverse();
    *kept = newest_first;
    kept.push((look, Arc::clone(&shown)));
    Some(shown)
}

/// Where the picture `file` is. A whole path can also be used, but not one on another computer:
/// opening it would tell that computer who is signed in here, and configs get shared.
fn place(file: &str) -> Option<PathBuf> {
    let local = match Path::new(file).components().next()? {
        Component::Prefix(prefix) => {
            matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_))
        }
        _ => true,
    };
    local.then(|| Some(FOLDER.get()?.join(file)))?
}

/// Reads no more than a picture can have, whatever the file says about its size.
fn read_file(path: &Path) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)
        .and_then(|file| file.take(LARGEST_FILE + 1).read_to_end(&mut bytes))
        .with_context(|| format!("reading {}", path.display()))?;
    if bytes.len() as u64 > LARGEST_FILE {
        bail!("the file is too large for a picture");
    }
    Ok(bytes)
}

/// Frees the loaded pictures. The ones made ready to show stay.
pub fn forget() {
    if let Ok(mut loaded) = LOADED.lock() {
        *loaded = Vec::new();
    }
}

/// Copies a picture into the folder. Returns the name to find it by.
pub fn add_file(path: &Path) -> Result<String> {
    let bytes = read_file(path)?;
    let name = path.file_stem().unwrap_or_default().to_string_lossy();
    add(&bytes, &name)
}

/// Like [`add_file`], for a picture that is not a file.
pub fn add(bytes: &[u8], name: &str) -> Result<String> {
    let folder = FOLDER.get().context("no folder for pictures")?;
    let mut picture = decode(bytes)?;
    let png = if let Some(film) = moving(bytes) {
        film::write(&film.frames, (film.width, film.height))?
    } else {
        if picture.width().max(picture.height()) > LARGEST {
            picture = picture.resize(LARGEST, LARGEST, FilterType::Triangle);
        }
        let mut png = Cursor::new(Vec::new());
        picture.to_rgba8().write_to(&mut png, ImageFormat::Png)?;
        png.into_inner()
    };
    let mut hasher = DefaultHasher::new();
    png.hash(&mut hasher);
    let plain = |letter: &char| letter.is_alphanumeric() || matches!(letter, '-' | '_' | ' ');
    let name: String = name.chars().filter(plain).take(40).collect();
    // The same picture gets the same name, so adding it twice keeps one copy.
    let file = format!("{}-{:08x}.png", name.trim(), hasher.finish() as u32);
    fs::create_dir_all(folder).with_context(|| format!("creating {}", folder.display()))?;
    let path = folder.join(&file);
    if !path.exists() {
        // Renaming puts it there in one step, so it is never half written.
        let id = std::thread::current().id();
        let temporary = folder.join(format!("{file}.{id:?}.tmp"));
        fs::write(&temporary, png).with_context(|| format!("writing {file}"))?;
        fs::rename(&temporary, &path).with_context(|| format!("writing {file}"))?;
    }
    if let Ok(mut loaded) = LOADED.lock() {
        loaded.retain(|((known, _), _)| *known != file);
    }
    if let Ok(mut shown) = SHOWN.lock() {
        shown.retain(|(look, _)| look.source.0 != file);
    }
    Ok(file)
}

fn decode(bytes: &[u8]) -> Result<DynamicImage> {
    let reader =
        || -> Result<_> { Ok(ImageReader::new(Cursor::new(bytes)).with_guessed_format()?) };
    let (width, height) = reader()?
        .into_dimensions()
        .context("this is not a PNG, JPG, GIF, WebP or BMP picture")?;
    if width.max(height) > MOST {
        bail!("the picture is too large");
    }
    if width == 0 || height == 0 {
        bail!("the picture is empty");
    }
    let mut reader = reader()?;
    let mut limits = Limits::default();
    limits.max_alloc = Some(LARGEST_DECODED);
    reader.limits(limits);
    let mut decoder = reader.into_decoder().context("the picture is damaged")?;
    // Phones save photos as they were held, with a note on how to turn them.
    let orientation = decoder.orientation()?;
    let mut picture = DynamicImage::from_decoder(decoder).context("the picture is damaged")?;
    picture.apply_orientation(orientation);
    Ok(picture)
}

/// The picture with all its frames, if it moves.
fn moving(bytes: &[u8]) -> Option<Picture> {
    let kept = |whole: (i32, i32)| match whole {
        (width, height) if width.max(height) > LARGEST_MOVING => fitted(whole, LARGEST_MOVING),
        _ => whole,
    };
    let (frames, (width, height)) = film::read(bytes, LARGEST_DECODED, kept, scaled)?;
    Some(Picture {
        width,
        height,
        frames,
    })
}

impl Picture {
    fn decode(bytes: &[u8]) -> Result<Self> {
        if let Some(moving) = moving(bytes) {
            return Ok(moving);
        }
        let mut picture = decode(bytes)?;
        // Pictures added through RustAim already are this small, but a config can name any
        // file. A crosshair needs no more.
        if picture.width().max(picture.height()) > LARGEST {
            picture = picture.resize(LARGEST, LARGEST, FilterType::Triangle);
        }
        let picture = picture.to_rgba8();
        if picture.width() == 0 || picture.height() == 0 {
            bail!("the picture is empty");
        }
        Ok(Self {
            width: picture.width() as i32,
            height: picture.height() as i32,
            frames: vec![Frame {
                shown: picture.pixels().map(|pixel| pixel.0).collect(),
                time: 0,
            }],
        })
    }

    /// Its size on the screen when the longer side is `size`.
    pub fn fitted(&self, size: i32) -> (i32, i32) {
        fitted((self.width, self.height), size)
    }

    /// Makes everything transparent that looks like the top left corner and is connected
    /// to the edge.
    fn remove_background(&mut self) {
        let size = (self.width, self.height);
        for frame in &mut self.frames {
            remove_background(&mut frame.shown, size);
        }
    }
}

/// `size` with its longer side `longer`.
fn fitted((width, height): (i32, i32), longer: i32) -> (i32, i32) {
    let whole = width.max(height).max(1) as f32;
    let side = |side: i32| ((side as f32 * longer as f32 / whole).round() as i32).max(1);
    (side(width), side(height))
}

/// The pixels of a picture as big as `from` at another size: sharp when enlarged, averaged when made smaller.
fn scaled(pixels: &[[u8; 4]], from: (i32, i32), (width, height): (i32, i32)) -> Pixels {
    let columns: Vec<_> = (0..width).map(|x| span(x, width, from.0)).collect();
    let mut scaled = Vec::with_capacity((width * height) as usize);
    for y in 0..height {
        let rows = span(y, height, from.1);
        for columns in &columns {
            scaled.push(mix(rows.clone().flat_map(|y| {
                let row = y * from.0;
                columns.clone().map(move |x| pixels[(row + x) as usize])
            })));
        }
    }
    scaled
}

fn remove_background(pixels: &mut [[u8; 4]], (width, height): (i32, i32)) {
    let corner = pixels[0];
    let close = |pixel: [u8; 4]| {
        let channels = pixel.iter().zip(corner);
        pixel[3] == 0
            || channels
                .into_iter()
                .all(|(a, b)| a.abs_diff(b) <= TOLERANCE)
    };
    let across = (0..width).flat_map(|x| [(x, 0), (x, height - 1)]);
    let down = (0..height).flat_map(|y| [(0, y), (width - 1, y)]);
    let mut seen = vec![false; pixels.len()];
    let mut next = Vec::new();
    // Each pixel is looked at once, so the list never holds more than all of them.
    let mut visit = |(x, y): (i32, i32), next: &mut Vec<(i32, i32)>| {
        if x < 0 || y < 0 || x >= width || y >= height {
            return;
        }
        let index = (y * width + x) as usize;
        if !std::mem::replace(&mut seen[index], true) {
            next.push((x, y));
        }
    };
    for place in across.chain(down) {
        visit(place, &mut next);
    }
    while let Some((x, y)) = next.pop() {
        let index = (y * width + x) as usize;
        if !close(pixels[index]) {
            continue;
        }
        pixels[index] = [0; 4];
        for place in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
            visit(place, &mut next);
        }
    }
}

/// Which of `from` pixels end up in pixel `index` of `to`.
fn span(index: i32, to: i32, from: i32) -> std::ops::Range<i32> {
    let edge = |index: i32| (i64::from(index) * i64::from(from) / i64::from(to)) as i32;
    let start = edge(index);
    start..edge(index + 1).max(start + 1)
}

/// From 0 to 1.
fn brightness([r, g, b, _]: [u8; 4]) -> f32 {
    (u32::from(r) * 3 + u32::from(g) * 6 + u32::from(b)) as f32 / 2550.0
}

/// The pixel in a shade of `color`. The brightest one of its picture is `color` itself.
pub fn recolored(pixel: [u8; 4], color: [u8; 3], brightest: f32) -> [u8; 4] {
    // A black picture has no shades to keep.
    let shade = if brightest < 0.1 {
        1.0
    } else {
        brightness(pixel) / brightest
    };
    let [r, g, b] = color.map(|value| (f32::from(value) * shade).round() as u8);
    [r, g, b, pixel[3]]
}

/// The average of some pixels.
fn mix(pixels: impl Iterator<Item = [u8; 4]>) -> [u8; 4] {
    let mut count = 0;
    // Shrinking a large picture a lot can add up more than a u32 holds.
    let mut sum = [0u64; 4];
    for pixel in pixels {
        let [r, g, b, a] = pixel.map(u64::from);
        // Transparent pixels have no color to add.
        for (sum, value) in sum.iter_mut().zip([r * a, g * a, b * a, a]) {
            *sum += value;
        }
        count += 1;
    }
    let [r, g, b, a] = sum;
    if a == 0 {
        return [0; 4];
    }
    let color = |sum: u64| ((sum + a / 2) / a) as u8;
    [
        color(r),
        color(g),
        color(b),
        ((a + count / 2) / count) as u8,
    ]
}

/// The room a picture needs when it is turned by `degrees`. Odd sides stay odd and even ones
/// even, so that its middle stays where it is.
pub fn turned_size((width, height): (i32, i32), degrees: i32) -> (i32, i32) {
    match degrees.rem_euclid(360) {
        0 | 180 => (width, height),
        90 | 270 => (height, width),
        degrees => {
            let (sin, cos) = (degrees as f32).to_radians().sin_cos();
            let (sin, cos) = (sin.abs(), cos.abs());
            let side = |length: f32, like: i32| {
                let side = (length - 0.01).ceil() as i32;
                side + (side - like).rem_euclid(2)
            };
            let (across, down) = (width as f32, height as f32);
            (
                side(across * cos + down * sin, width),
                side(across * sin + down * cos, height),
            )
        }
    }
}

/// A picture of `size`, turned clockwise. The result has the size from [`turned_size`].
pub fn turned(pixels: &[[u8; 4]], size: (i32, i32), degrees: i32) -> Vec<[u8; 4]> {
    /// Places looked at in each direction for every pixel, to keep the edges smooth.
    const STEPS: i32 = 3;
    let (width, height) = size;
    let (wide, high) = turned_size(size, degrees);
    let (sin, cos) = (degrees as f32).to_radians().sin_cos();
    let half = |side: i32| side as f32 / 2.0;
    let before = |x: f32, y: f32| {
        let (x, y) = (x - half(wide), y - half(high));
        let column = (x * cos + y * sin + half(width)).floor() as i32;
        let row = (y * cos - x * sin + half(height)).floor() as i32;
        let inside = (0..width).contains(&column) && (0..height).contains(&row);
        if inside {
            pixels[(row * width + column) as usize]
        } else {
            [0; 4]
        }
    };
    let step = |step: i32| (step as f32 + 0.5) / STEPS as f32;
    let pixel = |x: i32, y: i32| {
        mix((0..STEPS * STEPS)
            .map(|n| before(x as f32 + step(n % STEPS), y as f32 + step(n / STEPS))))
    };
    (0..high)
        .flat_map(|y| (0..wide).map(move |x| (x, y)))
        .map(|(x, y)| pixel(x, y))
        .collect()
}

#[cfg(test)]
pub mod tests {
    use super::*;

    const WHITE: [u8; 4] = [255; 4];
    const RED: [u8; 4] = [255, 0, 0, 255];

    fn picture(width: i32, pixels: &[[u8; 4]]) -> Picture {
        Picture {
            width,
            height: pixels.len() as i32 / width,
            frames: vec![Frame {
                shown: pixels.into(),
                time: 0,
            }],
        }
    }

    /// Pictures added in tests go into a folder of their own.
    pub fn use_test_folder() {
        let folder = std::env::temp_dir().join("rustaim-tests");
        set_folder(&folder.join("config.toml"));
    }

    pub fn png(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = Cursor::new(Vec::new());
        let picture = image::RgbaImage::from_pixel(width, height, image::Rgba(RED));
        picture.write_to(&mut bytes, ImageFormat::Png).unwrap();
        bytes.into_inner()
    }

    #[test]
    fn added_pictures_can_be_loaded() {
        use_test_folder();
        let file = add(&png(1024, 256), "my: aim/..").unwrap();
        assert!(file.starts_with("my aim-"), "{file}");
        let loaded = load(&file, false).unwrap();
        assert_eq!((loaded.width, loaded.height), (512, 128));
        assert_eq!(loaded.fitted(64), (64, 16));
        assert_eq!(add(&png(1024, 256), "my: aim/..").unwrap(), file);
        assert!(add(b"not a picture", "x").is_err());
        assert!(load("missing.png", false).is_none() && load("", false).is_none());
    }

    #[test]
    fn large_pictures_are_made_smaller_and_shown_from_memory() {
        use_test_folder();
        let folder = FOLDER.get().unwrap();
        fs::create_dir_all(folder).unwrap();
        let path = folder.join(format!("large-{}.png", std::process::id()));
        fs::write(&path, png(2000, 1000)).unwrap();
        let file = path.to_string_lossy().into_owned();
        let loaded = load(&file, false).unwrap();
        assert_eq!((loaded.width, loaded.height), (512, 256));

        let shown = shown(&file, false, 40, 90).unwrap();
        assert_eq!((shown.width, shown.height), (20, 40));
        assert!(shown.pixels(0).iter().all(|pixel| *pixel == RED) && !shown.moves());
        // Moving or aiming doesn't read the file again.
        fs::remove_file(&path).unwrap();
        forget();
        assert_eq!(super::shown(&file, false, 40, 90), Some(shown));
        assert_eq!(super::shown(&file, false, 41, 90), None);
    }

    #[test]
    fn many_pixels_mix_without_overflow() {
        let mixed = mix(std::iter::repeat_n(WHITE, 300_000));
        assert_eq!(mixed, WHITE);
    }

    #[test]
    fn files_on_other_computers_are_left_alone() {
        use_test_folder();
        let folder = FOLDER.get().unwrap();
        assert_eq!(place("a.png"), Some(folder.join("a.png")));
        assert_eq!(place("C:\\a.png"), Some("C:\\a.png".into()));
        for file in [
            r"\\server\share\a.png",
            "//server/share/a.png",
            r"\\?\UNC\server\share\a.png",
            r"\\.\pipe\a",
        ] {
            assert_eq!(place(file), None, "{file}");
        }
    }

    #[test]
    fn scaling() {
        let dots = [WHITE, [0; 4], [0; 4], WHITE];
        let large = scaled(&dots, (2, 2), (4, 4));
        assert_eq!(large[..4], [WHITE, WHITE, [0; 4], [0; 4]]);
        // Half covered, but still white.
        assert_eq!(scaled(&dots, (2, 2), (1, 1)), [[255, 255, 255, 128]]);
    }

    #[test]
    fn quarter_turns_keep_every_pixel() {
        let pixels = [WHITE, RED, [0; 4], RED, [0; 4], WHITE];
        assert_eq!(turned_size((3, 2), 90), (2, 3));
        let right = [RED, WHITE, [0; 4], RED, WHITE, [0; 4]];
        assert_eq!(turned(&pixels, (3, 2), 90), right);
        assert_eq!(turned(&right, (2, 3), 270), pixels);
        let mut back = pixels;
        back.reverse();
        assert_eq!(turned(&pixels, (3, 2), 180), back);
    }

    #[test]
    fn turned_pictures_fit_and_keep_their_middle() {
        for size in [(40, 40), (64, 17), (9, 30), (1, 1)] {
            let count = (size.0 * size.1) as usize;
            for degrees in [1, 30, 45, 135, 200, 359] {
                let (wide, high) = turned_size(size, degrees);
                assert_eq!((wide % 2, high % 2), (size.0 % 2, size.1 % 2));
                let pixels = turned(&vec![RED; count], size, degrees);
                assert_eq!(pixels.len() as i32, wide * high);
                // As much of it is there as before, and only in its own color.
                let covered: f32 = pixels.iter().map(|pixel| f32::from(pixel[3]) / 255.0).sum();
                let missing = (covered - count as f32).abs() / count as f32;
                assert!(count == 1 || missing < 0.02, "{size:?} {degrees} {covered}");
                assert!(pixels.iter().all(|it| it[3] == 0 || it[..3] == RED[..3]));
            }
        }
    }

    #[test]
    fn backgrounds_are_removed_from_the_edge_only() {
        let mut pixels = [WHITE; 25];
        for index in [6, 7, 8, 11, 13, 16, 17, 18] {
            pixels[index] = RED;
        }
        let mut ring = picture(5, &pixels);
        ring.remove_background();
        let pixels = &ring.frames[0].shown;
        assert_eq!(pixels[0], [0; 4]);
        assert_eq!(pixels[6], RED);
        assert_eq!(pixels[12], WHITE);
    }

    #[test]
    fn recoloring_keeps_shades() {
        let green = |pixel, brightest| recolored(pixel, [0, 200, 0], brightest);
        assert_eq!(green(WHITE, 1.0), [0, 200, 0, 255]);
        assert_eq!(green([0, 0, 0, 255], 1.0), [0, 0, 0, 255]);
        // Black pictures have no shades.
        assert_eq!(green([0, 0, 0, 90], 0.0), [0, 200, 0, 90]);
    }

    #[test]
    fn films_play_from_memory() {
        use_test_folder();
        let blue = [0, 0, 255, 255];
        let film = film::tests::gif((600, 300), &[(RED, 40), (blue, 60), (RED, 40)]);
        let file = add(&film, "film").unwrap();
        assert_eq!(add(&film, "film").unwrap(), file);
        let loaded = load(&file, false).unwrap();
        assert_eq!((loaded.width, loaded.height), (256, 128));
        let playing = shown(&file, false, 50, 0).unwrap();
        assert_eq!((playing.width, playing.height), (50, 25));
        assert!(playing.moves() && playing.frame_count() == 3);
        assert_eq!(playing.length(), Duration::from_millis(140));
        let color = |ms| playing.pixels(playing.frame_at(Duration::from_millis(ms)))[0];
        assert_eq!([color(0), color(45), color(110)], [RED, blue, RED]);
        // A huge one keeps its time, but not every frame.
        let huge = shown(&file, false, 1000, 0).unwrap();
        assert!(huge.frame_count() < 9 && huge.length() == playing.length());
    }
}
