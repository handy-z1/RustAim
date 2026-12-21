//! RustAim as a process: one per config file, how Windows treats it, and messages that need
//! no window.

use std::{
    sync::{
        OnceLock,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use anyhow::{Context as _, Result};
use windows::{
    Win32::{
        Foundation::{E_ACCESSDENIED, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, LPARAM, WPARAM},
        System::{
            Diagnostics::Debug::{EXCEPTION_POINTERS, SetUnhandledExceptionFilter},
            LibraryLoader::{LOAD_LIBRARY_SEARCH_SYSTEM32, SetDefaultDllDirectories},
            ProcessStatus::EmptyWorkingSet,
            SystemInformation::GetLocalTime,
            Threading::{
                CreateMutexW, GetCurrentProcess, PROCESS_POWER_THROTTLING_CURRENT_VERSION,
                PROCESS_POWER_THROTTLING_EXECUTION_SPEED, PROCESS_POWER_THROTTLING_STATE,
                ProcessPowerThrottling, SetProcessInformation, TerminateProcess,
            },
        },
        UI::WindowsAndMessaging::{
            AllowSetForegroundWindow, FindWindowW, GetWindowThreadProcessId, MB_ICONERROR,
            MB_ICONINFORMATION, MB_OK, MB_SETFOREGROUND, MESSAGEBOX_STYLE, MessageBoxW,
            PostMessageW,
        },
    },
    core::HSTRING,
};

use crate::win32::{CLASS_NAME, WM_OPEN_EDITOR, overlay_title};

/// How long another RustAim gets to finish starting or ending.
const PATIENCE: Duration = Duration::from_secs(5);

/// Held for the life of the process; Windows releases it on exit.
pub struct InstanceGuard(#[allow(dead_code)] HANDLE);

/// Returns `None` if RustAim is already running in this session with the same config, which
/// `instance` stands for. `wait` is for taking over from one that is ending.
pub fn single_instance(instance: &str, wait: bool) -> Result<Option<InstanceGuard>> {
    let name = HSTRING::from(format!("Local\\{instance}.SingleInstance"));
    let started = Instant::now();
    loop {
        match unsafe { CreateMutexW(None, false, &name) } {
            Ok(mutex) => {
                if unsafe { GetLastError() } != ERROR_ALREADY_EXISTS {
                    return Ok(Some(InstanceGuard(mutex)));
                }
                // Keeping it open would keep the name taken.
                unsafe { windows::Win32::Foundation::CloseHandle(mutex) }?;
            }
            // One that runs as administrator doesn't let others open its mutex.
            Err(error) if error.code() == E_ACCESSDENIED => {}
            Err(error) => return Err(error).context("looking for another RustAim"),
        }
        if !wait || started.elapsed() > PATIENCE {
            return Ok(None);
        }
        thread::sleep(Duration::from_millis(50));
    }
}

/// Asks the RustAim that is already running to open its editor.
pub fn open_running_editor(instance: &str) -> Result<()> {
    let started = Instant::now();
    // It may only just have started and have no window yet.
    let overlay = loop {
        match unsafe { FindWindowW(CLASS_NAME, &overlay_title(instance)) } {
            Ok(overlay) => break overlay,
            Err(_) if started.elapsed() < PATIENCE => thread::sleep(Duration::from_millis(50)),
            Err(error) => return Err(error).context("RustAim is already running, but not ready"),
        }
    };
    unsafe {
        let mut process = 0;
        GetWindowThreadProcessId(overlay, Some(&mut process));
        // Only the program the user just started may hand over the foreground.
        let _ = AllowSetForegroundWindow(process);
        PostMessageW(Some(overlay), WM_OPEN_EDITOR, WPARAM(0), LPARAM(0))
            .context("RustAim is already running. Click its tray icon to open the editor")
    }
}

/// Looks for DLLs in the system folder only. The exe often stays in Downloads, where any
/// website can put a file with the name of a system DLL.
pub fn only_load_system_dlls() {
    let _ = unsafe { SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32) };
}

/// Lets Windows run RustAim on slow, efficient cores, which leaves the fast ones to the game.
pub fn save_power(save: bool) {
    let state = PROCESS_POWER_THROTTLING_STATE {
        Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
        ControlMask: PROCESS_POWER_THROTTLING_EXECUTION_SPEED,
        StateMask: if save {
            PROCESS_POWER_THROTTLING_EXECUTION_SPEED
        } else {
            0
        },
    };
    // Windows 10 before 1709 doesn't have this, and nothing depends on it.
    let _ = unsafe {
        SetProcessInformation(
            GetCurrentProcess(),
            ProcessPowerThrottling,
            (&raw const state).cast(),
            size_of_val(&state) as u32,
        )
    };
}

/// Gives memory the closed editor no longer needs back to Windows.
pub fn trim_memory() {
    let _ = unsafe { EmptyWorkingSet(GetCurrentProcess()) };
}

/// Ends the process at once, without running anything that may be broken.
pub fn end() -> ! {
    let _ = unsafe { TerminateProcess(GetCurrentProcess(), 1) };
    std::process::abort()
}

/// Calls `handler` with the code and the address when the process fails outside of Rust, such
/// as in a graphics driver.
pub fn on_unhandled_exception(handler: fn(u32, usize)) {
    static HANDLER: OnceLock<fn(u32, usize)> = OnceLock::new();
    unsafe extern "system" fn filter(exception: *const EXCEPTION_POINTERS) -> i32 {
        const CONTINUE_SEARCH: i32 = 0;
        // Windows passes pointers that are valid during the call.
        let record = unsafe {
            exception
                .as_ref()
                .and_then(|it| it.ExceptionRecord.as_ref())
        };
        if let (Some(record), Some(handler)) = (record, HANDLER.get()) {
            handler(
                record.ExceptionCode.0 as u32,
                record.ExceptionAddress as usize,
            );
        }
        CONTINUE_SEARCH
    }
    let _ = HANDLER.set(handler);
    unsafe { SetUnhandledExceptionFilter(Some(filter)) };
}

/// Such as `2026-12-20 04:51:07`.
pub fn local_time() -> String {
    let time = unsafe { GetLocalTime() };
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        time.wYear, time.wMonth, time.wDay, time.wHour, time.wMinute, time.wSecond
    )
}

/// Shows a message box on its own thread, so hotkeys and the overlay keep working.
/// Does nothing if one is already open.
pub fn show_message(title: &'static str, text: &'static str) {
    static OPEN: AtomicBool = AtomicBool::new(false);
    if OPEN.swap(true, Ordering::Relaxed) {
        return;
    }
    thread::spawn(move || {
        message_box(title, text, MB_ICONINFORMATION);
        OPEN.store(false, Ordering::Relaxed);
    });
}

/// Shows why RustAim can't go on, and waits until the user has seen it.
pub fn show_error(text: &str) {
    let text = text.to_string();
    // On another thread, because a message box runs the message loop of its own.
    let _ = thread::spawn(move || message_box("RustAim", &text, MB_ICONERROR)).join();
}

fn message_box(title: &str, text: &str, icon: MESSAGEBOX_STYLE) {
    let (title, text) = (HSTRING::from(title), HSTRING::from(text));
    unsafe { MessageBoxW(None, &text, &title, MB_OK | MB_SETFOREGROUND | icon) };
}
