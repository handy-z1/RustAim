//! The overlay window, monitors and other Win32 calls. Everything here acts only on our own
//! windows.

use std::{
    path::Path,
    sync::{
        OnceLock,
        atomic::{AtomicIsize, Ordering},
    },
};

use anyhow::{Context as _, Result};
use windows::{
    Win32::{
        Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM},
        Graphics::Gdi::{
            AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
            CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject,
            EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITOR_DEFAULTTOPRIMARY,
            MONITORINFO, MonitorFromWindow, SelectObject,
        },
        System::LibraryLoader::GetModuleHandleW,
        System::SystemInformation::GetSystemDirectoryW,
        UI::{
            Accessibility::{HWINEVENTHOOK, SetWinEventHook},
            Shell::{
                NIF_INFO, NIIF_WARNING, NIM_MODIFY, NOTIFYICONDATAW, QUNS_RUNNING_D3D_FULL_SCREEN,
                SHQueryUserNotificationState, Shell_NotifyIconW, ShellExecuteW,
            },
            WindowsAndMessaging::{
                ChangeWindowMessageFilterEx, CreateWindowExW, DefWindowProcW, EVENT_OBJECT_REORDER,
                EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_MOVESIZEEND, GetForegroundWindow,
                GetSystemMetrics, HTTRANSPARENT, HWND_TOPMOST, IsIconic, IsWindowVisible,
                KillTimer, MONITORINFOF_PRIMARY, MSGFLT_ALLOW, OBJID_CLIENT,
                PBT_APMRESUMEAUTOMATIC, PostQuitMessage, RegisterClassW, SM_CXSMICON, SW_HIDE,
                SW_RESTORE, SW_SHOWNORMAL, SWP_NOACTIVATE, SWP_NOSIZE, SWP_SHOWWINDOW,
                SetForegroundWindow, SetTimer, SetWindowPos, ShowWindow, ULW_ALPHA,
                UpdateLayeredWindow, WINEVENT_OUTOFCONTEXT, WM_APP, WM_CLOSE, WM_DISPLAYCHANGE,
                WM_DPICHANGED, WM_ENDSESSION, WM_NCHITTEST, WM_POWERBROADCAST, WM_QUERYENDSESSION,
                WM_TIMER, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
                WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
            },
        },
    },
    core::{BOOL, HSTRING, PCWSTR, w},
};

use crate::{
    monitor::{self, Monitor, Screen},
    raster::Bitmap,
    topmost,
};

pub const CLASS_NAME: PCWSTR = w!("RustAimOverlay");

/// Sent to the overlay window by a second RustAim, which then quits.
pub const WM_OPEN_EDITOR: u32 = WM_APP + 1;

/// The timer for [`Signal::Frame`]. 15 ms become 15.6, the pace of Windows' own clock, so this
/// wakes nothing that would otherwise sleep.
const FRAME_TIMER: usize = topmost::TIMER + 1;
const FRAME: u32 = 15;
/// Fires if RustAim hasn't ended this long after it was asked to.
const CLOSE_TIMER: usize = FRAME_TIMER + 1;
const CLOSE_TIMEOUT: u32 = 3000;

static OVERLAY: AtomicIsize = AtomicIsize::new(0);
static ON_SIGNAL: OnceLock<Box<dyn Fn(Signal) + Send + Sync>> = OnceLock::new();
static ON_END: OnceLock<Box<dyn Fn() + Send + Sync>> = OnceLock::new();

/// Something the overlay window hears from Windows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Signal {
    /// The resolution, monitor layout or scaling changed.
    DisplayChanged,
    /// Another window is in use, or the one in use was moved.
    ForegroundChanged,
    /// It is time for the next picture of a crosshair that moves.
    Frame,
    /// The computer woke up. Windows may have forgotten what the overlay showed.
    Resumed,
    /// Windows is about to sign out or shut down.
    Ending,
    /// RustAim was started again.
    OpenEditor,
    /// Another program, such as an installer or `taskkill`, asks RustAim to end.
    Close,
}

fn signal(signal: Signal) {
    if let Some(send) = ON_SIGNAL.get() {
        send(signal);
    }
}

/// Sets what must happen at once, before this window's thread returns to Windows, when
/// Windows ends RustAim: there may be no later.
pub fn on_end(action: impl Fn() + Send + Sync + 'static) {
    let _ = ON_END.set(Box::new(action));
}

fn end() {
    if let Some(action) = ON_END.get() {
        action();
    }
}

pub fn overlay_title(instance: &str) -> HSTRING {
    HSTRING::from(format!("{instance} overlay"))
}

/// A frameless, click-through, always-on-top window that shows a bitmap.
pub struct LayeredWindow(HWND);

