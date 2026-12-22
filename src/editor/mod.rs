//! The editor window. It edits a copy of the config and sends every change to the app.

mod canvas;
mod color;
mod draw;
mod fields;
mod frame;
mod frames;
mod gallery;
mod games;
mod handles;
mod help;
mod history;
mod inspector;
mod layers;
mod panels;
mod pictures;
mod position;
mod preview;
mod settings;
mod sharing;
mod theme;
mod widgets;

use std::{cell::Cell, rc::Rc, time::Duration};

use anyhow::{Context as _, Result, bail};
use futures::channel::mpsc::UnboundedSender;
use gpui::{
    AnyWindowHandle, AsyncApp, Bounds, ClipboardItem, Context, Entity, ExternalPaths, FocusHandle,
    Focusable as _, KeyDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Render, ScrollDelta,
    ScrollEvent, ScrollHandle, SharedString, Subscription, Task, TitlebarOptions, Window,
    WindowBounds, WindowOptions, canvas, div, prelude::*, px, rgb, size,
};
use gpui_base::{
    Root,
    input::{InputEvent, InputState, Paste},
};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::Win32::Foundation::HWND;

use self::{
    color::Hsv,
    draw::{Pen, Tool},
    fields::{Field, HotkeySlot},
    games::Picker,
    handles::Handle,
    history::{History, Kind, Snapshot},
    layers::Layer,
    position::Axis,
    preview::{Backdrop, Look},
};
use crate::{
    app::Event,
    config::{Color, Config, Crosshair, Figure, PartColor},
    doctor::Seen,
    drawing::{Drawing, Place},
    import::{self, Imported},
    share, templates, win32,
};

const MAX_PRESETS: usize = 100;

/// The heights of the top bar and the status bar, and the widths of the panels.
const BAR: f32 = 44.0;
const STATUS: f32 = 30.0;
const LEFT: f32 = 212.0;
const RIGHT: f32 = 284.0;

const MESSAGE_TIME: Duration = Duration::from_secs(5);

/// The open editor, as the app sees it.
pub struct EditorWindow {
    window: AnyWindowHandle,
    view: Entity<Editor>,
    hwnd: HWND,
}

impl EditorWindow {
    /// GPUI must be in windowed mode.
    pub async fn open(
        config: Config,
        autostart: bool,
        visible: bool,
        events: UnboundedSender<Event>,
        cx: &mut AsyncApp,
    ) -> Result<Self> {
        let (view_sender, view) = futures::channel::oneshot::channel();
        let window = cx
            .update(|cx| {
                theme::init(cx);
                let bounds = Bounds::centered(None, size(px(1180.), px(740.)), cx);
                let options = WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(TitlebarOptions {
                        title: Some("RustAim".into()),
                        appears_transparent: true,
                        ..Default::default()
                    }),
                    window_min_size: Some(size(px(960.), px(620.))),
                    ..Default::default()
                };
                cx.open_window(options, move |window, cx| {
                    let view =
                        cx.new(|cx| Editor::new(config, autostart, visible, events, window, cx));
                    let _ = view_sender.send((view.clone(), raw_hwnd(window)));
                    cx.new(|cx| Root::new(view, window, cx))
                })
            })
            .await
            .context("opening the editor")?;
        let (view, hwnd) = view.await?;
        Ok(Self {
            window: window.into(),
            view,
            hwnd: hwnd?,
        })
    }

    /// Brings the window to the front without GPUI's `activate_window`, which sends a
    /// fake key press.
    pub fn focus(&self) {
        win32::bring_to_front(self.hwnd);
    }

    /// Shows a config that was changed elsewhere, such as by a hotkey.
    pub fn set_config(&self, config: &Config, cx: &mut AsyncApp) {
        let _ = self.window.update(cx, |_, window, cx| {
            self.view.update(cx, |editor, cx| {
                editor.replace_config(config, window, cx);
            });
        });
    }

    pub fn set_autostart(&self, enabled: bool, cx: &mut AsyncApp) {
        self.view.update(cx, |editor, cx| {
            editor.autostart = enabled;
            cx.notify();
        });
    }

    pub fn set_visible(&self, visible: bool, cx: &mut AsyncApp) {
        self.view.update(cx, |editor, cx| {
            editor.visible = visible;
            cx.notify();
        });
    }

    /// Shows what the app noticed about other programs.
    pub fn set_seen(&self, seen: &Seen, cx: &mut AsyncApp) {
        self.view
            .update(cx, |editor, cx| editor.set_seen(seen.clone(), cx));
    }

    /// Redraws after the monitors changed.
    pub fn refresh(&self, cx: &mut AsyncApp) {
        self.view.update(cx, |_, cx| cx.notify());
    }

    /// Shows `problem` over the page, or clears it.
    pub fn set_problem(&self, problem: Option<String>, cx: &mut AsyncApp) {
        self.view.update(cx, |editor, cx| {
            editor.status = problem.map(|text| Status {
                text: text.into(),
                problem: true,
                offer: None,
                _timer: None,
            });
            cx.notify();
        });
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
    Design,
    Gallery,
    Settings,
}

/// What the color field changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Paint {
    Crosshair,
    Outline,
    /// A layer with a color of its own.
    Part(Layer),
    /// What is drawn next.
    Pen,
}

impl Paint {
    fn get(self, crosshair: &Crosshair) -> Color {
        match self {
            Self::Crosshair | Self::Pen => crosshair.color,
            Self::Outline => crosshair.outline.color,
            Self::Part(layer) => {
                let mut crosshair = crosshair.clone();
                let part = layer.part_color(&mut crosshair).and_then(|part| part.0);
                part.unwrap_or(crosshair.color)
            }
        }
    }

    /// Choosing an outline color also turns the outline on.
    fn set(self, crosshair: &mut Crosshair, color: Color) {
        match self {
            Self::Crosshair => crosshair.color = color,
            Self::Outline => {
                crosshair.outline.color = color;
                crosshair.outline.enabled = true;
            }
            Self::Part(layer) => {
                if let Some(part) = layer.part_color(crosshair) {
                    *part = PartColor(Some(color));
                }
            }
            Self::Pen => {}
        }
    }
}

/// What the held left mouse button is changing.
enum Drag {
    Number {
        field: Field,
        last_x: Pixels,
        /// Dragged distance that hasn't added up to a whole step yet, in steps.
        remainder: f32,
    },
    Slider(Field),
    /// The position in the game at this index.
    Game {
        index: usize,
        axis: Axis,
        last_x: Pixels,
        remainder: f32,
    },
    Handle {
        handle: Handle,
        from: Point<Pixels>,
        /// The crosshair before the drag, which every move is measured from.
        start: Box<Crosshair>,
    },
    Pan {
        last: Point<Pixels>,
    },
    /// Drawing with a tool.
    Stroke {
        from: Place,
        last: Place,
        /// The drawing before.
        start: Drawing,
        erase: bool,
    },
    /// Moving the whole drawing.
    Move {
        from: Place,
        start: Drawing,
    },
    /// Saturation and brightness.
    Shade,
    Hue,
}

/// Digits being typed into a number, and the presets before the first one.
struct Typed {
    field: Field,
    text: String,
    before: Snapshot,
}

/// A button in a message.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Offer {
    /// Undoes what the message is about.
    Undo,
    /// Copies a code that CS2 takes, made from one that it no longer does.
    NewCs2Code(String),
    /// Shows what may hide the crosshair.
    Help,
}

struct Status {
    text: SharedString,
    problem: bool,
    offer: Option<Offer>,
    /// Takes the message away. Problems stay.
    _timer: Option<Task<()>>,
}

/// Where an element was last drawn.
type Area = Rc<Cell<Bounds<Pixels>>>;

struct Number {
    field: Field,
    /// The focused number is the one that arrow and number keys change.
    focus: FocusHandle,
    /// Where its slider is.
    track: Area,
}

/// A crosshair and what it looks like.
type Drawn = (Crosshair, Option<Look>);

