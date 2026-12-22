//! The canvas: the crosshair pixel by pixel between rulers, where layers are selected and
//! pulled into shape.

use gpui::{
    AnyElement, Bounds, Context, CursorStyle, Div, MouseButton, MouseDownEvent, MouseMoveEvent,
    Pixels, Point, ScrollEvent, Window, canvas, div, fill, outline, point, prelude::*, px, rgb,
    rgba, size,
};

use super::{
    BAR, Drag, Editor, LEFT, RIGHT, STATUS,
    draw::Tool,
    fields::Field,
    handles::Handle,
    layers::{Frame, Layer},
    preview::{self, MAX_ZOOM},
    scroll_direction, theme,
    widgets::{bubble, control, hint, icon, icon_button},
};
use crate::{
    drawing::{Drawing, Place},
    raster::Bitmap,
};

/// How close to a handle the pointer has to be to take it.
const REACH: f32 = 12.0;
const RULER: f32 = 24.0;
/// The zoom from which single pixels are worth showing.
const PIXEL_ZOOM: f32 = 6.0;
/// The most pixels a frame can have to be shown behind the next one. Each is painted alone.
const MOST_SHADOW: usize = 4000;

/// Where crosshair pixels are in the window. `aim` is in physical pixels.
#[derive(Clone, Copy)]
struct View {
    aim: (f32, f32),
    zoom: f32,
    scale: f32,
}

impl View {
    /// From a position in the window to a place on the crosshair.
    fn place(self, position: Point<Pixels>) -> (f32, f32) {
        (
            (f32::from(position.x) * self.scale - self.aim.0) / self.zoom,
            (f32::from(position.y) * self.scale - self.aim.1) / self.zoom,
        )
    }

    fn position(self, (x, y): (f32, f32)) -> Point<Pixels> {
        point(
            px((self.aim.0 + x * self.zoom) / self.scale),
            px((self.aim.1 + y * self.zoom) / self.scale),
        )
    }

    fn area(self, (left, top, right, bottom): Frame) -> Bounds<Pixels> {
        Bounds::from_corners(self.position((left, top)), self.position((right, bottom)))
    }
}

impl Editor {
    /// Where the canvas is in the window, without its rulers.
    fn canvas_bounds(window: &Window) -> Bounds<Pixels> {
        let all = window.viewport_size();
        Bounds::new(
            point(px(LEFT + RULER), px(BAR + RULER)),
            size(
                all.width - px(LEFT + RULER + RIGHT),
                all.height - px(BAR + RULER + STATUS),
            ),
        )
    }

    fn view(&self, window: &Window) -> View {
        let scale = window.scale_factor();
        let middle = preview::aim_point(Self::canvas_bounds(window), scale);
        View {
            aim: (middle.0 + self.pan.0.round(), middle.1 + self.pan.1.round()),
            zoom: self.current_zoom() as f32,
            scale,
        }
    }

    /// Physical pixels for each pixel of the crosshair.
    fn current_zoom(&self) -> i32 {
        self.zoom.unwrap_or(self.fitted.1).max(1)
    }

    /// Keeps the crosshair at a good size, without zooming at every small change or while
    /// a handle is held.
    pub(super) fn fit_zoom(&mut self, window: &Window) {
        let active = self.config.active;
        let (fitted_for, old) = self.fitted;
        let busy = self.drag.is_some() || self.pen.tool != Tool::Select;
        if busy && fitted_for == Some(active) {
            return;
        }
        if fitted_for != Some(active) {
            self.zoom = None;
            self.pan = (0.0, 0.0);
        }
        let canvas = Self::canvas_bounds(window).size;
        let space = f32::from(canvas.width.min(canvas.height)) * window.scale_factor();
        let fitting = preview::fitting_zoom(self.bitmap(), space);
        let ratio = fitting as f32 / old.max(1) as f32;
        if fitted_for != Some(active) || !(0.5..2.0).contains(&ratio) {
            self.fitted = (Some(active), fitting);
        }
    }

    /// The active crosshair as it is on the screen.
    fn bitmap(&self) -> Option<&Bitmap> {
        let look = self.looks[self.config.active].1.as_ref()?;
        Some(&look.bitmap)
    }

    /// The crosshair pixel at a position in the window.
    pub(super) fn pixel_at(&self, position: Point<Pixels>, window: &Window) -> Place {
        let (x, y) = self.view(window).place(position);
        (x.floor() as i32, y.floor() as i32)
    }

