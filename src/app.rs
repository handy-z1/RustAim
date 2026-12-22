//! Ties config, overlay, editor, hotkeys and tray together through one event queue.

use std::{
    borrow::Cow,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use anyhow::{Context as _, Result};
use futures::{
    StreamExt as _,
    channel::mpsc::{self, UnboundedReceiver, UnboundedSender},
};
use gpui::{AsyncApp, GraphicalEnvironment, WindowingRequest};
use notify::{RecommendedWatcher, RecursiveMode, Watcher as _};

use crate::{
    autostart,
    config::{self, AimAction, Config, Crosshair},
    doctor::Seen,
    editor::EditorWindow,
    hotkeys::{self, Hotkeys},
    images, log,
    monitor::Monitor,
    motion::{self, Spread},
    mouse::{self, Press},
    overlay::Overlay,
    pointer, process, programs,
    rules::{self, Front},
    storage,
    stream::Stream,
    tray::Tray,
    win32::{self, Signal},
};

/// Text editors often write a file in several steps; wait for them to finish.
const RELOAD_DELAY: Duration = Duration::from_millis(120);
/// Dragging a number changes the config many times a second; save once.
const SAVE_DELAY: Duration = Duration::from_millis(400);
/// When saving fails it is tried again after this time, then after twice as long, and so on.
const SAVE_AGAIN: Duration = Duration::from_secs(5);
/// The same for drawing, which fails while there is no monitor.
const REDRAW_AGAIN: Duration = Duration::from_millis(250);
/// And for reading a file that couldn't be read at all, such as while a virus scanner holds it.
const READ_AGAIN: Duration = Duration::from_secs(1);
const LONGEST_WAIT: Duration = Duration::from_secs(60);
/// The graphics driver may not be ready at once when the computer wakes up.
const WAKE_UP_TIME: Duration = Duration::from_secs(3);
/// A game may take a moment to take over the screen after it comes to the front.
const FULLSCREEN_TIME: Duration = Duration::from_secs(3);
const ABOUT: &str = concat!(
    "RustAim ",
    env!("CARGO_PKG_VERSION"),
    "\n\n",
    "\u{2022} Runs 100% on your computer: no servers, no telemetry\n",
    "\u{2022} No account\n",
    "\u{2022} Free: no paywall, no ads\n",
    "\u{2022} Open source: MIT or Apache-2.0\n",
    "\u{2022} Anti-cheat friendly by design: never injects into games, hooks graphics, ",
    "touches game memory or sends input\n\n",
    "github.com/handy-z1/RustAim",
);

#[derive(Clone, Debug)]
pub enum Event {
    ToggleVisible,
    NextPreset,
    PrevPreset,
    /// Switches to the preset at this index.
    ShowPreset(usize),
    Hotkey(u32),
    OpenEditor,
    EditorClosed,
    /// The editor changed something.
    Edited(Box<Config>),
    /// Shows the crosshair of the game at this index, while the editor moves it.
    PreviewGame(Option<usize>),
    SaveConfig,
    ConfigFileChanged,
    ReloadConfig,
    Signal(Signal),
    /// The button that aims or fires went down or up.
    Press(Press, bool),
    /// The mouse pointer may have appeared or disappeared.
    PointerChanged,
    /// Looks whether the program in front has the screen for itself, if none came to the front
    /// since this many did.
    CheckFullscreen(u64),
    /// The player says that this isn't what hides the crosshair.
    NotFullscreen,
    /// Draws the overlay again, whatever it shows.
    Redraw,
    ToggleAutostart,
    /// Frees the hotkeys while the editor records a new one, or takes them back.
    SuspendHotkeys(bool),
    OpenConfig,
    About,
    Quit,
}

/// What the player is doing, which decides what the crosshair looks like.
struct Play {
    front: Front,
    aiming: bool,
    /// Whether the mouse pointer shows, as far as it is watched.
    pointer: bool,
    spread: Spread,
    /// The game whose crosshair shows while the editor is in front.
    preview: Option<usize>,
    /// When moving crosshairs began to move.
    began: Instant,
}

impl Play {
    fn new(front: Front) -> Self {
        let now = Instant::now();
        Self {
            front,
            aiming: false,
            pointer: false,
            spread: Spread::new(now),
            preview: None,
            began: now,
        }
    }

    /// The crosshair as it looks now, if any, and whether it will look different in a moment.
    fn crosshair<'a>(&self, config: &'a Config) -> Option<(Cow<'a, Crosshair>, bool)> {
        if rules::hidden_by_pointer(config, &self.front, self.pointer) {
            return None;
        }
        let crosshair = self.still(config, self.aiming)?;
        let now = Instant::now();
        let spreads = crosshair.spread.enabled && self.spread.is_moving(now);
        let held = crosshair.spread.enabled && self.spread.level(now) > 0.0;
        let moving = motion::moves(&crosshair) || spreads;
        if !moving && !held {
            return Some((crosshair, false));
        }
        let time = now - self.began;
        let moved = motion::at(&crosshair, time, self.spread.level(now));
        Some((Cow::Owned(moved), moving))
    }

    /// The crosshair before it moves.
    fn still<'a>(&self, config: &'a Config, aiming: bool) -> Option<Cow<'a, Crosshair>> {
        let previewed = self.preview.filter(|_| self.front == Front::Editor);
        match previewed.and_then(|index| config.games.get(index)) {
            Some(game) => rules::preview(config, game),
            None => rules::crosshair(config, &self.front, aiming),
        }
    }
}

