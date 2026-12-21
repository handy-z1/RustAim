//! The left side: the presets, and the layers of the one being edited.

use gpui::{
    AnyElement, Bounds, Context, Div, ElementId, Pixels, SharedString, Stateful, Window, canvas,
    div, fill, point, prelude::*, px, rgb, size,
};

use super::{
    Editor, LEFT, MAX_PRESETS, Page, fields,
    history::Kind,
    layers::Layer,
    preview, theme,
    widgets::{Label, control, heading, hint, icon, icon_button},
};
use crate::config::Crosshair;

/// A preset picked up in the list.
struct DraggedPreset(usize);

impl Editor {
    pub(super) fn left_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let count = self.config.presets.len();
        let presets: Vec<_> = (0..count).map(|index| self.preset(index, cx)).collect();
        let add = icon_button("new", icon::ADD, "New preset", count < MAX_PRESETS)
            .size(px(24.))
            .text_size(px(12.))
            .on_click(cx.listener(|this, _, window, cx| {
                this.open_page(Page::Gallery, window, cx);
            }));
        let [lines, others @ ..] = Layer::ALL.map(|layer| self.layer_row(layer, cx));
        let list = || div().flex().flex_col().px(px(6.));
        div()
            .id("left")
            .flex_shrink_0()
            .flex()
            .flex_col()
            .w(px(LEFT))
            .h_full()
            .overflow_y_scroll()
            .bg(rgb(theme::PANEL))
            .border_r_1()
            .border_color(rgb(theme::RAISED))
            .child(heading("Presets").child(add))
            // A long list scrolls by itself, so that the layers stay in sight.
            .child(
                list()
                    .id("presets")
                    .flex_shrink(1.)
                    .min_h(px(108.))
                    .overflow_y_scroll()
                    .track_scroll(&self.preset_list)
                    .children(presets),
            )
            .child(heading("Layers").mt(px(6.)))
            .child(
                list()
                    .flex_shrink_0()
                    .pb(px(6.))
                    .child(lines)
                    .children(self.arm_rows(cx))
                    .children(others),
            )
            .into_any_element()
    }

    /// One preset in the list: click to use it, drag to move it.
    fn preset(&self, index: usize, cx: &mut Context<Self>) -> AnyElement {
        let active = index == self.config.active;
        let look = self.looks[index].1.clone();
        let backdrop = self.backdrop;
        let name = SharedString::from(self.config.presets[index].name.clone());
        let dragged_name = name.clone();
        let picture = canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                window.paint_quad(fill(bounds, rgb(backdrop.color())).corner_radii(px(3.)));
                preview::paint_whole(look.as_ref(), 1., bounds, window);
            },
        );
        row(("preset", index), active)
            .flex_shrink_0()
            .h(px(36.))
            .drag_over::<DraggedPreset>(|style, _, _, _| style.border_color(rgb(theme::MARK)))
            .child(picture.flex_shrink_0().size(px(28.)))
            .child(div().flex_1().min_w_0().truncate().child(name))
            // The ones that Ctrl and a digit select.
            .children((index < 9).then(|| self.preset_key(index)))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.select_preset(index, window, cx);
                this.open_page(Page::Design, window, cx);
            }))
            .on_drag(DraggedPreset(index), move |_, _, _, cx| {
                cx.new(|_| Label(dragged_name.clone()))
            })
            .on_drop(cx.listener(move |this, dragged: &DraggedPreset, _, cx| {
                this.move_preset(dragged.0, index, cx);
            }))
            .into_any_element()
    }

    /// The digit that picks a preset in the editor, and what it means.
    fn preset_key(&self, index: usize) -> Stateful<Div> {
        let digit = index + 1;
        let hotkey = &self.config.presets[index].hotkey;
        let about = if hotkey.is_empty() {
            format!("Ctrl+{digit} picks it while the editor is open")
        } else {
            let hotkey = fields::shown(hotkey);
            format!("Ctrl+{digit} picks it in the editor, {hotkey} anywhere")
        };
        div()
            .id(("preset-key", index))
            .mr(px(4.))
            .text_size(px(11.))
            .text_color(rgb(theme::DIM))
            .child(digit.to_string())
            .tooltip(hint(about))
    }

    fn layer_row(&self, layer: Layer, cx: &mut Context<Self>) -> AnyElement {
        let crosshair = self.config.active_crosshair();
        let on = layer.is_on(crosshair);
        // A hidden layer shows no color, so that only what is on looks on.
        let color = match layer {
            _ if !on => None,
            Layer::Drawing => None,
            Layer::Image if !crosshair.image.recolor => None,
            _ => Some(self.paint_of(layer).get(crosshair)),
        };
        // Round, so that a dark one isn't taken for an empty checkbox.
        let chip = color.map(|color| {
            div()
                .mr(px(4.))
                .size(px(12.))
                .rounded(px(6.))
                .border_1()
                .border_color(rgb(theme::MARK))
                .bg(rgb(u32::from_be_bytes([0, color.r, color.g, color.b])))
        });
        let chosen = self.layer == layer && self.page == Page::Design;
        let eye = eye(layer.name(), on).on_click(cx.listener(move |this, _, window, cx| {
            let crosshair = this.config.active_crosshair();
            if layer == Layer::Image && crosshair.image.file.is_empty() {
                this.choose_picture(false, window, cx);
            } else {
                this.edit(Kind::Step, cx, |crosshair| layer.toggle(crosshair));
            }
            this.select_layer(layer, window, cx);
        }));
        let name = row(("layer", layer as usize), chosen)
            .flex_1()
            .h(px(30.))
            .when(!on, |row| row.text_color(rgb(theme::MARK)))
            .child(div().flex_1().child(layer.name()))
            .children(chip)
            .on_click(cx.listener(move |this, _, window, cx| {
                this.select_layer(layer, window, cx);
            }));
        div()
            .flex()
            .items_center()
            .gap(px(2.))
            .child(eye)
            .child(name)
            .into_any_element()
    }

    /// The four lines, under their layer.
    fn arm_rows(&self, cx: &mut Context<Self>) -> Vec<Div> {
        type Arm = (&'static str, bool, (f32, f32), fn(&mut Crosshair));
        let lines = &self.config.active_crosshair().lines;
        // Other numbers of arms are spread evenly, and shown or hidden together.
        if lines.count != 4 || !lines.any() {
            return Vec::new();
        }
        let arms: [Arm; 4] = [
            ("Top", lines.top, (0., -1.), |c| c.lines.top ^= true),
            ("Bottom", lines.bottom, (0., 1.), |c| c.lines.bottom ^= true),
            ("Left", lines.left, (-1., 0.), |c| c.lines.left ^= true),
            ("Right", lines.right, (1., 0.), |c| c.lines.right ^= true),
        ];
        let rows = arms.map(|(name, on, direction, flip)| {
            let picture = canvas(
                |_, _, _| (),
                move |bounds, _, window, _| paint_arm(bounds, direction, on, window),
            );
            let eye = eye(name, on).on_click(cx.listener(move |this, _, window, cx| {
                this.edit(Kind::Step, cx, flip);
                this.select_layer(Layer::Lines, window, cx);
            }));
            div()
                .flex()
                .items_center()
                .h(px(24.))
                .text_size(px(12.))
                .text_color(rgb(if on { theme::DIM } else { theme::MARK }))
                .child(eye)
                .child(div().w(px(16.)))
                .child(picture.size(px(18.)))
                .child(div().ml(px(8.)).child(name))
        });
        rows.into()
    }
}

