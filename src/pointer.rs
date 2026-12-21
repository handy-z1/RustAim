//! Whether the mouse pointer shows. Games hide it while you play and show it in their menus,
//! on their maps and in the inventory.
//!
//! Windows tells when the pointer appears, disappears or changes its shape, so nothing runs in
//! between. Like the other window events, this only listens: it never reaches into a game.

use std::cell::RefCell;

use anyhow::{Result, ensure};
use windows::Win32::{
    Foundation::HWND,
    UI::{
        Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent},
        WindowsAndMessaging::{
            CURSOR_SHOWING, CURSORINFO, EVENT_OBJECT_HIDE, EVENT_OBJECT_NAMECHANGE,
            EVENT_OBJECT_SHOW, GetCursorInfo, OBJID_CURSOR, WINEVENT_OUTOFCONTEXT,
            WINEVENT_SKIPOWNPROCESS,
        },
    },
};

thread_local! {
    static ON_CHANGE: RefCell<Option<Box<dyn Fn()>>> = const { RefCell::new(None) };
}

/// Whether the pointer is on the screen now. A pointer without a picture doesn't count,
/// because some games hide it that way.
pub fn shows() -> bool {
    let mut info = CURSORINFO {
        cbSize: size_of::<CURSORINFO>() as u32,
        ..Default::default()
    };
    if unsafe { GetCursorInfo(&mut info) }.is_err() {
        // Such as on the secure desktop. Showing the crosshair is the safer guess.
        return false;
    }
    info.flags.0 & CURSOR_SHOWING.0 != 0 && !info.hCursor.is_invalid()
}

/// Watches until it is dropped. Only one may exist, on the thread with the message loop.
pub struct Watcher {
    hooks: Vec<HWINEVENTHOOK>,
}

impl Watcher {
    /// Calls `on_change` when the pointer may have appeared or disappeared. Ask [`shows`].
    pub fn new(on_change: impl Fn() + 'static) -> Result<Self> {
        ON_CHANGE.set(Some(Box::new(on_change)));
        let mut watcher = Self { hooks: Vec::new() };
        // Out-of-context: Windows queues the events to this thread's message loop.
        let flags = WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS;
        for (first, last) in [
            (EVENT_OBJECT_SHOW, EVENT_OBJECT_HIDE),
            (EVENT_OBJECT_NAMECHANGE, EVENT_OBJECT_NAMECHANGE),
        ] {
            let hook = unsafe { SetWinEventHook(first, last, None, Some(on_event), 0, 0, flags) };
            ensure!(!hook.is_invalid(), "watching the mouse pointer failed");
            watcher.hooks.push(hook);
        }
        Ok(watcher)
    }
}

impl Drop for Watcher {
    fn drop(&mut self) {
        for hook in self.hooks.drain(..) {
            let _ = unsafe { UnhookWinEvent(hook) };
        }
        ON_CHANGE.set(None);
    }
}

unsafe extern "system" fn on_event(
    _hook: HWINEVENTHOOK,
    _event: u32,
    _hwnd: HWND,
    object: i32,
    _child: i32,
    _thread: u32,
    _time: u32,
) {
    // Windows, menus and carets come and go here too.
    if object != OBJID_CURSOR.0 {
        return;
    }
    ON_CHANGE.with_borrow(|on_change| {
        if let Some(on_change) = on_change {
            on_change();
        }
    });
}