impl LayeredWindow {
    /// Only one of these windows may exist.
    pub fn new(instance: &str, on_signal: impl Fn(Signal) + Send + Sync + 'static) -> Result<Self> {
        let _ = ON_SIGNAL.set(Box::new(on_signal));
        let title = overlay_title(instance);
        unsafe {
            let instance = GetModuleHandleW(None)?.into();
            let class = WNDCLASSW {
                lpfnWndProc: Some(overlay_proc),
                hInstance: instance,
                lpszClassName: CLASS_NAME,
                ..Default::default()
            };
            anyhow::ensure!(RegisterClassW(&class) != 0, "registering the window class");
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED
                    | WS_EX_TRANSPARENT
                    | WS_EX_NOACTIVATE
                    | WS_EX_TOOLWINDOW
                    | WS_EX_TOPMOST,
                CLASS_NAME,
                &title,
                WS_POPUP,
                0,
                0,
                0,
                0,
                None,
                None,
                Some(instance),
                None,
            )
            .context("creating the overlay window")?;
            // Otherwise starting RustAim again can't reach one that runs as administrator.
            let _ = ChangeWindowMessageFilterEx(hwnd, WM_OPEN_EDITOR, MSGFLT_ALLOW, None);

            // Out-of-context: Windows queues the event to our own message loop.
            OVERLAY.store(hwnd.0 as isize, Ordering::Relaxed);
            for event in [
                EVENT_SYSTEM_FOREGROUND,
                EVENT_SYSTEM_MOVESIZEEND,
                EVENT_OBJECT_REORDER,
            ] {
                let hook = SetWinEventHook(
                    event,
                    event,
                    None,
                    Some(on_window_event),
                    0,
                    0,
                    WINEVENT_OUTOFCONTEXT,
                );
                anyhow::ensure!(!hook.is_invalid(), "watching the foreground window failed");
            }
            Ok(Self(hwnd))
        }
    }

    /// Replaces what the window shows and moves its top left corner to `x`, `y`.
    pub fn draw(&self, bitmap: &Bitmap, (x, y): (i32, i32)) -> Result<()> {
        let size = SIZE {
            cx: bitmap.bounds.width(),
            cy: bitmap.bounds.height(),
        };
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: size.cx,
                // Negative means the first row is the top one.
                biHeight: -size.cy,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
            ..Default::default()
        };
        unsafe {
            let dc = CreateCompatibleDC(None);
            let mut bits = std::ptr::null_mut();
            let dib = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0);
            let result = dib.and_then(|dib| {
                // The section is exactly width * height 32-bit pixels, like `pixels`.
                std::ptr::copy_nonoverlapping(
                    bitmap.pixels.as_ptr(),
                    bits.cast(),
                    bitmap.pixels.len(),
                );
                let previous = SelectObject(dc, dib.into());
                let result = UpdateLayeredWindow(
                    self.0,
                    None,
                    Some(&POINT { x, y }),
                    Some(&size),
                    Some(dc),
                    Some(&POINT::default()),
                    COLORREF(0),
                    Some(&blend),
                    ULW_ALPHA,
                );
                SelectObject(dc, previous);
                let _ = DeleteObject(dib.into());
                result
            });
            let _ = DeleteDC(dc);
            result.context("drawing the overlay")
        }
    }

    /// Shows what was drawn last, above all other windows.
    pub fn show(&self, (x, y): (i32, i32)) -> Result<()> {
        let flags = SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW;
        unsafe { SetWindowPos(self.0, Some(HWND_TOPMOST), x, y, 0, 0, flags) }
            .context("showing the overlay")?;
        topmost::raised(self.0);
        Ok(())
    }

    pub fn hide(&self) {
        let _ = unsafe { ShowWindow(self.0, SW_HIDE) };
    }

    /// Starts or stops sending [`Signal::Frame`].
    pub fn animate(&self, on: bool) {
        unsafe {
            if on {
                SetTimer(Some(self.0), FRAME_TIMER, FRAME, None);
            } else {
                let _ = KillTimer(Some(self.0), FRAME_TIMER);
            }
        }
    }
}

/// All monitors, in the order their numbers count.
pub fn screens() -> Vec<Screen> {
    unsafe extern "system" fn add(
        monitor: HMONITOR,
        _dc: HDC,
        _area: *mut RECT,
        found: LPARAM,
    ) -> BOOL {
        // Points at `found` below, which outlives the call to EnumDisplayMonitors.
        let found = unsafe { &mut *(found.0 as *mut Vec<HMONITOR>) };
        found.push(monitor);
        true.into()
    }

    let mut found = Vec::<HMONITOR>::new();
    let foreground = unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(add), LPARAM(&raw mut found as isize));
        MonitorFromWindow(GetForegroundWindow(), MONITOR_DEFAULTTOPRIMARY)
    };
    let mut screens: Vec<_> = found
        .into_iter()
        .filter_map(|monitor| {
            let mut info = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            unsafe { GetMonitorInfoW(monitor, &mut info) }.ok().ok()?;
            let RECT {
                left,
                top,
                right,
                bottom,
            } = info.rcMonitor;
            Some(Screen {
                left,
                top,
                right,
                bottom,
                primary: info.dwFlags & MONITORINFOF_PRIMARY != 0,
                foreground: monitor == foreground,
            })
        })
        .collect();
    monitor::sort(&mut screens);
    screens
}

