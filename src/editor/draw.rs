//! Drawing on the canvas: the tools, and turning a crosshair into pixels.

use gpui::{
    AnyElement, Bounds, Context, Div, Pixels, Window, canvas, div, fill, point, prelude::*, px,
    rgb, size,
};

use super::{
    Drag, Editor,
    history::Kind,
    layers::Layer,
    theme,
    widgets::{caption, control, hint, icon, row_switch, segment, segments},
};
use crate::{
    config::{Color, Crosshair},
    crosshair::Shapes,
    drawing::{self, Drawing, Place, REACH},
    motion,
    raster::Bitmap,
    templates,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Select,
    Pencil,
    Eraser,
    Line,
    Box,
    Ellipse,
    Fill,
    Picker,
}

impl Tool {
    pub const ALL: [Self; 8] = [
        Self::Select,
        Self::Pencil,
        Self::Eraser,
        Self::Line,
        Self::Box,
        Self::Ellipse,
        Self::Fill,
        Self::Picker,
    ];

    /// Its key, and what it does.
    fn about(self) -> (&'static str, &'static str) {
        match self {
            Self::Select => ("v", "Select and move (V)"),
            Self::Pencil => ("p", "Pencil (P). The right button erases."),
            Self::Eraser => ("e", "Eraser (E)"),
            Self::Line => ("l", "Line (L). Shift keeps it straight."),
            Self::Box => ("r", "Rectangle (R). Shift makes a square."),
            Self::Ellipse => ("o", "Ellipse (O). Shift makes a circle."),
            Self::Fill => ("b", "Fill an area (B)"),
            Self::Picker => ("i", "Pick a color from the canvas (I)"),
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|tool| tool.about().0 == key)
    }

    fn icon(self) -> &'static str {
        match self {
            Self::Select => icon::POINTER,
            Self::Pencil => icon::PENCIL,
            Self::Eraser => icon::ERASER,
            // Drawn by hand, as the symbol font has none.
            Self::Line | Self::Fill => "",
            Self::Box => icon::SQUARE,
            Self::Ellipse => icon::CIRCLE,
            Self::Picker => icon::PICKER,
        }
    }
}

/// What the tools draw with.
pub struct Pen {
    pub tool: Tool,
    pub color: Color,
    size: i32,
    /// Also draws on the other side of the line through the aim point.
    left_right: bool,
    up_down: bool,
}

impl Pen {
    pub fn new(color: Color) -> Self {
        Self {
            tool: Tool::Select,
            color,
            size: 1,
            left_right: false,
            up_down: false,
        }
    }

    /// The top left corners of the squares that a touch at `place` colors, and their size.
    pub fn touches(&self, (x, y): Place) -> (Vec<Place>, i32) {
        let size = match self.tool {
            Tool::Fill | Tool::Picker => 1,
            _ => self.size,
        };
        let (x, y) = (x - size / 2, y - size / 2);
        let mut places = vec![(x, y)];
        if self.tool != Tool::Picker {
            if self.left_right {
                places.push((-x - size, y));
            }
            if self.up_down {
                let below = |(x, y): &Place| (*x, -y - size);
                places.extend(places.iter().map(below).collect::<Vec<_>>());
            }
        }
        (places, size)
    }

    /// Colors or erases everything the pen touches on its way through `places`.
    fn apply(&self, drawing: &mut Drawing, places: &[Place], erase: bool) {
        let color = (!erase).then_some(self.color);
        for place in places {
            let (corners, size) = self.touches(*place);
            for (x, y) in corners {
                for dy in 0..size {
                    (0..size).for_each(|dx| drawing.set((x + dx, y + dy), color));
                }
            }
        }
    }
}

impl Editor {
    pub(super) fn set_tool(&mut self, tool: Tool, window: &mut Window, cx: &mut Context<Self>) {
        if tool != Tool::Select {
            self.select_layer(Layer::Drawing, window, cx);
        }
        self.pen.tool = tool;
        self.hovered = None;
        cx.notify();
    }

