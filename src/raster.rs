//! Turns crosshair shapes into pixels. The overlay and the editor preview both use
//! this, so the preview always matches the real thing.

use crate::{
    config::{Color, Crosshair},
    crosshair::{Rect, Ring, Shapes, Soft},
    polygon,
};

/// Pixels in premultiplied BGRA, the format layered windows take.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bitmap {
    /// Position relative to the aim point.
    pub bounds: Rect,
    pub pixels: Vec<[u8; 4]>,
}

/// A pixel of a [`Bitmap`] as RGBA without the premultiplied alpha, the format of pictures.
pub fn straight([b, g, r, a]: [u8; 4]) -> [u8; 4] {
    let channel = |value: u8| {
        let whole = u16::from(a).max(1);
        ((u16::from(value) * 255 + whole / 2) / whole).min(255) as u8
    };
    [channel(r), channel(g), channel(b), a]
}

impl Bitmap {
    /// `crosshair` as it shows on the screen, in its [`Crosshair::scale`].
    pub fn of(crosshair: &Crosshair) -> Option<Self> {
        Self::new(&Shapes::new(crosshair)).map(|bitmap| bitmap.scaled(crosshair.scale))
    }

    /// Like [`Self::of`], but only the part `within` a place relative to the aim point, such
    /// as the screen. What is off the screen would only cost memory and time.
    pub fn of_within(crosshair: &Crosshair, within: Rect) -> Option<Self> {
        let times = crosshair.scale.max(1);
        let within = Rect {
            left: within.left.div_euclid(times),
            top: within.top.div_euclid(times),
            right: within.right.div_euclid(times) + 1,
            bottom: within.bottom.div_euclid(times) + 1,
        };
        let bitmap = Self::new_within(&Shapes::new(crosshair), Some(within))?;
        Some(bitmap.scaled(crosshair.scale))
    }

    /// Every pixel as `times` pixels in each direction. The aim point stays where it is.
    pub fn scaled(self, times: i32) -> Self {
        if times <= 1 {
            return self;
        }
        let Rect {
            left,
            top,
            right,
            bottom,
        } = self.bounds;
        let bounds = Rect {
            left: left * times,
            top: top * times,
            right: right * times,
            bottom: bottom * times,
        };
        let width = self.bounds.width() as usize;
        let mut pixels = Vec::with_capacity(self.pixels.len() * (times * times) as usize);
        for row in self.pixels.chunks(width) {
            let wide: Vec<_> = row
                .iter()
                .flat_map(|pixel| std::iter::repeat_n(*pixel, times as usize))
                .collect();
            for _ in 0..times {
                pixels.extend_from_slice(&wide);
            }
        }
        Self { bounds, pixels }
    }

    /// Returns `None` if there is nothing to draw.
    pub fn new(shapes: &Shapes) -> Option<Self> {
        Self::new_within(shapes, None)
    }

    fn new_within(shapes: &Shapes, within: Option<Rect>) -> Option<Self> {
        let mut bounds = shapes.bounds()?;
        if let Some(within) = within {
            bounds = overlap(bounds, within)?;
        }
        let mut bitmap = Self {
            bounds,
            pixels: vec![[0; 4]; (bounds.width() * bounds.height()) as usize],
        };
        if let Some(picture) = &shapes.picture {
            let Rect { left, top, .. } = picture.bounds;
            let rows = picture.pixels.chunks(picture.bounds.width() as usize);
            for (y, row) in (top..).zip(rows) {
                for (x, color) in (left..).zip(row) {
                    bitmap.blend(x, y, *color, 1.0);
                }
            }
        }
        for ring in &shapes.rings {
            bitmap.draw_ring(ring);
        }
        for soft in &shapes.soft {
            bitmap.draw_soft(soft);
        }
        for (rect, color) in &shapes.rects {
            let Some(rect) = overlap(*rect, bitmap.bounds) else {
                continue;
            };
            for y in rect.top..rect.bottom {
                for x in rect.left..rect.right {
                    bitmap.blend(x, y, *color, 1.0);
                }
            }
        }
        for ((x, y), color) in &shapes.drawing {
            bitmap.blend(*x, *y, *color, 1.0);
        }
        Some(bitmap)
    }

