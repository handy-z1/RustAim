//! Small building blocks shared by the editor's pages. They hold no state.

use gpui::{
    AnyView, App, ClickEvent, Context, Div, ElementId, Entity, Render, SharedString, Stateful,
    Window, div, prelude::*, px, rgb,
};
use gpui_base::input::{Input, InputState};

use super::theme;

pub mod icon {
    pub const ADD: &str = "\u{E710}";
    /// The drawing tools.
    pub const POINTER: &str = "\u{E8B0}";
    pub const PENCIL: &str = "\u{E70F}";
    pub const ERASER: &str = "\u{E75C}";
    pub const SQUARE: &str = "\u{E739}";
    pub const CIRCLE: &str = "\u{EA3A}";
    pub const PICKER: &str = "\u{EF3C}";
    pub const PICTURE: &str = "\u{E8B9}";

    pub const BACK: &str = "\u{E72B}";
    pub const CLOSE: &str = "\u{E8BB}";
    pub const COPY: &str = "\u{E8C8}";
    pub const DELETE: &str = "\u{E74D}";
    pub const HIDDEN: &str = "\u{ED1A}";
    pub const MAXIMIZE: &str = "\u{E922}";
    pub const MINIMIZE: &str = "\u{E921}";
    pub const MINUS: &str = "\u{E738}";
    pub const REDO: &str = "\u{E7A6}";
    pub const RESET: &str = "\u{E777}";
    pub const SHOWN: &str = "\u{E7B3}";
    pub const SETTINGS: &str = "\u{E713}";
    pub const UNDO: &str = "\u{E7A7}";
}

pub fn caption(text: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(12.))
        .text_color(rgb(theme::DIM))
        .child(text.into())
}

/// The title of a part of a panel. What it is about can go on the right.
pub fn heading(title: &'static str) -> Div {
    div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_between()
        .h(px(34.))
        .px(px(12.))
        .child(title)
}

/// Anything that can be clicked: reachable with Tab, pressed with Space or Enter.
pub fn control(id: impl Into<ElementId>) -> Stateful<Div> {
    div()
        .id(id)
        .tab_index(0)
        .flex()
        .items_center()
        .cursor_pointer()
        .border_1()
        .border_color(gpui::transparent_black())
        .focus_visible(|style| style.border_color(rgb(theme::TEXT)))
}

pub fn button(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Stateful<Div> {
    control(id)
        .justify_center()
        .h(px(30.))
        .px(px(12.))
        .rounded(px(6.))
        .bg(rgb(theme::RAISED))
        .hover(|style| style.bg(rgb(theme::HOVER)))
        .child(label.into())
}

/// A symbol with its meaning in a tooltip. Faded when there is nothing for it to do.
pub fn icon_button(
    id: &'static str,
    icon: &'static str,
    about: &'static str,
    useful: bool,
) -> Stateful<Div> {
    control(id)
        .justify_center()
        .size(px(32.))
        .rounded(px(6.))
        .font_family(theme::ICONS)
        .text_size(px(14.))
        .text_color(rgb(theme::DIM))
        .when(!useful, |button| button.opacity(0.4))
        .hover(|style| style.bg(rgb(theme::RAISED)).text_color(rgb(theme::TEXT)))
        .child(icon)
        .tooltip(hint(about))
}

/// Holds [`segment`]s: choices of which exactly one is made.
pub fn segments() -> Div {
    div()
        .flex()
        .p(px(2.))
        .gap(px(2.))
        .rounded(px(8.))
        .bg(rgb(theme::WELL))
}

pub fn segment(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    chosen: bool,
) -> Stateful<Div> {
    control(id)
        .flex_1()
        .justify_center()
        .h(px(28.))
        .px(px(12.))
        .rounded(px(6.))
        .text_color(rgb(if chosen { theme::DEEP } else { theme::DIM }))
        .when(chosen, |segment| {
            segment
                .bg(rgb(theme::ACCENT))
                .focus_visible(|style| style.border_color(rgb(theme::MARK)))
        })
        .when(!chosen, |segment| {
            segment.hover(|style| style.text_color(rgb(theme::TEXT)))
        })
        .child(label.into())
}

pub fn switch(id: &'static str, on: bool) -> Stateful<Div> {
    control(id).p(px(2.)).rounded(px(11.)).child(
        div()
            .flex()
            .w(px(32.))
            .h(px(18.))
            .p(px(3.))
            .rounded(px(9.))
            .bg(rgb(if on { theme::ACCENT } else { theme::WELL }))
            .when(on, |track| track.justify_end())
            .child(div().size(px(12.)).rounded(px(6.)).bg(rgb(if on {
                theme::WELL
            } else {
                theme::MARK
            }))),
    )
}

/// A row of a panel that turns something on or off.
pub fn row_switch(
    id: &'static str,
    label: &'static str,
    on: bool,
    flip: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .h(px(28.))
        .child(caption(label))
        .child(switch(id, on).on_click(flip))
}

pub fn text_input(state: &Entity<InputState>, valid: bool) -> Div {
    let edge = if valid { theme::RAISED } else { theme::ERROR };
    div()
        .flex()
        .items_center()
        .w_full()
        .h(px(30.))
        .px(px(8.))
        .rounded(px(6.))
        .bg(rgb(theme::WELL))
        .border_1()
        .border_color(rgb(edge))
        .child(Input::new(state))
}

/// A tooltip's text. Use with `.tooltip(hint("..."))`.
pub fn hint(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let text = text.into();
    move |_, cx| cx.new(|_| Label(text.clone())).into()
}

/// Floating text: a tooltip, or the preset being dragged.
pub struct Label(pub SharedString);

impl Render for Label {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        bubble(self.0.clone()).bg(rgb(theme::RAISED)).shadow_md()
    }
}

pub fn bubble(text: impl Into<SharedString>) -> Div {
    div()
        .px(px(8.))
        .py(px(4.))
        .rounded(px(5.))
        .bg(rgb(theme::WELL))
        .font_family(theme::SANS)
        .text_size(px(12.))
        .text_color(rgb(theme::TEXT))
        .child(text.into())
}
