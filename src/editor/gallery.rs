//! Where new crosshairs come from: ready-made ones, or a code from a game.

use gpui::{AnyElement, Context, Div, Stateful, canvas, div, fill, prelude::*, px, rgb};

use super::{
    Editor, MAX_PRESETS, Page,
    draw::Tool,
    preview,
    settings::setting,
    theme,
    widgets::{button, caption, control, icon, text_input},
};
use crate::templates;

const COLUMNS: usize = 6;

impl Editor {
    pub(super) fn gallery(&self, cx: &mut Context<Self>) -> AnyElement {
        let full = self.config.presets.len() >= MAX_PRESETS;
        let mut groups = Vec::new();
        for (group, (title, templates)) in self.templates.iter().enumerate() {
            groups.push(div().mt(px(10.)).child(*title).into_any_element());
            let places: Vec<_> = (0..templates.len()).collect();
            for row in places.chunks(COLUMNS) {
                let cells: Vec<_> = row
                    .iter()
                    .map(|it| self.template((group, *it), cx))
                    .collect();
                let row = div().flex().gap(px(12.)).children(cells);
                groups.push(row.into_any_element());
            }
        }
        let draw = start(
            "draw",
            icon::PENCIL,
            "Draw your own",
            "An empty canvas with a pencil, shapes, fill and mirror",
        )
        .on_click(cx.listener(|this, _, window, cx| {
            let mut crosshair = templates::blank("Drawing");
            crosshair.drawing.enabled = true;
            if this.add_preset(crosshair, window, cx) {
                this.open_page(Page::Design, window, cx);
                this.set_tool(Tool::Pencil, window, cx);
            }
        }));
        let picture = start(
            "picture",
            icon::PICTURE,
            "Use a picture",
            "PNG, JPG, GIF, WebP or BMP. You can also drop or paste one",
        )
        .on_click(cx.listener(|this, _, window, cx| this.choose_picture(true, window, cx)));
        let about = if full {
            format!("All {MAX_PRESETS} presets are used. Delete one to add another.")
        } else {
            "Or pick one to start from. You can change everything about it.".into()
        };
        div()
            .id("gallery")
            .flex_1()
            .min_w_0()
            .h_full()
            .overflow_y_scroll()
            .bg(rgb(theme::PANEL))
            .px(px(32.))
            .py(px(24.))
            .child(
                div()
                    .max_w(px(1000.))
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .child(div().flex().gap(px(12.)).child(draw).child(picture))
                    .child(self.code_row(cx))
                    .child(self.old_code_row(cx))
                    .child(div().mt(px(8.)).text_color(rgb(theme::DIM)).child(about))
                    .children(groups),
            )
            .into_any_element()
    }

    fn code_row(&self, cx: &mut Context<Self>) -> Div {
        let import = button("import", "Import").on_click(cx.listener(|this, _, window, cx| {
            let code = this.code.read(cx).value();
            this.import(&code, window, cx);
        }));
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .child("Have a crosshair code?")
                    .child(caption(
                        "Copy it from RustAim, Valorant or CS2. Ctrl+V works too.",
                    )),
            )
            .child(div().w(px(300.)).child(text_input(&self.code, true)))
            .child(import)
    }

    /// For codes from before CS2 changed them.
    fn old_code_row(&self, cx: &mut Context<Self>) -> Div {
        let fix = button("fix-code", "Fix my old code")
            .on_click(cx.listener(|this, _, _, cx| this.renew_cs2_code(cx)));
        setting(
            "CS2 refuses your old code?",
            "Since September 2026, CS2 doesn't take codes that start with CSGO-. Copy yours, \
             and RustAim puts a new one on the clipboard.",
            fix,
        )
    }

    /// The template at a place in a group.
    fn template(&self, (group, index): (usize, usize), cx: &mut Context<Self>) -> AnyElement {
        let (crosshair, look) = &self.templates[group].1[index];
        let look = look.clone();
        let backdrop = self.backdrop;
        let picture = canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                window.paint_quad(fill(bounds, rgb(backdrop.color())).corner_radii(px(4.)));
                preview::paint_whole(look.as_ref(), 2., bounds, window);
            },
        );
        control(("template", group * 100 + index))
            .flex_1()
            .flex_col()
            .gap(px(6.))
            .p(px(4.))
            .rounded(px(6.))
            .hover(|style| style.bg(rgb(theme::RAISED)))
            .child(div().w_full().h(px(96.)).child(picture.size_full()))
            .child(div().pb(px(2.)).child(crosshair.name.clone()))
            .on_click(cx.listener(move |this, _, window, cx| {
                let crosshair = this.templates[group].1[index].0.clone();
                let name = crosshair.name.clone();
                if this.add_preset(crosshair, window, cx) {
                    this.open_page(Page::Design, window, cx);
                    this.say(format!("Added {name}."), cx);
                }
            }))
            .into_any_element()
    }
}

/// A way to begin without a template.
fn start(
    id: &'static str,
    symbol: &'static str,
    title: &'static str,
    about: &'static str,
) -> Stateful<Div> {
    control(id)
        .flex_1()
        .gap(px(14.))
        .h(px(64.))
        .px(px(16.))
        .rounded(px(6.))
        .bg(rgb(theme::RAISED))
        .hover(|style| style.bg(rgb(theme::HOVER)))
        .child(
            div()
                .font_family(theme::ICONS)
                .text_size(px(20.))
                .child(symbol),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .min_w_0()
                .child(title)
                .child(caption(about)),
        )
}