pub struct Editor {
    config: Config,
    autostart: bool,
    /// Whether the crosshair is on the screen.
    visible: bool,
    seen: Seen,
    events: UnboundedSender<Event>,
    page: Page,
    /// The one that the properties and handles belong to.
    layer: Layer,
    pen: Pen,
    /// The frame of the drawing that is edited; [`Editor::frame`] says which there is.
    frame: usize,
    history: History,
    /// Holds the keyboard focus when no control does.
    focus: FocusHandle,
    numbers: Vec<Number>,
    /// What the pointer is on, on the canvas or in the properties.
    hovered: Option<Field>,
    typed: Option<Typed>,
    drag: Option<Drag>,
    /// Where the pointer is on the canvas, in crosshair pixels from the aim point.
    pointer: Option<(f32, f32)>,
    /// `None` fits the crosshair to the canvas.
    zoom: Option<i32>,
    /// How far the canvas is moved, in physical pixels.
    pan: (f32, f32),
    grid: bool,
    /// The fitting zoom, and the preset it was chosen for.
    fitted: (Option<usize>, i32),
    backdrop: Backdrop,
    hsv: Hsv,
    shade_area: Area,
    hue_area: Area,
    /// Each preset as last drawn, so only changed ones are drawn again.
    looks: Vec<Drawn>,
    /// What the gallery shows, in groups with a title.
    templates: Vec<(&'static str, Vec<Drawn>)>,
    /// The shapes to choose from.
    figures: Vec<(Figure, Look)>,
    preset_list: ScrollHandle,
    /// The properties on the right.
    inspector_list: ScrollHandle,
    recording: Option<HotkeySlot>,
    /// What is being chosen on the Settings page.
    picker: Option<Picker>,
    status: Option<Status>,
    name: Entity<InputState>,
    hex: Entity<InputState>,
    code: Entity<InputState>,
    _subscriptions: Vec<Subscription>,
}

impl Editor {
    fn new(
        config: Config,
        autostart: bool,
        visible: bool,
        events: UnboundedSender<Event>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut input = |placeholder: &'static str, cx: &mut Context<Self>| {
            cx.new(|cx| InputState::new(window, cx).placeholder(placeholder))
        };
        let name = input("Preset name", cx);
        let hex = input("#RRGGBB", cx);
        let code = input("Paste a RustAim, Valorant or CS2 code", cx);
        let subscriptions = vec![
            cx.subscribe_in(&name, window, Self::on_name_event),
            cx.subscribe_in(&hex, window, Self::on_hex_event),
            cx.subscribe_in(&code, window, |this, input, event, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    let code = input.read(cx).value();
                    this.import(&code, window, cx);
                }
            }),
            cx.observe_window_activation(window, |this, window, cx| {
                // Hotkeys are off while recording, and the player may be back in a game.
                if !window.is_window_active() {
                    this.record(None, cx);
                }
            }),
        ];
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        let numbers = Field::ALL
            .map(|field| Number {
                field,
                focus: cx.focus_handle().tab_index(0).tab_stop(true),
                track: Area::default(),
            })
            .into();
        let mut this = Self {
            config,
            autostart,
            visible,
            seen: Seen::default(),
            events,
            page: Page::Design,
            layer: Layer::Lines,
            pen: Pen::new(Crosshair::default().color),
            frame: 0,
            history: History::default(),
            focus,
            numbers,
            typed: None,
            drag: None,
            hovered: None,
            pointer: None,
            zoom: None,
            pan: (0.0, 0.0),
            grid: true,
            fitted: (None, 1),
            backdrop: Backdrop::Gray,
            hsv: Hsv {
                h: 0.0,
                s: 1.0,
                v: 1.0,
            },
            shade_area: Area::default(),
            hue_area: Area::default(),
            looks: Vec::new(),
            templates: templates::groups()
                .into_iter()
                .map(|(title, group)| (title, group.into_iter().map(drawn).collect()))
                .collect(),
            figures: Figure::ALL.into_iter().filter_map(figure_icon).collect(),
            preset_list: ScrollHandle::new(),
            inspector_list: ScrollHandle::new(),
            recording: None,
            picker: None,
            status: None,
            name,
            hex,
            code,
            _subscriptions: subscriptions,
        };
        // Otherwise the properties may be those of a layer the preset doesn't show.
        this.show_used_layer();
        this.sync_inputs(window, cx);
        this
    }

    fn on_name_event(
        &mut self,
        input: &Entity<InputState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Change => {
                let name = input.read(cx).value().to_string();
                self.edit(Kind::Name, cx, |crosshair| crosshair.name = name);
            }
            InputEvent::Blur => {
                if self.config.active_crosshair().name.trim().is_empty() {
                    let name = format!("Preset {}", self.config.active + 1);
                    self.edit(Kind::Name, cx, |crosshair| crosshair.name = name);
                }
                self.history.seal();
                self.sync_inputs(window, cx);
            }
            InputEvent::PressEnter { .. } => self.focus.focus(window, cx),
            InputEvent::Focus => self.history.seal(),
        }
    }

    fn on_hex_event(
        &mut self,
        input: &Entity<InputState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Change => {
                // Also arrives after `sync_inputs`, when the color is already right.
                if let Ok(color) = input.read(cx).value().parse()
                    && color != self.current_color()
                {
                    self.set_color(color, cx);
                }
                cx.notify();
            }
            InputEvent::Blur => {
                self.history.seal();
                self.sync_inputs(window, cx);
            }
            InputEvent::PressEnter { .. } => self.focus.focus(window, cx),
            InputEvent::Focus => self.history.seal(),
        }
    }

    /// Puts the active preset's values into the text inputs.
    fn sync_inputs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let crosshair = self.config.active_crosshair();
        for (input, text) in [
            (&self.name, crosshair.name.clone()),
            (&self.hex, color_text(self.current_color())),
        ] {
            input.update(cx, |input, cx| {
                if input.value() != text {
                    input.set_value(text, window, cx);
                }
            });
        }
        cx.notify();
    }

    fn replace_config(&mut self, config: &Config, window: &mut Window, cx: &mut Context<Self>) {
        if self.config == *config {
            return;
        }
        let before = Snapshot::of(&self.config);
        if before.differs(config) {
            self.history.record(before, Kind::Step);
        }
        let switched = self.config.active != config.active;
        self.config = config.clone();
        self.typed = None;
        if switched {
            self.show_used_layer();
        }
        self.sync_inputs(window, cx);
    }

    /// Changes the active preset.
    fn edit(&mut self, kind: Kind, cx: &mut Context<Self>, change: impl FnOnce(&mut Crosshair)) {
        self.edit_presets(kind, cx, |config| change(config.active_crosshair_mut()));
    }

    /// Every change to the presets goes through here, so that all of them can be undone.
    fn edit_presets(
        &mut self,
        kind: Kind,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut Config),
    ) {
        let before = Snapshot::of(&self.config);
        change(&mut self.config);
        self.config.sanitize();
        if Snapshot::of(&self.config) != before {
            self.history.record(before, kind);
            self.status = None;
            self.send(cx);
        }
    }

    /// Applies the edited config to the real overlay.
    fn send(&mut self, cx: &mut Context<Self>) {
        let event = Event::Edited(Box::new(self.config.clone()));
        let _ = self.events.unbounded_send(event);
        cx.notify();
    }

    fn say(&mut self, text: impl Into<SharedString>, cx: &mut Context<Self>) {
        let timer = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(MESSAGE_TIME).await;
            let _ = this.update(cx, |this, cx| {
                // Says which keys to press, so it is needed until they are.
                if this.recording.is_none() {
                    this.status = None;
                    cx.notify();
                }
            });
        });
        self.status = Some(Status {
            text: text.into(),
            problem: false,
            offer: None,
            _timer: Some(timer),
        });
        cx.notify();
    }

    /// Like [`Self::say`], with a button that undoes what was just done.
    fn say_undoable(&mut self, text: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.say(text, cx);
        if let Some(status) = &mut self.status {
            status.offer = Some(Offer::Undo);
        }
    }

    /// Like [`Self::say`], with a button, and there until it is dismissed.
    fn say_offering(
        &mut self,
        text: impl Into<SharedString>,
        offer: Offer,
        cx: &mut Context<Self>,
    ) {
        self.status = Some(Status {
            text: text.into(),
            problem: false,
            offer: Some(offer),
            _timer: None,
        });
        cx.notify();
    }

    fn take_offer(&mut self, offer: &Offer, window: &mut Window, cx: &mut Context<Self>) {
        match offer {
            Offer::Undo => self.undo(window, cx),
            Offer::NewCs2Code(code) => self.copy_new_cs2_code(code.clone(), cx),
            Offer::Help => {
                self.status = None;
                self.open_page(Page::Settings, window, cx);
            }
        }
    }

    fn open_page(&mut self, page: Page, window: &mut Window, cx: &mut Context<Self>) {
        if self.page != page {
            self.page = page;
            self.pick(None, cx);
            self.status = None;
            self.hovered = None;
            // What had the focus is gone.
            self.focus.focus(window, cx);
        }
        cx.notify();
    }

    fn select_layer(&mut self, layer: Layer, window: &mut Window, cx: &mut Context<Self>) {
        if self.page != Page::Design {
            self.open_page(Page::Design, window, cx);
        }
        if self.layer != layer {
            self.layer = layer;
            // Its properties come first.
            self.inspector_list.set_offset(Point::default());
            // An empty drawing has nothing to select.
            let empty = self.drawing().is_empty();
            self.pen.tool = if layer == Layer::Drawing && empty {
                Tool::Pencil
            } else {
                Tool::Select
            };
            self.history.seal();
            self.sync_inputs(window, cx);
        }
    }

    /// Selects a layer that shows something, if the selected one is hidden in this preset.
    fn show_used_layer(&mut self) {
        let crosshair = self.config.active_crosshair();
        if !self.layer.is_on(crosshair) {
            let mut layers = Layer::ALL.into_iter();
            let used = layers.find(|layer| layer.is_on(crosshair));
            self.layer = used.unwrap_or(self.layer);
        }
        self.pen.tool = Tool::Select;
        self.frame = 0;
        // The pen goes on in the drawing's own color, not in a green it may not have.
        if let Some(color) = most_used(crosshair.drawing.pixels().map(|(_, color)| color)) {
            self.pen.color = color;
        }
        self.preset_list.scroll_to_item(self.config.active);
    }

    fn paint(&self) -> Paint {
        self.paint_of(self.layer)
    }

    /// The outline has its own color. Other layers share one unless told otherwise.
    fn paint_of(&self, layer: Layer) -> Paint {
        let crosshair = self.config.active_crosshair();
        let own = |color: PartColor| match color.0 {
            Some(_) => Paint::Part(layer),
            None => Paint::Crosshair,
        };
        match layer {
            Layer::Outline => Paint::Outline,
            Layer::Drawing => Paint::Pen,
            Layer::Outer => own(crosshair.outer.color),
            Layer::Dot => own(crosshair.dot.color),
            Layer::Circle => own(crosshair.circle.color),
            Layer::Shape => own(crosshair.shape.color),
            Layer::Lines | Layer::Image => Paint::Crosshair,
        }
    }

    /// What the color field shows.
    fn current_color(&self) -> Color {
        match self.paint() {
            Paint::Pen => self.pen.color,
            paint => paint.get(self.config.active_crosshair()),
        }
    }

    fn duplicate_preset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut crosshair = self.config.active_crosshair().clone();
        crosshair.name.push_str(" copy");
        // A hotkey does one thing.
        crosshair.hotkey.clear();
        self.add_preset(crosshair, window, cx);
    }

    fn hover(&mut self, field: Option<Field>, cx: &mut Context<Self>) {
        if self.hovered != field {
            self.hovered = field;
            cx.notify();
        }
    }

    fn number_of(&self, field: Field) -> &Number {
        let mut numbers = self.numbers.iter();
        let number = numbers.find(|number| number.field == field);
        number.expect("every field has a number")
    }

    fn undo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let done = self.history.undo(&mut self.config);
        self.after_undo(done, "Nothing to undo.", window, cx);
    }

    fn redo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let done = self.history.redo(&mut self.config);
        self.after_undo(done, "Nothing to redo.", window, cx);
    }

    fn after_undo(
        &mut self,
        done: bool,
        otherwise: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.typed = None;
        if !done {
            self.say(otherwise, cx);
            return;
        }
        // The focused control may be a preset that is gone now.
        if self.selected(window).is_none() {
            self.focus.focus(window, cx);
        }
        self.status = None;
        self.send(cx);
        self.sync_inputs(window, cx);
    }

    fn selected(&self, window: &Window) -> Option<Field> {
        let mut numbers = self.numbers.iter();
        let focused = numbers.find(|number| number.focus.is_focused(window));
        focused.map(|number| number.field)
    }

    fn set_number(&mut self, field: Field, value: i32, cx: &mut Context<Self>) {
        self.edit(Kind::Number(field), cx, |crosshair| {
            field.adjust(crosshair, value);
        });
    }

    fn add_to_number(&mut self, field: Field, change: i32, cx: &mut Context<Self>) {
        self.typed = None;
        let value = field.get(self.config.active_crosshair());
        self.set_number(field, value.saturating_add(change), cx);
    }

    fn set_color(&mut self, color: Color, cx: &mut Context<Self>) {
        let paint = self.paint();
        let kind = match paint {
            Paint::Crosshair => Kind::Color,
            Paint::Outline => Kind::OutlineColor,
            Paint::Part(layer) => Kind::PartColor(layer),
            Paint::Pen => {
                self.pen.color = color;
                cx.notify();
                return;
            }
        };
        self.edit(kind, cx, |crosshair| paint.set(crosshair, color));
    }

    fn select_preset(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if index >= self.config.presets.len() {
            return;
        }
        self.config.active = index;
        self.show_used_layer();
        self.history.seal();
        self.typed = None;
        self.send(cx);
        self.sync_inputs(window, cx);
    }

    /// Adds `crosshair` after the last preset and selects it. Returns whether it fitted.
    fn add_preset(
        &mut self,
        crosshair: Crosshair,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.config.presets.len() >= MAX_PRESETS {
            self.say(
                format!("All {MAX_PRESETS} presets are used. Delete one first."),
                cx,
            );
            return false;
        }
        self.edit_presets(Kind::Step, cx, |config| {
            config.active = config.presets.len();
            config.presets.push(crosshair);
        });
        self.show_used_layer();
        self.sync_inputs(window, cx);
        true
    }

    fn delete_preset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.config.presets.len() == 1 {
            self.say("The last preset can't be deleted.", cx);
            return;
        }
        let name = self.config.active_crosshair().name.clone();
        self.edit_presets(Kind::Step, cx, |config| {
            config.remove_preset(config.active);
        });
        self.say_undoable(format!("Deleted {name}."), cx);
        self.sync_inputs(window, cx);
    }

    /// Back to the default crosshair, under the same name.
    fn reset_preset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.edit(Kind::Step, cx, |crosshair| {
            *crosshair = Crosshair {
                name: std::mem::take(&mut crosshair.name),
                ..Crosshair::default()
            };
        });
        self.say_undoable("Back to the default crosshair.", cx);
        self.sync_inputs(window, cx);
    }

    /// Moves a preset in the list. The active one stays active.
    fn move_preset(&mut self, from: usize, to: usize, cx: &mut Context<Self>) {
        let count = self.config.presets.len();
        if from >= count || to >= count {
            return;
        }
        self.edit_presets(Kind::Step, cx, |config| {
            config.move_preset(from, to);
        });
    }

    fn import(&mut self, code: &str, window: &mut Window, cx: &mut Context<Self>) {
        let height = self.screen_height();
        let own = share::is_code(code);
        let imported = if own {
            let crosshair = share::decode(code);
            crosshair.map(|crosshair| Imported {
                crosshair,
                note: None,
            })
        } else {
            import::import(code, height).map_err(Into::into)
        };
        let imported = match imported {
            Ok(imported) => imported,
            Err(error) => {
                self.say(format!("Not imported: {error}."), cx);
                return;
            }
        };
        let name = &imported.crosshair.name;
        let done = if own {
            format!("Imported {name}.")
        } else {
            format!("Imported a {name} code.")
        };
        if self.add_preset(imported.crosshair, window, cx) {
            self.open_page(Page::Design, window, cx);
            match import::renewed_cs2(code, height) {
                Some(new) => self.say_offering(
                    "Imported. CS2 itself no longer takes this old code. RustAim made you a new one.",
                    Offer::NewCs2Code(new),
                    cx,
                ),
                None => self.say(imported.note.map_or(done.into(), SharedString::from), cx),
            }
            self.code
                .update(cx, |input, cx| input.set_value("", window, cx));
        }
    }

    /// Of the monitor that the crosshair is on. Game codes depend on it.
    fn screen_height(&self) -> i32 {
        win32::screen(self.config.monitor).map_or(1080, |screen| screen.height())
    }

    /// Puts a new code on the clipboard for the old CS2 code in the text box, or for the one
    /// on the clipboard if the box is empty.
    fn renew_cs2_code(&mut self, cx: &mut Context<Self>) {
        let mut code = self.code.read(cx).value().to_string();
        if code.trim().is_empty() {
            let copied = cx.read_from_clipboard().and_then(|item| item.text());
            code = copied.unwrap_or_default();
        }
        if let Some(new) = import::renewed_cs2(&code, self.screen_height()) {
            self.copy_new_cs2_code(new, cx);
            return;
        }
        let said = match import::is_cs2_code(&code) {
            true => "This is a new code already. CS2 takes it as it is.",
            false => "Copy your old code first. It starts with CSGO- and has 34 characters.",
        };
        self.say(said, cx);
    }

    fn copy_new_cs2_code(&mut self, code: String, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(code));
        self.say(
            "Copied the new code. Paste it in CS2's crosshair settings with Import.",
            cx,
        );
    }

    /// Imports the clipboard if it holds a code or a picture. Returns whether it did.
    fn paste_crosshair(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(item) = cx.read_from_clipboard() else {
            return false;
        };
        if self.paste_picture(&item, window, cx) {
            return true;
        }
        // `0` alone is Valorant's default crosshair, but in a text box it is a number.
        let typed = self.is_typing_text(window, cx) && item.text().is_some_and(|t| t.trim() == "0");
        match item.text() {
            Some(text) if !typed && (share::is_code(&text) || import::is_code(&text)) => {
                self.import(&text, window, cx);
                true
            }
            _ => false,
        }
    }

    fn is_typing_text(&self, window: &Window, cx: &Context<Self>) -> bool {
        [&self.name, &self.hex, &self.code]
            .into_iter()
            .any(|input| input.read(cx).focus_handle(cx).is_focused(window))
    }

    fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        let modifiers = keystroke.modifiers;
        if let Some(slot) = self.recording {
            cx.stop_propagation();
            self.record_hotkey(slot, event, cx);
            return;
        }
        if keystroke.key == "escape" && self.page != Page::Design {
            self.open_page(Page::Design, window, cx);
            return;
        }
        // Text inputs handle their own keys.
        if self.is_typing_text(window, cx) {
            return;
        }
        if modifiers.control && !modifiers.alt {
            match keystroke.key.as_str() {
                "z" if modifiers.shift => self.redo(window, cx),
                "z" => self.undo(window, cx),
                "y" => self.redo(window, cx),
                "c" => self.copy_code(cx),
                "d" => self.duplicate_preset(window, cx),
                // Not Delete alone, which people press to remove what they selected.
                "delete" => self.delete_preset(window, cx),
                "v" => {
                    if !self.paste_crosshair(window, cx) {
                        self.say("The clipboard has no picture and no crosshair code.", cx);
                    }
                }
                key => {
                    if let Ok(number @ 1..=9) = key.parse() {
                        self.select_preset(number - 1, window, cx);
                    }
                }
            }
            return;
        }
        if let Some(field) = self.selected(window) {
            self.on_number_key(field, event, window, cx);
        } else if self.page == Page::Design {
            match keystroke.key.as_str() {
                "g" => {
                    self.grid ^= true;
                    cx.notify();
                }
                "f" => self.fit(cx),
                "," => self.step_frame(-1, cx),
                "." => self.step_frame(1, cx),
                "=" | "+" => self.change_zoom(1, None, window, cx),
                "-" => self.change_zoom(-1, None, window, cx),
                "escape" => self.set_tool(Tool::Select, window, cx),
                key => {
                    if let Some(tool) = Tool::from_key(key) {
                        self.set_tool(tool, window, cx);
                    }
                }
            }
        }
    }

    fn on_number_key(
        &mut self,
        field: Field,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let modifiers = event.keystroke.modifiers;
        let step = if modifiers.shift { 10 } else { 1 };
        let typed = self.typed_text(field).unwrap_or_default();
        match event.keystroke.key.as_str() {
            "up" | "right" => self.add_to_number(field, step, cx),
            "down" | "left" => self.add_to_number(field, -step, cx),
            "enter" => self.focus.focus(window, cx),
            "escape" => {
                let typed = self.typed.take();
                if typed.is_some_and(|typed| typed.before != Snapshot::of(&self.config)) {
                    self.undo(window, cx);
                }
                self.focus.focus(window, cx);
            }
            "backspace" => {
                let mut text = typed.to_string();
                text.pop();
                self.type_number(field, text, cx);
            }
            key if key.len() == 1 && !modifiers.alt => {
                let text = format!("{typed}{key}");
                self.type_number(field, text, cx);
            }
            _ => {}
        }
    }

    fn typed_text(&self, field: Field) -> Option<&str> {
        let typed = self.typed.as_ref().filter(|typed| typed.field == field);
        typed.map(|typed| typed.text.as_str())
    }

    /// Ignores text that can't become a number.
    fn type_number(&mut self, field: Field, text: String, cx: &mut Context<Self>) {
        let value = text.parse();
        let unfinished = text.is_empty() || text == "-";
        if text.len() > 6 || (value.is_err() && !unfinished) {
            return;
        }
        let before = match self.typed.take() {
            Some(typed) if typed.field == field => typed.before,
            _ => {
                self.history.seal();
                Snapshot::of(&self.config)
            }
        };
        if let Ok(value) = value {
            self.set_number(field, value, cx);
        }
        self.typed = Some(Typed {
            field,
            text,
            before,
        });
        cx.notify();
    }

    /// Starts or stops waiting for a new hotkey. The hotkeys are off meanwhile, so that
    /// pressing one records it.
    fn record(&mut self, slot: Option<HotkeySlot>, cx: &mut Context<Self>) {
        if self.recording == slot {
            return;
        }
        self.recording = slot;
        self.status = None;
        let suspend = Event::SuspendHotkeys(slot.is_some());
        let _ = self.events.unbounded_send(suspend);
        if slot.is_some() {
            self.say(
                "Press the new keys. Esc cancels, Backspace turns the hotkey off.",
                cx,
            );
        }
        cx.notify();
    }

    fn record_hotkey(&mut self, slot: HotkeySlot, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let text = match event.keystroke.key.as_str() {
            "escape" => {
                self.record(None, cx);
                return;
            }
            "backspace" => Ok(String::new()),
            _ => fields::hotkey_text(&event.keystroke),
        };
        let text = match text {
            Ok(text) => text,
            Err(problem) => {
                self.say(problem, cx);
                return;
            }
        };
        let taken = HotkeySlot::all(&self.config)
            .find(|other| *other != slot && !text.is_empty() && other.get(&self.config) == text);
        if let Some(other) = taken {
            let label = other.label(&self.config);
            let text = fields::shown(&text);
            self.say(format!("{text} is already used for \"{label}\"."), cx);
            return;
        }
        self.record(None, cx);
        slot.set(&mut self.config, text);
        self.send(cx);
    }

    fn on_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.drag.is_some() && event.pressed_button.is_none() {
            self.end_drag(cx);
        }
        match &mut self.drag {
            Some(Drag::Number {
                field,
                last_x,
                remainder,
            }) => {
                let distance = f32::from(event.position.x - *last_x);
                *last_x = event.position.x;
                let modifiers = event.modifiers;
                *remainder += distance / fields::pixels_per_step(modifiers.shift, modifiers.alt);
                let steps = remainder.trunc();
                *remainder -= steps;
                let field = *field;
                if steps != 0.0 {
                    self.add_to_number(field, steps as i32, cx);
                }
            }
            Some(Drag::Game {
                index,
                axis,
                last_x,
                remainder,
            }) => {
                let distance = f32::from(event.position.x - *last_x);
                *last_x = event.position.x;
                let modifiers = event.modifiers;
                *remainder += distance / fields::pixels_per_step(modifiers.shift, modifiers.alt);
                let steps = remainder.trunc();
                *remainder -= steps;
                let (index, axis) = (*index, *axis);
                if steps != 0.0 {
                    self.move_game(index, axis, steps as i32, cx);
                }
            }
            Some(Drag::Slider(field)) => {
                let field = *field;
                self.slide(field, event.position, cx);
            }
            Some(Drag::Pan { last }) => {
                let moved = event.position - *last;
                *last = event.position;
                self.pan_by(moved, window, cx);
            }
            Some(Drag::Handle { .. }) => self.pull_handle(event.position, window, cx),
            Some(Drag::Stroke { .. }) => {
                let place = self.pixel_at(event.position, window);
                self.stroke_to(place, event.modifiers.shift, cx);
            }
            Some(Drag::Move { from, start }) => {
                let (from, start) = (*from, start.clone());
                let to = self.pixel_at(event.position, window);
                self.set_drawing(start.moved((to.0 - from.0, to.1 - from.1)), cx);
            }
            Some(Drag::Shade | Drag::Hue) => self.pick_color(event.position, window, cx),
            None => {}
        }
    }

    fn end_drag(&mut self, cx: &mut Context<Self>) {
        if let Some(drag) = self.drag.take() {
            if matches!(drag, Drag::Handle { .. }) {
                self.hovered = None;
            }
            self.history.seal();
            cx.notify();
        }
    }

    /// Called when a number, slider or handle is pressed. A double-click resets its value.
    fn start_change(&mut self, field: Field, clicks: usize, cx: &mut Context<Self>) {
        self.history.seal();
        self.typed = None;
        if clicks == 2 {
            let value = field.get(&Crosshair::default());
            self.edit(Kind::Step, cx, |crosshair| field.set(crosshair, value));
        }
        cx.notify();
    }

    /// Takes the color at `position`, or at the closest edge if that is outside.
    fn pick_color(&mut self, position: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        let fraction = |area: &Area| {
            let area = area.get();
            let offset = position - area.origin;
            (
                (offset.x / area.size.width).clamp(0.0, 1.0),
                (offset.y / area.size.height).clamp(0.0, 1.0),
            )
        };
        if matches!(self.drag, Some(Drag::Hue)) {
            // The right end is red again, as is 0.
            self.hsv.h = fraction(&self.hue_area).0.min(0.999);
        } else {
            let (across, down) = fraction(&self.shade_area);
            (self.hsv.s, self.hsv.v) = (across, 1.0 - down);
        }
        let mut color = self.current_color();
        self.hsv.apply_to(&mut color);
        self.set_color(color, cx);
        self.sync_inputs(window, cx);
    }

    /// Draws the presets that changed since the last call.
    fn update_looks(&mut self, window: &mut Window) {
        let shown = self.shown_crosshair();
        let presets = &self.config.presets;
        let mut unused = Vec::new();
        if self.looks.len() > presets.len() {
            unused.extend(self.looks.drain(presets.len()..));
        }
        for (index, preset) in presets.iter().enumerate() {
            let preset = if index == self.config.active {
                &shown
            } else {
                preset
            };
            let old = self.looks.get_mut(index);
            if old.as_ref().is_some_and(|(drawn, _)| drawn == preset) {
                continue;
            }
            let new = drawn(preset.clone());
            match old {
                Some(old) => unused.push(std::mem::replace(old, new)),
                None => self.looks.push(new),
            }
        }
        for look in unused.into_iter().filter_map(|(_, look)| look) {
            look.discard(window);
        }
    }
}

