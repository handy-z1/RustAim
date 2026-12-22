#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod autostart;
mod config;
mod crash;
mod crosshair;
mod doctor;
mod drawing;
mod editor;
mod export;
mod film;
mod hotkeys;
mod images;
mod import;
mod log;
mod monitor;
mod motion;
mod mouse;
mod overlay;
mod pointer;
mod polygon;
mod process;
mod programs;
mod raster;
mod rules;
mod share;
mod storage;
mod stream;
mod templates;
mod topmost;
mod tray;
mod win32;

use std::{
    cell::RefCell,
    ffi::OsString,
    hash::{DefaultHasher, Hash, Hasher},
    path::{Path, PathBuf, absolute},
    process::ExitCode,
    rc::Rc,
};

use anyhow::{Context as _, Result, bail};
use directories::BaseDirs;
use gpui::{QuitMode, WindowingRequest};

/// RustAim passes this to itself when it starts again after a crash.
const AFTER_CRASH: &str = "--after-crash";

fn main() -> ExitCode {
    process::only_load_system_dlls();
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        // There is no console to print to.
        Err(error) => {
            let text = format!("{error:#}");
            log::write(&text);
            process::show_error(&text);
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let args = Args::parse(std::env::args_os().skip(1))?;
    let path = match args.config {
        Some(path) => absolute(path)?,
        None => default_config_path()?,
    };
    images::set_folder(&path);
    stream::set_folder(&path);
    log::set_folder(&path);
    let instance = instance_name(&path);
    // Before handing over to a RustAim that is running: that may be the old copy. Not for
    // builds made while working on RustAim, which would take it from the real one.
    let follow = if cfg!(debug_assertions) {
        Ok(false)
    } else {
        autostart::follow(&path)
    };
    match follow {
        Ok(true) => log::write("Start with Windows now starts this copy of RustAim"),
        Ok(false) => {}
        Err(error) => log::write(&format!("Start with Windows: {error:#}")),
    }
    let Some(_guard) = process::single_instance(&instance, args.after_crash)? else {
        return process::open_running_editor(&instance);
    };
    crash::watch();
    // Headless, GPUI only runs the message loop: no graphics device and no frame timer.
    let application = gpui_platform::application()
        .with_windowing(WindowingRequest::Headless)
        .with_quit_mode(QuitMode::Explicit);
    let result = Rc::new(RefCell::new(Ok(())));
    let app_result = Rc::clone(&result);
    application.run(move |cx| {
        cx.spawn(async move |cx| {
            *app_result.borrow_mut() =
                app::run(path, &instance, args.after_crash, args.tray, cx).await;
            cx.update(|cx| cx.quit());
        })
        .detach();
    });
    result.replace(Ok(()))
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Args {
    config: Option<PathBuf>,
    after_crash: bool,
    /// Started with Windows: no editor, only the tray icon and the crosshair.
    tray: bool,
}

impl Args {
    fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Self> {
        let mut parsed = Self::default();
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            match arg.to_str() {
                Some("--config") => {
                    let path = args.next().context("--config needs a path")?;
                    parsed.config = Some(path.into());
                }
                Some(AFTER_CRASH) => parsed.after_crash = true,
                Some(autostart::TRAY) => parsed.tray = true,
                _ => bail!("unknown argument {arg:?}; usage: rustaim [--config <path>] [--tray]"),
            }
        }
        Ok(parsed)
    }
}

/// Every config file can have its own RustAim running.
fn instance_name(path: &Path) -> String {
    if default_config_path().is_ok_and(|default| default == path) {
        return "RustAim".into();
    }
    let mut hasher = DefaultHasher::new();
    path.to_string_lossy().to_lowercase().hash(&mut hasher);
    format!("RustAim {:016x}", hasher.finish())
}

/// `%APPDATA%\RustAim\config.toml`
fn default_config_path() -> Result<PathBuf> {
    let dirs = BaseDirs::new().context("no user folder found")?;
    Ok(dirs.config_dir().join("RustAim").join("config.toml"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arguments() {
        let parse = |args: &[&str]| Args::parse(args.iter().map(OsString::from));
        assert_eq!(parse(&[]).unwrap(), Args::default());
        let all = parse(&["--config", "a b.toml", AFTER_CRASH, "--tray"]).unwrap();
        assert_eq!(all.config, Some("a b.toml".into()));
        assert!(all.after_crash && all.tray);
        assert!(parse(&["--config"]).is_err() && parse(&["--help"]).is_err());
    }
}
