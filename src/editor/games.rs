//! The parts of the Settings page that choose between presets: for a game, and while aiming.

use std::path::PathBuf;

use gpui::{
    AnyElement, Context, Div, PathPromptOptions, SharedString, Stateful, Window, canvas, div, fill,
    prelude::*, px, rgb,
};

use super::{
    Editor,
    history::Kind,
    preview,
    settings::{section, setting},
    theme,
    widgets::{button, caption, control, hint, icon, icon_button, segment, segments, switch},
};
use crate::{
    app::Event,
    config::{AimAction, AimButton, Config, Game, PresetChoice},
    programs::{self, Program},
};

/// The list that is open on the Settings page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Picker {
    /// Programs to add.
    Program(Vec<Program>),
    Preset(Slot),
    /// Moving the crosshair in the game at this index.
    Position(usize),
}

/// What a preset is chosen for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Game(usize),
    Aiming,
}

impl Slot {
    fn get(self, config: &mut Config) -> Option<&mut PresetChoice> {
        match self {
            Self::Game(index) => config.games.get_mut(index).map(|game| &mut game.preset),
            Self::Aiming => Some(&mut config.aiming.preset),
        }
    }
}

impl Editor {
    /// Opens a list on the Settings page, or closes the open one. The crosshair on the screen
    /// is the one of the game being moved.
    pub(super) fn pick(&mut self, picker: Option<Picker>, cx: &mut Context<Self>) {
        let moved = |picker: &Option<Picker>| match picker {
            Some(Picker::Position(index)) => Some(*index),
            _ => None,
        };
        let game = moved(&picker);
        if game != moved(&self.picker) {
            let _ = self.events.unbounded_send(Event::PreviewGame(game));
        }
        self.picker = picker;
        cx.notify();
    }

    pub(super) fn games(&self, cx: &mut Context<Self>) -> Div {
        let games = &self.config.games;
        let adding = matches!(self.picker, Some(Picker::Program(_)));
        let add = button("add-game", if adding { "Cancel" } else { "Add a game" }).on_click(
            cx.listener(move |this, _, _, cx| {
                this.pick((!adding).then(|| Picker::Program(programs::open())), cx);
            }),
        );
        let only = switch("only-in-games", self.config.only_in_games).on_click(cx.listener(
            |this, _, _, cx| {
                this.config.only_in_games ^= true;
                this.send(cx);
            },
        ));
        let rows: Vec<_> = (0..games.len()).map(|index| self.game(index, cx)).collect();
        section("Games")
            .child(setting(
                "A crosshair for each game",
                "RustAim switches when the game comes to the front. Other programs use the \
                 active preset.",
                add,
            ))
            .children(self.programs(cx))
            .children(rows)
            .children((!games.is_empty()).then(|| {
                setting(
                    "Only in these games",
                    "Hides the crosshair everywhere else.",
                    only,
                )
            }))
    }