    /// Starts using the tool at `place`.
    pub(super) fn start_stroke(
        &mut self,
        place: Place,
        erase: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.history.seal();
        match self.pen.tool {
            Tool::Select => {}
            Tool::Fill => self.fill_area(place, erase, cx),
            Tool::Picker => {
                if let Some(color) = self.color_at(place) {
                    self.pen.color = color;
                    self.pen.tool = Tool::Pencil;
                    self.sync_inputs(window, cx);
                }
            }
            tool => {
                let start = self.drawing().clone();
                self.drag = Some(Drag::Stroke {
                    from: place,
                    last: place,
                    start,
                    erase: erase || tool == Tool::Eraser,
                });
                self.stroke_to(place, false, cx);
            }
        }
    }

    /// Goes on with a stroke. `even` keeps lines straight and boxes square.
    pub(super) fn stroke_to(&mut self, place: Place, even: bool, cx: &mut Context<Self>) {
        let tool = self.pen.tool;
        let Some(Drag::Stroke {
            from,
            last,
            start,
            erase,
        }) = &mut self.drag
        else {
            return;
        };
        let (from, erase) = (*from, *erase);
        let last = std::mem::replace(last, place);
        let to = if even {
            evened(from, place, tool == Tool::Line)
        } else {
            place
        };
        let shape = match tool {
            Tool::Line => Some(drawing::line(from, to)),
            Tool::Box => Some(drawing::rectangle(from, to)),
            Tool::Ellipse => Some(drawing::ellipse(from, to)),
            _ => None,
        };
        let new = match shape {
            // Lines and boxes follow the pointer, so they start over from what was there.
            Some(places) => {
                let mut drawing = start.clone();
                self.pen.apply(&mut drawing, &places, erase);
                drawing
            }
            None => {
                let mut drawing = self.drawing().clone();
                let places = drawing::line(last, place);
                self.pen.apply(&mut drawing, &places, erase);
                drawing
            }
        };
        self.set_drawing(new, cx);
    }

    pub(super) fn set_drawing(&mut self, mut drawing: Drawing, cx: &mut Context<Self>) {
        drawing.enabled = true;
        let frame = self.frame();
        self.edit(Kind::Drawing, cx, |crosshair| {
            crosshair.drawing.enabled = true;
            *crosshair.frame_mut(frame) = drawing;
        });
    }

    fn fill_area(&mut self, place: Place, erase: bool, cx: &mut Context<Self>) {
        let mut drawing = self.drawing().clone();
        let color = (!erase).then_some(self.pen.color);
        for start in self.pen.touches(place).0 {
            let Some(area) = drawing.area(start) else {
                self.say("That area is open. Close its edge to fill it.", cx);
                return;
            };
            area.into_iter().for_each(|place| drawing.set(place, color));
        }
        self.set_drawing(drawing, cx);
        self.history.seal();
    }

    /// The color shown at `place`, without the crosshair's opacity.
    fn color_at(&self, place: Place) -> Option<Color> {
        self.drawing().get(place).or_else(|| {
            let pixels = flat_pixels(&self.shown_crosshair());
            let mut pixels = pixels.into_iter();
            pixels.find(|(other, _)| *other == place).map(|it| it.1)
        })
    }

    /// Replaces the layers with a drawing that looks the same.
    pub(super) fn turn_into_pixels(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let crosshair = self.config.active_crosshair();
        let (times, speed) = motion::samples(crosshair);
        let frames: Vec<_> = times
            .into_iter()
            .map(|time| {
                let mut frame = crosshair.clone();
                motion::play(&mut frame, time);
                flat_pixels(&frame)
            })
            .collect();
        let inside = -REACH..REACH;
        if frames.iter().all(Vec::is_empty) {
            self.say("There is nothing to convert yet.", cx);
            return;
        }
        if !frames
            .iter()
            .flatten()
            .all(|((x, y), _)| inside.contains(x) && inside.contains(y))
        {
            let most = 2 * REACH;
            self.say(
                format!("Too large: a drawing can be {most} × {most} pixels."),
                cx,
            );
            return;
        }
        let frames = frames.into_iter().map(|pixels| {
            let mut drawing = Drawing::default();
            for (place, color) in pixels {
                drawing.set(place, Some(color));
            }
            drawing
        });
        let frames = frames.collect();
        let mut drawn = Crosshair {
            color: crosshair.color,
            opacity: crosshair.opacity,
            offset_x: crosshair.offset_x,
            offset_y: crosshair.offset_y,
            ..templates::blank(&crosshair.name)
        };
        drawn.drawing.enabled = true;
        drawn.set_frames(frames);
        drawn.animation.speed = speed;
        // The outline is part of the pixels now.
        drawn.outline.enabled = false;
        self.edit(Kind::Step, cx, |crosshair| *crosshair = drawn);
        self.set_tool(Tool::Pencil, window, cx);
        self.say_undoable("Every pixel can be changed now.", cx);
    }