/// Edits that aren't in the file yet, for a last save when Windows ends RustAim.
#[derive(Default)]
struct Unsaved {
    /// What [`App::save`] would write, whether the file is broken, and the known text.
    edits: Option<(Config, bool, Option<String>)>,
    /// What the last save wrote.
    written: Option<String>,
}

struct App {
    path: PathBuf,
    config: Config,
    /// The file on disk doesn't parse, so `config` is the last one that did.
    file_is_broken: bool,
    /// The text RustAim last read from the file or wrote to it. Any other text in the file
    /// was written by someone else, so it is copied before it is replaced.
    known_text: Option<String>,
    /// How often reading the file failed before it was ever read.
    failed_reads: u32,
    unsaved: Arc<Mutex<Unsaved>>,
    visible: bool,
    play: Play,
    overlay: Overlay,
    /// Which buttons `mouse` watches.
    watched: mouse::Wanted,
    mouse: Option<mouse::Watcher>,
    pointer: Option<pointer::Watcher>,
    stream: Option<Stream>,
    seen: Seen,
    /// Programs that aren't in exclusive fullscreen, although it looked like it.
    not_fullscreen: Vec<String>,
    /// How often another program came to the front.
    fronts: u64,
    editor: Option<EditorWindow>,
    hotkeys: Hotkeys,
    tray: Tray,
    events: UnboundedSender<Event>,
    reload_pending: bool,
    save_pending: bool,
    /// How often saving failed since it last worked.
    failed_saves: u32,
    redraw_pending: bool,
    failed_redraws: u32,
    _watcher: Option<RecommendedWatcher>,
}

pub async fn run(
    path: PathBuf,
    instance: &str,
    after_crash: bool,
    at_sign_in: bool,
    cx: &mut AsyncApp,
) -> Result<()> {
    let (events, queue) = mpsc::unbounded();
    let sender = || {
        let events = events.clone();
        move |event| {
            let _ = events.unbounded_send(event);
        }
    };

    process::save_power(true);
    let tray = Tray::new(sender())?;
    // Only a file that is surely missing is new: AppData may not be there yet at sign-in.
    let first_run = matches!(path.try_exists(), Ok(false));
    let mut problems = Vec::new();
    if after_crash {
        problems.push("RustAim had a problem and started again. See rustaim.log".to_string());
    }
    let (config, known_text, error) = if first_run {
        let config = Config::default();
        match create(&path, &config) {
            Ok(text) => (config, Some(text), None),
            Err(error) => (config, None, Some(format!("Not saved: {error:#}"))),
        }
    } else {
        load(&path)
    };
    let unread = !first_run && known_text.is_none();
    let file_is_broken = !first_run && error.is_some();
    problems.extend(error);
    let watcher = match watch(&path, sender()) {
        Ok(watcher) => Some(watcher),
        Err(error) => {
            problems.push(format!("Changes to the config file won't show: {error:#}"));
            None
        }
    };
    let on_hotkey = sender();
    let mut hotkeys = Hotkeys::new(move |id| on_hotkey(Event::Hotkey(id)))?;
    problems.extend(hotkeys.set(&config));
    let on_signal = sender();
    let overlay = Overlay::new(instance, move |signal| on_signal(Event::Signal(signal)))?;
    let unsaved = Arc::new(Mutex::new(Unsaved::default()));
    let (last, last_path) = (Arc::clone(&unsaved), path.clone());
    win32::on_end(move || save_now(&last_path, &last));
    tray.set_autostart(autostart::enabled(&path));
    let on_window_closed = sender();
    cx.update(|cx| {
        cx.on_window_closed(move |_, _| on_window_closed(Event::EditorClosed))
            .detach();
    });
    // Started by hand, from the Start menu or a shortcut: show what was started. Not when
    // Windows starts it at sign-in, or after a crash, which may be in the middle of a game.
    if first_run || !(at_sign_in || after_crash) {
        let _ = events.unbounded_send(Event::OpenEditor);
    }

    let mut app = App {
        path,
        config,
        file_is_broken,
        known_text,
        failed_reads: 0,
        unsaved,
        visible: true,
        play: Play::new(Front::Unknown),
        overlay,
        watched: mouse::Wanted::default(),
        mouse: None,
        pointer: None,
        stream: None,
        seen: Seen::default(),
        not_fullscreen: Vec::new(),
        fronts: 0,
        editor: None,
        hotkeys,
        tray,
        events,
        reload_pending: false,
        save_pending: false,
        failed_saves: 0,
        redraw_pending: false,
        failed_redraws: 0,
        _watcher: watcher,
    };
    app.play.front = app.front();
    problems.extend(app.watch_mouse());
    problems.extend(app.watch_pointer());
    problems.extend(app.start_stream());
    app.report(problems, cx);
    if unread {
        app.send_later(Event::ReloadConfig, READ_AGAIN, cx);
    }
    app.redraw(cx);
    app.process(queue, cx).await;
    Ok(())
}

