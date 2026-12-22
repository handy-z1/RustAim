//! The programs whose windows are open. This only reads Windows' own lists of windows and
//! processes; it never opens another process.

use std::collections::BTreeMap;

use windows::{
    Win32::{
        Foundation::{CloseHandle, HWND, LPARAM},
        System::Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
            TH32CS_SNAPPROCESS,
        },
        UI::WindowsAndMessaging::{
            EnumWindows, GWL_EXSTYLE, GetForegroundWindow, GetWindowLongW, GetWindowTextW,
            GetWindowThreadProcessId, IsWindowVisible, WS_EX_TOOLWINDOW,
        },
    },
    core::BOOL,
};

use crate::rules::Front;

/// Parts of Windows that always have a window.
const NOT_GAMES: [&str; 5] = [
    "applicationframehost.exe",
    "explorer.exe",
    "searchhost.exe",
    "systemsettings.exe",
    "textinputhost.exe",
];

/// A program that could be a game.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Program {
    /// The file name, such as `cs2.exe`.
    pub exe: String,
    /// The title of its window.
    pub title: String,
}

/// Whether a program could be a game, as far as its file name tells.
pub fn may_be_game(exe: &str) -> bool {
    !NOT_GAMES.contains(&exe.to_lowercase().as_str())
}

pub fn in_front() -> Front {
    let window = unsafe { GetForegroundWindow() };
    let Some(process) = process_of(window) else {
        return Front::Unknown;
    };
    if process == std::process::id() {
        return Front::Editor;
    }
    let mut name = None;
    each_process(|id, exe| {
        if id == process {
            name = Some(exe);
        }
        name.is_none()
    });
    name.map_or(Front::Unknown, Front::Program)
}

/// Whether the window in use is one of ours.
pub fn is_in_front() -> bool {
    process_of(unsafe { GetForegroundWindow() }) == Some(std::process::id())
}

/// All programs with a window, sorted by title.
pub fn open() -> Vec<Program> {
    unsafe extern "system" fn add(window: HWND, found: LPARAM) -> BOOL {
        // Points at `titles` below, which outlives the call to EnumWindows.
        let titles = unsafe { &mut *(found.0 as *mut BTreeMap<u32, String>) };
        let style = unsafe { GetWindowLongW(window, GWL_EXSTYLE) } as u32;
        let normal =
            unsafe { IsWindowVisible(window) }.as_bool() && style & WS_EX_TOOLWINDOW.0 == 0;
        if normal
            && let Some(process) = process_of(window)
            && let Some(title) = title(window)
        {
            // The first one is the one used last.
            titles.entry(process).or_insert(title);
        }
        true.into()
    }

    let mut titles = BTreeMap::<u32, String>::new();
    let _ = unsafe { EnumWindows(Some(add), LPARAM(&raw mut titles as isize)) };
    titles.remove(&std::process::id());
    let mut programs = Vec::<Program>::new();
    each_process(|id, exe| {
        let known = !may_be_game(&exe) || programs.iter().any(|program| program.exe == exe);
        if !known && let Some(title) = titles.remove(&id) {
            programs.push(Program { exe, title });
        }
        !titles.is_empty()
    });
    programs.sort_by_cached_key(|program| program.title.to_lowercase());
    programs
}

fn process_of(window: HWND) -> Option<u32> {
    let mut process = 0;
    unsafe { GetWindowThreadProcessId(window, Some(&mut process)) };
    (process != 0).then_some(process)
}

fn title(window: HWND) -> Option<String> {
    let mut title = [0; 128];
    // For windows of other programs this doesn't wait for them to answer.
    let length = unsafe { GetWindowTextW(window, &mut title) };
    let title = String::from_utf16_lossy(&title[..length.max(0) as usize]);
    let title = title.trim();
    (!title.is_empty()).then(|| title.to_string())
}

/// Calls `next` with the number and file name of each process, as long as it returns `true`.
fn each_process(mut next: impl FnMut(u32, String) -> bool) {
    let Ok(snapshot) = (unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }) else {
        return;
    };
    let mut entry = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    let mut found = unsafe { Process32FirstW(snapshot, &mut entry) };
    while found.is_ok() {
        let name = &entry.szExeFile;
        let end = name.iter().position(|unit| *unit == 0);
        let name = String::from_utf16_lossy(&name[..end.unwrap_or(name.len())]);
        if !next(entry.th32ProcessID, name) {
            break;
        }
        found = unsafe { Process32NextW(snapshot, &mut entry) };
    }
    let _ = unsafe { CloseHandle(snapshot) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_this_program() {
        let mut own = None;
        each_process(|id, exe| {
            if id == std::process::id() {
                own = Some(exe);
            }
            own.is_none()
        });
        let path = std::env::current_exe().unwrap();
        let name = path.file_name().unwrap().to_string_lossy();
        assert_eq!(own.as_deref(), Some(&*name));
    }

    #[test]
    fn lists_each_program_once() {
        let mut programs: Vec<_> = open().into_iter().map(|program| program.exe).collect();
        let count = programs.len();
        programs.sort();
        programs.dedup();
        assert_eq!(programs.len(), count);
    }
}