    /// The tools, over the top left of the canvas.
    pub(super) fn toolbar(&self, cx: &mut Context<Self>) -> Div {
        let buttons = Tool::ALL.map(|tool| {
            let chosen = self.pen.tool == tool;
            let color = if chosen { theme::DEEP } else { theme::DIM };
            control(("tool", tool as usize))
                .justify_center()
                .size(px(30.))
                .rounded(px(5.))
                .font_family(theme::ICONS)
                .text_size(px(14.))
                .text_color(rgb(color))
                .when(chosen, |button| button.bg(rgb(theme::ACCENT)))
                .when(!chosen, |button| {
                    button.hover(|style| style.bg(rgb(theme::RAISED)).text_color(rgb(theme::TEXT)))
                })
                .child(tool.icon())
                .when(tool == Tool::Line, |button| button.child(line_icon(color)))
                .when(tool == Tool::Fill, |button| button.child(fill_icon(color)))
                .tooltip(hint(tool.about().1))
                .on_click(cx.listener(move |this, _, window, cx| this.set_tool(tool, window, cx)))
        });
        div()
            .absolute()
            .left(px(10.))
            .top(px(10.))
            .occlude()
            .flex()
            .flex_col()
            .gap(px(2.))
            .p(px(4.))
            .rounded(px(8.))
            .bg(rgb(theme::PANEL))
            .border_1()
            .border_color(rgb(theme::RAISED))
            .children(buttons)
    }

    /// The pen's settings, in the drawing's properties.
    pub(super) fn pen_settings(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let sizes = [1, 2, 3, 4, 6].map(|size| {
            segment(
                ("pen", size as usize),
                size.to_string(),
                self.pen.size == size,
            )
            .px(px(0.))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.pen.size = size;
                cx.notify();
            }))
        });
        let size = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .h(px(34.))
            .child(caption("Pen size").w(px(64.)))
            .child(segments().flex_1().children(sizes));
        let left_right = row_switch(
            "left-right",
            "Mirror left and right",
            self.pen.left_right,
            cx.listener(|this, _, _, cx| {
                this.pen.left_right ^= true;
                cx.notify();
            }),
        );
        let up_down = row_switch(
            "up-down",
            "Mirror top and bottom",
            self.pen.up_down,
            cx.listener(|this, _, _, cx| {
                this.pen.up_down ^= true;
                cx.notify();
            }),
        );
        let empty = self.drawing().is_empty();
        let clear = wide_button("clear", "Clear")
            .when(empty, |button| button.opacity(0.4))
            .on_click(cx.listener(|this, _, _, cx| {
                let frame = this.frame();
                this.edit(Kind::Step, cx, |crosshair| {
                    crosshair.frame_mut(frame).clear()
                });
                let animated = this.config.active_crosshair().frame_count() > 1;
                let what = if animated { "frame" } else { "drawing" };
                this.say_undoable(format!("Cleared the {what}."), cx);
            }));
        let convert = wide_button("convert", "Convert to drawing")
            .tooltip(hint(
                "Replaces the layers with one drawing you can edit pixel by pixel. Undo brings them back.",
            ))
            .on_click(cx.listener(|this, _, window, cx| this.turn_into_pixels(window, cx)));
        let buttons = div()
            .flex()
            .gap(px(6.))
            .pt(px(6.))
            .child(clear)
            .child(convert.flex_1());
        vec![
            size.into_any_element(),
            left_right.into_any_element(),
            up_down.into_any_element(),
            buttons.into_any_element(),
        ]
    }
}