impl App {
    async fn process(mut self, mut queue: UnboundedReceiver<Event>, cx: &mut AsyncApp) {
        while let Some(event) = queue.next().await {
            let event = match event {
                Event::Hotkey(id) => match self.hotkeys.event(id) {
                    Some(event) => event,
                    None => continue,
                },
                event => event,
            };
            match event {
                Event::ToggleVisible => {
                    self.visible = !self.visible;
                    self.redraw(cx);
                    self.tray.set_visible(self.visible);
                    if let Some(editor) = &self.editor {
                        editor.set_visible(self.visible, cx);
                    }
                }
                Event::NextPreset => self.cycle_preset(1, cx),
                Event::PrevPreset => self.cycle_preset(-1, cx),
                Event::ShowPreset(index) => self.choose_preset(index, cx),
                Event::OpenEditor => {
                    if let Err(error) = self.open_editor(cx).await {
                        self.report([format!("{error:#}")], cx);
                    }
                }
                Event::EditorClosed => self.editor_closed(cx).await,
                Event::Edited(config) => {
                    self.apply(*config, cx);
                    self.save_later(cx);
                }
                Event::PreviewGame(game) => {
                    self.play.preview = game;
                    self.redraw(cx);
                }
                Event::SaveConfig => self.save(cx),
                Event::ConfigFileChanged => {
                    if !std::mem::replace(&mut self.reload_pending, true) {
                        self.send_later(Event::ReloadConfig, RELOAD_DELAY, cx);
                    }
                }
                Event::ReloadConfig => self.reload(cx),
                Event::Signal(signal) => self.on_signal(signal, cx),
                Event::Press(press, held) => self.on_press(press, held, cx),
                Event::PointerChanged => self.check_pointer(cx),
                Event::CheckFullscreen(front) => self.check_fullscreen(front, cx),
                Event::NotFullscreen => self.not_fullscreen.extend(self.seen.fullscreen.take()),
                Event::Redraw => {
                    self.redraw_pending = false;
                    self.overlay.forget();
                    self.redraw(cx);
                }
                Event::ToggleAutostart => self.toggle_autostart(cx),
                Event::SuspendHotkeys(true) => self.hotkeys.clear(),
                Event::SuspendHotkeys(false) => self.resume_hotkeys(cx),
                Event::OpenConfig => {
                    if let Err(error) = win32::open_in_editor(&self.path) {
                        self.report([format!("{error:#}")], cx);
                    }
                }
                Event::About => process::show_message("About RustAim", ABOUT),
                Event::Quit => break,
                Event::Hotkey(_) => {}
            }
        }
        self.save(cx);
    }

    /// Brings the overlay up to date. If that fails, such as while all monitors are off, it is
    /// tried again later: the crosshair has to come back by itself.
    fn redraw(&mut self, cx: &mut AsyncApp) {
        self.update_stream();
        let shown = self.play.crosshair(&self.config);
        let shown = shown.filter(|_| self.visible);
        let (crosshair, moving) = match &shown {
            Some((crosshair, moving)) => (crosshair.as_ref(), *moving),
            None => (self.config.active_crosshair(), false),
        };
        let monitor = self.config.monitor;
        let updated = self.overlay.update(crosshair, monitor, shown.is_some());
        self.overlay.animate(moving && updated.is_ok());
        // The window has its own copy of what it shows.
        if self.editor.is_none() && !moving {
            images::forget();
        }
        let Err(error) = updated else {
            self.failed_redraws = 0;
            return;
        };
        if self.failed_redraws == 0 {
            log::write(&format!("The crosshair can't be shown: {error:#}"));
        }
        if !std::mem::replace(&mut self.redraw_pending, true) {
            let delay = wait(REDRAW_AGAIN, self.failed_redraws);
            self.failed_redraws += 1;
            self.send_later(Event::Redraw, delay, cx);
        }
    }

