//! The right side: the selected layer's properties, each as a slider and a number, its color,
//! and the crosshair as it will look.

use std::rc::Rc;

use gpui::{
    AnyElement, Bounds, Context, CursorStyle, Div, MouseButton, MouseDownEvent, Pixels, Point,
    ScrollEvent, SharedString, Window, canvas, div, fill, prelude::*, px, relative, rgb,
};

use super::{
    Area, Drag, Editor, Paint, RIGHT, color,
    draw::Tool,
    fields::Field,
    history::Kind,
    layers::Layer,
    preview::{self, Backdrop},
    scroll_direction, theme,
    widgets::{button, caption, control, heading, hint, row_switch, segment, segments, text_input},
};
use crate::{
    config::{Color, Figure, MotionKind, PartColor},
    polygon,
};

const SWATCHES: [u32; 9] = [
    0x00FF00, 0x00FFFF, 0xFF3B30, 0xFF4FD8, 0xFFEB3B, 0xFF8000, 0x2F7BFF, 0xFFFFFF, 0x000000,
];

impl Editor {
    pub(super) fn inspector(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        div()
            .id("inspector")
            .flex_shrink_0()
            .w(px(RIGHT))
            .h_full()
            .overflow_y_scroll()
            .track_scroll(&self.inspector_list)
            .bg(rgb(theme::PANEL))
            .border_l_1()
            .border_color(rgb(theme::RAISED))
            .child(self.properties(window, cx))
            .children(
                (self.layer == Layer::Drawing).then(|| {
                    section("Animation").child(content().child(self.animation(window, cx)))
                }),
            )
            .children(self.color(window, cx))
            .child(self.position(window, cx))
            .child(self.backdrops(cx))
            .child(self.motion(window, cx))
            .child(section("Share").child(content().child(self.sharing(cx))))
            .into_any_element()
    }

