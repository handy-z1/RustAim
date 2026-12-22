//! Reading and writing the config file so that nothing in it gets lost.

use std::{
    fs::{self, File},
    io::{self, Write as _},
    path::{Path, PathBuf},
    thread,
    time::Duration,
};

use anyhow::{Context as _, Result, bail};

/// Virus scanners, backup tools and text editors hold files open for a moment.
const TRIES: u32 = 5;
const WAIT: Duration = Duration::from_millis(30);
/// The oldest backup is replaced when there are this many.
const BACKUPS: u32 = 5;

/// Reads a text file. Notepad can also save UTF-16, so that works too.
pub fn read(path: &Path) -> Result<String> {
    let bytes = retry(|| fs::read(path)).with_context(|| format!("reading {}", path.display()))?;
    decode(&bytes).with_context(|| format!("{} is not a text file", path.display()))
}

fn decode(bytes: &[u8]) -> Option<String> {
    let wide = |bytes: &[u8], unit: fn([u8; 2]) -> u16| {
        let (units, rest) = bytes.as_chunks();
        let units: Vec<_> = units.iter().copied().map(unit).collect();
        rest.is_empty().then(|| String::from_utf16(&units).ok())?
    };
    match bytes {
        [0xff, 0xfe, text @ ..] => wide(text, u16::from_le_bytes),
        [0xfe, 0xff, text @ ..] => wide(text, u16::from_be_bytes),
        [0xef, 0xbb, 0xbf, text @ ..] | text => String::from_utf8(text.to_vec()).ok(),
    }
}

/// Replaces the file in one step: after a crash or power cut there is either the old text
/// or the new one.
pub fn write(path: &Path, text: &str) -> Result<()> {
    replace(path, |file| file.write_all(text.as_bytes()))
}

/// Like [`write`], for a file of any kind. `fill` runs again if the first try fails.
pub fn replace(path: &Path, mut fill: impl FnMut(&mut File) -> io::Result<()>) -> Result<()> {
    // Renaming over a link would replace the link instead of the file it stands for.
    let is_link = fs::symlink_metadata(path).is_ok_and(|data| data.is_symlink());
    let target = if is_link {
        fs::canonicalize(path).with_context(|| format!("following {}", path.display()))?
    } else {
        path.to_path_buf()
    };
    let mut temporary = target.clone().into_os_string();
    temporary.push(".tmp");
    let temporary = PathBuf::from(temporary);
    let written = retry(|| {
        let mut file = File::create(&temporary)?;
        fill(&mut file)?;
        // Otherwise the new name can reach the disk before the text does.
        file.sync_all()
    });
    let replaced = written.and_then(|()| retry(|| fs::rename(&temporary, &target)));
    if replaced.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    replaced.with_context(|| format!("writing {}", path.display()))
}

/// Copies the file to `config.toml.bak`, or `.bak2` and so on if that is taken by another
/// version. Returns where it is.
pub fn back_up(path: &Path) -> Result<PathBuf> {
    let bytes = retry(|| fs::read(path)).with_context(|| format!("reading {}", path.display()))?;
    let name = |number: u32| match number {
        1 => path.with_extension("toml.bak"),
        _ => path.with_extension(format!("toml.bak{number}")),
    };
    let mut oldest = None;
    for backup in (1..=BACKUPS).map(name) {
        match fs::read(&backup) {
            Ok(kept) if kept == bytes => return Ok(backup),
            Ok(_) => {
                // A copy whose age can't be told is left alone.
                let Ok(time) = fs::metadata(&backup).and_then(|data| data.modified()) else {
                    continue;
                };
                if oldest.as_ref().is_none_or(|(other, _)| time < *other) {
                    oldest = Some((time, backup));
                }
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return save_backup(&backup, &bytes);
            }
            Err(_) => {}
        }
    }
    match oldest {
        Some((_, backup)) => save_backup(&backup, &bytes),
        None => bail!("no place for a backup of {}", path.display()),
    }
}

fn save_backup(backup: &Path, bytes: &[u8]) -> Result<PathBuf> {
    let saved = File::create(backup).and_then(|mut file| {
        file.write_all(bytes)?;
        file.sync_all()
    });
    saved.with_context(|| format!("writing {}", backup.display()))?;
    Ok(backup.to_path_buf())
}

fn retry<T>(mut action: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    const SHARING_VIOLATION: i32 = 32;
    const LOCK_VIOLATION: i32 = 33;
    let mut tries = 1;
    loop {
        match action() {
            Err(error)
                if tries < TRIES && {
                    // Renaming over a file that is open is "access denied".
                    error.kind() == io::ErrorKind::PermissionDenied
                        || matches!(
                            error.raw_os_error(),
                            Some(SHARING_VIOLATION | LOCK_VIOLATION)
                        )
                } =>
            {
                thread::sleep(WAIT * tries);
                tries += 1;
            }
            result => return result,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::os::windows::fs::OpenOptionsExt as _;

    use super::*;

    /// An empty folder that only the test called `name` uses.
    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("rustaim-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[test]
    fn writes_and_reads() {
        let folder = folder("writes");
        let path = folder.join("config.toml");
        for text in ["one", "two, which is longer", ""] {
            write(&path, text).unwrap();
            assert_eq!(read(&path).unwrap(), text);
        }
        // Nothing else is left behind.
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 1);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn reads_what_notepad_saves() {
        let little: Vec<_> = "é = 1".encode_utf16().flat_map(u16::to_le_bytes).collect();
        let big: Vec<_> = "é = 1".encode_utf16().flat_map(u16::to_be_bytes).collect();
        for bytes in [
            "é = 1".as_bytes().to_vec(),
            ["\u{feff}".as_bytes(), "é = 1".as_bytes()].concat(),
            [&[0xff, 0xfe], little.as_slice()].concat(),
            [&[0xfe, 0xff], big.as_slice()].concat(),
        ] {
            assert_eq!(decode(&bytes).as_deref(), Some("é = 1"), "{bytes:?}");
        }
        assert_eq!(decode(&[0xff, 0xfe, 0]), None);
        assert_eq!(decode(&[0x80]), None);
    }

    #[test]
    fn waits_for_other_programs() {
        let folder = folder("waits");
        let path = folder.join("config.toml");
        write(&path, "old").unwrap();
        // No sharing at all, like a virus scanner.
        let mut options = File::options();
        let held = options.read(true).share_mode(0).open(&path).unwrap();
        assert!(write(&path, "new").is_err());
        let release = thread::spawn(move || {
            thread::sleep(WAIT);
            drop(held);
        });
        write(&path, "new").unwrap();
        release.join().unwrap();
        assert_eq!(read(&path).unwrap(), "new");
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn backups_do_not_replace_each_other() {
        let folder = folder("backups");
        let path = folder.join("config.toml");
        let mut backups = Vec::new();
        for text in ["a", "b", "b", "c"] {
            write(&path, text).unwrap();
            let backup = back_up(&path).unwrap();
            assert_eq!(read(&backup).unwrap(), text);
            backups.push(backup);
        }
        assert_eq!(backups[0], folder.join("config.toml.bak"));
        assert_eq!(backups[1], backups[2]);
        assert_ne!(backups[2], backups[3]);
        for number in 0..10 {
            write(&path, &number.to_string()).unwrap();
            back_up(&path).unwrap();
        }
        assert_eq!(fs::read_dir(&folder).unwrap().count(), BACKUPS as usize + 1);
        fs::remove_dir_all(folder).unwrap();
    }
}