    /// Like [`Self::redraw`], but much cheaper. Only for a crosshair that is already there.
    fn next_frame(&mut self, cx: &mut AsyncApp) {
        let shown = self.play.crosshair(&self.config);
        match shown.filter(|_| self.visible) {
            Some((crosshair, moving)) if self.overlay.next(&crosshair).is_ok() => {
                self.overlay.animate(moving);
                if self.editor.is_none() && !moving {
                    images::forget();
                }
            }
            _ => self.redraw(cx),
        }
    }

    fn on_press(&mut self, press: Press, held: bool, cx: &mut AsyncApp) {
        // The last events may arrive after watching has ended.
        if !self.watched.any() {
            return;
        }
        match press {
            Press::Aim => {
                if !self.config.aiming.toggle {
                    self.play.aiming = held;
                } else if held {
                    self.play.aiming ^= true;
                }
                self.redraw(cx);
            }
            Press::Fire => {
                self.play.spread.fire(held, Instant::now());
                self.next_frame(cx);
            }
        }
    }

    /// The program in front, as far as the config needs to know.
    fn front(&self) -> Front {
        let front = if !self.config.games.is_empty() {
            programs::in_front()
        } else if self.editor.is_some() && programs::is_in_front() {
            Front::Editor
        } else {
            Front::Unknown
        };
        // Without the editor it is only the menu of the tray icon.
        if front == Front::Editor && self.editor.is_none() {
            return Front::Unknown;
        }
        front
    }

    fn on_signal(&mut self, signal: Signal, cx: &mut AsyncApp) {
        match signal {
            Signal::Frame => self.next_frame(cx),
            Signal::DisplayChanged => {
                self.overlay.forget();
                self.redraw(cx);
                if let Some(editor) = &self.editor {
                    editor.refresh(cx);
                }
                self.check_fullscreen_later(cx);
            }
            Signal::ForegroundChanged => {
                // Windows doesn't say when a button goes up over its own secure screens.
                let aimed = std::mem::take(&mut self.play.aiming);
                self.play.spread.fire(false, Instant::now());
                let front = self.front();
                let other = std::mem::replace(&mut self.play.front, front) != self.play.front;
                // Windows may not say when a game hides the pointer as it comes to the front.
                let pointer = self.pointer.is_some() && self.pointer_changed();
                if aimed || other || pointer || self.config.monitor == Monitor::FollowForeground {
                    self.redraw(cx);
                }
                if other {
                    self.remember_front(cx);
                }
                self.check_fullscreen_later(cx);
            }
            Signal::Resumed => {
                self.overlay.forget();
                self.redraw(cx);
                self.send_later(Event::Redraw, WAKE_UP_TIME, cx);
            }
            // There may be no time left for the event that saves.
            Signal::Ending => self.save(cx),
            Signal::OpenEditor => {
                let _ = self.events.unbounded_send(Event::OpenEditor);
            }
            Signal::Close => {
                let _ = self.events.unbounded_send(Event::Quit);
            }
        }
    }

    /// Keeps the last program for when the player opens the editor to see what is wrong.
    fn remember_front(&mut self, cx: &mut AsyncApp) {
        if let Front::Program(exe) = &self.play.front
            && programs::may_be_game(exe)
            && self.seen.program.as_ref() != Some(exe)
        {
            self.seen.program = Some(exe.clone());
            self.show_seen(cx);
        }
    }

    fn check_fullscreen_later(&mut self, cx: &mut AsyncApp) {
        self.fronts += 1;
        self.send_later(Event::CheckFullscreen(self.fronts), FULLSCREEN_TIME, cx);
    }

    /// Remembers which game may be covering the crosshair, until it is in front without doing so.
    fn check_fullscreen(&mut self, front: u64, cx: &mut AsyncApp) {
        if front != self.fronts {
            return;
        }
        let fullscreen = win32::is_exclusive_fullscreen();
        // The name takes a walk through all processes, so only ask when it matters.
        if !fullscreen && self.seen.fullscreen.is_none() {
            return;
        }
        let Front::Program(exe) = programs::in_front() else {
            return;
        };
        let before = self.seen.fullscreen.clone();
        if !fullscreen {
            self.seen.fullscreen.take_if(|seen| *seen == exe);
        } else if programs::may_be_game(&exe) && !self.not_fullscreen.contains(&exe) {
            self.seen.fullscreen = Some(exe);
        }
        if self.seen.fullscreen != before {
            self.show_seen(cx);
        }
    }

