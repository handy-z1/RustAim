//! Crosshair geometry in whole physical pixels.
//!
//! Coordinates are relative to the aim point: pixel 0 is the first pixel right of
//! (or below) the monitor's centre line. Even sizes straddle that line exactly. Odd
//! sizes can't, so they centre on pixel 0.

use crate::{
    config::{Color, Crosshair, Lines, PartColor},
    images,
    polygon::{self, Polygon},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Rect {
    fn new(left: i32, top: i32, right: i32, bottom: i32) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }

    pub fn width(&self) -> i32 {
        self.right - self.left
    }

    pub fn height(&self) -> i32 {
        self.bottom - self.top
    }

    /// The whole pixels that `frame` touches.
    fn around((left, top, right, bottom): (f32, f32, f32, f32)) -> Self {
        // Sines and cosines are a little off.
        let (low, high) = (
            |value: f32| (value + 0.01).floor() as i32,
            |value: f32| (value - 0.01).ceil() as i32,
        );
        Self::new(low(left), low(top), high(right), high(bottom))
    }

    fn is_empty(&self) -> bool {
        self.width() <= 0 || self.height() <= 0
    }

    fn grow(&self, by: i32) -> Self {
        Self::new(
            self.left - by,
            self.top - by,
            self.right + by,
            self.bottom + by,
        )
    }

    fn union(&self, other: &Self) -> Self {
        Self::new(
            self.left.min(other.left),
            self.top.min(other.top),
            self.right.max(other.right),
            self.bottom.max(other.bottom),
        )
    }

    /// The parts of `self` not covered by `hole`.
    fn subtract(self, hole: &Self) -> impl Iterator<Item = Self> {
        let top = self.top.max(hole.top).min(self.bottom);
        let bottom = self.bottom.min(hole.bottom).max(top);
        let overlaps = self.left < hole.right
            && hole.left < self.right
            && self.top < hole.bottom
            && hole.top < self.bottom;
        let pieces = if overlaps {
            [
                Self::new(self.left, self.top, self.right, top),
                Self::new(self.left, bottom, self.right, self.bottom),
                Self::new(self.left, top, hole.left, bottom),
                Self::new(hole.right, top, self.right, bottom),
            ]
        } else {
            [
                self,
                Self::new(0, 0, 0, 0),
                Self::new(0, 0, 0, 0),
                Self::new(0, 0, 0, 0),
            ]
        };
        pieces.into_iter().filter(|piece| !piece.is_empty())
    }
}

/// A circle outline: `bounds` is its outer edge and `thickness` grows inwards.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ring {
    pub bounds: Rect,
    pub thickness: i32,
    pub color: Color,
}

/// Polygons of one color that count as one shape where they overlap.
#[derive(Clone, Debug, PartialEq)]
pub struct Soft {
    pub bounds: Rect,
    pub polygons: Vec<Polygon>,
    /// How far the color goes in from the edge; `None` fills them.
    pub stroke: Option<f32>,
    pub color: Color,
    pub outline: f32,
    pub outline_color: Color,
}

/// Single pixels, from a drawing or a picture.
#[derive(Clone, Debug, PartialEq)]
pub struct Image {
    pub bounds: Rect,
    /// Row by row.
    pub pixels: Vec<Color>,
}

/// What to draw, from the bottom to the top.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shapes {
    pub picture: Option<Image>,
    pub rings: Vec<Ring>,
    pub soft: Vec<Soft>,
    /// Never overlap each other, so translucent colors blend once per pixel.
    pub rects: Vec<(Rect, Color)>,
    pub drawing: Vec<((i32, i32), Color)>,
}

