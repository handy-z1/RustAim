//! Starting with Windows, through the current user's `Run` registry key.

use std::path::Path;

use anyhow::{Context as _, Result};
use windows::{
    Win32::{
        Foundation::{ERROR_FILE_NOT_FOUND, WIN32_ERROR},
        System::Registry::{
            HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_BINARY, RRF_RT_REG_SZ, RegDeleteKeyValueW,
            RegGetValueW, RegSetKeyValueW,
        },
    },
    core::{HSTRING, PCWSTR, w},
};

const RUN: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
/// Where Task Manager's "Startup apps" page remembers what the user turned off.
const APPROVED: PCWSTR =
    w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run");
const NAME: PCWSTR = w!("RustAim");
/// Starts RustAim in the tray without opening the editor, as at sign-in.
pub const TRAY: &str = "--tray";

/// Whether Windows will start this exe with this config.
pub fn enabled(config: &Path) -> bool {
    let Ok(command) = command(config) else {
        return false;
    };
    registered().is_some_and(|it| it == command) && !turned_off()
}

/// If Windows starts RustAim with this config from another place, such as an older copy in
/// Downloads, or without [`TRAY`] as versions up to 0.6 did, it starts this exe the current way
/// from now on. Returns whether it changed.
pub fn follow(config: &Path) -> Result<bool> {
    let command = command(config)?;
    let Some(registered) = registered() else {
        return Ok(false);
    };
    if !is_outdated(&registered, &command) || turned_off() {
        return Ok(false);
    }
    set(config, true)?;
    Ok(true)
}

/// Whether `registered` starts RustAim with the same config as `command`, but not as it does.
fn is_outdated(registered: &str, command: &str) -> bool {
    let without_tray = |line: &str| {
        let line = line.strip_suffix(TRAY).map_or(line, str::trim_end);
        line.to_owned()
    };
    let (old, new) = (without_tray(registered), without_tray(command));
    let same = old.eq_ignore_ascii_case(&new) && !registered.eq_ignore_ascii_case(command);
    same || is_moved(&old, &new)
}

/// Whether `registered` starts another exe than `command` does, with the same config.
fn is_moved(registered: &str, command: &str) -> bool {
    // The exe comes first, in quotes.
    let after_exe = |line: &str| Some(line.strip_prefix('"')?.split_once('"')?.1.to_owned());
    match (after_exe(registered), after_exe(command)) {
        (Some(old), Some(new)) => {
            old.eq_ignore_ascii_case(&new) && !registered.eq_ignore_ascii_case(command)
        }
        _ => false,
    }
}

/// The command line in the `Run` key, if there is one.
fn registered() -> Option<String> {
    let mut text = vec![0u16; 4096];
    let mut size = (text.len() * 2) as u32;
    let read = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            RUN,
            NAME,
            RRF_RT_REG_SZ,
            None,
            Some(text.as_mut_ptr().cast()),
            Some(&mut size),
        )
    };
    let length = (size as usize / 2).saturating_sub(1);
    read.is_ok()
        .then(|| String::from_utf16_lossy(&text[..length]))
}

pub fn set(config: &Path, enable: bool) -> Result<()> {
    if !enable {
        return delete(RUN).context("turning off start with Windows");
    }
    let text = HSTRING::from(command(config)?);
    // The size includes the string's ending zero.
    let size = (text.len() as u32 + 1) * 2;
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            RUN,
            NAME,
            REG_SZ.0,
            Some(text.as_ptr().cast()),
            size,
        )
    }
    .ok()
    .context("turning on start with Windows")?;
    // Otherwise an earlier "off" in Task Manager would still win.
    delete(APPROVED).context("turning on start with Windows")
}

fn command(config: &Path) -> Result<String> {
    let exe = std::env::current_exe()?;
    Ok(command_line(&exe, config, &crate::default_config_path()?))
}

fn command_line(exe: &Path, config: &Path, default_config: &Path) -> String {
    let exe = exe.display();
    if config == default_config {
        format!("\"{exe}\" {TRAY}")
    } else {
        format!("\"{exe}\" --config \"{}\" {TRAY}", config.display())
    }
}

fn turned_off() -> bool {
    let mut state = [0u8; 12];
    let mut size = state.len() as u32;
    let read = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            APPROVED,
            NAME,
            RRF_RT_REG_BINARY,
            None,
            Some(state.as_mut_ptr().cast()),
            Some(&mut size),
        )
    };
    // Windows sets the lowest bit of the first byte for "off".
    read.is_ok() && state[0] & 1 == 1
}

fn delete(key: PCWSTR) -> windows::core::Result<()> {
    match unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, key, NAME) } {
        ERROR_FILE_NOT_FOUND => Ok(()),
        result => WIN32_ERROR::ok(result),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_lines() {
        let exe = Path::new("C:\\My Apps\\rustaim.exe");
        let default = Path::new("C:\\config.toml");
        assert_eq!(
            command_line(exe, default, default),
            "\"C:\\My Apps\\rustaim.exe\" --tray"
        );
        assert_eq!(
            command_line(exe, Path::new("D:\\a b.toml"), default),
            "\"C:\\My Apps\\rustaim.exe\" --config \"D:\\a b.toml\" --tray"
        );
    }

    #[test]
    fn old_entries_are_noticed() {
        let new = "\"C:\\Apps\\RustAim.exe\" --tray";
        assert!(!is_outdated(new, new));
        // Versions up to 0.6 opened RustAim without the editor anyway.
        assert!(is_outdated("\"C:\\Apps\\RustAim.exe\"", new));
        assert!(is_outdated("\"C:\\Downloads\\rustaim.exe\"", new));
        assert!(is_outdated("\"C:\\Downloads\\rustaim.exe\" --tray", new));
        let other = "\"C:\\Apps\\RustAim.exe\" --config \"D:\\a.toml\"";
        assert!(!is_outdated(other, new));
        let with_config = "\"C:\\Apps\\RustAim.exe\" --config \"D:\\a.toml\" --tray";
        assert!(is_outdated(other, with_config));
        assert!(!is_outdated("something else", new));
    }

    #[test]
    fn a_moved_exe_is_noticed() {
        let new = "\"C:\\Apps\\RustAim.exe\"";
        assert!(is_moved("\"C:\\Downloads\\rustaim.exe\"", new));
        assert!(!is_moved(new, new));
        assert!(!is_moved("\"c:\\apps\\rustaim.exe\"", new));
        // Another config is another RustAim.
        let other = "\"C:\\Downloads\\rustaim.exe\" --config \"D:\\a.toml\"";
        assert!(!is_moved(other, new));
        let with_config = "\"C:\\Apps\\RustAim.exe\" --config \"D:\\a.toml\"";
        assert!(is_moved(other, with_config));
        assert!(!is_moved("something else", new));
    }
}