    fn show_seen(&self, cx: &mut AsyncApp) {
        if let Some(editor) = &self.editor {
            editor.set_seen(&self.seen, cx);
        }
    }

    fn toggle_autostart(&mut self, cx: &mut AsyncApp) {
        let enable = !autostart::enabled(&self.path);
        if let Err(error) = autostart::set(&self.path, enable) {
            self.report([format!("{error:#}")], cx);
        }
        let enabled = autostart::enabled(&self.path);
        self.tray.set_autostart(enabled);
        if let Some(editor) = &self.editor {
            editor.set_autostart(enabled, cx);
        }
    }

    /// Switches to `config`, whether it came from the editor or the file.
    fn apply(&mut self, config: Config, cx: &mut AsyncApp) {
        let old = std::mem::replace(&mut self.config, config);
        if hotkeys::changed(&old, &self.config) {
            let problems = self.hotkeys.set(&self.config);
            self.report(problems, cx);
        }
        if let Some(problem) = self.watch_mouse() {
            self.report([problem], cx);
        }
        if let Some(problem) = self.watch_pointer() {
            self.report([problem], cx);
        }
        if let Some(problem) = self.start_stream() {
            self.report([problem], cx);
        }
        self.play.front = self.front();
        self.redraw(cx);
    }

    /// Starts or ends the picture for OBS, as the config says.
    fn start_stream(&mut self) -> Option<String> {
        if self.config.stream_picture == self.stream.is_some() {
            return None;
        }
        self.stream = None;
        if !self.config.stream_picture {
            return None;
        }
        match Stream::new() {
            Ok(stream) => {
                self.stream = Some(stream);
                None
            }
            Err(error) => Some(format!("{error:#}")),
        }
    }

    /// Brings the picture for OBS up to date. It keeps the crosshair while another program is
    /// in front or the player aims, because a viewer would only see it flicker.
    fn update_stream(&mut self) {
        let Some(stream) = &mut self.stream else {
            return;
        };
        let Ok(screen) = win32::screen(self.config.monitor) else {
            return;
        };
        if !self.visible {
            stream.show(None, &screen);
            return;
        }
        let still = |aiming| self.play.still(&self.config, aiming);
        if let Some(crosshair) = still(false).or_else(|| still(true)) {
            stream.show(Some(&crosshair), &screen);
        } else if stream.is_empty() {
            // Something to put in its place in OBS before the game starts.
            stream.show(Some(self.config.active_crosshair()), &screen);
        }
    }

    /// Watches the buttons that the config needs now. Windows reports every movement too, so
    /// this is off unless it is needed.
    fn watch_mouse(&mut self) -> Option<String> {
        let aiming = &self.config.aiming;
        let spreads = |index: usize| self.config.presets[index].spread.enabled;
        let wanted = mouse::Wanted {
            aim: (aiming.action != AimAction::Nothing).then_some(aiming.button),
            fire: rules::presets_in_use(&self.config).any(spreads),
        };
        if wanted == self.watched {
            return None;
        }
        self.watched = wanted;
        self.play.aiming = false;
        self.play.spread = Spread::new(Instant::now());
        self.mouse = None;
        if !wanted.any() {
            return None;
        }
        let events = self.events.clone();
        let watcher = mouse::Watcher::new(wanted, move |press, held| {
            let _ = events.unbounded_send(Event::Press(press, held));
        });
        match watcher {
            Ok(watcher) => {
                self.mouse = Some(watcher);
                None
            }
            Err(error) => Some(format!("{error:#}")),
        }
    }

    /// Watches the mouse pointer while the config needs it.
    fn watch_pointer(&mut self) -> Option<String> {
        let wanted = self.config.hide_with_pointer;
        if wanted == self.pointer.is_some() {
            return None;
        }
        self.pointer = None;
        self.play.pointer = false;
        if !wanted {
            return None;
        }
        let events = self.events.clone();
        let watcher = pointer::Watcher::new(move || {
            let _ = events.unbounded_send(Event::PointerChanged);
        });
        match watcher {
            Ok(watcher) => {
                self.pointer = Some(watcher);
                self.play.pointer = pointer::shows();
                None
            }
            Err(error) => Some(format!("{error:#}")),
        }
    }