    /// Smooth edges: each pixel is covered by how far its centre is inside.
    fn draw_soft(&mut self, soft: &Soft) {
        let covered = |distance: f32| (0.5 - distance).clamp(0.0, 1.0);
        let Some(bounds) = overlap(soft.bounds, self.bounds) else {
            return;
        };
        // Pixels farther than this from a polygon's frame get no color from it.
        let reach = soft.outline.max(0.0) + 1.0;
        let frames: Vec<_> = (soft.polygons.iter())
            .filter_map(|polygon| polygon::frame(std::slice::from_ref(polygon)))
            .map(|(left, top, right, bottom)| {
                (left - reach, top - reach, right + reach, bottom + reach)
            })
            .collect();
        let mut near = Vec::new();
        for y in bounds.top..bounds.bottom {
            let middle = y as f32 + 0.5;
            near.clear();
            near.extend(
                (0..frames.len()).filter(|&i| (frames[i].1..=frames[i].3).contains(&middle)),
            );
            // Only between the frames that reach this row: the rest of a turned crosshair's
            // box is empty.
            let Some((from, to)) = near
                .iter()
                .map(|&i| (frames[i].0, frames[i].2))
                .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
            else {
                continue;
            };
            let from = (from.floor() as i32).max(bounds.left);
            let to = (to.ceil() as i32).min(bounds.right);
            for x in from..to {
                let centre = (x as f32 + 0.5, middle);
                let closest = near
                    .iter()
                    .filter(|&&i| (frames[i].0..=frames[i].2).contains(&centre.0))
                    .map(|&i| polygon::signed(&soft.polygons[i], centre))
                    .reduce(f32::min);
                let Some(mut distance) = closest else {
                    continue;
                };
                if let Some(width) = soft.stroke {
                    distance = distance.max(-distance - width);
                }
                let fill = covered(distance);
                let outline = covered(distance - soft.outline) - fill;
                if outline > 0.0 {
                    // What the fill covers later must not take from the outline now.
                    let share = outline / (1.0 - fill * f32::from(soft.color.a) / 255.0);
                    self.blend(x, y, soft.outline_color, share.min(1.0));
                }
                if fill > 0.0 {
                    self.blend(x, y, soft.color, fill);
                }
            }
        }
    }

    /// Like [`Self::draw_soft`], for circles.
    fn draw_ring(&mut self, ring: &Ring) {
        let bounds = ring.bounds;
        let outer = bounds.width() as f32 / 2.0;
        let inner = outer - ring.thickness as f32;
        let centre = (
            (bounds.left + bounds.right) as f32 / 2.0,
            (bounds.top + bounds.bottom) as f32 / 2.0,
        );
        let Some(bounds) = overlap(bounds, self.bounds) else {
            return;
        };
        for y in bounds.top..bounds.bottom {
            for x in bounds.left..bounds.right {
                let distance = (x as f32 + 0.5 - centre.0).hypot(y as f32 + 0.5 - centre.1);
                let inside = |radius: f32| (radius - distance + 0.5).clamp(0.0, 1.0);
                let coverage = inside(outer) - if inner > 0.0 { inside(inner) } else { 0.0 };
                if coverage > 0.0 {
                    self.blend(x, y, ring.color, coverage);
                }
            }
        }
    }

    fn blend(&mut self, x: i32, y: i32, color: Color, coverage: f32) {
        let Rect {
            left,
            top,
            right,
            bottom,
        } = self.bounds;
        if !(left..right).contains(&x) || !(top..bottom).contains(&y) {
            return;
        }
        let index = (y - self.bounds.top) * self.bounds.width() + x - self.bounds.left;
        let pixel = &mut self.pixels[index as usize];
        let alpha = f32::from(color.a) / 255.0 * coverage;
        for (channel, value) in pixel.iter_mut().zip([color.b, color.g, color.r, 255]) {
            let mixed = f32::from(value) * alpha + f32::from(*channel) * (1.0 - alpha);
            *channel = mixed.round() as u8;
        }
    }
}

