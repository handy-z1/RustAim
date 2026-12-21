//! Pictures used as crosshairs. They are copied into a folder next to the config file, so
//! that moving or deleting the original changes nothing.

use std::{
    fs::{self, File},
    hash::{DefaultHasher, Hash, Hasher},
    io::{Cursor, Read as _},
    path::{Component, Path, PathBuf, Prefix},
    sync::{Arc, Mutex, OnceLock},
};

use anyhow::{Context as _, Result, bail};
use image::{
    DynamicImage, ImageDecoder as _, ImageFormat, ImageReader, Limits, imageops::FilterType,
};

/// Larger pictures are made smaller when they are added; a crosshair needs no more.
const LARGEST: u32 = 512;
/// Anything larger than this is not meant to be a crosshair.
const MOST: u32 = 12_000;
const LARGEST_FILE: u64 = 64 * 1024 * 1024;
/// The most memory decoding one picture may take.
const LARGEST_DECODED: u64 = 256 * 1024 * 1024;
/// How many pixels of pictures made ready to show are kept, all together.
const SHOWN_PIXELS: usize = 1 << 20;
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

/// How a picture is shown: its file, background, size, turn and color.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Look {
    source: Source,
    size: i32,
    rotation: i32,
    color: Option<[u8; 3]>,
}