impl Shapes {
    pub fn new(crosshair: &Crosshair) -> Self {
        let mut shapes = Self::default();
        let fill = fade(crosshair.color, crosshair.opacity);
        let outline_color = fade(crosshair.outline.color, crosshair.opacity);
        let outline = if crosshair.outline.enabled {
            crosshair.outline.thickness
        } else {
            0
        };

        let color_of = |part: PartColor| {
            let color = part.0.unwrap_or(crosshair.color);
            fade(color, crosshair.opacity)
        };
        shapes.picture = picture(crosshair);

        // Straight lines are exact rects. Turned ones need smooth edges.
        let straight = crosshair.lines.count == 4 && crosshair.lines.rotation == 0;
        let solid = solid_rects(crosshair, straight);
        if outline > 0 {
            for (rect, _) in &solid {
                shapes.cover(rect.grow(outline), outline_color);
            }
        }
        for (rect, part) in &solid {
            shapes.cover(*rect, color_of(*part));
        }

        let mut soft = |polygons: Vec<Polygon>, stroke, color| {
            if let Some(frame) = polygon::frame(&polygons) {
                shapes.soft.push(Soft {
                    bounds: Rect::around(frame).grow(outline),
                    polygons,
                    stroke,
                    color,
                    outline: outline as f32,
                    outline_color,
                });
            }
        };
        if !straight {
            soft(polygon::inner_lines(crosshair), None, fill);
            let color = color_of(crosshair.outer.color);
            soft(polygon::outer_lines(crosshair), None, color);
        }
        let shape = &crosshair.shape;
        let hollow = !shape.filled && polygon::is_area(shape.figure);
        if shape.thickness > 0 || !hollow {
            let stroke = hollow.then_some(shape.thickness as f32);
            soft(polygon::shape(crosshair), stroke, color_of(shape.color));
        }

        let drawing = &crosshair.drawing;
        if drawing.enabled {
            shapes.drawing = drawn_outline(crosshair, outline, outline_color);
            let pixels = drawing.pixels();
            shapes
                .drawing
                .extend(pixels.map(|(place, color)| (place, fade(color, crosshair.opacity))));
        }

        let circle = &crosshair.circle;
        if circle.enabled && circle.radius > 0 && circle.thickness > 0 {
            let odd = crosshair.lines.thickness % 2;
            let inner = Rect::new(
                -circle.radius,
                -circle.radius,
                circle.radius + odd,
                circle.radius + odd,
            );
            let outer = inner.grow(circle.thickness);
            if outline > 0 {
                let edge = |bounds, thickness| Ring {
                    bounds,
                    thickness,
                    color: outline_color,
                };
                shapes.rings.push(edge(outer.grow(outline), outline));
                shapes.rings.push(edge(inner, outline.min(circle.radius)));
            }
            shapes.rings.push(Ring {
                bounds: outer,
                thickness: circle.thickness,
                color: color_of(circle.color),
            });
        }
        shapes
    }

    /// The smallest rect holding everything, or `None` if there is nothing to draw.
    pub fn bounds(&self) -> Option<Rect> {
        let rects = self.rects.iter().map(|(rect, _)| *rect);
        let rings = self.rings.iter().map(|ring| ring.bounds);
        let soft = self.soft.iter().map(|soft| soft.bounds);
        let picture = self.picture.iter().map(|picture| picture.bounds);
        let pixel = |((x, y), _): &((i32, i32), Color)| Rect::new(*x, *y, x + 1, y + 1);
        let drawing = self.drawing.iter().map(pixel);
        let all = rects.chain(rings).chain(soft).chain(picture).chain(drawing);
        all.reduce(|a, b| a.union(&b))
    }

    /// Adds `rect` on top, cutting it out of the rects already there.
    fn cover(&mut self, rect: Rect, color: Color) {
        self.rects = std::mem::take(&mut self.rects)
            .into_iter()
            .flat_map(|(below, color)| below.subtract(&rect).map(move |piece| (piece, color)))
            .collect();
        self.rects.push((rect, color));
    }
}

