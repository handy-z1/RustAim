//! A small file of problems next to the config file. It never leaves this computer.

use std::{
    fs::{self, File},
    io::Write as _,
    path::{Path, PathBuf},
    sync::OnceLock,
};

use crate::process;

/// Past this size the log starts again, and the one before it is kept.
const LARGEST: u64 = 64 * 1024;

static FILE: OnceLock<PathBuf> = OnceLock::new();

/// Sets where the log is kept: `rustaim.log`, next to the config file.
pub fn set_folder(config: &Path) {
    let _ = FILE.set(config.with_file_name("rustaim.log"));
}

/// Adds a line. A log that can't be written is no reason to stop.
pub fn write(text: &str) {
    eprintln!("{text}");
    if let Some(path) = FILE.get() {
        let _ = append(path, text);
    }
}

fn append(path: &Path, text: &str) -> std::io::Result<()> {
    if fs::metadata(path).is_ok_and(|data| data.len() > LARGEST) {
        fs::rename(path, path.with_extension("old.log"))?;
    }
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let mut file = File::options().create(true).append(true).open(path)?;
    let time = process::local_time();
    let version = env!("CARGO_PKG_VERSION");
    // One call, so that lines of two threads can't mix.
    file.write_all(format!("{time} [{version}] {text}\r\n").as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_again_when_it_gets_large() {
        let folder = std::env::temp_dir().join(format!("rustaim-log-{}", std::process::id()));
        let path = folder.join("rustaim.log");
        append(&path, "first").unwrap();
        append(&path, "second").unwrap();
        let text = fs::read_to_string(&path).unwrap();
        assert_eq!(text.lines().count(), 2);
        assert!(text.lines().next().unwrap().ends_with("] first"), "{text}");

        append(&path, &"x".repeat(LARGEST as usize)).unwrap();
        append(&path, "new").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap().lines().count(), 1);
        let old = fs::read_to_string(folder.join("rustaim.old.log")).unwrap();
        assert!(old.contains("first"));
        fs::remove_dir_all(folder).unwrap();
    }
}