    /// Looks whether the pointer appeared or disappeared, and remembers it.
    fn pointer_changed(&mut self) -> bool {
        let shows = pointer::shows();
        std::mem::replace(&mut self.play.pointer, shows) != shows
    }

    fn check_pointer(&mut self, cx: &mut AsyncApp) {
        // The last events may arrive after watching has ended.
        if self.pointer.is_some() && self.pointer_changed() {
            self.redraw(cx);
        }
    }

    fn resume_hotkeys(&mut self, cx: &mut AsyncApp) {
        let problems = self.hotkeys.set(&self.config);
        if !problems.is_empty() {
            self.report(problems, cx);
        }
    }

    async fn open_editor(&mut self, cx: &mut AsyncApp) -> Result<()> {
        if let Some(editor) = &self.editor {
            editor.focus();
            return Ok(());
        }
        process::save_power(false);
        let autostart = autostart::enabled(&self.path);
        self.tray.set_autostart(autostart);
        let windowed = WindowingRequest::Windowed(GraphicalEnvironment::detect());
        let (config, events) = (self.config.clone(), self.events.clone());
        let opened = match cx.update(|cx| cx.request_windowing(windowed)).await {
            Ok(()) => EditorWindow::open(config, autostart, self.visible, events, cx).await,
            Err(error) => Err(error),
        };
        match opened {
            Ok(editor) => {
                self.editor = Some(editor);
                self.show_seen(cx);
            }
            Err(error) => {
                self.editor_closed(cx).await;
                return Err(error).context("opening the editor");
            }
        }
        Ok(())
    }

    /// Goes back to headless, which frees the graphics device and stops GPUI's frame timer.
    async fn editor_closed(&mut self, cx: &mut AsyncApp) {
        self.editor = None;
        self.play.preview = None;
        images::forget();
        // It may have been closed while recording a hotkey.
        self.resume_hotkeys(cx);
        let headless = cx.update(|cx| cx.request_windowing(WindowingRequest::Headless));
        if let Err(error) = headless.await {
            log::write(&format!("Staying windowed: {error:#}"));
        }
        process::trim_memory();
        process::save_power(true);
    }

    fn cycle_preset(&mut self, step: isize, cx: &mut AsyncApp) {
        rules::cycle(&mut self.config, &self.play.front, step);
        self.preset_changed(cx);
    }

    fn choose_preset(&mut self, index: usize, cx: &mut AsyncApp) {
        if index < self.config.presets.len() {
            rules::choose(&mut self.config, &self.play.front, index);
            self.preset_changed(cx);
        }
    }

    fn preset_changed(&mut self, cx: &mut AsyncApp) {
        if let Some(problem) = self.watch_mouse() {
            self.report([problem], cx);
        }
        self.redraw(cx);
        self.update_editor(cx);
        // Someone may be halfway through editing a broken file; leave it alone.
        if !self.file_is_broken {
            self.save_later(cx);
        }
    }

    fn save_later(&mut self, cx: &mut AsyncApp) {
        if !std::mem::replace(&mut self.save_pending, true) {
            self.send_later(Event::SaveConfig, SAVE_DELAY, cx);
        }
        self.share_unsaved();
    }

    /// Keeps what the last save would write up to date.
    fn share_unsaved(&self) {
        if let Ok(mut unsaved) = self.unsaved.lock() {
            unsaved.edits = self.save_pending.then(|| {
                let known = self.known_text.clone();
                (self.config.clone(), self.file_is_broken, known)
            });
        }
    }

    /// Learns what the last save wrote, if it ran.
    fn take_written(&mut self) {
        let written = self
            .unsaved
            .lock()
            .ok()
            .and_then(|mut it| it.written.take());
        if let Some(text) = written {
            self.known_text = Some(text);
            self.file_is_broken = false;
        }
    }

    /// Writes the config if it changed. If that fails, it is tried again later.
    fn save(&mut self, cx: &mut AsyncApp) {
        self.take_written();
        if !self.save_pending {
            return;
        }
        let known = self.known_text.as_deref();
        match write_file(&self.path, &self.config, self.file_is_broken, known) {
            Ok((text, backup)) => {
                self.save_pending = false;
                let was_broken = std::mem::take(&mut self.file_is_broken);
                self.known_text = Some(text);
                if let Some(backup) = backup {
                    let name = backup.file_name().unwrap_or_default().display();
                    let kept = if was_broken {
                        format!("The config file with the error is kept as {name}")
                    } else {
                        format!(
                            "The config file was changed outside RustAim. That version is kept as {name}"
                        )
                    };
                    self.report([kept], cx);
                } else if self.failed_saves > 0 {
                    self.report([], cx);
                }
                self.failed_saves = 0;
            }
            Err(error) => {
                if self.failed_saves == 0 {
                    self.report([format!("Not saved: {error:#}")], cx);
                }
                let delay = wait(SAVE_AGAIN, self.failed_saves);
                self.failed_saves += 1;
                self.send_later(Event::SaveConfig, delay, cx);
            }
        }
        self.share_unsaved();
    }