impl Render for Editor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.update_looks(window);
        self.fit_zoom(window);
        self.hsv = Hsv::from_color(self.current_color(), self.hsv);
        if self.typed.as_ref().map(|typed| typed.field) != self.selected(window) {
            self.typed = None;
        }
        let view = cx.entity();
        // Window-wide, so a drag goes on outside the control it started in.
        let mouse_tracker = canvas(
            |_, _, _| (),
            move |_, _, window, _| {
                let moved = view.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, _, window, cx| {
                    moved.update(cx, |editor, cx| editor.on_mouse_move(event, window, cx));
                });
                window.on_mouse_event(move |_: &MouseUpEvent, _, _, cx| {
                    view.update(cx, |editor, cx| editor.end_drag(cx));
                });
            },
        )
        .absolute()
        .size_0();
        let page = match self.page {
            Page::Design => vec![self.canvas(window, cx), self.inspector(window, cx)],
            Page::Gallery => vec![self.gallery(cx)],
            Page::Settings => vec![self.settings_page(cx)],
        };
        div()
            .relative()
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(theme::PANEL))
            .text_color(rgb(theme::TEXT))
            .font_family(theme::SANS)
            .text_size(px(13.))
            .capture_key_down(cx.listener(Self::on_key))
            .capture_any_mouse_down(cx.listener(|this, _, _, cx| this.record(None, cx)))
            .capture_action(cx.listener(|this, _: &Paste, window, cx| {
                if this.paste_crosshair(window, cx) {
                    cx.stop_propagation();
                }
            }))
            .on_drop(cx.listener(|this, paths: &ExternalPaths, window, cx| {
                let new = this.page != Page::Design;
                this.add_picture_file(paths.paths().to_vec(), new, window, cx);
            }))
            .child(mouse_tracker)
            .child(self.top_bar(cx))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(self.left_panel(cx))
                    .children(page),
            )
            .children(self.toast(cx))
    }
}

