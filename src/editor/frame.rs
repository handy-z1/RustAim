//! What surrounds every page: the top bar and the messages.

use gpui::{
    AnyElement, Context, Div, Stateful, Window, WindowControlArea, div, point, prelude::*, px, rgb,
};

use super::{
    BAR, Editor, LEFT, MAX_PRESETS, Offer, Page, RIGHT, theme,
    widgets::{button, control, hint, icon, icon_button, switch, text_input},
};
use crate::app::Event;

impl Editor {
    pub(super) fn top_bar(&self, cx: &mut Context<Self>) -> Div {
        let window_button = |id: &'static str, icon: &'static str, area| {
            div()
                .id(id)
                .window_control_area(area)
                .w(px(44.))
                .h_full()
                .flex()
                .items_center()
                .justify_center()
                .font_family(theme::ICONS)
                .text_size(px(10.))
                .text_color(rgb(theme::DIM))
                .hover(|style| style.bg(rgb(theme::RAISED)).text_color(rgb(theme::TEXT)))
                .child(icon)
        };
        let drag_area = || {
            div()
                .window_control_area(WindowControlArea::Drag)
                .h_full()
                .flex()
                .items_center()
        };
        let label = if self.visible {
            "Crosshair on"
        } else {
            "Crosshair hidden"
        };
        let show_or_hide = cx.listener(|this, _: &gpui::ClickEvent, _, _| {
            let _ = this.events.unbounded_send(Event::ToggleVisible);
        });
        let settings = icon_button("settings", icon::SETTINGS, "Settings", true)
            .when(self.page == Page::Settings, |button| {
                button.bg(rgb(theme::RAISED)).text_color(rgb(theme::TEXT))
            })
            .on_click(cx.listener(|this, _, window, cx| {
                let page = if this.page == Page::Settings {
                    Page::Design
                } else {
                    Page::Settings
                };
                this.open_page(page, window, cx);
            }));
        div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .h(px(BAR))
            .bg(rgb(theme::DEEP))
            .border_b_1()
            .border_color(rgb(theme::RAISED))
            .child(
                drag_area()
                    .w(px(LEFT))
                    .px(px(14.))
                    .text_size(px(15.))
                    .child("RustAim"),
            )
            .children(match self.page {
                Page::Design => self.preset_tools(cx),
                Page::Gallery => self.page_title("New preset", cx),
                Page::Settings => self.page_title("Settings", cx),
            })
            .child(drag_area().flex_1())
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .mr(px(10.))
                    .text_color(rgb(if self.visible {
                        theme::TEXT
                    } else {
                        theme::DIM
                    }))
                    .child(label)
                    .child(
                        switch("visible", self.visible)
                            .tooltip(hint("Show or hide the crosshair on your screen"))
                            .on_click(show_or_hide),
                    ),
            )
            .child(settings)
            .child(div().w(px(10.)))
            .child(
                window_button("minimize", icon::MINIMIZE, WindowControlArea::Min)
                    .on_click(|_, window, _| window.minimize_window()),
            )
            // Windows maximizes by itself; a click handler would undo it at once.
            .child(window_button(
                "maximize",
                icon::MAXIMIZE,
                WindowControlArea::Max,
            ))
            .child(
                window_button("close", icon::CLOSE, WindowControlArea::Close)
                    .tooltip(hint("Close. RustAim keeps running in the tray."))
                    .on_click(|_, window, _| window.remove_window()),
            )
    }

    fn page_title(&self, title: &'static str, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let back = icon_button("back", icon::BACK, "Back (Esc)", true)
            .on_click(cx.listener(|this, _, window, cx| this.open_page(Page::Design, window, cx)));
        vec![
            back.into_any_element(),
            div()
                .ml(px(8.))
                .text_size(px(16.))
                .child(title)
                .into_any_element(),
        ]
    }

    fn preset_tools(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        // Gives way first when the window is narrow.
        let name = div()
            .w(px(190.))
            .min_w(px(110.))
            .flex_shrink(1.)
            .mr(px(8.))
            .text_size(px(16.))
            .child(text_input(&self.name, true));
        let history = [
            icon_button("undo", icon::UNDO, "Undo (Ctrl+Z)", self.history.can_undo())
                .on_click(cx.listener(|this, _, window, cx| this.undo(window, cx))),
            icon_button("redo", icon::REDO, "Redo (Ctrl+Y)", self.history.can_redo())
                .on_click(cx.listener(|this, _, window, cx| this.redo(window, cx))),
        ];
        let count = self.config.presets.len();
        let preset = [
            icon_button(
                "duplicate",
                icon::COPY,
                "Duplicate this preset (Ctrl+D)",
                count < MAX_PRESETS,
            )
            .on_click(cx.listener(|this, _, window, cx| this.duplicate_preset(window, cx))),
            icon_button(
                "delete",
                icon::DELETE,
                "Delete this preset (Ctrl+Del)",
                count > 1,
            )
            .on_click(cx.listener(|this, _, window, cx| this.delete_preset(window, cx))),
        ];
        // In words, and away from Undo and Redo, whose arrows its symbol would look like.
        let reset = word_button("reset", "Reset")
            .tooltip(hint("Start this preset over from the default crosshair"))
            .on_click(cx.listener(|this, _, window, cx| this.reset_preset(window, cx)));
        let share = word_button("share", "Share")
            .tooltip(hint(
                "Copy it as a code, for a game, or save it as a picture",
            ))
            .on_click(cx.listener(|this, _, window, cx| this.show_sharing(window, cx)));
        let mut tools = vec![name.into_any_element()];
        tools.extend(history.map(IntoElement::into_any_element));
        tools.push(div().w(px(10.)).into_any_element());
        tools.extend(preset.map(IntoElement::into_any_element));
        tools.push(reset.into_any_element());
        tools.push(share.into_any_element());
        tools
    }

    /// Scrolls the properties down to the ways to share the crosshair, which come last.
    fn show_sharing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_page(Page::Design, window, cx);
        // The panel stops at its end.
        self.inspector_list.set_offset(point(px(0.), px(-100_000.)));
        cx.notify();
    }

    /// The latest message, over the page.
    pub(super) fn toast(&self, cx: &mut Context<Self>) -> Option<Div> {
        let status = self.status.as_ref()?;
        let color = if status.problem {
            theme::ERROR
        } else {
            theme::TEXT
        };
        let offer = status.offer.clone().map(|offer| {
            let label = match offer {
                Offer::Undo => "Undo",
                Offer::NewCs2Code(_) => "Copy new code",
                Offer::Help => "What to do",
            };
            button("toast-offer", label)
                .flex_shrink_0()
                .h(px(26.))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.take_offer(&offer, window, cx);
                }))
        });
        let close = icon_button("toast-close", icon::CLOSE, "Dismiss", true)
            .size(px(26.))
            .text_size(px(10.))
            .on_click(cx.listener(|this, _, _, cx| {
                this.status = None;
                cx.notify();
            }));
        let message = div()
            .occlude()
            .flex()
            .items_center()
            .gap(px(8.))
            .max_w(px(560.))
            .pl(px(14.))
            .pr(px(6.))
            .py(px(6.))
            .rounded(px(8.))
            .bg(rgb(theme::DEEP))
            .shadow_lg()
            .child(
                div()
                    .min_w_0()
                    .text_color(rgb(color))
                    .child(status.text.clone()),
            )
            .children(offer)
            .child(close);
        // Over the canvas, below its ruler.
        let (top, right) = match self.page {
            Page::Design => (38., RIGHT),
            _ => (14., 0.),
        };
        Some(
            div()
                .absolute()
                .top(px(BAR + top))
                .left(px(LEFT))
                .right(px(right))
                .flex()
                .justify_center()
                .child(message),
        )
    }
}

/// A button in words, as quiet as the symbols next to it.
fn word_button(id: &'static str, label: &'static str) -> Stateful<Div> {
    control(id)
        .h(px(32.))
        .px(px(10.))
        .rounded(px(6.))
        .text_color(rgb(theme::DIM))
        .hover(|style| style.bg(rgb(theme::RAISED)).text_color(rgb(theme::TEXT)))
        .child(label)
}