    /// Applies the file, keeping the last good config if it doesn't parse.
    fn reload(&mut self, cx: &mut AsyncApp) {
        self.reload_pending = false;
        self.take_written();
        let text = match storage::read(&self.path) {
            Ok(text) => text,
            Err(error) => {
                self.file_is_broken = true;
                self.report([format!("Config error: {error:#}")], cx);
                if self.known_text.is_none() {
                    let delay = wait(READ_AGAIN, self.failed_reads);
                    self.failed_reads += 1;
                    self.send_later(Event::ReloadConfig, delay, cx);
                }
                return;
            }
        };
        self.failed_reads = 0;
        // Mostly RustAim's own save.
        if self.known_text.as_deref() == Some(text.as_str()) {
            return;
        }
        // Edits that aren't in the file yet are newer than the file. Saving them keeps a copy
        // of this text, because it isn't the text RustAim knows.
        if self.save_pending && self.failed_saves == 0 {
            return;
        }
        let parsed = Config::parse(&text);
        self.known_text = Some(text);
        let config = match parsed {
            Ok(config) => config,
            Err(error) => {
                self.file_is_broken = true;
                self.report([format!("Config error: {error:#}")], cx);
                return;
            }
        };
        if std::mem::take(&mut self.file_is_broken) {
            self.report([], cx);
        }
        if config != self.config {
            self.apply(config, cx);
            self.update_editor(cx);
            self.share_unsaved();
        }
    }

    fn update_editor(&self, cx: &mut AsyncApp) {
        if let Some(editor) = &self.editor {
            editor.set_config(&self.config, cx);
        }
    }

    fn send_later(&self, event: Event, delay: Duration, cx: &mut AsyncApp) {
        let events = self.events.clone();
        let timer = cx.background_executor().timer(delay);
        cx.spawn(async move |_| {
            timer.await;
            let _ = events.unbounded_send(event);
        })
        .detach();
    }

    /// Shows `problems` to the user, or clears the earlier ones if there are none.
    fn report(&self, problems: impl IntoIterator<Item = String>, cx: &mut AsyncApp) {
        let problems: Vec<_> = problems.into_iter().collect();
        for problem in &problems {
            log::write(problem);
        }
        self.tray.set_status(problems.first().map(String::as_str));
        if let Some(editor) = &self.editor {
            editor.set_problem(problems.first().cloned(), cx);
        }
    }
}

/// How long to wait after failing `failures` times before: longer each time.
fn wait(first: Duration, failures: u32) -> Duration {
    first
        .saturating_mul(1 << failures.min(16))
        .min(LONGEST_WAIT)
}

/// Writes edits that aren't saved yet, at once. Waits for nothing, because Windows may end
/// RustAim as soon as this returns.
fn save_now(path: &Path, unsaved: &Mutex<Unsaved>) {
    let Ok(mut unsaved) = unsaved.try_lock() else {
        return;
    };
    let Some((config, is_broken, known)) = unsaved.edits.take() else {
        return;
    };
    match write_file(path, &config, is_broken, known.as_deref()) {
        Ok((text, _)) => unsaved.written = Some(text),
        Err(error) => log::write(&format!("Not saved: {error:#}")),
    }
}

/// Writes the file for the first time. Returns the text.
fn create(path: &Path, config: &Config) -> Result<String> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)
            .with_context(|| format!("creating {}", folder.display()))?;
    }
    let text = config::new_file(config)?;
    storage::write(path, &text)?;
    Ok(text)
}

/// The config in the file, the text that was read, and what is wrong with it. Of a file with
/// mistakes, this is what can still be used.
fn load(path: &Path) -> (Config, Option<String>, Option<String>) {
    let text = match storage::read(path) {
        Ok(text) => text,
        Err(error) => {
            return (
                Config::default(),
                None,
                Some(format!("Config error: {error:#}")),
            );
        }
    };
    match Config::parse(&text) {
        Ok(config) => (config, Some(text), None),
        Err(error) => (
            Config::rescue(&text).unwrap_or_default(),
            Some(text),
            Some(format!("Config error: {error:#}")),
        ),
    }
}