/// Where `a` and `b` overlap, if they do.
fn overlap(a: Rect, b: Rect) -> Option<Rect> {
    let rect = Rect {
        left: a.left.max(b.left),
        top: a.top.max(b.top),
        right: a.right.min(b.right),
        bottom: a.bottom.min(b.bottom),
    };
    (rect.left < rect.right && rect.top < rect.bottom).then_some(rect)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Circle, Config, Crosshair, Lines};

    #[test]
    fn scaling_keeps_the_aim_point() {
        let mut crosshair = Crosshair::default();
        crosshair.outline.enabled = false;
        let small = Bitmap::of(&crosshair).unwrap();
        crosshair.scale = 3;
        let big = Bitmap::of(&crosshair).unwrap();
        let at = |bitmap: &Bitmap, x: i32, y: i32| {
            let Rect { left, top, .. } = bitmap.bounds;
            bitmap.pixels[((y - top) * bitmap.bounds.width() + x - left) as usize]
        };
        assert_eq!(big.bounds.width(), 3 * small.bounds.width());
        assert_eq!(big.bounds.left, 3 * small.bounds.left);
        assert_eq!(big.pixels.len(), 9 * small.pixels.len());
        for (x, y) in [(0, -5), (-1, -12), (6, 0), (0, 0)] {
            for (dx, dy) in [(0, 0), (2, 2), (1, 0)] {
                assert_eq!(at(&small, x, y), at(&big, 3 * x + dx, 3 * y + dy));
            }
        }
        assert_eq!(small.clone().scaled(1), small);
    }

    #[test]
    fn rects_fill_whole_pixels() {
        let bitmap = Bitmap::new(&Shapes::new(&Crosshair::default())).unwrap();
        assert_eq!(bitmap.bounds.width(), 26);
        let count = |pixel| bitmap.pixels.iter().filter(|p| **p == pixel).count();
        assert_eq!(count([0, 255, 0, 255]), 64);
        assert_eq!(count([0, 0, 0, 255]), 96);
        assert_eq!(count([0; 4]), 26 * 26 - 160);
    }

    #[test]
    fn colors_are_premultiplied() {
        let mut crosshair = Crosshair::default();
        crosshair.outline.enabled = false;
        crosshair.opacity = 0.5;
        let bitmap = Bitmap::new(&Shapes::new(&crosshair)).unwrap();
        assert!(bitmap.pixels.contains(&[0, 128, 0, 128]));
        for pixel in &bitmap.pixels {
            assert!(pixel[..3].iter().all(|channel| *channel <= pixel[3]));
        }
    }

    #[test]
    fn rings_are_hollow_and_symmetric() {
        let crosshair = Crosshair {
            lines: Lines {
                length: 0,
                ..Lines::default()
            },
            circle: Circle {
                enabled: true,
                radius: 12,
                thickness: 2,
                ..Circle::default()
            },
            ..Crosshair::default()
        };
        let bitmap = Bitmap::new(&Shapes::new(&crosshair)).unwrap();
        let size = bitmap.bounds.width() as usize;
        assert_eq!(size, 30);
        let mut reversed = bitmap.pixels.clone();
        reversed.reverse();
        assert_eq!(bitmap.pixels, reversed);
        assert_eq!(bitmap.pixels[size * size / 2 + size / 2], [0; 4]);
        // Across the middle row: outline, two fill pixels, outline.
        let row = &bitmap.pixels[size * size / 2..][..4];
        assert!(
            row[1][1] > 200 && row[2][1] > 200 && row[0][1] < 60,
            "{row:?}"
        );
    }

    /// Turning by a quarter must give the same picture as not turning at all.
    /// Each pixel looks only at the polygons near it, and gets what looking at all gives.
    #[test]
    fn turned_lines_look_only_where_they_are() {
        let mut crosshair = Crosshair::default();
        crosshair.lines.rotation = 30;
        crosshair.lines.count = 3;
        crosshair.lines.gap = 9;
        crosshair.lines.length = 14;
        let shapes = Shapes {
            soft: Shapes::new(&crosshair).soft,
            ..Shapes::default()
        };
        let soft = &shapes.soft[0];
        assert!(soft.polygons.len() > 1);
        let fast = Bitmap::new(&shapes).unwrap();
        let mut slow = Bitmap {
            bounds: fast.bounds,
            pixels: vec![[0; 4]; fast.pixels.len()],
        };
        let covered = |distance: f32| (0.5 - distance).clamp(0.0, 1.0);
        for y in soft.bounds.top..soft.bounds.bottom {
            for x in soft.bounds.left..soft.bounds.right {
                let distance = polygon::distance(&soft.polygons, (x as f32 + 0.5, y as f32 + 0.5));
                let fill = covered(distance);
                let outline = covered(distance - soft.outline) - fill;
                if outline > 0.0 {
                    let share = outline / (1.0 - fill * f32::from(soft.color.a) / 255.0);
                    slow.blend(x, y, soft.outline_color, share.min(1.0));
                }
                if fill > 0.0 {
                    slow.blend(x, y, soft.color, fill);
                }
            }
        }
        assert_eq!(fast, slow);
    }

    #[test]
    fn only_the_part_on_the_screen_is_drawn() {
        let crosshair = Crosshair::default();
        let whole = Bitmap::of(&crosshair).unwrap();
        let within = Rect {
            left: 0,
            top: -100,
            right: 100,
            bottom: 100,
        };
        let part = Bitmap::of_within(&crosshair, within).unwrap();
        assert_eq!(part.bounds.left, 0);
        assert_eq!(part.bounds.right, whole.bounds.right);
        let width = whole.bounds.width();
        let column = |bitmap: &Bitmap, x: i32| {
            let Rect { left, .. } = bitmap.bounds;
            let width = bitmap.bounds.width();
            (0..bitmap.bounds.height())
                .map(|y| bitmap.pixels[(y * width + x - left) as usize])
                .collect::<Vec<_>>()
        };
        assert!(width > part.bounds.width());
        assert_eq!(column(&part, 3), column(&whole, 3));
        let off = Rect {
            left: 1000,
            top: 1000,
            right: 1100,
            bottom: 1100,
        };
        assert_eq!(Bitmap::of_within(&crosshair, off), None);
    }

    #[test]
    fn turned_lines_match_straight_ones() {
        for (thickness, gap) in [(1, 0), (1, 3), (2, 0), (2, 4), (3, 2)] {
            let mut crosshair = Crosshair::default();
            crosshair.lines.thickness = thickness;
            crosshair.lines.gap = gap;
            crosshair.outline.enabled = false;
            let straight = Bitmap::new(&Shapes::new(&crosshair)).unwrap();
            crosshair.lines.rotation = 90;
            let turned = Bitmap::new(&Shapes::new(&crosshair)).unwrap();
            assert_eq!(straight, turned, "thickness {thickness}, gap {gap}");
        }
    }

    #[test]
    fn shapes_are_hollow_unless_filled() {
        let mut crosshair = Crosshair::default();
        crosshair.lines.length = 0;
        crosshair.shape.enabled = true;
        for figure in crate::config::Figure::ALL {
            crosshair.shape.figure = figure;
            let mut middle = |filled| {
                crosshair.shape.filled = filled;
                let bitmap = Bitmap::new(&Shapes::new(&crosshair)).unwrap();
                let Rect { left, top, .. } = bitmap.bounds;
                let index = -top * bitmap.bounds.width() - left;
                bitmap.pixels[index as usize][3]
            };
            if polygon::is_area(figure) {
                assert_eq!((middle(false), middle(true)), (0, 255), "{figure:?}");
            }
        }
    }

    #[test]
    fn nothing_to_draw() {
        let mut config = Config::default();
        let crosshair = &mut config.presets[0];
        crosshair.lines.length = 0;
        assert_eq!(Bitmap::new(&Shapes::new(crosshair)), None);
    }
}