/// The picture in its size on the screen, centred on the aim point.
fn picture(crosshair: &Crosshair) -> Option<Image> {
    let image = &crosshair.image;
    if !image.enabled || image.size <= 0 {
        return None;
    }
    let recolor =
        image
            .recolor
            .then_some([crosshair.color.r, crosshair.color.g, crosshair.color.b]);
    let shown = images::shown(
        &image.file,
        image.remove_background,
        image.size,
        image.rotation,
        recolor,
    )?;
    let (width, height) = (shown.width, shown.height);
    let (left, right) = centred(width);
    let (top, bottom) = centred(height);
    let color = |[r, g, b, a]: [u8; 4]| fade(Color { r, g, b, a }, crosshair.opacity);
    Some(Image {
        bounds: Rect::new(left, top, right, bottom),
        pixels: shown.pixels.iter().copied().map(color).collect(),
    })
}

/// The empty pixels within `width` of the drawing.
fn drawn_outline(crosshair: &Crosshair, width: i32, color: Color) -> Vec<((i32, i32), Color)> {
    let drawn: Vec<(i32, i32)> = crosshair.drawing.pixels().map(|(place, _)| place).collect();
    let (Some(&(first_x, first_y)), true) = (drawn.first(), width > 0) else {
        return Vec::new();
    };
    let frame = drawn.iter().fold(
        (first_x, first_y, first_x, first_y),
        |(left, top, right, bottom), &(x, y)| {
            (left.min(x), top.min(y), right.max(x), bottom.max(y))
        },
    );
    let (left, top) = (frame.0 - width, frame.1 - width);
    let columns = (frame.2 - frame.0 + 1 + 2 * width) as usize;
    let rows = (frame.3 - frame.1 + 1 + 2 * width) as usize;
    let cell = |x: i32, y: i32| (y - top) as usize * columns + (x - left) as usize;
    let mut is_drawn = vec![false; columns * rows];
    for &(x, y) in &drawn {
        is_drawn[cell(x, y)] = true;
    }
    // A square around each pixel is a line across, then a line down: each takes one pass.
    let reach = width as usize;
    let spread = |cells: &[bool], count: usize, step: usize, lines: usize, next: usize| {
        let mut near = vec![false; cells.len()];
        let mut sums = vec![0u32; count + 1];
        for line in 0..lines {
            let at = |i: usize| line * next + i * step;
            for i in 0..count {
                sums[i + 1] = sums[i] + u32::from(cells[at(i)]);
            }
            for i in 0..count {
                let (from, to) = (i.saturating_sub(reach), (i + reach + 1).min(count));
                near[at(i)] = sums[to] > sums[from];
            }
        }
        near
    };
    let across = spread(&is_drawn, columns, 1, rows, columns);
    let near = spread(&across, rows, columns, columns, 1);
    let mut places = Vec::new();
    for x in 0..columns {
        for y in 0..rows {
            let index = y * columns + x;
            if near[index] && !is_drawn[index] {
                places.push(((left + x as i32, top + y as i32), color));
            }
        }
    }
    places
}

/// Dots and straight lines. Which color a part has goes with it.
fn solid_rects(crosshair: &Crosshair, straight: bool) -> Vec<(Rect, PartColor)> {
    let mut rects = Vec::new();
    if straight {
        let lines = &crosshair.lines;
        let same = PartColor(None);
        rects.extend(straight_lines(lines).map(|rect| (rect, same)));
        let outer = &crosshair.outer;
        if outer.enabled {
            let all = !lines.any();
            let outer_lines = Lines {
                length: outer.length,
                thickness: outer.thickness,
                gap: outer.gap,
                top: lines.top || all,
                bottom: lines.bottom || all,
                left: lines.left || all,
                right: lines.right || all,
                ..lines.clone()
            };
            rects.extend(straight_lines(&outer_lines).map(|rect| (rect, outer.color)));
        }
    }
    let dot = &crosshair.dot;
    if dot.enabled && dot.size > 0 {
        let (d0, d1) = centred(dot.size);
        rects.push((Rect::new(d0, d0, d1, d1), dot.color));
    }
    rects
}