/// The color that comes most often, if any comes at all.
fn most_used(colors: impl Iterator<Item = Color>) -> Option<Color> {
    let mut counts: Vec<(Color, usize)> = Vec::new();
    for color in colors {
        match counts.iter_mut().find(|(other, _)| *other == color) {
            Some((_, count)) => *count += 1,
            None => counts.push((color, 1)),
        }
    }
    let most = counts.into_iter().max_by_key(|(_, count)| *count);
    most.map(|(color, _)| color)
}

fn drawn(crosshair: Crosshair) -> Drawn {
    let look = Look::new(&crosshair);
    (crosshair, look)
}

/// A small picture of a shape, in white.
fn figure_icon(figure: Figure) -> Option<(Figure, Look)> {
    let mut crosshair = templates::blank("");
    crosshair.color = Color {
        r: 255,
        g: 255,
        b: 255,
        a: 255,
    };
    crosshair.outline.enabled = false;
    crosshair.shape.enabled = true;
    crosshair.shape.figure = figure;
    crosshair.shape.size = 10;
    Some((figure, Look::new(&crosshair)?))
}

/// 1 for up, -1 for down, 0 for neither.
fn scroll_direction(event: &ScrollEvent) -> i32 {
    let (x, y) = match event.delta {
        ScrollDelta::Lines(lines) => (lines.x, lines.y),
        ScrollDelta::Pixels(pixels) => (pixels.x.into(), pixels.y.into()),
    };
    // A wheel can scroll sideways while Shift is held.
    let amount: f32 = if y == 0.0 { x } else { y };
    if amount == 0.0 {
        0
    } else {
        amount.signum() as i32
    }
}

