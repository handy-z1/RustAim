//! Starts the real app and looks at its window the way other programs see it.
//!
//! The ignored tests open the editor or click the mouse. CI runs them too:
//! `cargo nextest run --run-ignored all`

use std::{
    fs,
    os::windows::io::AsRawHandle as _,
    path::PathBuf,
    process::{Child, Command},
    time::{Duration, Instant},
};

use windows::{
    Win32::{
        Foundation::{CloseHandle, HANDLE, HWND, LPARAM, RECT, WPARAM},
        System::{
            LibraryLoader::{GetModuleHandleW, GetProcAddress},
            Threading::CreateRemoteThread,
        },
        UI::{
            Input::KeyboardAndMouse::{
                INPUT, INPUT_0, INPUT_MOUSE, MOUSE_EVENT_FLAGS, MOUSEEVENTF_RIGHTDOWN,
                MOUSEEVENTF_RIGHTUP, MOUSEINPUT, SendInput,
            },
            WindowsAndMessaging::{
                CreateWindowExW, DestroyWindow, EnumWindows, FindWindowW, GW_HWNDNEXT, GWL_EXSTYLE,
                GetClassNameW, GetSystemMetrics, GetWindow, GetWindowLongW, GetWindowRect,
                GetWindowTextW, GetWindowThreadProcessId, HWND_TOPMOST, IsWindowVisible,
                PostMessageW, SM_CXSCREEN, SM_CYSCREEN, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
                SWP_SHOWWINDOW, SetWindowPos, WINDOW_EX_STYLE, WM_CLOSE, WS_EX_LAYERED,
                WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
            },
        },
    },
    core::{BOOL, HSTRING, s, w},
};

const PATIENCE: Duration = Duration::from_secs(15);

/// A 20x20 crosshair that is hardly visible, and no hotkeys that could be taken.
const CONFIG: &str = "\
[hotkeys]
toggle = \"\"
next_preset = \"\"
prev_preset = \"\"

[[presets]]
name = \"Test\"
opacity = 0.02
lines = { length = 6, gap = 4, thickness = 2 }
outline = { enabled = false }
";

/// A RustAim with a config of its own. Ends with the test.
struct App {
    process: Child,
    folder: PathBuf,
}

impl App {
    /// As at sign-in, without the editor, which would come to the front.
    fn start(name: &str, config: &str) -> Self {
        Self::start_with(name, config, &["--tray"])
    }

    fn start_with(name: &str, config: &str, args: &[&str]) -> Self {
        let folder = std::env::temp_dir().join(format!("rustaim-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("config.toml"), config).unwrap();
        let process = Self::command(&folder).args(args).spawn().unwrap();
        Self { process, folder }
    }

    fn command(folder: &std::path::Path) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_rustaim"));
        command.arg("--config").arg(folder.join("config.toml"));
        command
    }

    fn windows(&self) -> Vec<HWND> {
        unsafe extern "system" fn add(window: HWND, found: LPARAM) -> BOOL {
            // Points at `all` below, which outlives the call to EnumWindows.
            unsafe { &mut *(found.0 as *mut Vec<HWND>) }.push(window);
            true.into()
        }
        let mut all = Vec::<HWND>::new();
        unsafe { EnumWindows(Some(add), LPARAM(&raw mut all as isize)) }.unwrap();
        all.retain(|window| {
            let mut process = 0;
            unsafe { GetWindowThreadProcessId(*window, Some(&mut process)) };
            process == self.process.id()
        });
        all
    }

    fn overlay(&self) -> Option<HWND> {
        let is_overlay = |window: &HWND| class(*window) == "RustAimOverlay" && visible(*window);
        self.windows().into_iter().find(is_overlay)
    }

    /// The overlay, once it shows something.
    fn wait_for_overlay(&self) -> HWND {
        wait_until("the overlay shows", || self.overlay().is_some());
        self.overlay().unwrap()
    }
}

impl Drop for App {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
        let _ = fs::remove_dir_all(&self.folder);
    }
}

