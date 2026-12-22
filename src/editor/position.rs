//! Where the crosshair is in one game: a panel under the game in the list.

use gpui::{
    AnyElement, Context, CursorStyle, KeyDownEvent, MouseButton, MouseDownEvent, Stateful, div,
    prelude::*, px, rgb,
};

use super::{
    Drag, Editor,
    games::Picker,
    history::Kind,
    theme,
    widgets::{button, caption, control, hint},
};
use crate::config::Game;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    X,
    Y,
}

impl Axis {
    fn of(self, game: &mut Game) -> &mut i32 {
        match self {
            Self::X => &mut game.offset_x,
            Self::Y => &mut game.offset_y,
        }
    }
}

impl Editor {
    /// Says where the game's crosshair is. A click opens the panel that moves it.
    pub(super) fn position_button(
        &self,
        index: usize,
        cx: &mut Context<Self>,
    ) -> Stateful<gpui::Div> {
        let game = &self.config.games[index];
        let open = self.picker == Some(Picker::Position(index));
        let label = match (game.offset_x, game.offset_y) {
            (0, 0) => "Position".to_string(),
            (x, y) => format!("{x}, {y}"),
        };
        button(("game-position", index), label)
            .flex_shrink_0()
            .min_w(px(84.))
            .when(open, |button| button.border_color(rgb(theme::ACCENT)))
            .tooltip(hint("Moves the crosshair in this game only"))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.history.seal();
                this.pick((!open).then_some(Picker::Position(index)), cx);
            }))
    }

    /// The panel of the game at `index`, if it is open.
    pub(super) fn position_panel(
        &self,
        index: usize,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if self.picker != Some(Picker::Position(index)) {
            return None;
        }
        let center =
            button("center-game", "Center").on_click(cx.listener(move |this, _, _, cx| {
                this.edit_presets(Kind::Step, cx, |config| {
                    let game = &mut config.games[index];
                    (game.offset_x, game.offset_y) = (0, 0);
                });
            }));
        let numbers = div()
            .flex()
            .items_center()
            .gap(px(16.))
            .child(self.position_number(index, Axis::X, cx))
            .child(self.position_number(index, Axis::Y, cx))
            .child(div().flex_1())
            .child(center);
        let panel = div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .p(px(10.))
            .rounded(px(6.))
            .bg(rgb(theme::WELL))
            .child(numbers)
            .child(caption(
                "Look at the crosshair on your screen while you change this. It adds to the \
                 preset's own position. Drag a number, or click it and use the arrow keys. \
                 Shift goes faster.",
            ));
        Some(panel.into_any_element())
    }

    fn position_number(&self, index: usize, axis: Axis, cx: &mut Context<Self>) -> gpui::Div {
        let game = &self.config.games[index];
        let (id, less, more, label, value) = match axis {
            Axis::X => ("game-x", "left", "right", "X", game.offset_x),
            Axis::Y => ("game-y", "up", "down", "Y", game.offset_y),
        };
        let step = |id: &'static str, label: &'static str, change: i32| {
            button(id, label)
                .w(px(28.))
                .h(px(26.))
                .px(px(0.))
                .on_click(cx.listener(move |this, event: &gpui::ClickEvent, _, cx| {
                    let times = if event.modifiers().shift { 10 } else { 1 };
                    this.move_game(index, axis, change * times, cx);
                }))
        };
        let number = control(id)
            .justify_center()
            .w(px(58.))
            .h(px(26.))
            .rounded(px(5.))
            .bg(rgb(theme::PANEL))
            .border_color(rgb(theme::RAISED))
            .focus(|style| style.border_color(rgb(theme::ACCENT)))
            .cursor(CursorStyle::ResizeLeftRight)
            .child(value.to_string())
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, _| {
                    this.history.seal();
                    this.drag = Some(Drag::Game {
                        index,
                        axis,
                        last_x: event.position.x,
                        remainder: 0.0,
                    });
                }),
            )
            // The arrows move the crosshair the way they point, on either number.
            .on_key_down(cx.listener(move |this, event: &KeyDownEvent, _, cx| {
                let times = if event.keystroke.modifiers.shift {
                    10
                } else {
                    1
                };
                let (axis, change) = match event.keystroke.key.as_str() {
                    "left" => (Axis::X, -1),
                    "right" => (Axis::X, 1),
                    "up" => (Axis::Y, -1),
                    "down" => (Axis::Y, 1),
                    _ => return,
                };
                this.move_game(index, axis, change * times, cx);
                cx.stop_propagation();
            }));
        div()
            .flex()
            .items_center()
            .gap(px(4.))
            .child(caption(label).mr(px(4.)))
            .child(step(less, "\u{2212}", -1))
            .child(number)
            .child(step(more, "+", 1))
    }

    /// Moves the crosshair in one game by `change` pixels.
    pub(super) fn move_game(
        &mut self,
        index: usize,
        axis: Axis,
        change: i32,
        cx: &mut Context<Self>,
    ) {
        self.edit_presets(Kind::GamePosition(index), cx, |config| {
            if let Some(game) = config.games.get_mut(index) {
                let offset = axis.of(game);
                *offset = offset.saturating_add(change);
            }
        });
    }
}
