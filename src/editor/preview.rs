//! Draws the crosshair bitmap pixel for pixel: enlarged to edit it, small in the presets.

use std::{rc::Rc, sync::Arc};

use gpui::{Bounds, ContentMask, Pixels, RenderImage, Rgba, Window, fill, point, px, size};
use image::{Frame, RgbaImage};

use crate::{config::Crosshair, crosshair::Shapes, raster::Bitmap};

/// With more areas of one color than this, it is drawn from a texture instead.
const MANY_QUADS: usize = 3000;

/// What a crosshair looks like.
#[derive(Clone)]
pub struct Look {
    pub bitmap: Rc<Bitmap>,
    /// Only for detailed pictures.
    texture: Option<Arc<RenderImage>>,
}

impl Look {
    pub fn new(crosshair: &Crosshair) -> Option<Self> {
        let bitmap = Bitmap::new(&Shapes::new(crosshair))?;
        let rows = bitmap.pixels.chunks(bitmap.bounds.width() as usize);
        let runs: usize = rows.map(|row| row.chunk_by(|a, b| a == b).count()).sum();
        let texture = (runs > MANY_QUADS).then(|| texture(&bitmap)).flatten();
        Some(Self {
            bitmap: Rc::new(bitmap),
            texture,
        })
    }

    /// Frees the memory on the graphics card.
    pub fn discard(self, window: &mut Window) {
        if let Some(texture) = self.texture {
            let _ = window.drop_image(texture);
        }
    }
}

/// Each pixel becomes several, so that smoothing only touches their edges.
fn texture(bitmap: &Bitmap) -> Option<Arc<RenderImage>> {
    let (width, height) = (bitmap.bounds.width(), bitmap.bounds.height());
    let times = (1024 / width.max(height)).clamp(1, 8);
    let mut bytes = Vec::with_capacity((width * height * times * times * 4) as usize);
    for row in bitmap.pixels.chunks(width as usize) {
        let colors = row.iter().map(|pixel| {
            let Rgba { r, g, b, a } = straight(*pixel);
            // Textures are blue first, like the bitmap.
            [b, g, r, a].map(|channel| (channel * 255.0).round() as u8)
        });
        let wide: Vec<u8> = colors
            .flat_map(|color| std::iter::repeat_n(color, times as usize))
            .flatten()
            .collect();
        (0..times).for_each(|_| bytes.extend(&wide));
    }
    let picture = RgbaImage::from_raw((width * times) as u32, (height * times) as u32, bytes)?;
    Some(Arc::new(RenderImage::new(vec![Frame::new(picture)])))
}

pub const MAX_ZOOM: i32 = 40;

/// What is behind the crosshair: plain colors that games have a lot of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backdrop {
    Gray,
    Black,
    White,
    Grass,
    Sand,
    Sky,
}

impl Backdrop {
    pub const ALL: [Self; 6] = [
        Self::Gray,
        Self::Black,
        Self::White,
        Self::Grass,
        Self::Sand,
        Self::Sky,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Gray => "Gray",
            Self::Black => "Black",
            Self::White => "White",
            Self::Grass => "Grass",
            Self::Sand => "Sand",
            Self::Sky => "Sky",
        }
    }

    pub fn color(self) -> u32 {
        match self {
            Self::Gray => 0x3A3A3A,
            Self::Black => 0x0B0B0B,
            Self::White => 0xF2F2F2,
            Self::Grass => 0x4F6B45,
            Self::Sand => 0xB98F5E,
            Self::Sky => 0x9DBCD0,
        }
    }

    /// Lines on it have to be dark.
    pub fn is_light(self) -> bool {
        matches!(self, Self::White | Self::Sand | Self::Sky)
    }
}

/// How far the crosshair reaches from the aim point, on the side where it reaches furthest.
pub fn reach(bitmap: &Bitmap) -> i32 {
    let frame = bitmap.bounds;
    let sides = [-frame.left, -frame.top, frame.right, frame.bottom];
    sides.into_iter().max().unwrap_or(1).max(1)
}

/// The zoom at which the crosshair takes up a good part of `space` screen pixels.
pub fn fitting_zoom(bitmap: Option<&Bitmap>, space: f32) -> i32 {
    // Leaves room around the smallest ones, too.
    let extent = bitmap.map_or(26, |bitmap| 2 * reach(bitmap));
    ((space * 0.5 / extent as f32) as i32).clamp(1, 14)
}

