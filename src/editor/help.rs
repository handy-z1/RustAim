//! "Can't see the crosshair?" on the Settings page: what may hide it, and a button that helps.

use gpui::{Context, Div, SharedString, Window, prelude::*};

use super::{
    Editor, Offer, Page,
    fields::{self, HotkeySlot},
    history::Kind,
    settings::{section, setting},
    widgets::button,
};
use crate::{
    app::Event,
    config::AimAction,
    doctor::{self, Reason, Seen},
    monitor::Monitor,
    win32,
};

const BORDERLESS: &str = "In the game's video settings, set the display mode to borderless or \
                          windowed fullscreen. RustAim can't draw over exclusive fullscreen, \
                          because it never hooks into games.";

impl Editor {
    /// Takes over what the app noticed, and says so if a game may cover the crosshair.
    pub(super) fn set_seen(&mut self, seen: Seen, cx: &mut Context<Self>) {
        let new = seen.fullscreen != self.seen.fullscreen;
        self.seen = seen;
        let problem = self.status.as_ref().is_some_and(|status| status.problem);
        if let Some(exe) = self.seen.fullscreen.as_ref().filter(|_| new && !problem) {
            self.say_offering(
                format!("{exe} may be in exclusive fullscreen, which hides the crosshair."),
                Offer::Help,
                cx,
            );
        }
        cx.notify();
    }

    pub(super) fn help(&self, cx: &mut Context<Self>) -> Div {
        let looks = self.looks.get(self.config.active);
        let empty = looks.is_some_and(|(_, look)| look.is_none());
        let screens = win32::screens();
        let reasons = doctor::reasons(&self.config, self.visible, empty, &self.seen, &screens);
        let tip = !reasons
            .iter()
            .any(|reason| matches!(reason, Reason::Fullscreen(_)));
        let rows = reasons.into_iter().enumerate().map(|(place, reason)| {
            let (title, about, fix) = self.explain(&reason);
            let fix = button(("fix", place), fix)
                .on_click(cx.listener(move |this, _, window, cx| this.fix(&reason, window, cx)));
            setting(title, about, fix)
        });
        let rows: Vec<_> = rows.collect();
        let nothing = rows.is_empty();
        section("Can't see the crosshair?")
            .children(rows)
            .children(tip.then(|| {
                let title = if nothing {
                    "Nothing here hides it. If a game covers it:"
                } else {
                    "If a game covers it:"
                };
                setting(title, BORDERLESS, gpui::div())
            }))
    }

    /// What a reason is called, what to know about it, and what its button says.
    fn explain(&self, reason: &Reason) -> (SharedString, SharedString, &'static str) {
        match reason {
            Reason::Off => {
                let about = match HotkeySlot::Toggle.get(&self.config) {
                    "" => "The switch at the top turns it on, too.".into(),
                    hotkey => format!("{} turns it on and off.", fields::shown(hotkey)),
                };
                ("It is turned off".into(), about.into(), "Turn on")
            }
            Reason::Fullscreen(exe) => (
                format!("{exe} may be in exclusive fullscreen").into(),
                BORDERLESS.into(),
                "It isn't that",
            ),
            Reason::NotListed(exe) => (
                format!("{exe} isn't on your list of games").into(),
                "\"Only in these games\" hides the crosshair everywhere else.".into(),
                "Add it",
            ),
            Reason::Empty => (
                "The preset is empty".into(),
                format!(
                    "Every layer of {} is hidden or see-through.",
                    self.config.active_crosshair().name
                )
                .into(),
                "Edit it",
            ),
            Reason::Outside => (
                "It is moved off the screen".into(),
                "The preset's position is farther out than your monitor is big.".into(),
                "Center it",
            ),
            Reason::OnlyAiming => (
                "It only shows while you aim".into(),
                "Set below, under While aiming.".into(),
                "Always show",
            ),
            Reason::Pointer => (
                "It hides while the mouse pointer shows".into(),
                "Some games never hide the pointer, and then the crosshair stays away.".into(),
                "Turn off",
            ),
            Reason::OtherMonitor => (
                "It stays on one monitor".into(),
                "If your game is on another, let the crosshair follow it.".into(),
                "Follow the game",
            ),
        }
    }

    pub(super) fn fix(&mut self, reason: &Reason, window: &mut Window, cx: &mut Context<Self>) {
        match reason {
            Reason::Off => {
                let _ = self.events.unbounded_send(Event::ToggleVisible);
            }
            Reason::Fullscreen(_) => {
                self.seen.fullscreen = None;
                self.status = None;
                let _ = self.events.unbounded_send(Event::NotFullscreen);
            }
            Reason::NotListed(exe) => {
                let name = exe.strip_suffix(".exe").unwrap_or(exe).to_string();
                self.add_game(exe.clone(), name, cx);
            }
            Reason::Empty => self.open_page(Page::Design, window, cx),
            Reason::Outside => self.edit(Kind::Step, cx, |crosshair| {
                (crosshair.offset_x, crosshair.offset_y) = (0, 0);
            }),
            Reason::OnlyAiming => self.edit_presets(Kind::Step, cx, |config| {
                config.aiming.action = AimAction::Nothing;
            }),
            Reason::Pointer => {
                self.config.hide_with_pointer = false;
                self.send(cx);
            }
            Reason::OtherMonitor => {
                self.config.monitor = Monitor::FollowForeground;
                self.send(cx);
            }
        }
        cx.notify();
    }
}