pub fn wide_button(id: &'static str, label: &'static str) -> gpui::Stateful<Div> {
    control(id)
        .justify_center()
        .h(px(28.))
        .px(px(12.))
        .rounded(px(6.))
        .text_size(px(12.))
        .bg(rgb(theme::RAISED))
        .hover(|style| style.bg(rgb(theme::HOVER)))
        .child(label)
}

/// A box that is half full.
fn fill_icon(color: u32) -> Div {
    div()
        .size(px(13.))
        .flex()
        .flex_col()
        .justify_end()
        .border_1()
        .border_color(rgb(color))
        .child(div().h(px(6.)).bg(rgb(color)))
}

/// A slanted line.
fn line_icon(color: u32) -> impl IntoElement {
    let picture = canvas(
        |_, _, _| (),
        move |bounds: Bounds<Pixels>, _, window, _| {
            for step in 0..12 {
                let step = px(step as f32);
                let corner = point(bounds.origin.x + step, bounds.bottom() - step - px(2.));
                window.paint_quad(fill(Bounds::new(corner, size(px(2.), px(2.))), rgb(color)));
            }
        },
    );
    picture.size(px(13.))
}

/// Moves `to` so that the line from `from` is level, upright or diagonal, or the box a square.
fn evened(from: Place, to: Place, line: bool) -> Place {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let longer = dx.abs().max(dy.abs());
    if line && dx.abs() > 2 * dy.abs() {
        return (to.0, from.1);
    }
    if line && dy.abs() > 2 * dx.abs() {
        return (from.0, to.1);
    }
    let sign = |value: i32| if value < 0 { -1 } else { 1 };
    (from.0 + longer * sign(dx), from.1 + longer * sign(dy))
}

/// Every visible pixel of a crosshair at full opacity.
fn flat_pixels(crosshair: &Crosshair) -> Vec<(Place, Color)> {
    let solid = Crosshair {
        opacity: 1.0,
        ..crosshair.clone()
    };
    let Some(bitmap) = Bitmap::new(&Shapes::new(&solid)) else {
        return Vec::new();
    };
    let width = bitmap.bounds.width();
    let pixels = (0..).zip(&bitmap.pixels).filter(|(_, pixel)| pixel[3] > 0);
    pixels
        .map(|(index, &[b, g, r, a])| {
            let place = (
                bitmap.bounds.left + index % width,
                bitmap.bounds.top + index / width,
            );
            let straight = |value: u8| {
                let value = (u32::from(value) * 255 + u32::from(a) / 2) / u32::from(a);
                value.min(255) as u8
            };
            let color = Color {
                r: straight(r),
                g: straight(g),
                b: straight(b),
                a,
            };
            (place, color)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pen_mirrors_around_the_aim_point() {
        let mut pen = Pen::new(Crosshair::default().color);
        (pen.left_right, pen.up_down) = (true, true);
        let (mut places, _) = pen.touches((3, 1));
        places.sort_unstable();
        assert_eq!(places, [(-4, -2), (-4, 1), (3, -2), (3, 1)]);
        for size in 1..7 {
            pen.size = size;
            pen.tool = Tool::Pencil;
            let mut drawing = Drawing::default();
            pen.apply(&mut drawing, &[(9, 5)], false);
            assert_eq!(drawing.pixels().count() as i32, 4 * size * size);
            for ((x, y), _) in drawing.pixels() {
                assert!(drawing.get((-1 - x, -1 - y)).is_some());
            }
        }
    }

    #[test]
    fn shift_makes_things_even() {
        assert_eq!(evened((0, 0), (9, 2), true), (9, 0));
        assert_eq!(evened((0, 0), (-9, 8), true), (-9, 9));
        assert_eq!(evened((1, 1), (9, 2), false), (9, 9));
    }

    #[test]
    fn every_tool_has_its_own_key() {
        for tool in Tool::ALL {
            assert_eq!(Tool::from_key(tool.about().0), Some(tool));
        }
        assert_eq!(Tool::from_key("g"), None);
    }
}
