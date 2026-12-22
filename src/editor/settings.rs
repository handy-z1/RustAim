//! The Settings page: everything that isn't part of one crosshair.

use gpui::{
    AnyElement, ClipboardItem, Context, Div, ElementId, SharedString, Stateful, div, prelude::*,
    px, rgb,
};

use super::{
    Editor,
    fields::{self, HotkeySlot},
    theme,
    widgets::{button, caption, segment, segments, switch},
};
use crate::{app::Event, config::PresetChoice, monitor::Monitor, stream, win32};

impl Editor {
    pub(super) fn settings_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let autostart =
            switch("autostart", self.autostart).on_click(cx.listener(|this, _, _, _| {
                let _ = this.events.unbounded_send(Event::ToggleAutostart);
            }));
        let open_file = button("config", "Open file").on_click(cx.listener(|this, _, _, _| {
            let _ = this.events.unbounded_send(Event::OpenConfig);
        }));
        let hotkeys = HotkeySlot::GENERAL.map(|slot| {
            let (title, about) = match slot {
                HotkeySlot::Toggle => (
                    "Show or hide",
                    "Works everywhere, also while a game is in front.",
                ),
                HotkeySlot::Next => (
                    "Next preset",
                    "Switches to the next crosshair in the list on the left.",
                ),
                _ => ("Previous preset", "Switches to the one above."),
            };
            setting(title, about, self.hotkey(slot, cx))
        });
        let sections = [
            self.help(cx),
            section("Hotkeys")
                .children(hotkeys)
                .child(self.preset_hotkeys(cx)),
            self.pointer(cx),
            self.games(cx),
            self.aiming(cx),
            section("On your screen").child(setting(
                "Monitor",
                "Active window follows the game you click into.",
                self.monitors(cx),
            )),
            self.streaming(cx),
            section("RustAim")
                .child(setting(
                    "Start with Windows",
                    "Starts in the tray with your last crosshair.",
                    autostart,
                ))
                .child(setting(
                    "Config file",
                    "Everything is in one text file you can back up, share or edit.",
                    open_file,
                )),
        ];
        div()
            .id("settings-page")
            .bg(rgb(theme::PANEL))
            .flex_1()
            .h_full()
            .overflow_y_scroll()
            .px(px(32.))
            .py(px(16.))
            .child(
                div()
                    .max_w(px(680.))
                    .flex()
                    .flex_col()
                    .gap(px(18.))
                    .children(sections)
                    .child(caption(concat!(
                        "Version ",
                        env!("CARGO_PKG_VERSION"),
                        ". Free and open source. No account, no telemetry."
                    ))),
            )
            .into_any_element()
    }

    /// One hotkey for each preset, which goes straight to it.
    fn preset_hotkeys(&self, cx: &mut Context<Self>) -> Div {
        let rows: Vec<_> = (0..self.config.presets.len())
            .map(|index| {
                let slot = HotkeySlot::Preset(index);
                let name = self.config.presets[index].name.clone();
                let (picture, _) = self.preset_label(PresetChoice(Some(index)));
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(picture)
                    .child(div().flex_1().min_w_0().truncate().child(name))
                    .child(self.hotkey(slot, cx))
            })
            .collect();
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(setting(
                "Switch to a preset",
                "Goes straight to one crosshair. In a game with its own preset, that game \
                 keeps the new one.",
                div(),
            ))
            .children(rows)
    }

    /// Hiding the crosshair in menus, where the game shows the mouse pointer.
    fn pointer(&self, cx: &mut Context<Self>) -> Div {
        let on = self.config.hide_with_pointer;
        let flip = switch("hide-with-pointer", on).on_click(cx.listener(|this, _, _, cx| {
            this.config.hide_with_pointer ^= true;
            this.send(cx);
        }));
        section("In menus").child(setting(
            "Hide while the mouse pointer shows",
            "Games show the pointer in their menus, maps and inventory, and hide it while you \
             play. Works in most games; some draw a pointer of their own.",
            flip,
        ))
    }

    /// The picture that viewers of a stream see.
    fn streaming(&self, cx: &mut Context<Self>) -> Div {
        let on = self.config.stream_picture;
        let flip = switch("stream-picture", on).on_click(cx.listener(|this, _, _, cx| {
            this.config.stream_picture ^= true;
            this.send(cx);
        }));
        let copy =
            button("copy-stream-path", "Copy path").on_click(cx.listener(|this, _, _, cx| {
                let path = stream::file().display().to_string();
                cx.write_to_clipboard(ClipboardItem::new_string(path));
                this.say(
                    "Copied. In OBS, add an Image source and paste it as the file.",
                    cx,
                );
            }));
        section("Streaming")
            .child(setting(
                "Crosshair for OBS",
                "OBS captures your game without RustAim. This keeps a picture of the crosshair \
                 up to date for your viewers. They don't see it move.",
                flip,
            ))
            .children(on.then(|| {
                setting(
                    "The picture",
                    "Add it in OBS as an Image source over your game, and choose Transform, Fit \
                     to screen. It is as big as your monitor and changes within two seconds.",
                    copy,
                )
            }))
    }

    fn hotkey(&self, slot: HotkeySlot, cx: &mut Context<Self>) -> Stateful<Div> {
        let recording = self.recording == Some(slot);
        let text = match slot.get(&self.config) {
            _ if recording => "Press keys",
            "" => "None",
            text => &fields::shown(text),
        };
        let id = match slot {
            HotkeySlot::Toggle => ElementId::from("hotkey-toggle"),
            HotkeySlot::Next => "hotkey-next".into(),
            HotkeySlot::Previous => "hotkey-previous".into(),
            HotkeySlot::Preset(index) => ("hotkey-preset", index).into(),
        };
        button(id, text.to_string())
            .min_w(px(150.))
            .when(recording, |button| button.border_color(rgb(theme::ACCENT)))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.focus.focus(window, cx);
                this.record(Some(slot), cx);
            }))
    }

    fn monitors(&self, cx: &mut Context<Self>) -> Div {
        let count = win32::screens().len() as u32;
        // One monitor needs no numbers, unless the config names one that is unplugged.
        let chosen = match self.config.monitor {
            Monitor::Number(number) => number,
            _ => 0,
        };
        let numbers = if count > 1 { count.max(chosen) } else { chosen };
        let choices = [
            (Monitor::Primary, "Primary".to_string()),
            (Monitor::FollowForeground, "Active window".to_string()),
        ]
        .into_iter()
        .chain((1..=numbers).map(|number| (Monitor::Number(number), number.to_string())))
        .enumerate()
        .map(|(index, (monitor, label))| {
            let chosen = self.config.monitor == monitor;
            segment(("monitor", index), label, chosen).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.config.monitor = monitor;
                    this.send(cx);
                },
            ))
        });
        segments().children(choices.collect::<Vec<_>>())
    }
}

pub fn section(title: &'static str) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(9.))
        .child(div().text_size(px(17.)).child(title))
}

/// One setting: what it is and does on the left, its control on the right.
pub fn setting(
    title: impl Into<SharedString>,
    about: impl Into<SharedString>,
    control: impl IntoElement,
) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(24.))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(title.into())
                .child(caption(about)),
        )
        .child(div().flex_shrink_0().child(control))
}
