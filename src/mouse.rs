//! Watches the buttons that aim and fire. Raw Input only reports what the mouse does; it can't change
//! or block it.
//!
//! Windows reports every movement too, up to 8000 times a second. So this has a thread of its
//! own that rests after each report and then takes all the new ones at once.

use std::{sync::mpsc, thread};

use anyhow::{Context as _, Result};
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, WPARAM},
        System::Threading::{GetCurrentThreadId, Sleep},
        UI::{
            Input::{
                GetRawInputBuffer, GetRawInputData, HRAWINPUT, RAWINPUT, RAWINPUTDEVICE,
                RAWINPUTHEADER, RID_INPUT, RIDEV_INPUTSINK, RIDEV_REMOVE, RIM_TYPEMOUSE,
                RegisterRawInputDevices,
            },
            WindowsAndMessaging::{
                CreateWindowExW, DestroyWindow, DispatchMessageW, GetMessageW, GetSystemMetrics,
                HWND_MESSAGE, MSG, PostThreadMessageW, RI_MOUSE_BUTTON_4_DOWN,
                RI_MOUSE_BUTTON_4_UP, RI_MOUSE_BUTTON_5_DOWN, RI_MOUSE_BUTTON_5_UP,
                RI_MOUSE_LEFT_BUTTON_DOWN, RI_MOUSE_LEFT_BUTTON_UP, RI_MOUSE_MIDDLE_BUTTON_DOWN,
                RI_MOUSE_MIDDLE_BUTTON_UP, RI_MOUSE_RIGHT_BUTTON_DOWN, RI_MOUSE_RIGHT_BUTTON_UP,
                SM_SWAPBUTTON, WINDOW_EX_STYLE, WINDOW_STYLE, WM_INPUT, WM_QUIT,
            },
        },
    },
    core::w,
};

use crate::config::AimButton;

/// In milliseconds. Windows rounds it up to its next tick, so this makes about 64 rounds a
/// second. `thread::sleep` is more exact, which costs more than it saves here.
const REST: u32 = 8;
const HEADER_SIZE: u32 = size_of::<RAWINPUTHEADER>() as u32;

/// What a button does in the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    Aim,
    Fire,
}

/// Which buttons to watch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Wanted {
    pub aim: Option<AimButton>,
    /// The left button.
    pub fire: bool,
}

impl Wanted {
    pub fn any(self) -> bool {
        self.aim.is_some() || self.fire
    }
}

/// Watches until it is dropped.
pub struct Watcher {
    thread_id: u32,
    thread: Option<thread::JoinHandle<()>>,
}

impl Watcher {
    /// Calls `on_change` with `true` when a button goes down and `false` when it goes up. For
    /// left-handed mice, Windows swaps the left and the right one, and so does this.
    pub fn new(wanted: Wanted, on_change: impl Fn(Press, bool) + Send + 'static) -> Result<Self> {
        let (ready, started) = mpsc::channel();
        let thread = thread::Builder::new().name("mouse".into()).spawn(move || {
            let window = match start() {
                Ok(window) => window,
                Err(error) => {
                    let _ = ready.send(Err(error));
                    return;
                }
            };
            let _ = ready.send(Ok(unsafe { GetCurrentThreadId() }));
            watch(wanted, &on_change);
            let _ = register(RIDEV_REMOVE, HWND::default());
            let _ = unsafe { DestroyWindow(window) };
        })?;
        let thread_id = started.recv().context("watching the mouse")??;
        Ok(Self {
            thread_id,
            thread: Some(thread),
        })
    }
}

impl Drop for Watcher {
    fn drop(&mut self) {
        let quit = unsafe { PostThreadMessageW(self.thread_id, WM_QUIT, WPARAM(0), LPARAM(0)) };
        if let (Ok(()), Some(thread)) = (quit, self.thread.take()) {
            let _ = thread.join();
        }
    }
}

/// Raw input needs a window to arrive at, but not one that can be seen.
fn start() -> Result<HWND> {
    let window = unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("STATIC"),
            None,
            WINDOW_STYLE(0),
            0,
            0,
            0,
            0,
            Some(HWND_MESSAGE),
            None,
            None,
            None,
        )
    }?;
    register(RIDEV_INPUTSINK, window)?;
    Ok(window)
}

fn register(flags: windows::Win32::UI::Input::RAWINPUTDEVICE_FLAGS, window: HWND) -> Result<()> {
    let device = RAWINPUTDEVICE {
        usUsagePage: 0x01, // Generic desktop controls
        usUsage: 0x02,     // Mouse
        dwFlags: flags,
        hwndTarget: window,
    };
    unsafe { RegisterRawInputDevices(&[device], size_of::<RAWINPUTDEVICE>() as u32) }
        .context("watching the mouse buttons")
}