/// Saves `config`, keeping the comments and layout of the file. The file is copied first if
/// it `is_broken`, can't be read, or isn't the `known` text: then it may hold presets or
/// changes that aren't in `config`. Returns the new text and the copy.
fn write_file(
    path: &Path,
    config: &Config,
    is_broken: bool,
    known: Option<&str>,
) -> Result<(String, Option<PathBuf>)> {
    // An error here means the file may well be there.
    let exists = path.try_exists().unwrap_or(true);
    let current = exists.then(|| storage::read(path).ok()).flatten();
    let merged = current
        .as_deref()
        .filter(|_| !is_broken)
        .and_then(|text| config::merge_into(text, config).ok());
    let foreign = current.is_none() || current.as_deref() != known;
    let backup = (exists && (is_broken || foreign || merged.is_none()))
        .then(|| storage::back_up(path))
        .transpose()?;
    let text = match merged {
        Some(text) => text,
        None => config::new_file(config)?,
    };
    storage::write(path, &text)?;
    Ok((text, backup))
}

/// Watches the folder, since many editors replace the file instead of writing to it.
fn watch(path: &Path, send: impl Fn(Event) + Send + 'static) -> Result<RecommendedWatcher> {
    let file_name = path.file_name().context("config path has no file name")?;
    let file_name = file_name.to_owned();
    let mut watcher = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
        if event.is_ok_and(|event| {
            let paths = &event.paths;
            paths
                .iter()
                .any(|path| path.file_name() == Some(&file_name))
        }) {
            send(Event::ConfigFileChanged);
        }
    })?;
    let dir = path.parent().context("config path has no folder")?;
    watcher
        .watch(dir, RecursiveMode::NonRecursive)
        .with_context(|| format!("watching {}", dir.display()))?;
    Ok(watcher)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn waits_get_longer() {
        assert_eq!(wait(SAVE_AGAIN, 0), SAVE_AGAIN);
        assert_eq!(wait(SAVE_AGAIN, 2), SAVE_AGAIN * 4);
        assert_eq!(wait(REDRAW_AGAIN, u32::MAX), LONGEST_WAIT);
    }

    /// One wrong word must not cost the presets around it.
    #[test]
    fn presets_survive_a_mistake_in_the_file() {
        let folder = std::env::temp_dir().join(format!("rustaim-app-{}", std::process::id()));
        let path = folder.join("config.toml");
        let text = create(&path, &Config::default()).unwrap();
        assert_eq!(load(&path), (Config::default(), Some(text), None));

        let names = ["One", "Two", "Three", "Four", "Five", "Six"];
        let presets = names.map(|name| format!("[[presets]]\nname = \"{name}\"\n"));
        let broken = format!("{}color = \"reddish\"\n", presets.concat());
        fs::write(&path, &broken).unwrap();
        let (mut config, known, problem) = load(&path);
        assert_eq!(known.as_deref(), Some(broken.as_str()));
        assert!(problem.unwrap().contains("reddish"));
        assert!(config.presets.iter().map(|it| &it.name).eq(names));

        config.active = 1;
        let (text, backup) = write_file(&path, &config, true, known.as_deref()).unwrap();
        assert_eq!(fs::read_to_string(backup.unwrap()).unwrap(), broken);
        assert_eq!(load(&path), (config.clone(), Some(text.clone()), None));
        let (text, backup) = write_file(&path, &config, false, Some(&text)).unwrap();
        assert_eq!(backup, None);

        // Not even TOML, and nobody noticed yet.
        fs::write(&path, "= = =").unwrap();
        let (_, backup) = write_file(&path, &config, false, Some(&text)).unwrap();
        assert_eq!(fs::read_to_string(backup.unwrap()).unwrap(), "= = =");
        assert_eq!(load(&path).0, config);
        fs::remove_dir_all(folder).unwrap();
    }

    /// A change made in another editor while RustAim was about to save is kept in a copy.
    #[test]
    fn changes_from_elsewhere_are_kept() {
        let folder = std::env::temp_dir().join(format!("rustaim-other-{}", std::process::id()));
        let path = folder.join("config.toml");
        let mut config = Config::default();
        let known = create(&path, &config).unwrap();
        let changed = known.replace("[[presets]]", "# Mine\n[[presets]]");
        fs::write(&path, &changed).unwrap();

        config.active = 1;
        let (text, backup) = write_file(&path, &config, false, Some(&known)).unwrap();
        assert_eq!(fs::read_to_string(backup.unwrap()).unwrap(), changed);
        assert_eq!(load(&path).0, config);

        // A file that was never read is never replaced without a copy either.
        let (_, backup) = write_file(&path, &config, false, None).unwrap();
        assert_eq!(fs::read_to_string(backup.unwrap()).unwrap(), text);
        fs::remove_dir_all(folder).unwrap();
    }
}