    /// Back to the whole crosshair in the middle.
    pub(super) fn fit(&mut self, cx: &mut Context<Self>) {
        self.fitted.0 = None;
        cx.notify();
    }

    /// Zooms in or out around `position`, or around the middle.
    pub(super) fn change_zoom(
        &mut self,
        direction: i32,
        position: Option<Point<Pixels>>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        if self.drag.is_some() {
            return;
        }
        let old = self.view(window);
        let zoom = self.current_zoom();
        let step = (zoom / 6).max(1);
        let zoom = (zoom + direction * step).clamp(1, MAX_ZOOM);
        self.zoom = Some(zoom);
        let position = position.unwrap_or(Self::canvas_bounds(window).center());
        let (x, y) = old.place(position);
        // The place under the pointer stays under it.
        let change = old.zoom - zoom as f32;
        self.pan.0 += x * change;
        self.pan.1 += y * change;
        cx.notify();
    }

    pub(super) fn pan_by(&mut self, moved: Point<Pixels>, window: &Window, cx: &mut Context<Self>) {
        let scale = window.scale_factor();
        self.pan.0 += f32::from(moved.x) * scale;
        self.pan.1 += f32::from(moved.y) * scale;
        cx.notify();
    }

    /// The selected layer's handle under the pointer.
    fn handle_at(&self, position: Point<Pixels>, window: &Window) -> Option<Handle> {
        if self.pen.tool != Tool::Select {
            return None;
        }
        let view = self.view(window);
        let reach = REACH * view.scale / view.zoom;
        let crosshair = self.config.active_crosshair();
        Handle::at(view.place(position), reach, self.layer.handles(), crosshair)
    }

    pub(super) fn pull_handle(
        &mut self,
        position: Point<Pixels>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let Some(Drag::Handle {
            handle,
            from,
            start,
        }) = &self.drag
        else {
            return;
        };
        let view = self.view(window);
        let (from, to) = (view.place(*from), view.place(position));
        let field = handle.field();
        let value = field.get(start) + handle.pull(start, (to.0 - from.0, to.1 - from.1));
        self.set_number(field, value, cx);
    }

    /// The value being changed or pointed at, on the canvas or in the properties.
    pub(super) fn highlighted(&self) -> Option<Field> {
        match &self.drag {
            Some(Drag::Handle { handle, .. }) => Some(handle.field()),
            Some(Drag::Slider(field) | Drag::Number { field, .. }) => Some(*field),
            Some(_) => None,
            None => self.hovered,
        }
    }

    pub(super) fn canvas(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let bounds = Self::canvas_bounds(window);
        let view = self.view(window);
        let ruler = || {
            div()
                .flex()
                .flex_shrink_0()
                .bg(rgb(theme::PANEL))
                .border_color(rgb(theme::RAISED))
        };
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .child(
                ruler()
                    .h(px(RULER))
                    .border_b_1()
                    .child(ruler().w(px(RULER)).border_r_1())
                    .child(self.ruler(view, bounds, true)),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(
                        ruler()
                            .w(px(RULER))
                            .border_r_1()
                            .child(self.ruler(view, bounds, false)),
                    )
                    .child(self.surface(view, bounds, cx)),
            )
            .child(self.status_bar(cx))
            .into_any_element()
    }