fn wait_until(what: &str, mut done: impl FnMut() -> bool) {
    let started = Instant::now();
    while !done() {
        assert!(started.elapsed() < PATIENCE, "waited too long until {what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn class(window: HWND) -> String {
    let mut name = [0; 64];
    let length = unsafe { GetClassNameW(window, &mut name) };
    String::from_utf16_lossy(&name[..length as usize])
}

fn visible(window: HWND) -> bool {
    unsafe { IsWindowVisible(window) }.as_bool()
}

fn area(window: HWND) -> RECT {
    let mut area = RECT::default();
    unsafe { GetWindowRect(window, &mut area) }.unwrap();
    area
}

fn width(window: HWND) -> i32 {
    area(window).right - area(window).left
}

fn is_above(window: HWND, other: HWND) -> bool {
    let next = |window: &HWND| unsafe { GetWindow(*window, GW_HWNDNEXT) }.ok();
    std::iter::successors(next(&window), next).any(|below| below == other)
}

fn screen_centre() -> (i32, i32) {
    let size = |metric| unsafe { GetSystemMetrics(metric) };
    (size(SM_CXSCREEN) / 2, size(SM_CYSCREEN) / 2)
}

#[test]
fn shows_a_small_window_that_lets_everything_through() {
    let app = App::start("shows", CONFIG);
    let overlay = app.wait_for_overlay();
    // Nothing larger than the crosshair, and the mouse can't notice it.
    assert_eq!(width(overlay), 20);
    let style = WINDOW_EX_STYLE(unsafe { GetWindowLongW(overlay, GWL_EXSTYLE) } as u32);
    for wanted in [
        WS_EX_LAYERED,
        WS_EX_NOACTIVATE,
        WS_EX_TOOLWINDOW,
        WS_EX_TOPMOST,
        WS_EX_TRANSPARENT,
    ] {
        assert!(style.contains(wanted), "{wanted:?} missing from {style:?}");
    }
}

#[test]
fn follows_the_config_file() {
    let app = App::start("follows", CONFIG);
    let overlay = app.wait_for_overlay();
    let path = app.folder.join("config.toml");
    fs::write(&path, CONFIG.replace("length = 6", "length = 16")).unwrap();
    wait_until("the crosshair is larger", || width(overlay) == 40);

    // A mistake changes nothing on the screen, and is written down.
    fs::write(&path, CONFIG.replace("0.02", "\"lots\"")).unwrap();
    let log = app.folder.join("rustaim.log");
    wait_until("the mistake is in the log", || {
        fs::read_to_string(&log).is_ok_and(|log| log.contains("Config error"))
    });
    assert!(visible(overlay) && width(overlay) == 40);

    fs::write(&path, CONFIG).unwrap();
    wait_until("the crosshair is small again", || width(overlay) == 20);
}

#[test]
fn shows_only_in_the_chosen_games() {
    let mut app = App::start("games", CONFIG);
    let overlay = app.wait_for_overlay();
    let path = app.folder.join("config.toml");
    let games = "only_in_games = true\ngames = [{ exe = \"no-such-game.exe\" }]\n";
    fs::write(&path, format!("{games}{CONFIG}")).unwrap();
    wait_until("the crosshair hides", || !visible(overlay));
    fs::write(&path, CONFIG).unwrap();
    wait_until("the crosshair is back", || visible(overlay));
    assert!(app.process.try_wait().unwrap().is_none());
}

#[test]
fn moves_and_stops() {
    let app = App::start("moves", CONFIG);
    let overlay = app.wait_for_overlay();
    let path = app.folder.join("config.toml");
    let motion = "motion = { kind = \"pulse\", speed = 120, reach = 10 }\n";
    fs::write(&path, format!("{CONFIG}{motion}")).unwrap();
    wait_until("the crosshair is wider", || width(overlay) > 36);
    wait_until("the crosshair is small again", || width(overlay) < 24);
    wait_until("the crosshair is wider again", || width(overlay) > 36);
    fs::write(&path, CONFIG).unwrap();
    wait_until("the crosshair stops", || {
        let mut still = (0..10).map(|_| {
            std::thread::sleep(Duration::from_millis(20));
            width(overlay) == 20
        });
        still.all(|still| still)
    });
}

#[test]
fn plays_the_frames_of_a_drawing() {
    let app = App::start("plays", CONFIG);
    let overlay = app.wait_for_overlay();
    let path = app.folder.join("config.toml");
    let frame = |width: usize| {
        let row = "A".repeat(width);
        let left = width / 2;
        format!("enabled = true, left = -{left}, colors = [\"#00FF00FF\"], rows = [\"{row}\"]")
    };
    let (small, large) = (frame(4), frame(60));
    let animation = format!(
        "drawing = {{ {small} }}\nanimation = {{ speed = 10, frames = [{{ {large} }}] }}\n"
    );
    fs::write(&path, format!("{CONFIG}{animation}")).unwrap();
    for _ in 0..3 {
        wait_until("the second frame shows", || width(overlay) == 60);
        wait_until("the first frame shows", || width(overlay) == 20);
    }
}

#[test]
fn keeps_a_picture_for_obs() {
    let mut app = App::start("obs", &format!("stream_picture = true\n{CONFIG}"));
    let overlay = app.wait_for_overlay();
    let path = app.folder.join("crosshair-for-obs.png");
    let visible_pixels = || {
        let picture = image::open(&path).ok()?.into_rgba8();
        Some(picture.pixels().filter(|pixel| pixel.0[3] > 0).count())
    };
    // Four lines of 6 by 2 pixels.
    wait_until("the picture shows the crosshair", || {
        visible_pixels() == Some(48)
    });
    let (width, height) = image::image_dimensions(&path).unwrap();
    let (x, y) = screen_centre();
    assert_eq!((width as i32 / 2, height as i32 / 2), (x, y));
    // Viewers don't see a crosshair that is gone.
    unsafe { PostMessageW(Some(overlay), WM_CLOSE, WPARAM(0), LPARAM(0)) }.unwrap();
    wait_until("RustAim ends", || app.process.try_wait().unwrap().is_some());
    assert_eq!(visible_pixels(), Some(0));
}

#[test]
fn starts_with_a_broken_file_and_leaves_it_alone() {
    let broken = format!("monitor = \"upstairs\"\n{CONFIG}");
    let app = App::start("broken", &broken);
    // The preset is fine, so it is used.
    assert_eq!(width(app.wait_for_overlay()), 20);
    let text = fs::read_to_string(app.folder.join("config.toml")).unwrap();
    assert_eq!(text, broken);
}

/// Some games are always on top, too, and go back there when they like.
#[test]
fn goes_back_on_top_of_others() {
    let app = App::start("top", CONFIG);
    let overlay = app.wait_for_overlay();
    let (x, y) = screen_centre();
    let game = unsafe {
        CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            w!("STATIC"),
            None,
            WS_POPUP,
            x - 1,
            y - 1,
            2,
            2,
            None,
            None,
            None,
            None,
        )
    }
    .unwrap();
    for _ in 0..3 {
        let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW;
        unsafe { SetWindowPos(game, Some(HWND_TOPMOST), 0, 0, 0, 0, flags) }.unwrap();
        wait_until("the overlay is on top", || is_above(overlay, game));
    }
    unsafe { DestroyWindow(game) }.unwrap();
}

#[test]
fn ends_when_asked_to() {
    let mut app = App::start("ends", CONFIG);
    let overlay = app.wait_for_overlay();
    unsafe { PostMessageW(Some(overlay), WM_CLOSE, WPARAM(0), LPARAM(0)) }.unwrap();
    wait_until("the app has ended", || {
        app.process.try_wait().unwrap().is_some()
    });
    assert!(app.process.wait().unwrap().success());
}

#[test]
#[ignore = "opens the editor"]
fn starting_again_opens_the_editor() {
    let mut first = App::start("again", CONFIG);
    // Right away: the first one may not have a window yet. It may not even hold the
    // single-instance mutex yet, so either one can end up running and the other one hands over.
    let mut second = App {
        process: App::command(&first.folder).spawn().unwrap(),
        folder: first.folder.clone(),
    };
    let mut ended = None;
    wait_until("one of them hands over and ends", || {
        ended = [&mut first, &mut second]
            .into_iter()
            .enumerate()
            .find_map(|(index, app)| Some((index, app.process.try_wait().unwrap()?)));
        ended.is_some()
    });
    let (index, status) = ended.unwrap();
    assert!(status.success(), "handing over failed with {status}");
    let running = if index == 0 { &second } else { &first };
    wait_for_editor(running);
    assert!(running.overlay().is_some());
}

#[test]
#[ignore = "opens the editor"]
fn starting_by_hand_opens_the_editor() {
    let app = App::start_with("by-hand", CONFIG, &[]);
    wait_for_editor(&app);
    assert!(app.overlay().is_some());
}

fn wait_for_editor(app: &App) {
    wait_until("the editor shows", || {
        let size = |window: &HWND| width(*window);
        app.windows()
            .iter()
            .any(|it| visible(*it) && size(it) > 300)
    });
}

#[test]
#[ignore = "clicks the right mouse button"]
fn hides_while_aiming() {
    let app = App::start("aiming", &format!("hide_while_aiming = true\n{CONFIG}"));
    let overlay = app.wait_for_overlay();
    for _ in 0..3 {
        click(MOUSEEVENTF_RIGHTDOWN);
        wait_until("the crosshair hides", || !visible(overlay));
        click(MOUSEEVENTF_RIGHTUP);
        wait_until("the crosshair is back", || visible(overlay));
    }
}

fn click(flags: MOUSE_EVENT_FLAGS) {
    let input = INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dwFlags: flags,
                ..Default::default()
            },
        },
    };
    let sent = unsafe { SendInput(&[input], size_of::<INPUT>() as i32) };
    assert_eq!(sent, 1);
}