fn straight_lines(lines: &Lines) -> impl Iterator<Item = Rect> + use<> {
    let mut rects = Vec::new();

    // Across the arm, and along the arm on the positive and negative sides.
    let (a0, a1) = centred(lines.thickness);
    let odd = lines.thickness % 2;
    // Without a gap, the arms also cover the centre pixel that odd widths have.
    let (positive, negative) = if lines.gap == 0 {
        (0, odd)
    } else {
        (lines.gap + odd, -lines.gap)
    };
    let far_positive = lines.gap + odd + lines.length;
    let far_negative = -lines.gap - lines.length;
    if lines.length > 0 && lines.thickness > 0 {
        if lines.top {
            rects.push(Rect::new(a0, far_negative, a1, negative));
        }
        if lines.bottom {
            rects.push(Rect::new(a0, positive, a1, far_positive));
        }
        if lines.left {
            rects.push(Rect::new(far_negative, a0, negative, a1));
        }
        if lines.right {
            rects.push(Rect::new(positive, a0, far_positive, a1));
        }
    }
    rects.into_iter()
}

fn centred(size: i32) -> (i32, i32) {
    let start = -(size / 2);
    (start, start + size)
}

fn fade(color: Color, opacity: f32) -> Color {
    Color {
        a: (f32::from(color.a) * opacity).round() as u8,
        ..color
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Circle, Config, Dot, Outline};

    fn plain(length: i32, thickness: i32, gap: i32) -> Crosshair {
        Crosshair {
            lines: Lines {
                length,
                thickness,
                gap,
                ..Lines::default()
            },
            outline: Outline {
                enabled: false,
                ..Outline::default()
            },
            ..Crosshair::default()
        }
    }

    fn pixels(shapes: &Shapes) -> Vec<(i32, i32)> {
        let mut pixels: Vec<_> = shapes
            .rects
            .iter()
            .flat_map(|(r, _)| {
                (r.top..r.bottom).flat_map(|y| (r.left..r.right).map(move |x| (x, y)))
            })
            .collect();
        pixels.sort_unstable();
        pixels
    }

    fn assert_no_overlap(shapes: &Shapes) {
        let all = pixels(shapes);
        let mut unique = all.clone();
        unique.dedup();
        assert_eq!(all, unique);
    }

    #[test]
    fn even_thickness_straddles_the_centre_line() {
        let shapes = Shapes::new(&plain(8, 2, 4));
        assert_eq!(shapes.bounds(), Some(Rect::new(-12, -12, 12, 12)));
        assert!(
            pixels(&shapes)
                .iter()
                .all(|(x, y)| pixels(&shapes).contains(&(-1 - x, -1 - y)))
        );
        assert_eq!(shapes.rects[0].0, Rect::new(-1, -12, 1, -4));
    }

    #[test]
    fn odd_thickness_centres_on_one_pixel() {
        for thickness in [1, 3, 5] {
            let shapes = Shapes::new(&plain(8, thickness, 4));
            assert_eq!(shapes.bounds(), Some(Rect::new(-12, -12, 13, 13)));
            let pixels = pixels(&shapes);
            assert!(pixels.iter().all(|(x, y)| pixels.contains(&(-x, -y))));
        }
    }

    #[test]
    fn no_gap_makes_a_solid_plus() {
        for thickness in [1, 2, 3, 4] {
            let shapes = Shapes::new(&plain(5, thickness, 0));
            assert!(pixels(&shapes).contains(&(0, 0)), "thickness {thickness}");
            assert_no_overlap(&shapes);
        }
    }

    #[test]
    fn t_style_has_no_top_arm() {
        let mut crosshair = plain(8, 2, 4);
        crosshair.lines.top = false;
        let shapes = Shapes::new(&crosshair);
        assert_eq!(shapes.rects.len(), 3);
        assert_eq!(shapes.bounds(), Some(Rect::new(-12, -1, 12, 12)));
    }

    #[test]
    fn dot_is_centred() {
        let mut crosshair = plain(0, 2, 0);
        crosshair.dot = Dot {
            enabled: true,
            size: 4,
            ..Dot::default()
        };
        assert_eq!(
            Shapes::new(&crosshair).bounds(),
            Some(Rect::new(-2, -2, 2, 2))
        );
        crosshair.dot.size = 3;
        assert_eq!(
            Shapes::new(&crosshair).bounds(),
            Some(Rect::new(-1, -1, 2, 2))
        );
    }

    #[test]
    fn outline_surrounds_the_fill_without_overlap() {
        let mut crosshair = plain(8, 2, 1);
        let fill_pixels = pixels(&Shapes::new(&crosshair));
        crosshair.outline.enabled = true;
        crosshair.dot.enabled = true;
        let shapes = Shapes::new(&crosshair);
        assert_no_overlap(&shapes);
        assert_eq!(shapes.bounds(), Some(Rect::new(-10, -10, 10, 10)));
        let fill = fade(crosshair.color, 1.0);
        let filled = Shapes {
            rects: shapes
                .rects
                .iter()
                .filter(|(_, color)| *color == fill)
                .copied()
                .collect(),
            ..Shapes::default()
        };
        assert!(
            fill_pixels
                .iter()
                .all(|pixel| pixels(&filled).contains(pixel))
        );
    }

    #[test]
    fn circle_is_symmetric_and_outlined() {
        let mut crosshair = plain(0, 2, 0);
        crosshair.circle = Circle {
            enabled: true,
            radius: 12,
            thickness: 2,
            ..Circle::default()
        };
        assert_eq!(
            Shapes::new(&crosshair).bounds(),
            Some(Rect::new(-14, -14, 14, 14))
        );
        crosshair.outline.enabled = true;
        let shapes = Shapes::new(&crosshair);
        assert_eq!(shapes.rings.len(), 3);
        assert_eq!(shapes.bounds(), Some(Rect::new(-15, -15, 15, 15)));
    }

    #[test]
    fn opacity_scales_alpha_and_nothing_enabled_is_empty() {
        let mut crosshair = plain(8, 2, 4);
        crosshair.opacity = 0.5;
        assert_eq!(Shapes::new(&crosshair).rects[0].1.a, 128);
        assert_eq!(Shapes::new(&plain(0, 2, 4)).bounds(), None);
    }

    #[test]
    fn parts_use_their_own_color() {
        let red = Color {
            r: 255,
            g: 0,
            b: 0,
            a: 255,
        };
        let mut crosshair = plain(4, 2, 4);
        crosshair.outer.enabled = true;
        crosshair.outer.color = PartColor(Some(red));
        let colors = Shapes::new(&crosshair).rects;
        let count = |color| colors.iter().filter(|(_, it)| *it == color).count();
        assert_eq!((count(red), count(crosshair.color)), (4, 4));
    }

    #[test]
    fn outer_lines_need_no_inner_ones() {
        let mut crosshair = plain(4, 2, 4);
        let lines = &mut crosshair.lines;
        (lines.top, lines.bottom, lines.left, lines.right) = (false, false, false, false);
        crosshair.outer.enabled = true;
        assert_eq!(Shapes::new(&crosshair).rects.len(), 4);
        crosshair.lines.rotation = 45;
        assert_eq!(Shapes::new(&crosshair).soft[0].polygons.len(), 4);
    }

    #[test]
    fn drawings_get_an_outline() {
        let mut crosshair = plain(0, 2, 0);
        crosshair.drawing.enabled = true;
        crosshair.drawing.set((3, 3), Some(crosshair.color));
        assert_eq!(Shapes::new(&crosshair).drawing.len(), 1);
        crosshair.outline.enabled = true;
        let shapes = Shapes::new(&crosshair);
        assert_eq!(shapes.drawing.len(), 9);
        assert_eq!(shapes.bounds(), Some(Rect::new(2, 2, 5, 5)));
    }

    #[test]
    fn default_presets_all_draw_something() {
        for preset in &Config::default().presets {
            let shapes = Shapes::new(preset);
            assert!(shapes.bounds().is_some(), "{}", preset.name);
            assert_no_overlap(&shapes);
        }
    }
}