    /// Counts crosshair pixels from the aim point, and marks where the pointer is.
    fn ruler(&self, view: View, canvas_bounds: Bounds<Pixels>, across: bool) -> Div {
        let along =
            |position: Point<Pixels>| f32::from(if across { position.x } else { position.y });
        let start = along(canvas_bounds.origin);
        let length = along(canvas_bounds.bottom_right()) - start;
        let zero = along(view.position((0.0, 0.0))) - start;
        let per_pixel = view.zoom / view.scale;
        let steps = [5, 10, 20, 50, 100, 200, 500];
        let wide_enough = |step: &i32| *step as f32 * per_pixel >= 44.0;
        let step = steps.into_iter().find(wide_enough).unwrap_or(1000);
        let distance = step as f32 * per_pixel;
        let first = (-zero / distance).floor() as i32;
        let last = ((length - zero) / distance).ceil() as i32;
        let labels = (first..=last).map(|index| {
            let place = px(zero + index as f32 * distance);
            let label = div()
                .absolute()
                .text_size(px(9.))
                .line_height(px(10.))
                .text_color(rgb(theme::DIM))
                .child((index * step).to_string());
            if across {
                label.left(place + px(3.)).top(px(2.))
            } else {
                label.top(place + px(2.)).left(px(2.))
            }
        });
        let labels: Vec<_> = labels.collect();
        let pointer = self.pointer.map(|(x, y)| if across { x } else { y });
        let ticks = canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let mut tick = |place: f32, depth: f32, color: u32| {
                    let (place, depth) = (px(place), px(depth));
                    let area = if across {
                        let origin = point(bounds.origin.x + place, bounds.bottom() - depth);
                        Bounds::new(origin, size(px(1.), depth))
                    } else {
                        let origin = point(bounds.right() - depth, bounds.origin.y + place);
                        Bounds::new(origin, size(depth, px(1.)))
                    };
                    window.paint_quad(fill(area, rgb(color)));
                };
                for index in first * 5..=last * 5 {
                    let place = zero + index as f32 * distance / 5.0;
                    if index % 5 == 0 {
                        tick(place, 9.0, theme::MARK);
                    } else {
                        tick(place, 4.0, theme::HOVER);
                    }
                }
                if let Some(value) = pointer {
                    tick(zero + value * per_pixel, RULER, theme::ACCENT);
                }
            },
        );
        div()
            .relative()
            .flex_1()
            .h_full()
            .overflow_hidden()
            .child(ticks.absolute().size_full())
            .children(labels)
    }

    fn surface(
        &self,
        view: View,
        canvas_bounds: Bounds<Pixels>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let crosshair = &self.shown_crosshair();
        let look = self.looks[self.config.active].1.clone();
        let drawing = self.pen.tool != Tool::Select;
        let empty = look.is_none() && !drawing;
        let (backdrop, grid) = (self.backdrop, self.grid);
        let hot = self.highlighted().and_then(Handle::of);
        let frame = self.layer.frame(crosshair).filter(|_| !drawing);
        let handles = self.layer.handles().iter();
        let handles: Vec<_> = handles
            .filter(|_| !drawing)
            .filter_map(|handle| Some((handle.position(crosshair)?, hot == Some(*handle))))
            .collect();
        // A shadow of the frame before shows how far things move.
        let before = self
            .frame()
            .checked_sub(1)
            .filter(|_| self.layer == Layer::Drawing)
            .map(|index| self.config.active_crosshair().frame(index).clone())
            .filter(|before| before.pixels().count() <= MOST_SHADOW);
        let current = self.drawing().clone();
        // The pixels that a click would color, or the one under the pointer.
        let stroking = matches!(self.drag, Some(Drag::Stroke { .. }));
        let pixel = self.pointer.filter(|_| self.drag.is_none() || stroking);
        let pixel = pixel.map(|(x, y)| (x.floor() as i32, y.floor() as i32));
        let (touched, pen_size) = match pixel {
            Some(pixel) if drawing => self.pen.touches(pixel),
            _ => (pixel.into_iter().collect(), 1),
        };
        let picture = canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                window.paint_quad(fill(bounds, rgb(backdrop.color())));
                for ((x, y), color) in before.iter().flat_map(Drawing::pixels) {
                    if current.get((x, y)).is_none() {
                        let (left, top) = (x as f32, y as f32);
                        let area = view.area((left, top, left + 1.0, top + 1.0));
                        let [r, g, b] = [color.r, color.g, color.b].map(u32::from);
                        window.paint_quad(fill(area, rgba(r << 24 | g << 16 | b << 8 | 0x40)));
                    }
                }
                preview::paint(look.as_ref(), view.aim, view.zoom, bounds, window);
                if grid {
                    paint_grid(view, backdrop.is_light(), bounds, window);
                }
                if drawing || view.zoom >= PIXEL_ZOOM {
                    for (x, y) in touched {
                        let (left, top, size) = (x as f32, y as f32, pen_size as f32);
                        let area = view.area((left, top, left + size, top + size));
                        if drawing {
                            paint_selection(area, window);
                        } else {
                            let edge = outline(area, rgb(theme::ACCENT), Default::default());
                            window.paint_quad(edge);
                        }
                    }
                }
                if let Some(frame) = frame {
                    paint_selection(view.area(frame), window);
                }
                for (place, hot) in handles {
                    paint_handle(view.position(place), hot, window);
                }
            },
        );
        let cursor = match &self.drag {
            Some(Drag::Handle { .. } | Drag::Pan { .. } | Drag::Move { .. }) => {
                CursorStyle::ClosedHand
            }
            None if hot.is_some() => CursorStyle::OpenHand,
            _ => CursorStyle::Crosshair,
        };
        div()
            .id("canvas")
            .relative()
            .flex_1()
            .h_full()
            .overflow_hidden()
            .cursor(cursor)
            .child(picture.absolute().size_full())
            .children(hot.and_then(|handle| self.handle_label(handle, view, canvas_bounds)))
            .child(self.toolbar(cx))
            .when(empty, |surface| {
                surface.child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(bubble("Empty. Show a layer, or draw with the pencil.")),
                )
            })
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                let place = this.view(window).place(event.position);
                let pixel = |(x, y): (f32, f32)| (x.floor() as i32, y.floor() as i32);
                if this.pointer.map(pixel) != Some(pixel(place)) {
                    this.pointer = Some(place);
                    cx.notify();
                }
                if this.drag.is_none() {
                    let hovered = this.handle_at(event.position, window).map(Handle::field);
                    this.hover(hovered, cx);
                }
            }))
            .on_hover(cx.listener(|this, inside: &bool, _, cx| {
                if !inside {
                    this.pointer = None;
                    if this.drag.is_none() {
                        this.hovered = None;
                    }
                    cx.notify();
                }
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    let last = event.position;
                    let pixel = this.pixel_at(last, window);
                    if this.pen.tool != Tool::Select {
                        this.start_stroke(pixel, false, window, cx);
                        return;
                    }
                    if let Some(handle) = this.handle_at(last, window) {
                        this.start_change(handle.field(), event.click_count, cx);
                        this.drag = Some(Drag::Handle {
                            handle,
                            from: last,
                            start: Box::new(this.config.active_crosshair().clone()),
                        });
                        return;
                    }
                    let view = this.view(window);
                    let reach = 3.0 * view.scale / view.zoom;
                    match Layer::at(view.place(last), reach, &this.shown_crosshair()) {
                        Some(Layer::Drawing) if this.layer == Layer::Drawing => {
                            this.history.seal();
                            this.drag = Some(Drag::Move {
                                from: pixel,
                                start: this.drawing().clone(),
                            });
                        }
                        Some(layer) => this.select_layer(layer, window, cx),
                        None => this.drag = Some(Drag::Pan { last }),
                    }
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    if !matches!(this.pen.tool, Tool::Select | Tool::Picker) {
                        let pixel = this.pixel_at(event.position, window);
                        this.start_stroke(pixel, true, window, cx);
                    }
                }),
            )
            .on_mouse_down(
                MouseButton::Middle,
                cx.listener(|this, event: &MouseDownEvent, _, _| {
                    this.drag = Some(Drag::Pan {
                        last: event.position,
                    });
                }),
            )
            .on_scroll(cx.listener(|this, event: &ScrollEvent, window, cx| {
                let direction = scroll_direction(event);
                if direction != 0 {
                    this.change_zoom(direction, Some(event.position), window, cx);
                }
            }))
            .into_any_element()
    }

    /// The name and value next to a handle in use.
    fn handle_label(
        &self,
        handle: Handle,
        view: View,
        canvas_bounds: Bounds<Pixels>,
    ) -> Option<Div> {
        let crosshair = self.config.active_crosshair();
        let position = view.position(handle.position(crosshair)?) - canvas_bounds.origin;
        let field = handle.field();
        let text = format!("{} {} px", field.label(), field.get(crosshair));
        let furthest = canvas_bounds.size.width - px(130.);
        Some(
            div()
                .absolute()
                .left((position.x + px(14.)).clamp(px(8.), furthest))
                .top((position.y - px(38.)).max(px(8.)))
                .child(bubble(text)),
        )
    }

    fn status_bar(&self, cx: &mut Context<Self>) -> Div {
        let place = match self.pointer {
            Some((x, y)) => format!("X {}, Y {}", x.floor(), y.floor()),
            None => String::new(),
        };
        let whole = self.bitmap().map(|bitmap| {
            let (width, height) = (bitmap.bounds.width(), bitmap.bounds.height());
            format!("Crosshair {width} × {height} px")
        });
        let step = |id: &'static str, icon: &'static str, about: &'static str| {
            icon_button(id, icon, about, true)
                .size(px(24.))
                .text_size(px(10.))
        };
        let word = |id: &'static str| {
            control(id)
                .px(px(8.))
                .h(px(22.))
                .rounded(px(4.))
                .hover(|style| style.text_color(rgb(theme::TEXT)))
        };
        let grid = word("grid")
            .when(self.grid, |grid| {
                grid.bg(rgb(theme::RAISED)).text_color(rgb(theme::TEXT))
            })
            .child("Grid")
            .tooltip(hint("Pixel grid (G)"))
            .on_click(cx.listener(|this, _, _, cx| {
                this.grid ^= true;
                cx.notify();
            }));
        let fit = word("fit")
            .child("Fit")
            .tooltip(hint("Fit the crosshair (F)"))
            .on_click(cx.listener(|this, _, _, cx| this.fit(cx)));
        div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(4.))
            .h(px(STATUS))
            .px(px(8.))
            .bg(rgb(theme::PANEL))
            .border_t_1()
            .border_color(rgb(theme::RAISED))
            .text_size(px(12.))
            .text_color(rgb(theme::DIM))
            .child(div().w(px(160.)).children(whole))
            .child(place)
            .child(div().flex_1())
            .child(grid)
            .child(fit)
            .child(
                step("zoom-out", icon::MINUS, "Zoom out (wheel or -)").on_click(
                    cx.listener(|this, _, window, cx| this.change_zoom(-1, None, window, cx)),
                ),
            )
            .child(
                div()
                    .w(px(48.))
                    .flex()
                    .justify_center()
                    .text_color(rgb(theme::TEXT))
                    .child(format!("{}%", self.current_zoom() * 100)),
            )
            .child(
                step("zoom-in", icon::ADD, "Zoom in (wheel or +)").on_click(
                    cx.listener(|this, _, window, cx| this.change_zoom(1, None, window, cx)),
                ),
            )
    }

    /// Where a crosshair pixel is in the window.
    #[cfg(test)]
    pub(super) fn pixel_middle(&self, (x, y): Place, window: &Window) -> Point<Pixels> {
        let middle = (x as f32 + 0.5, y as f32 + 0.5);
        self.view(window).position(middle)
    }

    /// Where a handle of `crosshair` would be in the window.
    #[cfg(test)]
    pub(super) fn handle_place(
        &self,
        handle: Handle,
        crosshair: &crate::config::Crosshair,
        window: &Window,
    ) -> Point<Pixels> {
        let position = handle.position(crosshair).expect("the part is on");
        self.view(window).position(position)
    }
}