fn watch(wanted: Wanted, on_change: &impl Fn(Press, bool)) {
    let aim = wanted.aim.map(|button| (Press::Aim, button.into()));
    let fire = wanted.fire.then_some((Press::Fire, Button::Left));
    let mut buttons = [aim, fire].map(|it| it.map(|(press, button)| (press, button, false)));
    let mut note = |input: &RAWINPUT| {
        let flags = flags(input);
        // Almost every report is only a movement.
        if flags == 0 {
            return;
        }
        let swapped = unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0;
        for (press, button, held) in buttons.iter_mut().flatten() {
            if let Some(now) = change(flags, *button, swapped)
                && std::mem::replace(held, now) != now
            {
                on_change(*press, now);
            }
        }
    };
    let mut message = MSG::default();
    while unsafe { GetMessageW(&mut message, None, 0, 0) }.0 > 0 {
        if message.message != WM_INPUT {
            unsafe { DispatchMessageW(&message) };
            continue;
        }
        if let Some(input) = read(message.lParam) {
            note(&input);
        }
        // Frees the input.
        unsafe { DispatchMessageW(&message) };
        unsafe { Sleep(REST) };
        read_waiting(&mut note);
    }
}

/// The input of one `WM_INPUT` message.
fn read(lparam: LPARAM) -> Option<RAWINPUT> {
    let mut input = RAWINPUT::default();
    let mut size = size_of::<RAWINPUT>() as u32;
    let copied = unsafe {
        GetRawInputData(
            HRAWINPUT(lparam.0 as *mut _),
            RID_INPUT,
            Some((&raw mut input).cast()),
            &mut size,
            HEADER_SIZE,
        )
    };
    (copied != u32::MAX).then_some(input)
}

/// Everything that has arrived since, without one message for each.
fn read_waiting(note: &mut impl FnMut(&RAWINPUT)) {
    // Only mice are registered, and all their reports have this size.
    let mut inputs = [RAWINPUT::default(); 64];
    loop {
        let mut size = size_of_val(&inputs) as u32;
        let count = unsafe { GetRawInputBuffer(Some(inputs.as_mut_ptr()), &mut size, HEADER_SIZE) };
        if count == 0 || count == u32::MAX {
            return;
        }
        inputs.iter().take(count as usize).for_each(&mut *note);
    }
}

fn flags(input: &RAWINPUT) -> u32 {
    if input.header.dwType != RIM_TYPEMOUSE.0 {
        return 0;
    }
    // The type says which part of the union is in use.
    u32::from(unsafe { input.data.mouse.Anonymous.Anonymous.usButtonFlags })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Button {
    Left,
    Right,
    Middle,
    Back,
    Forward,
}

impl From<AimButton> for Button {
    fn from(button: AimButton) -> Self {
        match button {
            AimButton::Right => Self::Right,
            AimButton::Middle => Self::Middle,
            AimButton::Back => Self::Back,
            AimButton::Forward => Self::Forward,
        }
    }
}

/// Whether the button went down or up, if it did either.
fn change(flags: u32, button: Button, swapped: bool) -> Option<bool> {
    let left = (RI_MOUSE_LEFT_BUTTON_DOWN, RI_MOUSE_LEFT_BUTTON_UP);
    let right = (RI_MOUSE_RIGHT_BUTTON_DOWN, RI_MOUSE_RIGHT_BUTTON_UP);
    let (down, up) = match button {
        Button::Left if swapped => right,
        Button::Right if swapped => left,
        Button::Left => left,
        Button::Right => right,
        Button::Middle => (RI_MOUSE_MIDDLE_BUTTON_DOWN, RI_MOUSE_MIDDLE_BUTTON_UP),
        Button::Back => (RI_MOUSE_BUTTON_4_DOWN, RI_MOUSE_BUTTON_4_UP),
        Button::Forward => (RI_MOUSE_BUTTON_5_DOWN, RI_MOUSE_BUTTON_5_UP),
    };
    if flags & down != 0 {
        Some(true)
    } else if flags & up != 0 {
        Some(false)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buttons_go_down_and_up() {
        let right = |flags| change(flags, Button::Right, false);
        assert_eq!(right(RI_MOUSE_RIGHT_BUTTON_DOWN), Some(true));
        assert_eq!(right(RI_MOUSE_RIGHT_BUTTON_UP), Some(false));
        assert_eq!(right(RI_MOUSE_LEFT_BUTTON_DOWN), None);
        assert_eq!(right(0), None);
        // Both at once.
        let flags = RI_MOUSE_LEFT_BUTTON_DOWN | RI_MOUSE_BUTTON_5_UP;
        assert_eq!(change(flags, Button::Left, false), Some(true));
        assert_eq!(change(flags, Button::Forward, false), Some(false));
        assert_eq!(change(flags, Button::Back, false), None);
    }

    #[test]
    fn left_handed_mice_are_the_other_way_around() {
        let change = |button| change(RI_MOUSE_LEFT_BUTTON_DOWN, button, true);
        assert_eq!(change(Button::Right), Some(true));
        assert_eq!(change(Button::Left), None);
        assert_eq!(change(Button::Middle), None);
    }

    #[test]
    fn watching_starts_and_stops() {
        let wanted = Wanted {
            aim: Some(AimButton::Right),
            fire: true,
        };
        for _ in 0..3 {
            drop(Watcher::new(wanted, |_, _| {}).unwrap());
        }
    }
}