pub fn screen(monitor: Monitor) -> Result<Screen> {
    monitor::choose(&screens(), monitor).context("no monitor found")
}
/// The width and height of icons in the taskbar and title bars.
pub fn small_icon_size() -> u32 {
    unsafe { GetSystemMetrics(SM_CXSMICON) }.max(16) as u32
}

pub fn bring_to_front(hwnd: HWND) {
    unsafe {
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
        let _ = SetForegroundWindow(hwnd);
    }
}

/// Opens `path` in its associated editor, or Notepad if it has none.
pub fn open_in_editor(path: &Path) -> Result<()> {
    let file = HSTRING::from(path);
    let result =
        unsafe { ShellExecuteW(None, w!("open"), &file, None, None, SW_SHOWNORMAL) }.0 as isize;
    // Values above 32 mean success.
    if result <= 32 {
        // By its full path: Windows would look in RustAim's own folder first, which is often
        // Downloads.
        let mut folder = [0u16; 260];
        let length = unsafe { GetSystemDirectoryW(Some(&mut folder)) } as usize;
        anyhow::ensure!(
            length > 0 && length < folder.len(),
            "the Windows folder wasn't found"
        );
        let notepad = Path::new(&String::from_utf16_lossy(&folder[..length])).join("notepad.exe");
        std::process::Command::new(notepad)
            .arg(path)
            .spawn()
            .context("starting Notepad")?;
    }
    Ok(())
}

/// Whether Windows says that the program in front has the screen for itself. Windows keeps this
/// itself, to know when to hold back notifications; no other program is looked at.
pub fn is_exclusive_fullscreen() -> bool {
    unsafe { SHQueryUserNotificationState() }
        .is_ok_and(|state| state == QUNS_RUNNING_D3D_FULL_SCREEN)
}

/// Shows a warning notification from the tray icon `id` that belongs to `hwnd`.
pub fn notify(hwnd: HWND, id: u32, title: &str, text: &str) {
    fn copy<const N: usize>(text: &str, buffer: &mut [u16; N]) {
        // The last element stays zero to end the string.
        for (unit, slot) in text.encode_utf16().zip(&mut buffer[..N - 1]) {
            *slot = unit;
        }
    }
    let mut data = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: id,
        uFlags: NIF_INFO,
        dwInfoFlags: NIIF_WARNING,
        ..Default::default()
    };
    copy(title, &mut data.szInfoTitle);
    copy(text, &mut data.szInfo);
    let _ = unsafe { Shell_NotifyIconW(NIM_MODIFY, &data) };
}

unsafe extern "system" fn on_window_event(
    _hook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    object: i32,
    _child: i32,
    _thread: u32,
    _time: u32,
) {
    let overlay = HWND(OVERLAY.load(Ordering::Relaxed) as *mut _);
    if event == EVENT_OBJECT_REORDER {
        if object == OBJID_CLIENT.0 {
            topmost::on_reorder(overlay, hwnd);
        }
        return;
    }
    if unsafe { IsWindowVisible(overlay) }.as_bool() {
        topmost::raise(overlay);
    }
    signal(Signal::ForegroundChanged);
}

unsafe extern "system" fn overlay_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_NCHITTEST => return LRESULT(HTTRANSPARENT as isize),
        WM_DISPLAYCHANGE => signal(Signal::DisplayChanged),
        WM_DPICHANGED => {
            signal(Signal::DisplayChanged);
            // By default Windows would move and resize the window to suit the new scaling.
            return LRESULT(0);
        }
        WM_POWERBROADCAST if wparam.0 == PBT_APMRESUMEAUTOMATIC as usize => {
            signal(Signal::Resumed);
        }
        // By default Windows would only destroy this window.
        WM_CLOSE => {
            signal(Signal::Close);
            // `taskkill` also closes GPUI's hidden window, which can take the message that would
            // run the `Close` along with it. Then this ends RustAim instead.
            unsafe { SetTimer(Some(hwnd), CLOSE_TIMER, CLOSE_TIMEOUT, None) };
            return LRESULT(0);
        }
        WM_TIMER if wparam.0 == CLOSE_TIMER => {
            let _ = unsafe { KillTimer(Some(hwnd), CLOSE_TIMER) };
            end();
            unsafe { PostQuitMessage(0) };
            return LRESULT(0);
        }
        // GPUI ends the process as soon as it hears WM_ENDSESSION, before anything that waits.
        WM_QUERYENDSESSION => {
            end();
            signal(Signal::Ending);
        }
        WM_ENDSESSION if wparam.0 != 0 => end(),
        WM_TIMER if wparam.0 == topmost::TIMER => {
            topmost::on_timer(hwnd);
            return LRESULT(0);
        }
        WM_TIMER if wparam.0 == FRAME_TIMER => {
            signal(Signal::Frame);
            return LRESULT(0);
        }
        WM_OPEN_EDITOR => {
            signal(Signal::OpenEditor);
            return LRESULT(0);
        }
        _ => {}
    }
    unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
}