    fn properties(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let layer = self.layer;
        let crosshair = self.config.active_crosshair();
        let about = match layer {
            _ if layer.is_on(crosshair) => None,
            Layer::Image => None,
            Layer::Drawing => Some("Hidden. Drawing shows it."),
            _ => Some("Hidden. Changing a value shows it."),
        };
        let fields = layer.fields().iter();
        let rows: Vec<_> = fields
            .map(|field| self.number(*field, window, cx))
            .collect();
        let others = match layer {
            Layer::Drawing => self.pen_settings(cx),
            Layer::Image => self.picture_settings(window, cx),
            _ => Vec::new(),
        };
        let figures = (layer == Layer::Shape).then(|| self.figures(cx));
        let fillable = layer == Layer::Shape && polygon::is_area(crosshair.shape.figure);
        let filled = fillable.then(|| {
            let flip = cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                this.edit(Kind::Step, cx, |crosshair| {
                    crosshair.shape.filled ^= true;
                    crosshair.shape.enabled = true;
                });
            });
            row_switch("filled", "Filled", crosshair.shape.filled, flip)
        });
        section(layer.name())
            .child(
                content()
                    .children(figures)
                    .children(rows)
                    .children(filled)
                    .children(others),
            )
            .children(about.map(|about| content().child(caption(about))))
    }

    /// The kinds of shapes to choose from.
    fn figures(&self, cx: &mut Context<Self>) -> Div {
        let chosen = self.config.active_crosshair().shape.figure;
        let cells = self.figures.iter().map(|(figure, look)| {
            let (figure, look) = (*figure, look.clone());
            let on = figure == chosen;
            let picture = canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    preview::paint_whole(Some(&look), 1., bounds, window);
                },
            );
            control(("figure", figure as usize))
                .flex_1()
                .h(px(34.))
                .rounded(px(5.))
                .bg(rgb(theme::WELL))
                .when(on, |cell| cell.border_color(rgb(theme::ACCENT)))
                .when(!on, |cell| {
                    cell.hover(|style| style.border_color(rgb(theme::MARK)))
                })
                .child(picture.size_full())
                .tooltip(hint(format!("{figure:?}")))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.edit(Kind::Step, cx, |crosshair| {
                        crosshair.shape.figure = figure;
                        crosshair.shape.enabled = true;
                    });
                }))
        });
        let mut cells = cells.collect::<Vec<_>>().into_iter();
        let rows = Figure::ALL.chunks(5).map(|row| {
            let row: Vec<_> = cells.by_ref().take(row.len()).collect();
            div().flex().gap(px(4.)).children(row)
        });
        let rows: Vec<_> = rows.collect();
        div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .pb(px(6.))
            .children(rows)
    }

    fn position(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let centre = button("centre", "Center")
            .h(px(22.))
            .px(px(8.))
            .text_size(px(12.))
            .on_click(cx.listener(|this, _, _, cx| {
                this.edit(Kind::Step, cx, |crosshair| {
                    (crosshair.offset_x, crosshair.offset_y) = (0, 0);
                });
            }));
        part()
            .child(heading("Position on screen").child(centre))
            .child(
                content()
                    .child(self.number(Field::OffsetX, window, cx))
                    .child(self.number(Field::OffsetY, window, cx))
                    .child(self.number(Field::Scale, window, cx))
                    .child(caption(
                        "Scale shows every pixel bigger, such as 2× on a 4K monitor.",
                    )),
            )
    }

    /// What moves: all the time, or while firing. The real crosshair shows it.
    fn motion(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let crosshair = self.config.active_crosshair();
        let chosen = crosshair.motion.kind;
        let kinds = [
            (MotionKind::None, "None"),
            (MotionKind::Spin, "Spin"),
            (MotionKind::Pulse, "Pulse"),
            (MotionKind::Fade, "Fade"),
            (MotionKind::Rainbow, "Rainbow"),
        ]
        .map(|(kind, label)| {
            segment(("motion", kind as usize), label, kind == chosen)
                .flex_auto()
                .px(px(4.))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.edit(Kind::Step, cx, |crosshair| crosshair.motion.kind = kind);
                }))
        });
        let mut fields = Vec::new();
        if chosen != MotionKind::None {
            fields.push(Field::MotionSpeed);
        }
        if chosen == MotionKind::Pulse {
            fields.push(Field::MotionReach);
        }
        let rows: Vec<_> = fields
            .into_iter()
            .map(|field| self.number(field, window, cx))
            .collect();
        let spreads = crosshair.spread.enabled;
        let flip = cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
            this.edit(Kind::Step, cx, |crosshair| crosshair.spread.enabled ^= true);
        });
        let reach = spreads.then(|| self.number(Field::SpreadReach, window, cx));
        section("Motion").child(
            content()
                .child(segments().children(kinds))
                .children(rows)
                .child(div().pt(px(4.)).child(row_switch(
                    "spread",
                    "Spread while firing",
                    spreads,
                    flip,
                )))
                .children(reach),
        )
    }

    /// The crosshair in its actual size on every background. A click puts one on the canvas.
    fn backdrops(&self, cx: &mut Context<Self>) -> Div {
        let cell = |backdrop: Backdrop, cx: &mut Context<Self>| {
            let look = self.looks[self.config.active].1.clone();
            let times = self.config.active_crosshair().scale as f32;
            let chosen = self.backdrop == backdrop;
            let picture = canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    window.paint_quad(fill(bounds, rgb(backdrop.color())));
                    let centre = preview::aim_point(bounds, window.scale_factor());
                    preview::paint(look.as_ref(), centre, times, bounds, window);
                },
            );
            control(backdrop.name())
                .flex_1()
                .h(px(46.))
                .border_color(rgb(if chosen { theme::ACCENT } else { theme::RAISED }))
                .when(!chosen, |cell| {
                    cell.hover(|style| style.border_color(rgb(theme::MARK)))
                })
                .child(picture.size_full())
                .tooltip(hint(format!("{} background", backdrop.name())))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.backdrop = backdrop;
                    cx.notify();
                }))
        };
        let rows: Vec<_> = Backdrop::ALL
            .chunks(3)
            .map(|row| {
                let cells: Vec<_> = row.iter().map(|it| cell(*it, cx)).collect();
                div().flex().gap(px(4.)).children(cells)
            })
            .collect();
        section("Actual size").child(content().gap(px(4.)).children(rows))
    }

    /// `None` for a picture in its own colors.
    fn color(&self, window: &Window, cx: &mut Context<Self>) -> Option<Div> {
        let crosshair = self.config.active_crosshair();
        if self.layer == Layer::Image && !crosshair.image.recolor {
            let opacity = content().child(self.number(Field::Opacity, window, cx));
            return Some(part().pt(px(8.)).child(opacity));
        }
        let valid = self.hex.read(cx).value().parse::<Color>().is_ok();
        let current = self.current_color();
        let swatches = SWATCHES.map(|value| {
            let [_, r, g, b] = value.to_be_bytes();
            let color = Color { r, g, b, a: 255 };
            let edge = if current == color {
                theme::TEXT
            } else {
                theme::PANEL
            };
            control(("swatch", value as usize))
                .size(px(26.))
                .p(px(1.))
                .border_2()
                .border_color(rgb(edge))
                .rounded(px(13.))
                .hover(|style| style.border_color(rgb(theme::MARK)))
                .child(
                    div()
                        .size_full()
                        .rounded(px(10.))
                        .bg(rgb(value))
                        // Black needs an edge to be seen on the panel.
                        .when(value == 0, |disc| {
                            disc.border_1().border_color(rgb(theme::MARK))
                        }),
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.history.seal();
                    this.set_color(color, cx);
                    this.history.seal();
                    // A new color is for drawing with, not for erasing.
                    if this.layer == Layer::Drawing && this.pen.tool == Tool::Eraser {
                        this.pen.tool = Tool::Pencil;
                    }
                    this.sync_inputs(window, cx);
                }))
        });
        let hsv = self.hsv;
        let shades = color_area(
            &self.shade_area,
            88.,
            || Drag::Shade,
            move |bounds, window| color::paint_field(hsv, bounds, window),
            cx,
        );
        let hues = color_area(
            &self.hue_area,
            14.,
            || Drag::Hue,
            move |bounds, window| color::paint_hues(hsv, bounds, window),
            cx,
        );
        let title = match self.paint() {
            Paint::Outline => "Outline color",
            Paint::Crosshair => "Crosshair color",
            Paint::Pen => "Pen color",
            Paint::Part(_) => "Own color",
        };
        let has_own = matches!(
            self.layer,
            Layer::Outer | Layer::Dot | Layer::Circle | Layer::Shape
        );
        let own = has_own.then(|| {
            let on = matches!(self.paint(), Paint::Part(_));
            let flip = cx.listener(move |this, _: &gpui::ClickEvent, window, cx| {
                let layer = this.layer;
                let color = this.current_color();
                this.edit(Kind::Step, cx, |crosshair| {
                    if let Some(part) = layer.part_color(crosshair) {
                        *part = PartColor((!on).then_some(color));
                    }
                });
                this.sync_inputs(window, cx);
            });
            content().child(row_switch(
                "own-color",
                "Different from the lines",
                on,
                flip,
            ))
        });
        let colors = section(title)
            .children(own)
            .child(
                content()
                    .gap(px(8.))
                    .child(shades)
                    .child(hues)
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .mx(px(-3.))
                            .children(swatches),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .child(caption("Hex").w(px(LABEL)))
                            .child(text_input(&self.hex, valid).flex_1()),
                    ),
            )
            .child(
                content()
                    .pt(px(4.))
                    .child(self.number(Field::Opacity, window, cx)),
            );
        Some(colors)
    }

    /// A label, a slider for the usual range, and the number itself, which can go further.
    pub(super) fn number(&self, field: Field, window: &Window, cx: &mut Context<Self>) -> Div {
        let crosshair = self.config.active_crosshair();
        let number = self.number_of(field);
        let focused = number.focus.is_focused(window);
        let hot = self.highlighted() == Some(field);
        let typed = self.typed_text(field);
        let unit = field.unit();
        let value = match typed {
            Some(text) => text.to_string(),
            None => format!("{}{unit}", field.get(crosshair)),
        };
        let level = field.level(crosshair);
        // Offsets fill from the middle, the others from the left.
        let (start, width) = match field {
            Field::OffsetX | Field::OffsetY => (level.min(0.5), (level - 0.5).abs()),
            _ => (0.0, level),
        };
        let track = Rc::clone(&number.track);
        let slider = div()
            .flex_1()
            .flex()
            .items_center()
            .h(px(28.))
            .px(px(7.))
            .cursor_pointer()
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(px(4.))
                    .rounded(px(2.))
                    .bg(rgb(theme::WELL))
                    .child(
                        canvas(move |bounds, _, _| track.set(bounds), |_, _, _, _| ())
                            .absolute()
                            .size_full(),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(relative(start))
                            .w(relative(width))
                            .h_full()
                            .rounded(px(2.))
                            .bg(rgb(if hot { theme::ACCENT } else { theme::MARK })),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(relative(level))
                            .ml(px(-7.))
                            .top(px(-5.))
                            .size(px(14.))
                            .rounded(px(7.))
                            .border_2()
                            .border_color(rgb(theme::PANEL))
                            .bg(rgb(if hot { theme::ACCENT } else { theme::TEXT })),
                    ),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    this.start_change(field, event.click_count, cx);
                    if event.click_count == 1 {
                        this.drag = Some(Drag::Slider(field));
                        this.slide(field, event.position, cx);
                    }
                }),
            );
        let edge = if focused { theme::ACCENT } else { theme::WELL };
        let box_id = SharedString::from(format!("{field:?}"));
        let number_box = div()
            .id(box_id)
            .track_focus(&number.focus)
            .flex()
            .items_center()
            .justify_end()
            .w(px(50.))
            .h(px(24.))
            .px(px(8.))
            .rounded(px(5.))
            .bg(rgb(theme::WELL))
            .border_1()
            .border_color(rgb(edge))
            .when(!focused, |cell| {
                cell.hover(|style| style.border_color(rgb(theme::MARK)))
            })
            .cursor(CursorStyle::ResizeLeftRight)
            .child(value)
            .when(typed.is_some(), |cell| {
                cell.child(div().w(px(1.)).h(px(12.)).bg(rgb(theme::ACCENT)))
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    this.start_change(field, event.click_count, cx);
                    this.drag = Some(Drag::Number {
                        field,
                        last_x: event.position.x,
                        remainder: 0.0,
                    });
                }),
            );
        let row = div()
            .id(SharedString::from(format!("{field:?} row")))
            .flex()
            .items_center()
            .gap(px(6.))
            .h(px(28.))
            .child(
                caption(field.label())
                    .w(px(LABEL - 6.))
                    .when(hot, |label| label.text_color(rgb(theme::TEXT))),
            )
            .child(slider)
            .child(number_box)
            .on_hover(cx.listener(move |this, inside: &bool, _, cx| {
                if *inside {
                    this.hover(Some(field), cx);
                } else if this.hovered == Some(field) {
                    this.hover(None, cx);
                }
            }))
            // Otherwise the wheel would change every number it passes on the way down the panel.
            .on_scroll(cx.listener(move |this, event: &ScrollEvent, window, cx| {
                let chosen = this.number_of(field).focus.is_focused(window);
                if !chosen && !event.modifiers.control {
                    return;
                }
                let direction = scroll_direction(event);
                if direction != 0 {
                    let step = if event.modifiers.shift { 10 } else { 1 };
                    this.add_to_number(field, step * direction, cx);
                    cx.stop_propagation();
                }
            }));
        div().child(row)
    }

    /// Sets a number from where the pointer is on its slider.
    pub(super) fn slide(&mut self, field: Field, position: Point<Pixels>, cx: &mut Context<Self>) {
        let track = self.number_of(field).track.get();
        if track.size.width > px(0.) {
            let level = (position.x - track.origin.x) / track.size.width;
            self.set_number(field, field.at_level(level), cx);
        }
    }
}

/// Room for a row's label, so that the sliders line up.
const LABEL: f32 = 70.0;

/// A part of the panel, with a line below it.
fn part() -> Div {
    div()
        .flex()
        .flex_col()
        .pb(px(8.))
        .border_b_1()
        .border_color(rgb(theme::RAISED))
}

fn section(title: &'static str) -> Div {
    part().child(heading(title))
}

fn content() -> Div {
    div().flex().flex_col().px(px(12.))
}

/// A part of the color field that can be dragged in.
fn color_area(
    area: &Area,
    height: f32,
    drag: fn() -> Drag,
    paint: impl Fn(Bounds<Pixels>, &mut Window) + 'static,
    cx: &mut Context<Editor>,
) -> Div {
    let area = Rc::clone(area);
    div()
        .h(px(height))
        .cursor(CursorStyle::Crosshair)
        .child(
            canvas(
                move |bounds, _, _| area.set(bounds),
                move |bounds, _, window, _| paint(bounds, window),
            )
            .size_full(),
        )
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                this.history.seal();
                this.drag = Some(drag());
                this.pick_color(event.position, window, cx);
            }),
        )
}