#[test]
#[ignore = "takes a minute and shows a notification"]
fn starts_again_after_a_crash() {
    let mut app = App::start("crash", CONFIG);
    let overlay = app.wait_for_overlay();
    let title = title(overlay);
    // It doesn't start again if it fails right away.
    std::thread::sleep(Duration::from_secs(61));
    break_into(&app.process);
    wait_until("the app has crashed", || {
        app.process.try_wait().unwrap().is_some()
    });
    let again = || unsafe { FindWindowW(w!("RustAimOverlay"), &HSTRING::from(&title)) }.ok();
    wait_until("the crosshair is back", || again().is_some_and(visible));
    let log = fs::read_to_string(app.folder.join("rustaim.log")).unwrap();
    assert!(log.contains("Crashed: exception 0x80000003"), "{log}");
    assert!(log.contains("started again"), "{log}");
    unsafe { PostMessageW(again(), WM_CLOSE, WPARAM(0), LPARAM(0)) }.unwrap();
    wait_until("it has ended", || again().is_none());
}

/// Ends a process the way a bug in it would. `DebugBreakProcess` does nothing without a debugger.
fn break_into(process: &Child) {
    // System DLLs are at the same address in every process.
    let module = unsafe { GetModuleHandleW(w!("kernelbase.dll")) }.unwrap();
    let start = unsafe { GetProcAddress(module, s!("DebugBreak")) }.unwrap();
    let thread = unsafe {
        CreateRemoteThread(
            HANDLE(process.as_raw_handle()),
            None,
            0,
            Some(std::mem::transmute::<
                unsafe extern "system" fn() -> isize,
                unsafe extern "system" fn(*mut std::ffi::c_void) -> u32,
            >(start)),
            None,
            0,
            None,
        )
    };
    unsafe { CloseHandle(thread.unwrap()) }.unwrap();
}

fn title(window: HWND) -> String {
    let mut title = [0; 128];
    let length = unsafe { GetWindowTextW(window, &mut title) };
    String::from_utf16_lossy(&title[..length as usize])
}