    fn game(&self, index: usize, cx: &mut Context<Self>) -> Div {
        let game = &self.config.games[index];
        let slot = Slot::Game(index);
        let aims = self.config.aiming.action != AimAction::Nothing;
        let aiming = aims.then(|| {
            segment(("game-aiming", index), "Aiming", game.aiming)
                .flex_none()
                .tooltip(hint("Whether \"While aiming\" counts in this game"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.edit_presets(Kind::Step, cx, |config| {
                        config.games[index].aiming ^= true;
                    });
                }))
        });
        let remove = div().id(("remove-game", index)).child(
            icon_button("remove", icon::DELETE, "Remove from the list", true)
                .on_click(cx.listener(move |this, _, _, cx| this.remove_game(index, cx))),
        );
        let name = if game.name.is_empty() {
            game.exe.clone()
        } else {
            game.name.clone()
        };
        let row = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(div().truncate().child(name))
                    .child(caption(game.exe.clone()).truncate()),
            )
            .children(aiming)
            .child(self.position_button(index, cx))
            .child(self.choice(slot, game.preset, cx))
            .child(remove);
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(row)
            .children(self.presets_for(slot, game.preset, cx))
            .children(self.position_panel(index, cx))
    }

    pub(super) fn aiming(&self, cx: &mut Context<Self>) -> Div {
        let aiming = &self.config.aiming;
        let actions = [
            (AimAction::Nothing, "Do nothing"),
            (AimAction::Hide, "Hide"),
            (AimAction::Show, "Show only then"),
            (AimAction::Switch, "Switch"),
        ]
        .map(|(action, label)| {
            let chosen = aiming.action == action;
            segment(("aim-action", action as usize), label, chosen)
                .flex_auto()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.edit_presets(Kind::Step, cx, |config| config.aiming.action = action);
                }))
        });
        let buttons = [
            (AimButton::Right, "Right"),
            (AimButton::Middle, "Middle"),
            (AimButton::Back, "Back"),
            (AimButton::Forward, "Forward"),
        ]
        .map(|(choice, label)| {
            let chosen = aiming.button == choice;
            segment(("aim-button", choice as usize), label, chosen).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.edit_presets(Kind::Step, cx, |config| config.aiming.button = choice);
                },
            ))
        });
        let toggle = switch("aim-toggle", aiming.toggle).on_click(cx.listener(|this, _, _, cx| {
            this.edit_presets(Kind::Step, cx, |config| config.aiming.toggle ^= true);
        }));
        let section = section("While aiming").child(setting(
            "Crosshair",
            "Hide it, show it only while you aim, or switch to another preset. Uses a little \
             CPU whenever the mouse moves.",
            segments().children(actions),
        ));
        if aiming.action == AimAction::Nothing {
            return section;
        }
        let switches = aiming.action == AimAction::Switch;
        section
            .children(switches.then(|| {
                setting(
                    "Preset",
                    "The one to show while you aim.",
                    self.choice(Slot::Aiming, aiming.preset, cx),
                )
            }))
            .children(self.presets_for(Slot::Aiming, aiming.preset, cx))
            .child(setting(
                "Mouse button",
                "Back and Forward are the ones on the side.",
                segments().children(buttons),
            ))
            .child(setting(
                "Press to aim, press again to stop",
                "For games in which you don't hold the button.",
                toggle,
            ))
    }

    /// The preset chosen for `slot`. A click opens the list.
    fn choice(&self, slot: Slot, choice: PresetChoice, cx: &mut Context<Self>) -> Stateful<Div> {
        let open = self.picker == Some(Picker::Preset(slot));
        let id = match slot {
            Slot::Game(index) => ("game-preset", index),
            Slot::Aiming => ("aim-preset", 0),
        };
        let (picture, name) = self.preset_label(choice);
        button(id, "")
            .w(px(170.))
            .justify_start()
            .gap(px(6.))
            .px(px(4.))
            .when(open, |button| button.border_color(rgb(theme::ACCENT)))
            .child(picture)
            .child(div().flex_1().min_w_0().truncate().child(name))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.pick((!open).then_some(Picker::Preset(slot)), cx);
            }))
    }

    /// All presets to choose from, if the list of `slot` is open.
    fn presets_for(
        &self,
        slot: Slot,
        chosen: PresetChoice,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if self.picker != Some(Picker::Preset(slot)) {
            return None;
        }
        let presets = (0..self.config.presets.len()).map(Some);
        let cells = [None].into_iter().chain(presets).enumerate();
        let cells = cells.map(|(place, index)| {
            let choice = PresetChoice(index);
            let (picture, name) = self.preset_label(choice);
            control(("choose-preset", place))
                .w(px(165.))
                .gap(px(6.))
                .p(px(3.))
                .rounded(px(4.))
                .when(choice == chosen, |cell| cell.bg(rgb(theme::HOVER)))
                .hover(|style| style.bg(rgb(theme::RAISED)))
                .child(picture)
                .child(div().flex_1().min_w_0().truncate().child(name))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.pick(None, cx);
                    this.edit_presets(Kind::Step, cx, |config| {
                        if let Some(preset) = slot.get(config) {
                            *preset = choice;
                        }
                    });
                    cx.notify();
                }))
        });
        let cells: Vec<_> = cells.collect();
        Some(
            well("presets-to-choose")
                .flex_wrap()
                .children(cells)
                .into_any_element(),
        )
    }

    /// A small picture and the name.
    pub(super) fn preset_label(&self, choice: PresetChoice) -> (Div, SharedString) {
        let index = choice.0.unwrap_or(self.config.active);
        let drawn = self.looks.get(index);
        let look = drawn.and_then(|(_, look)| look.clone());
        let backdrop = self.backdrop;
        let picture = canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                window.paint_quad(fill(bounds, rgb(backdrop.color())).corner_radii(px(3.)));
                preview::paint_whole(look.as_ref(), 1., bounds, window);
            },
        );
        let name = match choice.0 {
            Some(index) => {
                let preset = self.config.presets.get(index);
                preset.map(|preset| preset.name.clone()).unwrap_or_default()
            }
            None => "Active preset".into(),
        };
        let picture = div()
            .flex_shrink_0()
            .size(px(22.))
            .child(picture.size_full());
        (picture, name.into())
    }

    /// The open programs, if one is being added.
    fn programs(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let Some(Picker::Program(open)) = &self.picker else {
            return None;
        };
        let is_new = |program: &&Program| {
            let exe = program.exe.to_lowercase();
            let mut games = self.config.games.iter();
            !games.any(|game| game.exe.to_lowercase() == exe)
        };
        let rows = open
            .iter()
            .filter(is_new)
            .enumerate()
            .map(|(place, program)| {
                let program = program.clone();
                control(("program", place))
                    .flex_shrink_0()
                    .gap(px(10.))
                    .h(px(30.))
                    .px(px(8.))
                    .rounded(px(4.))
                    .hover(|style| style.bg(rgb(theme::RAISED)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .child(program.title.clone()),
                    )
                    .child(caption(program.exe.clone()))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.add_game(program.exe.clone(), program.title.clone(), cx);
                    }))
            });
        let rows: Vec<_> = rows.collect();
        let file = button("game-file", "Choose a file")
            .on_click(cx.listener(|this, _, window, cx| this.choose_game_file(window, cx)));
        let about = setting(
            "Open programs",
            "Is the game missing? Start it and add it then, or choose its .exe file.",
            file,
        );
        Some(
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(about)
                .child(well("programs").flex_col().children(rows))
                .into_any_element(),
        )
    }

    /// Adds a game and opens the list of presets for it.
    pub(super) fn add_game(&mut self, exe: String, title: String, cx: &mut Context<Self>) {
        let name = title.chars().take(60).collect();
        let slot = Slot::Game(self.config.games.len());
        self.edit_presets(Kind::Step, cx, |config| {
            config.games.push(Game {
                exe,
                name,
                ..Game::default()
            });
        });
        self.pick(Some(Picker::Preset(slot)), cx);
    }

    fn remove_game(&mut self, index: usize, cx: &mut Context<Self>) {
        self.pick(None, cx);
        let game = &self.config.games[index];
        let name = if game.name.is_empty() {
            &game.exe
        } else {
            &game.name
        };
        let said = format!("Removed {name}.");
        self.edit_presets(Kind::Step, cx, |config| {
            config.games.remove(index);
        });
        self.say_undoable(said, cx);
    }

    fn choose_game_file(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let chosen = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Add game".into()),
        });
        cx.spawn_in(window, async move |this, cx| {
            let chosen = chosen.await;
            let _ = this.update(cx, |this, cx| match chosen {
                Ok(Ok(Some(paths))) => this.add_game_file(paths, cx),
                Ok(Err(error)) => this.say(format!("Can't open the file dialog: {error}"), cx),
                _ => {}
            });
        })
        .detach();
    }

    fn add_game_file(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        let Some(path) = paths.into_iter().next() else {
            return;
        };
        let text = |part: Option<&std::ffi::OsStr>| {
            part.unwrap_or_default().to_string_lossy().into_owned()
        };
        if !text(path.extension()).eq_ignore_ascii_case("exe") {
            self.say("That isn't a program. Choose the game's .exe file.", cx);
            return;
        }
        self.add_game(text(path.file_name()), text(path.file_stem()), cx);
    }
}

/// A list that scrolls by itself.
fn well(id: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .gap(px(2.))
        .max_h(px(230.))
        .overflow_y_scroll()
        .p(px(6.))
        .rounded(px(6.))
        .bg(rgb(theme::WELL))
}
