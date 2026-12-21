//! What happens when RustAim itself fails: it writes down why and starts again, so that the
//! crosshair comes back by itself in the middle of a game.

use std::{
    panic,
    process::Command,
    sync::{
        OnceLock,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use crate::{AFTER_CRASH, log, process};

/// Failing sooner than this would only fail again.
const WORTH_RESTARTING: Duration = Duration::from_secs(60);

static STARTED: OnceLock<Instant> = OnceLock::new();

pub fn watch() {
    let _ = STARTED.set(Instant::now());
    panic::set_hook(Box::new(|info| crashed(&info.to_string())));
    process::on_unhandled_exception(|code, address| {
        crashed(&format!("exception {code:#x} at {address:#x}"));
    });
}

/// Ends the process.
fn crashed(reason: &str) {
    static CRASHED: AtomicBool = AtomicBool::new(false);
    // Another thread, or writing the log, may fail while this is running.
    if CRASHED.swap(true, Ordering::Relaxed) {
        return;
    }
    log::write(&format!("Crashed: {}", reason.replace('\n', " ")));
    let ran_long = STARTED
        .get()
        .is_some_and(|started| started.elapsed() > WORTH_RESTARTING);
    if !(ran_long && restart().is_ok()) {
        let text = "RustAim had a problem and has to close.\n\n\
                    rustaim.log, next to the config file, says what happened.";
        process::show_error(text);
    }
    process::end();
}

fn restart() -> std::io::Result<()> {
    let args = std::env::args_os().skip(1).filter(|arg| arg != AFTER_CRASH);
    Command::new(std::env::current_exe()?)
        .args(args)
        .arg(AFTER_CRASH)
        .spawn()?;
    Ok(())
}