/// Draws with the aim point at `centre`, in physical pixels.
pub fn paint(
    look: Option<&Look>,
    centre: (f32, f32),
    zoom: f32,
    bounds: Bounds<Pixels>,
    window: &mut Window,
) {
    window.with_content_mask(Some(ContentMask { bounds }), |window| {
        let scale = window.scale_factor();
        let snapped = |value: Pixels| (f32::from(value) * scale).round();
        // Physical pixels from the aim point to a place in the window.
        let place = |x: f32, y: f32, width: f32, height: f32| {
            Bounds::new(
                point(px((centre.0 + x) / scale), px((centre.1 + y) / scale)),
                size(px(width / scale), px(height / scale)),
            )
        };
        if let Some(Look { bitmap, texture }) = look {
            let frame = bitmap.bounds;
            let side = |length: Pixels| f32::from(length) * scale / zoom;
            let shown = side(bounds.size.width) * side(bounds.size.height);
            if let Some(texture) = texture
                && shown > MANY_QUADS as f32
            {
                let area = place(
                    frame.left as f32 * zoom,
                    frame.top as f32 * zoom,
                    frame.width() as f32 * zoom,
                    frame.height() as f32 * zoom,
                );
                let corners = Default::default();
                let _ = window.paint_image(area, area, corners, texture.clone(), 0, false);
                return;
            }
            let rows = bitmap.pixels.chunks(frame.width() as usize).enumerate();
            for (row, pixels) in rows {
                let top = (frame.top + row as i32) as f32 * zoom;
                if centre.1 + top + zoom < snapped(bounds.origin.y)
                    || centre.1 + top > snapped(bounds.bottom())
                {
                    continue;
                }
                let mut left = frame.left;
                for run in pixels.chunk_by(|a, b| a == b) {
                    let columns = run.len() as i32;
                    if run[0][3] > 0 {
                        let area = place(left as f32 * zoom, top, columns as f32 * zoom, zoom);
                        window.paint_quad(fill(area, straight(run[0])));
                    }
                    left += columns;
                }
            }
        }
    });
}

/// The middle of `bounds` in physical pixels, on the corner of one.
pub fn aim_point(bounds: Bounds<Pixels>, scale: f32) -> (f32, f32) {
    let middle = |start: Pixels, length: Pixels| {
        let (start, length) = (f32::from(start) * scale, f32::from(length) * scale);
        start.round() + (length / 2.0).floor()
    };
    (
        middle(bounds.origin.x, bounds.size.width),
        middle(bounds.origin.y, bounds.size.height),
    )
}

/// Shows the whole crosshair: shrunk if it is large, up to `largest` times if it is small.
pub fn paint_whole(look: Option<&Look>, largest: f32, bounds: Bounds<Pixels>, window: &mut Window) {
    if let Some(look) = look {
        let side = bounds.size.width.min(bounds.size.height);
        let space = f32::from(side) * window.scale_factor() - 6.0;
        let zoom = whole_zoom(&look.bitmap, largest, space);
        let centre = aim_point(bounds, window.scale_factor());
        paint(Some(look), centre, zoom, bounds, window);
    }
}

fn whole_zoom(bitmap: &Bitmap, largest: f32, space: f32) -> f32 {
    let fit = space / (2 * reach(bitmap)) as f32;
    if fit >= 1.0 {
        fit.floor().min(largest)
    } else {
        fit
    }
}

/// Undoes the bitmap's premultiplied alpha.
pub fn straight([b, g, r, a]: [u8; 4]) -> Rgba {
    if a == 0 {
        return Rgba::default();
    }
    let channel = |value: u8| f32::from(value) / f32::from(a);
    Rgba {
        r: channel(r),
        g: channel(g),
        b: channel(b),
        a: f32::from(a) / 255.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bitmap(length: i32) -> Bitmap {
        let mut crosshair = Crosshair::default();
        crosshair.lines.length = length;
        Bitmap::new(&Shapes::new(&crosshair)).unwrap()
    }

    #[test]
    fn whole_crosshairs_fit() {
        assert_eq!(whole_zoom(&bitmap(1), 2.0, 28.0), 2.0);
        assert_eq!(whole_zoom(&bitmap(8), 2.0, 28.0), 1.0);
        // 45 pixels of line and outline on each side.
        assert_eq!(whole_zoom(&bitmap(40), 2.0, 28.0), 28.0 / 90.0);
    }

    #[test]
    fn only_detailed_pictures_use_a_texture() {
        let mut crosshair = Crosshair::default();
        assert!(Look::new(&crosshair).unwrap().texture.is_none());
        crosshair.drawing.enabled = true;
        for index in 0..8000 {
            let color = crate::config::Color {
                r: (index % 251) as u8,
                ..crosshair.color
            };
            crosshair
                .drawing
                .set((index % 100 - 50, index / 100 - 40), Some(color));
        }
        assert!(Look::new(&crosshair).unwrap().texture.is_some());
    }

    #[test]
    fn zoom_follows_the_size() {
        assert!(fitting_zoom(Some(&bitmap(8)), 500.0) > fitting_zoom(Some(&bitmap(60)), 500.0));
        assert_eq!(fitting_zoom(Some(&bitmap(900)), 500.0), 1);
        assert_eq!(fitting_zoom(None, 0.0), 1);
    }
}