/// The shortest form that means the same color.
fn color_text(color: Color) -> String {
    let Color { r, g, b, a } = color;
    if a == 255 {
        format!("#{r:02X}{g:02X}{b:02X}")
    } else {
        format!("#{r:02X}{g:02X}{b:02X}{a:02X}")
    }
}

fn raw_hwnd(window: &Window) -> Result<HWND> {
    let handle = HasWindowHandle::window_handle(window)
        .map_err(|error| anyhow::anyhow!("no window handle: {error}"))?;
    match handle.as_raw() {
        RawWindowHandle::Win32(handle) => Ok(HWND(handle.hwnd.get() as *mut _)),
        other => bail!("unexpected window handle {other:?}"),
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Modifiers, MouseButton, TestAppContext, VisualTestContext};

    use super::*;
    use crate::{
        config::{AimAction, Game, MotionKind, PresetChoice},
        doctor,
    };

    const CODE: &str = "0;P;c;5;h;0;0l;4;0o;2;0a;1;0f;0;1b;0";

    fn open(cx: &mut TestAppContext) -> (Entity<Editor>, &mut VisualTestContext) {
        cx.update(theme::init);
        let (events, _) = futures::channel::mpsc::unbounded();
        cx.add_window_view(|window, cx| {
            Editor::new(Config::default(), false, true, events, window, cx)
        })
    }

    fn status(editor: &Editor) -> &str {
        editor.status.as_ref().map_or("", |status| &status.text)
    }

    fn focus_number(field: Field, editor: &Entity<Editor>, cx: &mut VisualTestContext) {
        editor.update_in(cx, |editor, window, cx| {
            editor.number_of(field).focus.focus(window, cx);
        });
    }

    fn length(editor: &Entity<Editor>, cx: &mut VisualTestContext) -> i32 {
        editor.read_with(cx, |editor, _| {
            editor.config.active_crosshair().lines.length
        })
    }

    fn paste(text: &str, cx: &mut VisualTestContext) {
        cx.write_to_clipboard(ClipboardItem::new_string(text.into()));
        cx.simulate_keystrokes("ctrl-v");
    }

    #[gpui::test]
    fn pasting_a_code_anywhere_imports_it(cx: &mut TestAppContext) {
        let (editor, cx) = open(cx);
        let presets = editor.read_with(cx, |editor, _| editor.config.presets.len());
        paste(CODE, cx);
        let name = editor.read_with(cx, |editor, _| editor.name.clone());
        name.update_in(cx, |name, window, cx| name.focus(window, cx));
        paste(CODE, cx);
        editor.read_with(cx, |editor, cx| {
            assert_eq!(editor.config.presets.len(), presets + 2);
            assert_eq!(editor.config.active_crosshair().name, "Valorant");
            assert_eq!(editor.name.read(cx).value(), "Valorant");
        });
    }

    #[gpui::test]
    fn old_cs2_codes_get_a_new_one(cx: &mut TestAppContext) {
        const OLD: &str = "CSGO-LibdP-VCVEd-ESayK-rSivi-2UBtG";
        let copied = |cx: &mut VisualTestContext| {
            let copied = cx.read_from_clipboard().and_then(|item| item.text());
            copied.unwrap_or_default()
        };
        let (editor, cx) = open(cx);
        paste(OLD, cx);
        let offer = editor.read_with(cx, |editor, _| {
            assert_eq!(editor.config.active_crosshair().name, "CS2");
            assert!(status(editor).contains("no longer takes"));
            editor
                .status
                .as_ref()
                .and_then(|status| status.offer.clone())
        });
        let offer = offer.expect("a new code is offered");
        editor.update_in(cx, |editor, window, cx| {
            editor.take_offer(&offer, window, cx);
        });
        let new = copied(cx);
        assert_eq!(offer, Offer::NewCs2Code(new.clone()));
        // The new one needs no fixing.
        editor.update(cx, |editor, cx| editor.renew_cs2_code(cx));
        editor.read_with(cx, |editor, _| assert!(status(editor).contains("already")));
        assert_eq!(copied(cx), new);

        cx.write_to_clipboard(ClipboardItem::new_string(OLD.into()));
        editor.update(cx, |editor, cx| editor.renew_cs2_code(cx));
        assert_eq!(copied(cx), new);
        cx.write_to_clipboard(ClipboardItem::new_string("hello".into()));
        editor.update(cx, |editor, cx| editor.renew_cs2_code(cx));
        assert_eq!(copied(cx), "hello");
    }

    #[gpui::test]
    fn pasting_other_text_goes_into_the_focused_input(cx: &mut TestAppContext) {
        let (editor, cx) = open(cx);
        let name = editor.read_with(cx, |editor, _| editor.name.clone());
        name.update_in(cx, |name, window, cx| {
            name.set_value("", window, cx);
            name.focus(window, cx);
        });
        paste("My preset", cx);
        paste("0", cx);
        editor.read_with(cx, |editor, _| {
            assert_eq!(editor.config.active_crosshair().name, "My preset0");
            assert_eq!(editor.config.presets.len(), Config::default().presets.len());
        });
    }

    #[gpui::test]
    fn one_preset_too_many_is_refused(cx: &mut TestAppContext) {
        let (editor, cx) = open(cx);
        for _ in 0..MAX_PRESETS {
            paste(CODE, cx);
        }
        editor.read_with(cx, |editor, _| {
            assert_eq!(editor.config.presets.len(), MAX_PRESETS);
            assert!(status(editor).contains("All 100 presets"));
        });
    }

    #[gpui::test]
    fn deleted_presets_come_back(cx: &mut TestAppContext) {
        let (editor, cx) = open(cx);
        for _ in 0..4 {
            editor.update_in(cx, |editor, window, cx| editor.delete_preset(window, cx));
        }
        editor.read_with(cx, |editor, _| {
            assert_eq!(editor.config.presets.len(), 1);
            assert!(status(editor).contains("last preset"));
        });
        cx.simulate_keystrokes("ctrl-z ctrl-z ctrl-z ctrl-z");
        editor.read_with(cx, |editor, _| {
            assert_eq!(editor.config, Config::default());
            assert!(status(editor).contains("Nothing to undo"));
        });
        cx.simulate_keystrokes("ctrl-y");
        editor.read_with(cx, |editor, _| {
            assert_eq!(editor.config.presets.len(), 3);
        });
    }

    #[test]
    fn the_pen_takes_the_most_used_color() {
        let [red, blue] = [(255, 0), (0, 255)].map(|(r, b)| Color { r, g: 0, b, a: 255 });
        assert_eq!(
            most_used([red, blue, blue, red, blue].into_iter()),
            Some(blue)
        );
        assert_eq!(most_used(std::iter::empty()), None);
    }

    #[gpui::test]
    fn delete_alone_keeps_the_preset(cx: &mut TestAppContext) {
        let (editor, cx) = open(cx);
        let count = Config::default().presets.len();
        cx.simulate_keystrokes("delete");
        editor.read_with(cx, |editor, _| {
            assert_eq!(editor.config.presets.len(), count);
        });
        cx.simulate_keystrokes("ctrl-delete");
        editor.read_with(cx, |editor, _| {
            assert_eq!(editor.config.presets.len(), count - 1);
        });
    }

    #[gpui::test]
    fn the_editor_opens_on_a_layer_that_shows(cx: &mut TestAppContext) {
        cx.update(theme::init);
        let mut config = Config::default();
        let mut presets = config.presets.iter();
        let without_lines = presets.position(|preset| !Layer::Lines.is_on(preset));
        config.active = without_lines.expect("a default preset has no lines");
        let (events, _) = futures::channel::mpsc::unbounded();
        let (editor, cx) =
            cx.add_window_view(|window, cx| Editor::new(config, false, true, events, window, cx));
        editor.read_with(cx, |editor, _| {
            assert!(editor.layer.is_on(editor.config.active_crosshair()));
        });
    }

    #[gpui::test]
    fn numbers_can_be_typed_and_cancelled(cx: &mut TestAppContext) {
        let (editor, cx) = open(cx);
        focus_number(Field::Length, &editor, cx);
        cx.simulate_keystrokes("2 5");
        assert_eq!(length(&editor, cx), 25);
        cx.simulate_keystrokes("backspace 7 x enter");
        assert_eq!(length(&editor, cx), 27);
        focus_number(Field::Length, &editor, cx);
        cx.simulate_keystrokes("4 4 escape");
        assert_eq!(length(&editor, cx), 27);
        focus_number(Field::Length, &editor, cx);
        cx.simulate_keystrokes("up shift-up escape");
        assert_eq!(length(&editor, cx), 38);
    }

    #[gpui::test]
    fn tab_reaches_the_numbers(cx: &mut TestAppContext) {
        let (editor, cx) = open(cx);
        editor.update(cx, |editor, cx| {
            editor.edit(Kind::Step, cx, |crosshair| {
                crosshair.dot.enabled = true;
                crosshair.circle.enabled = true;
                crosshair.image.file = "some.png".into();
                crosshair.motion.kind = MotionKind::Pulse;
                crosshair.spread.enabled = true;
                crosshair.animation.frames = vec![Drawing::default()];
            });
        });
        let mut reached = Vec::new();
        for layer in Layer::ALL {
            editor.update(cx, |editor, cx| {
                editor.layer = layer;
                cx.notify();
            });
            for _ in 0..120 {
                cx.update(|window, cx| window.focus_next(cx));
                cx.run_until_parked();
                reached.extend(editor.update_in(cx, |editor, window, _| editor.selected(window)));
            }
        }
        for field in Field::ALL {
            assert!(reached.contains(&field), "{field:?}");
        }
    }

    #[gpui::test]
    fn copied_codes_can_be_pasted(cx: &mut TestAppContext) {
        let (editor, cx) = open(cx);
        let change = |crosshair: &mut Crosshair| {
            crosshair.name = "Mine".into();
            crosshair.lines.gap = 9;
        };
        editor.update(cx, |editor, cx| editor.edit(Kind::Step, cx, change));
        cx.simulate_keystrokes("ctrl-c ctrl-v");
        editor.read_with(cx, |editor, _| {
            let [first, .., last] = editor.config.presets.as_slice() else {
                panic!("no presets");
            };
            assert_eq!(first, last);
            assert_eq!(status(editor), "Imported Mine.");
        });
        paste("RustAim:nonsense", cx);
        editor.read_with(cx, |editor, _| {
            assert!(status(editor).contains("Not imported: the code is damaged"));
        });
    }

    #[gpui::test]
    fn what_hides_the_crosshair_can_be_fixed(cx: &mut TestAppContext) {
        let (editor, cx) = open(cx);
        editor.update_in(cx, |editor, window, cx| {
            editor.config.only_in_games = true;
            editor.config.hide_with_pointer = true;
            editor.config.aiming.action = AimAction::Show;
            editor.add_game("a.exe".into(), "A".into(), cx);
            let seen = Seen {
                program: Some("b.exe".into()),
                fullscreen: Some("b.exe".into()),
            };
            editor.set_seen(seen.clone(), cx);
            assert!(status(editor).starts_with("b.exe may be in exclusive fullscreen"));
            editor.take_offer(&Offer::Help, window, cx);
            assert_eq!((editor.page, status(editor)), (Page::Settings, ""));
            // Told once.
            editor.set_seen(seen, cx);
            assert_eq!(status(editor), "");

            let found =
                |editor: &Editor| doctor::reasons(&editor.config, true, false, &editor.seen, &[]);
            let reasons = found(editor);
            assert_eq!(reasons.len(), 4);
            for reason in reasons {
                editor.fix(&reason, window, cx);
            }
            assert_eq!(found(editor), []);
            assert_eq!(editor.config.games[1].name, "b");
        });
        // Every row can be drawn.
        editor.update_in(cx, |editor, _, cx| {
            editor.visible = false;
            editor.config.monitor = crate::monitor::Monitor::FollowForeground;
            cx.notify();
        });
        cx.run_until_parked();
    }

    #[gpui::test]
    fn games_come_back_with_their_presets(cx: &mut TestAppContext) {
        let (editor, cx) = open(cx);
        editor.update_in(cx, |editor, window, cx| {
            editor.open_page(Page::Settings, window, cx);
            editor.add_game("a.exe".into(), "A".into(), cx);
            editor.edit_presets(Kind::Step, cx, |config| {
                config.games[0].preset = PresetChoice(Some(2));
            });
            editor.select_preset(2, window, cx);
            editor.delete_preset(window, cx);
            assert_eq!(editor.config.games[0].preset, PresetChoice(None));
            editor.undo(window, cx);
            assert_eq!(editor.config.games[0].preset, PresetChoice(Some(2)));
            editor.undo(window, cx);
            editor.undo(window, cx);
            assert_eq!(editor.config.games, Vec::<Game>::new());
        });
    }

    #[gpui::test]
    fn a_game_can_move_the_crosshair(cx: &mut TestAppContext) {
        let (editor, cx) = open(cx);
        editor.update_in(cx, |editor, window, cx| {
            editor.open_page(Page::Settings, window, cx);
            editor.add_game("a.exe".into(), "A".into(), cx);
            editor.pick(Some(Picker::Position(0)), cx);
        });
        let place = |editor: &Entity<Editor>, cx: &mut VisualTestContext| {
            editor.read_with(cx, |editor, _| {
                let game = &editor.config.games[0];
                (game.offset_x, game.offset_y)
            })
        };
        editor.update(cx, |editor, cx| {
            editor.move_game(0, Axis::X, 30, cx);
            editor.move_game(0, Axis::X, 1, cx);
            editor.history.seal();
            editor.move_game(0, Axis::Y, -20_000, cx);
        });
        assert_eq!(place(&editor, cx), (31, -10_000));
        cx.simulate_keystrokes("ctrl-z");
        assert_eq!(place(&editor, cx), (31, 0));
        cx.simulate_keystrokes("ctrl-z");
        assert_eq!(place(&editor, cx), (0, 0));
        // Gone with its game, while its panel is open.
        cx.simulate_keystrokes("ctrl-z");
        editor.read_with(cx, |editor, _| assert!(editor.config.games.is_empty()));
    }

    #[gpui::test]
    fn pulling_a_handle_changes_its_number(cx: &mut TestAppContext) {
        let (editor, cx) = open(cx);
        let before = length(&editor, cx);
        let (from, to) = editor.update_in(cx, |editor, window, _| {
            let mut crosshair = editor.config.active_crosshair().clone();
            let from = editor.handle_place(Handle::Length, &crosshair, window);
            crosshair.lines.length += 6;
            (
                from,
                editor.handle_place(Handle::Length, &crosshair, window),
            )
        });
        cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::default());
        cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::default());
        cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::default());
        assert_eq!(length(&editor, cx), before + 6);
        cx.simulate_keystrokes("ctrl-z");
        assert_eq!(length(&editor, cx), before);
    }

    /// Where a crosshair pixel is in the window.
    fn on_canvas(
        editor: &Entity<Editor>,
        place: Place,
        cx: &mut VisualTestContext,
    ) -> Point<Pixels> {
        editor.update_in(cx, |editor, window, _| editor.pixel_middle(place, window))
    }

    fn draw_line(editor: &Entity<Editor>, from: Place, to: Place, cx: &mut VisualTestContext) {
        let (from, to) = (on_canvas(editor, from, cx), on_canvas(editor, to, cx));
        cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::default());
        cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::default());
        cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::default());
    }

    fn drawn_pixels(editor: &Entity<Editor>, cx: &mut VisualTestContext) -> usize {
        editor.read_with(cx, |editor, _| {
            editor.config.active_crosshair().drawing.pixels().count()
        })
    }

    #[gpui::test]
    fn drawing_moving_and_undoing(cx: &mut TestAppContext) {
        let (editor, cx) = open(cx);
        cx.simulate_keystrokes("p");
        draw_line(&editor, (2, 3), (8, 3), cx);
        assert_eq!(drawn_pixels(&editor, cx), 7);
        cx.simulate_keystrokes("r");
        draw_line(&editor, (-5, -5), (-2, -2), cx);
        assert_eq!(drawn_pixels(&editor, cx), 19);
        cx.simulate_keystrokes("b");
        draw_line(&editor, (-3, -3), (-3, -3), cx);
        assert_eq!(drawn_pixels(&editor, cx), 23);
        cx.simulate_keystrokes("e");
        draw_line(&editor, (2, 3), (4, 3), cx);
        assert_eq!(drawn_pixels(&editor, cx), 20);
        cx.simulate_keystrokes("v");
        draw_line(&editor, (-5, -5), (-6, -4), cx);
        editor.read_with(cx, |editor, _| {
            let drawing = &editor.config.active_crosshair().drawing;
            assert!(drawing.enabled && drawing.get((-6, -4)).is_some());
            assert!(drawing.get((-5, -5)).is_none());
        });
        cx.simulate_keystrokes("ctrl-z ctrl-z ctrl-z ctrl-z");
        assert_eq!(drawn_pixels(&editor, cx), 7);
        cx.simulate_keystrokes("ctrl-z");
        editor.read_with(cx, |editor, _| assert_eq!(editor.config, Config::default()));
    }

    #[gpui::test]
    fn every_frame_is_drawn_by_itself(cx: &mut TestAppContext) {
        let (editor, cx) = open(cx);
        let counts = |editor: &Entity<Editor>, cx: &mut VisualTestContext| {
            editor.read_with(cx, |editor, _| {
                let frames = editor.config.active_crosshair().frames();
                let counts = frames.iter().map(|frame| frame.pixels().count());
                (editor.frame(), counts.collect::<Vec<_>>())
            })
        };
        cx.simulate_keystrokes("p");
        draw_line(&editor, (2, 3), (8, 3), cx);
        editor.update(cx, |editor, cx| editor.add_frame(cx));
        draw_line(&editor, (2, 5), (4, 5), cx);
        assert_eq!(counts(&editor, cx), (1, vec![7, 10]));
        cx.simulate_keystrokes(",");
        draw_line(&editor, (0, 0), (0, 0), cx);
        assert_eq!(counts(&editor, cx), (0, vec![8, 10]));
        // Round and round.
        cx.simulate_keystrokes(", .");
        assert_eq!(counts(&editor, cx).0, 0);
        editor.read_with(cx, |editor, _| {
            let look = &editor.looks[editor.config.active].0;
            assert_eq!(look.drawing.pixels().count(), 8);
        });
        editor.update(cx, |editor, cx| {
            editor.delete_frame(cx);
            assert!(!crate::motion::moves(editor.config.active_crosshair()));
        });
        assert_eq!(counts(&editor, cx), (0, vec![10]));
        cx.simulate_keystrokes("ctrl-z ctrl-z ctrl-z ctrl-z");
        assert_eq!(counts(&editor, cx), (0, vec![7]));
    }

    #[gpui::test]
    fn pixels_look_like_the_layers_they_replace(cx: &mut TestAppContext) {
        let (editor, cx) = open(cx);
        let picture = |editor: &Editor| {
            let look = Look::new(editor.config.active_crosshair()).unwrap();
            look.bitmap
        };
        editor.update_in(cx, |editor, window, cx| {
            let before = picture(editor);
            editor.turn_into_pixels(window, cx);
            assert_eq!(picture(editor), before);
            assert!(!editor.config.active_crosshair().lines.any());
        });
    }

    #[gpui::test]
    fn pictures_can_be_pasted(cx: &mut TestAppContext) {
        crate::images::tests::use_test_folder();
        let (editor, cx) = open(cx);
        let bytes = crate::images::tests::png(32, 16);
        let picture = gpui::Image::from_bytes(gpui::ImageFormat::Png, bytes);
        cx.write_to_clipboard(ClipboardItem::new_image(&picture));
        cx.simulate_keystrokes("ctrl-v");
        editor.read_with(cx, |editor, _| {
            let image = &editor.config.active_crosshair().image;
            assert!(image.enabled && image.size == 32, "{}", status(editor));
            assert_eq!(editor.layer, Layer::Image);
        });
    }

    #[gpui::test]
    fn films_become_frames_of_a_drawing(cx: &mut TestAppContext) {
        crate::images::tests::use_test_folder();
        let (editor, cx) = open(cx);
        let red = [255, 0, 0, 255];
        let blue = [0, 0, 255, 255];
        let film = crate::film::tests::gif((20, 20), &[(red, 100), (blue, 100)]);
        let picture = gpui::Image::from_bytes(gpui::ImageFormat::Gif, film);
        cx.write_to_clipboard(ClipboardItem::new_image(&picture));
        cx.simulate_keystrokes("ctrl-v");
        editor.update_in(cx, |editor, window, cx| {
            assert!(status(editor).contains("It plays"), "{}", status(editor));
            editor.edit(Kind::Step, cx, |crosshair| {
                crosshair.outline.enabled = false;
                crosshair.lines = crate::templates::blank("").lines;
            });
            assert!(crate::motion::moves(editor.config.active_crosshair()));
            editor.turn_into_pixels(window, cx);
            let crosshair = editor.config.active_crosshair();
            assert_eq!(
                (crosshair.frame_count(), crosshair.animation.speed),
                (2, 10)
            );
            let colors = [0, 1].map(|frame| {
                let Color { r, g, b, .. } = crosshair.frame(frame).get((3, 3)).unwrap();
                [r, g, b]
            });
            assert_eq!(colors, [[255, 0, 0], [0, 0, 255]]);
        });
    }

    #[gpui::test]
    fn a_layer_can_have_its_own_color(cx: &mut TestAppContext) {
        let (editor, cx) = open(cx);
        editor.update_in(cx, |editor, window, cx| {
            let red = "#FF0000".parse().unwrap();
            editor.edit(Kind::Step, cx, |crosshair| {
                crosshair.dot.color = PartColor(Some(Crosshair::default().color));
            });
            editor.select_layer(Layer::Dot, window, cx);
            editor.set_color(red, cx);
            let crosshair = editor.config.active_crosshair();
            assert_eq!(crosshair.dot.color, PartColor(Some(red)));
            assert_eq!(crosshair.color, Crosshair::default().color);
        });
    }

    #[gpui::test]
    fn a_slider_covers_its_range(cx: &mut TestAppContext) {
        let (editor, cx) = open(cx);
        let track = editor.read_with(cx, |editor, _| editor.number_of(Field::Length).track.get());
        let (left, right) = (track.origin, track.top_right());
        cx.simulate_mouse_down(left, MouseButton::Left, Modifiers::default());
        assert_eq!(length(&editor, cx), 0);
        cx.simulate_mouse_move(right, MouseButton::Left, Modifiers::default());
        assert_eq!(length(&editor, cx), 50);
        cx.simulate_mouse_up(right, MouseButton::Left, Modifiers::default());
    }

    #[gpui::test]
    fn moving_presets_keeps_the_active_one(cx: &mut TestAppContext) {
        let (editor, cx) = open(cx);
        for (active, from, to) in (0..64).map(|n| (n / 16, n / 4 % 4, n % 4)) {
            editor.update_in(cx, |editor, window, cx| {
                editor.select_preset(active, window, cx);
                let name = editor.config.active_crosshair().name.clone();
                let moved = editor.config.presets[from].name.clone();
                editor.move_preset(from, to, cx);
                assert_eq!(editor.config.active_crosshair().name, name);
                assert_eq!(editor.config.presets[to].name, moved);
            });
        }
    }

    #[gpui::test]
    fn the_outline_color_can_be_typed(cx: &mut TestAppContext) {
        let (editor, cx) = open(cx);
        editor.update_in(cx, |editor, window, cx| {
            editor.layer = Layer::Outline;
            editor.hex.clone().update(cx, |hex, cx| {
                hex.set_value("", window, cx);
                hex.focus(window, cx);
            });
        });
        cx.simulate_input("#102030");
        editor.read_with(cx, |editor, _| {
            let crosshair = editor.config.active_crosshair();
            assert_eq!(color_text(crosshair.outline.color), "#102030");
            assert_eq!(crosshair.color, Crosshair::default().color);
        });
    }

    #[gpui::test]
    fn a_hotkey_cannot_be_used_twice(cx: &mut TestAppContext) {
        let (editor, cx) = open(cx);
        editor.update(cx, |editor, cx| editor.record(Some(HotkeySlot::Next), cx));
        cx.simulate_keystrokes("ctrl-alt-f9");
        editor.read_with(cx, |editor, _| {
            assert!(status(editor).contains("Show or hide"));
            assert_eq!(editor.recording, Some(HotkeySlot::Next));
        });
        cx.simulate_keystrokes("f7");
        editor.read_with(cx, |editor, _| {
            assert_eq!(editor.config.hotkeys.next_preset, "F7");
            assert_eq!(editor.recording, None);
        });
    }

    #[gpui::test]
    fn presets_get_their_own_hotkeys(cx: &mut TestAppContext) {
        let (editor, cx) = open(cx);
        editor.update(cx, |editor, cx| {
            editor.record(Some(HotkeySlot::Preset(1)), cx)
        });
        cx.simulate_keystrokes("ctrl-alt-right");
        editor.read_with(cx, |editor, _| {
            assert!(status(editor).contains("Next preset"));
        });
        cx.simulate_keystrokes("ctrl-alt-2");
        editor.update(cx, |editor, cx| {
            assert_eq!(editor.config.presets[1].hotkey, "Ctrl+Alt+2");
            assert_eq!(editor.recording, None);
            editor.record(Some(HotkeySlot::Preset(2)), cx);
        });
        cx.simulate_keystrokes("ctrl-alt-2");
        editor.read_with(cx, |editor, _| {
            assert!(
                status(editor).contains("Switch to T-style"),
                "{}",
                status(editor)
            );
            assert_eq!(editor.config.presets[2].hotkey, "");
        });
    }

    #[gpui::test]
    fn duplicates_leave_the_hotkey(cx: &mut TestAppContext) {
        let (editor, cx) = open(cx);
        editor.update_in(cx, |editor, window, cx| {
            editor.config.presets[0].hotkey = "Ctrl+Alt+1".into();
            editor.duplicate_preset(window, cx);
            let copy = editor.config.active_crosshair();
            assert!(copy.name.ends_with(" copy"));
            assert_eq!(copy.hotkey, "");
        });
    }

    #[gpui::test]
    fn game_codes_can_be_copied(cx: &mut TestAppContext) {
        let (editor, cx) = open(cx);
        for game in [
            rustaim_gamecodes::Game::Valorant,
            rustaim_gamecodes::Game::Cs2,
        ] {
            editor.update(cx, |editor, cx| editor.copy_game_code(game, cx));
            let copied = cx.read_from_clipboard().and_then(|item| item.text());
            let copied = copied.unwrap_or_default();
            assert!(import::is_code(&copied), "{copied}");
            editor.read_with(cx, |editor, _| {
                assert!(status(editor).starts_with("Copied"))
            });
        }
        editor.update(cx, |editor, cx| {
            editor.edit(Kind::Step, cx, |crosshair| crosshair.circle.enabled = true);
            editor.copy_game_code(rustaim_gamecodes::Game::Cs2, cx);
        });
        editor.read_with(cx, |editor, _| {
            assert_eq!(
                status(editor),
                "Copied without the circle, which CS2 can't show."
            );
        });
    }
}
