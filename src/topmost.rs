//! Keeps the overlay above other windows that are always on top, such as games that put
//! themselves there again after the overlay did.
//!
//! Nothing here runs on a timer by itself: Windows tells when the order of windows changes.

use std::{
    cell::{Cell, RefCell},
    time::{Duration, Instant},
};

use windows::Win32::{
    Foundation::{HWND, RECT},
    Graphics::Gdi::IntersectRect,
    UI::WindowsAndMessaging::{
        GW_HWNDPREV, GetDesktopWindow, GetWindow, GetWindowRect, HWND_TOPMOST, IsWindowVisible,
        KillTimer, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetTimer, SetWindowPos,
    },
};

/// Two programs that both want to be on top would otherwise take turns without end.
const PAUSE: Duration = Duration::from_millis(500);
/// The overlay window's only timer.
pub const TIMER: usize = 1;
/// More windows than this are never above; it only ends the loop if their order keeps changing.
const MOST: usize = 1000;

thread_local! {
    static RAISED: Cell<Option<Instant>> = const { Cell::new(None) };
    /// Windows that stay above whatever the overlay does, such as the Start menu.
    static HIGHER: RefCell<Vec<HWND>> = const { RefCell::new(Vec::new()) };
}

/// Puts the overlay above all windows it can be above of.
pub fn raise(overlay: HWND) {
    let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
    let _ = unsafe { SetWindowPos(overlay, Some(HWND_TOPMOST), 0, 0, 0, 0, flags) };
    raised(overlay);
}

/// Call this after the overlay was put on top in another way.
pub fn raised(overlay: HWND) {
    RAISED.set(Some(Instant::now()));
    HIGHER.set(above(overlay).collect());
}

/// Call this when the order of `window`'s children changed.
pub fn on_reorder(overlay: HWND, window: HWND) {
    if window != unsafe { GetDesktopWindow() } || !is_covered(overlay) {
        return;
    }
    match RAISED.get().map(|raised| raised.elapsed()) {
        Some(since) if since < PAUSE => {
            let rest = (PAUSE - since).as_millis() as u32 + 1;
            unsafe { SetTimer(Some(overlay), TIMER, rest, None) };
        }
        _ => raise(overlay),
    }
}

pub fn on_timer(overlay: HWND) {
    let _ = unsafe { KillTimer(Some(overlay), TIMER) };
    if is_covered(overlay) {
        raise(overlay);
    }
}

fn is_covered(overlay: HWND) -> bool {
    if !unsafe { IsWindowVisible(overlay) }.as_bool() {
        return false;
    }
    let Some(area) = area(overlay) else {
        return false;
    };
    HIGHER.with_borrow(|higher| {
        above(overlay).any(|window| {
            !higher.contains(&window)
                && unsafe { IsWindowVisible(window) }.as_bool()
                && area_overlaps(window, &area)
        })
    })
}

fn above(overlay: HWND) -> impl Iterator<Item = HWND> {
    let next = |window: &HWND| unsafe { GetWindow(*window, GW_HWNDPREV) }.ok();
    std::iter::successors(next(&overlay), next).take(MOST)
}

fn area(window: HWND) -> Option<RECT> {
    let mut area = RECT::default();
    unsafe { GetWindowRect(window, &mut area) }.ok()?;
    Some(area)
}

fn area_overlaps(window: HWND, other: &RECT) -> bool {
    let mut both = RECT::default();
    area(window).is_some_and(|area| unsafe { IntersectRect(&mut both, &area, other) }.as_bool())
}
