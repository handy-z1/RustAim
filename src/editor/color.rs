//! The color field: saturation across, brightness down, and a hue strip below.

use gpui::{
    Background, Bounds, Hsla, Pixels, Window, fill, linear_color_stop, linear_gradient, outline,
    point, px, rgb, size,
};

use crate::config::Color;

/// Hue, saturation and value, each from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hsv {
    pub h: f32,
    pub s: f32,
    pub v: f32,
}

impl Hsv {
    /// Grays have no hue and black has no saturation either, so those come from `previous`.
    /// Otherwise the marker would jump while dragging through them.
    pub fn from_color(color: Color, previous: Self) -> Self {
        if previous.rgb() == [color.r, color.g, color.b] {
            return previous;
        }
        let [r, g, b] = [color.r, color.g, color.b].map(|channel| f32::from(channel) / 255.0);
        let max = r.max(g).max(b);
        let range = max - r.min(g).min(b);
        let h = if range == 0.0 {
            previous.h
        } else if max == r {
            ((g - b) / range).rem_euclid(6.0) / 6.0
        } else if max == g {
            ((b - r) / range + 2.0) / 6.0
        } else {
            ((r - g) / range + 4.0) / 6.0
        };
        let s = if max == 0.0 { previous.s } else { range / max };
        Self { h, s, v: max }
    }

    pub fn rgb(self) -> [u8; 3] {
        let channel = |offset: f32| {
            let k = (offset + self.h * 6.0).rem_euclid(6.0);
            let value = self.v * (1.0 - self.s * k.min(4.0 - k).clamp(0.0, 1.0));
            (value * 255.0).round() as u8
        };
        [channel(5.0), channel(3.0), channel(1.0)]
    }

    /// Keeps the opacity of `color`.
    pub fn apply_to(self, color: &mut Color) {
        [color.r, color.g, color.b] = self.rgb();
    }
}

pub fn paint_field(hsv: Hsv, bounds: Bounds<Pixels>, window: &mut Window) {
    let [r, g, b] = Hsv {
        s: 1.0,
        v: 1.0,
        ..hsv
    }
    .rgb();
    let pure = u32::from_be_bytes([0, r, g, b]);
    window.paint_quad(fill(bounds, gradient(90.0, rgb(0xFFFFFF), rgb(pure))).corner_radii(px(6.)));
    let black = Hsla::from(rgb(0));
    window
        .paint_quad(fill(bounds, gradient(180.0, black.opacity(0.0), black)).corner_radii(px(6.)));
    paint_marker(
        bounds.origin.x + bounds.size.width * hsv.s,
        bounds.origin.y + bounds.size.height * (1.0 - hsv.v),
        px(14.),
        bounds,
        window,
    );
}

pub fn paint_hues(hsv: Hsv, bounds: Bounds<Pixels>, window: &mut Window) {
    const HUES: [u32; 7] = [
        0xFF0000, 0xFFFF00, 0x00FF00, 0x00FFFF, 0x0000FF, 0xFF00FF, 0xFF0000,
    ];
    let width = bounds.size.width / 6.0;
    for (index, pair) in HUES.windows(2).enumerate() {
        let origin = point(bounds.origin.x + width * index as f32, bounds.origin.y);
        let part = Bounds::new(origin, size(width, bounds.size.height));
        window.paint_quad(fill(part, gradient(90.0, rgb(pair[0]), rgb(pair[1]))));
    }
    paint_marker(
        bounds.origin.x + bounds.size.width * hsv.h,
        bounds.center().y,
        bounds.size.height,
        bounds,
        window,
    );
}

fn gradient(angle: f32, from: impl Into<Hsla>, to: impl Into<Hsla>) -> Background {
    linear_gradient(
        angle,
        linear_color_stop(from, 0.0),
        linear_color_stop(to, 1.0),
    )
}

/// A white ring with a black edge, visible on every color. Stays inside `bounds`.
fn paint_marker(x: Pixels, y: Pixels, side: Pixels, bounds: Bounds<Pixels>, window: &mut Window) {
    let inside = |value: Pixels, start: Pixels, length: Pixels| {
        (value - side / 2.0).clamp(start, start + length - side)
    };
    let origin = point(
        inside(x, bounds.origin.x, bounds.size.width),
        inside(y, bounds.origin.y, bounds.size.height),
    );
    let outer = Bounds::new(origin, size(side, side));
    let inner = Bounds::new(
        origin + point(px(1.), px(1.)),
        size(side - px(2.), side - px(2.)),
    );
    window.paint_quad(outline(outer, rgb(0x000000), Default::default()).corner_radii(side / 2.0));
    let ring = outline(inner, rgb(0xFFFFFF), Default::default());
    window.paint_quad(ring.corner_radii(side / 2.0).border_widths(px(2.)));
}

#[cfg(test)]
mod tests {
    use super::*;

    const START: Hsv = Hsv {
        h: 0.3,
        s: 0.4,
        v: 0.5,
    };

    fn color(value: u32) -> Color {
        let [_, r, g, b] = value.to_be_bytes();
        Color { r, g, b, a: 255 }
    }

    #[test]
    fn colors_survive_the_round_trip() {
        for value in (0..=0xFFFFFF).step_by(4099).chain([0xFFFFFF, 0xFF0000]) {
            let color = color(value);
            let rgb = Hsv::from_color(color, START).rgb();
            assert_eq!(rgb, [color.r, color.g, color.b], "{value:06X}");
        }
    }

    #[test]
    fn grays_keep_the_hue() {
        let gray = Hsv::from_color(color(0x808080), START);
        assert_eq!((gray.h, gray.s), (START.h, 0.0));
        let black = Hsv::from_color(color(0), START);
        assert_eq!((black.h, black.s, black.v), (START.h, START.s, 0.0));
    }
}