/// An entry of a list in which one is chosen.
fn row(id: impl Into<ElementId>, chosen: bool) -> Stateful<Div> {
    control(id)
        .gap(px(8.))
        .px(px(4.))
        .rounded(px(4.))
        .when(chosen, |row| row.bg(rgb(theme::HOVER)))
        .when(!chosen, |row| {
            row.hover(|style| style.bg(rgb(theme::RAISED)))
        })
}

fn eye(name: &'static str, on: bool) -> Stateful<Div> {
    let (picture, about) = if on {
        (icon::SHOWN, "Hide")
    } else {
        (icon::HIDDEN, "Show")
    };
    icon_button(name, picture, about, true)
        .size(px(24.))
        .text_size(px(12.))
        .when(!on, |eye| eye.opacity(0.5))
}

/// A small cross in which one line stands out.
fn paint_arm(bounds: Bounds<Pixels>, (dx, dy): (f32, f32), on: bool, window: &mut Window) {
    let centre = bounds.center();
    for (x, y) in [(0., -1.), (0., 1.), (-1., 0.), (1., 0.)] {
        let color = match ((x, y) == (dx, dy), on) {
            (true, true) => theme::TEXT,
            (true, false) => theme::MARK,
            (false, _) => theme::HOVER,
        };
        let middle = centre + point(px(x * 5.0), px(y * 5.0));
        let (width, height) = if x == 0.0 { (2., 6.) } else { (6., 2.) };
        let corner = middle - point(px(width / 2.0), px(height / 2.0));
        let line = Bounds::new(corner, size(px(width), px(height)));
        window.paint_quad(fill(line, rgb(color)));
    }
}