/// A picture at its size on the screen, turned and colored.
#[derive(Debug, PartialEq, Eq)]
pub struct Shown {
    pub width: i32,
    pub height: i32,
    /// Red, green, blue and alpha, not premultiplied.
    pub pixels: Vec<[u8; 4]>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Picture {
    pub width: i32,
    pub height: i32,
    /// Red, green, blue and alpha, not premultiplied.
    pixels: Vec<[u8; 4]>,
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

/// The picture `file` with its longer side `size`, turned clockwise by `rotation` degrees and
/// in shades of `color`. `None` if the file is missing or not a picture.
pub fn shown(
    file: &str,
    without_background: bool,
    size: i32,
    rotation: i32,
    color: Option<[u8; 3]>,
) -> Option<Arc<Shown>> {
    let look = Look {
        source: (file.to_string(), without_background),
        size,
        rotation,
        color,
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
    let mut pixels = picture.scaled(fitted.0, fitted.1);
    if rotation != 0 {
        pixels = turned(&pixels, fitted, rotation);
    }
    let (width, height) = turned_size(fitted, rotation);
    if let Some(color) = color {
        recolor(&mut pixels, color);
    }
    let shown = Arc::new(Shown {
        width,
        height,
        pixels,
    });
    let mut kept = SHOWN.lock().ok()?;
    // The newest one is always kept, then as many earlier ones as fit.
    let mut room = SHOWN_PIXELS.saturating_sub(shown.pixels.len());
    let mut newest_first = std::mem::take(&mut *kept);
    newest_first.reverse();
    newest_first.retain(|(_, it)| {
        let fits = it.pixels.len() <= room;
        if fits {
            room -= it.pixels.len();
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
    if picture.width().max(picture.height()) > LARGEST {
        picture = picture.resize(LARGEST, LARGEST, FilterType::Triangle);
    }
    let mut png = Cursor::new(Vec::new());
    picture.to_rgba8().write_to(&mut png, ImageFormat::Png)?;
    let png = png.into_inner();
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

impl Picture {
    fn decode(bytes: &[u8]) -> Result<Self> {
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
            pixels: picture.pixels().map(|pixel| pixel.0).collect(),
        })
    }

    /// Its size on the screen when the longer side is `size`.
    pub fn fitted(&self, size: i32) -> (i32, i32) {
        let longer = self.width.max(self.height).max(1) as f32;
        let side = |side: i32| ((side as f32 * size as f32 / longer).round() as i32).max(1);
        (side(self.width), side(self.height))
    }

    /// The pixels at another size: sharp when enlarged, averaged when made smaller.
    pub fn scaled(&self, width: i32, height: i32) -> Vec<[u8; 4]> {
        let columns: Vec<_> = (0..width).map(|x| span(x, width, self.width)).collect();
        let mut pixels = Vec::with_capacity((width * height) as usize);
        for y in 0..height {
            let rows = span(y, height, self.height);
            for columns in &columns {
                pixels.push(self.average(columns.clone(), rows.clone()));
            }
        }
        pixels
    }

    fn average(&self, columns: std::ops::Range<i32>, rows: std::ops::Range<i32>) -> [u8; 4] {
        mix(rows.flat_map(|y| {
            let row = y * self.width;
            columns
                .clone()
                .map(move |x| self.pixels[(row + x) as usize])
        }))
    }

    /// Makes everything transparent that looks like the top left corner and is connected
    /// to the edge.
    fn remove_background(&mut self) {
        let corner = self.pixels[0];
        let close = |pixel: [u8; 4]| {
            let channels = pixel.iter().zip(corner);
            pixel[3] == 0
                || channels
                    .into_iter()
                    .all(|(a, b)| a.abs_diff(b) <= TOLERANCE)
        };
        let (width, height) = (self.width, self.height);
        let across = (0..width).flat_map(|x| [(x, 0), (x, height - 1)]);
        let down = (0..height).flat_map(|y| [(0, y), (width - 1, y)]);
        let mut seen = vec![false; self.pixels.len()];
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
            if !close(self.pixels[index]) {
                continue;
            }
            self.pixels[index] = [0; 4];
            for place in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                visit(place, &mut next);
            }
        }
    }
}

/// Which of `from` pixels end up in pixel `index` of `to`.
fn span(index: i32, to: i32, from: i32) -> std::ops::Range<i32> {
    let edge = |index: i32| (i64::from(index) * i64::from(from) / i64::from(to)) as i32;
    let start = edge(index);
    start..edge(index + 1).max(start + 1)
}

/// Pixels in shades of one color, the brightest one being `color` itself.
pub fn recolor(pixels: &mut [[u8; 4]], color: [u8; 3]) {
    let brightness = |[r, g, b, _]: [u8; 4]| {
        (u32::from(r) * 3 + u32::from(g) * 6 + u32::from(b)) as f32 / 2550.0
    };
    let visible = pixels.iter().filter(|pixel| pixel[3] > 0);
    let brightest = visible.copied().map(brightness).fold(0.0, f32::max);
    for pixel in pixels {
        // A black picture has no shades to keep.
        let shade = if brightest < 0.1 {
            1.0
        } else {
            brightness(*pixel) / brightest
        };
        for (channel, value) in pixel.iter_mut().zip(color) {
            *channel = (f32::from(value) * shade).round() as u8;
        }
    }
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
            pixels: pixels.into(),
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

        let shown = shown(&file, false, 40, 90, None).unwrap();
        assert_eq!((shown.width, shown.height), (20, 40));
        assert!(shown.pixels.iter().all(|pixel| *pixel == RED));
        // Moving or aiming doesn't read the file again.
        fs::remove_file(&path).unwrap();
        forget();
        assert_eq!(super::shown(&file, false, 40, 90, None), Some(shown));
        assert_eq!(super::shown(&file, false, 41, 90, None), None);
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
        let dots = picture(2, &[WHITE, [0; 4], [0; 4], WHITE]);
        let large = dots.scaled(4, 4);
        assert_eq!(large[..4], [WHITE, WHITE, [0; 4], [0; 4]]);
        // Half covered, but still white.
        assert_eq!(dots.scaled(1, 1), [[255, 255, 255, 128]]);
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
        assert_eq!(ring.pixels[0], [0; 4]);
        assert_eq!(ring.pixels[6], RED);
        assert_eq!(ring.pixels[12], WHITE);
    }

    #[test]
    fn recoloring_keeps_shades() {
        let mut pixels = [WHITE, [0, 0, 0, 255]];
        recolor(&mut pixels, [0, 200, 0]);
        assert_eq!(pixels, [[0, 200, 0, 255], [0, 0, 0, 255]]);
        let mut black = [[0, 0, 0, 90]];
        recolor(&mut black, [0, 200, 0]);
        assert_eq!(black, [[0, 200, 0, 90]]);
    }
}