/// Every pixel, stronger every tenth, and the two lines through the aim point.
fn paint_grid(view: View, light: bool, bounds: Bounds<Pixels>, window: &mut Window) {
    let ink = if light { 0x0000_0000 } else { 0xFFFF_FF00 };
    let first = view.place(bounds.origin);
    let last = view.place(bounds.bottom_right());
    let one = px(1.0 / view.scale);
    let mut line = |value: i32, upright: bool, strength: u32| {
        let start = view.position((value as f32, value as f32));
        let area = if upright {
            Bounds::new(
                point(start.x, bounds.origin.y),
                size(one, bounds.size.height),
            )
        } else {
            Bounds::new(
                point(bounds.origin.x, start.y),
                size(bounds.size.width, one),
            )
        };
        window.paint_quad(fill(area, rgba(ink | strength)));
    };
    for (first, last, upright) in [(first.0, last.0, true), (first.1, last.1, false)] {
        for value in first.ceil() as i32..=last as i32 {
            match value {
                0 => line(value, upright, 0x70),
                _ if value % 10 == 0 => line(value, upright, 0x2C),
                _ if view.zoom >= PIXEL_ZOOM => line(value, upright, 0x10),
                _ => {}
            }
        }
    }
}

/// White between black, so it shows on everything.
fn paint_selection(area: Bounds<Pixels>, window: &mut Window) {
    let mut frame = |grow: f32, color: u32| {
        let by = point(px(grow), px(grow));
        let area = Bounds::from_corners(area.origin - by, area.bottom_right() + by);
        window.paint_quad(outline(area, rgb(color), Default::default()));
    };
    frame(1.0, theme::WELL);
    frame(0.0, theme::ACCENT);
}

/// A white square with a dark edge.
fn paint_handle(centre: Point<Pixels>, hot: bool, window: &mut Window) {
    let mut square = |reach: f32, color: u32| {
        let corner = centre - point(px(reach), px(reach));
        let bounds = Bounds::new(corner, size(px(2.0 * reach), px(2.0 * reach)));
        window.paint_quad(fill(bounds, rgb(color)));
    };
    let reach = if hot { 6.0 } else { 4.0 };
    square(reach + 1.0, theme::WELL);
    square(reach, theme::ACCENT);
    if hot {
        square(reach - 3.0, theme::WELL);
    }
}
