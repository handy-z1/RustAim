//! The parts of a crosshair as layers, which can be hidden and selected one by one.

use super::{fields::Field, handles::Handle};
use crate::{
    config::{Crosshair, PartColor},
    images,
    polygon::{self, Polygon},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    Lines,
    Outer,
    Dot,
    Circle,
    Shape,
    Drawing,
    Image,
    Outline,
}

/// Left, top, right and bottom, in crosshair pixels from the aim point.
pub type Frame = (f32, f32, f32, f32);

impl Layer {
    pub const ALL: [Self; 8] = [
        Self::Lines,
        Self::Outer,
        Self::Dot,
        Self::Circle,
        Self::Shape,
        Self::Drawing,
        Self::Image,
        Self::Outline,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Lines => "Lines",
            Self::Outer => "Outer lines",
            Self::Dot => "Dot",
            Self::Circle => "Circle",
            Self::Shape => "Shape",
            Self::Drawing => "Drawing",
            Self::Image => "Picture",
            Self::Outline => "Outline",
        }
    }

    /// The picture's size is not among them, as it is only there with a picture.
    pub fn fields(self) -> &'static [Field] {
        match self {
            Self::Lines => &[
                Field::Length,
                Field::Gap,
                Field::Thickness,
                Field::Count,
                Field::Rotation,
            ],
            Self::Outer => &[Field::OuterLength, Field::OuterGap, Field::OuterThickness],
            Self::Dot => &[Field::DotSize],
            Self::Circle => &[Field::CircleRadius, Field::CircleThickness],
            Self::Shape => &[
                Field::ShapeSize,
                Field::ShapeThickness,
                Field::ShapeRotation,
            ],
            Self::Drawing | Self::Image => &[],
            Self::Outline => &[Field::OutlineThickness],
        }
    }

    pub fn handles(self) -> &'static [Handle] {
        match self {
            Self::Lines => &[Handle::Length, Handle::Gap, Handle::Thickness],
            Self::Outer => &[
                Handle::OuterLength,
                Handle::OuterGap,
                Handle::OuterThickness,
            ],
            Self::Dot => &[Handle::Dot],
            Self::Circle => &[Handle::Circle],
            Self::Shape => &[Handle::Shape],
            Self::Image => &[Handle::Image],
            Self::Drawing | Self::Outline => &[],
        }
    }

    pub fn is_on(self, crosshair: &Crosshair) -> bool {
        match self {
            Self::Lines => crosshair.lines.any(),
            Self::Outer => crosshair.outer.enabled,
            Self::Dot => crosshair.dot.enabled,
            Self::Circle => crosshair.circle.enabled,
            Self::Shape => crosshair.shape.enabled,
            Self::Drawing => crosshair.drawing.enabled,
            Self::Image => crosshair.image.enabled && !crosshair.image.file.is_empty(),
            Self::Outline => crosshair.outline.enabled,
        }
    }

    pub fn toggle(self, crosshair: &mut Crosshair) {
        let on = !self.is_on(crosshair);
        match self {
            Self::Lines => {
                let lines = &mut crosshair.lines;
                (lines.top, lines.bottom, lines.left, lines.right) = (on, on, on, on);
            }
            Self::Outer => crosshair.outer.enabled = on,
            Self::Dot => crosshair.dot.enabled = on,
            Self::Circle => crosshair.circle.enabled = on,
            Self::Shape => crosshair.shape.enabled = on,
            Self::Drawing => crosshair.drawing.enabled = on,
            Self::Image => crosshair.image.enabled = on,
            Self::Outline => crosshair.outline.enabled = on,
        }
    }

    /// The color setting of a part that can differ from the crosshair's.
    pub fn part_color(self, crosshair: &mut Crosshair) -> Option<&mut PartColor> {
        match self {
            Self::Outer => Some(&mut crosshair.outer.color),
            Self::Dot => Some(&mut crosshair.dot.color),
            Self::Circle => Some(&mut crosshair.circle.color),
            Self::Shape => Some(&mut crosshair.shape.color),
            _ => None,
        }
    }

    /// The smallest frame around the layer, if it shows anything.
    pub fn frame(self, crosshair: &Crosshair) -> Option<Frame> {
        if !self.is_on(crosshair) {
            return None;
        }
        match self {
            Self::Lines | Self::Outer | Self::Shape => polygon::frame(&self.polygons(crosshair)),
            Self::Dot => {
                let size = crosshair.dot.size;
                let (start, end) = (-(size / 2) as f32, (size - size / 2) as f32);
                Some((start, start, end, end))
            }
            Self::Circle => {
                let circle = &crosshair.circle;
                let reach = (circle.radius + circle.thickness) as f32;
                // Centred like the lines.
                let end = reach + (crosshair.lines.thickness % 2) as f32;
                Some((-reach, -reach, end, end))
            }
            Self::Drawing => around(crosshair.drawing.pixels().map(|((x, y), _)| {
                let (x, y) = (x as f32, y as f32);
                (x, y, x + 1.0, y + 1.0)
            })),
            Self::Image => {
                let image = &crosshair.image;
                let picture = images::load(&image.file, image.remove_background)?;
                let (width, height) =
                    images::turned_size(picture.fitted(image.size), image.rotation);
                let ends = |side: i32| (-(side / 2) as f32, (side - side / 2) as f32);
                let ((left, right), (top, bottom)) = (ends(width), ends(height));
                Some((left, top, right, bottom))
            }
            Self::Outline => {
                let outlined = |layer: &Self| !matches!(layer, Self::Image | Self::Outline);
                let parts = Self::ALL.into_iter().filter(outlined);
                let width = crosshair.outline.thickness as f32;
                let (left, top, right, bottom) =
                    around(parts.filter_map(|part| part.frame(crosshair)))?;
                Some((left - width, top - width, right + width, bottom + width))
            }
        }
    }

    fn polygons(self, crosshair: &Crosshair) -> Vec<Polygon> {
        match self {
            Self::Lines => polygon::inner_lines(crosshair),
            Self::Outer => polygon::outer_lines(crosshair),
            Self::Shape => polygon::shape(crosshair),
            _ => Vec::new(),
        }
    }

    /// The topmost layer at a place, give or take `reach`.
    pub fn at(place: (f32, f32), reach: f32, crosshair: &Crosshair) -> Option<Self> {
        let order = [
            Self::Drawing,
            Self::Dot,
            Self::Lines,
            Self::Outer,
            Self::Shape,
            Self::Circle,
            Self::Image,
        ];
        let mut order = order.into_iter().filter(|layer| layer.is_on(crosshair));
        order.find(|layer| layer.covers(place, reach, crosshair))
    }

    fn covers(self, (x, y): (f32, f32), reach: f32, crosshair: &Crosshair) -> bool {
        match self {
            Self::Circle => {
                let circle = &crosshair.circle;
                let half = circle.thickness as f32 / 2.0;
                let centre = polygon::middle(crosshair.lines.thickness);
                let distance = (x - centre).hypot(y - centre) - circle.radius as f32 - half;
                distance.abs() <= half + reach
            }
            Self::Lines | Self::Outer | Self::Shape => {
                let distance = polygon::distance(&self.polygons(crosshair), (x, y));
                let shape = &crosshair.shape;
                let hollow = self == Self::Shape && !shape.filled && polygon::is_area(shape.figure);
                distance <= reach && !(hollow && distance < -(shape.thickness as f32) - reach)
            }
            Self::Drawing => {
                let pixel = (x.floor() as i32, y.floor() as i32);
                crosshair.drawing.get(pixel).is_some()
            }
            _ => self
                .frame(crosshair)
                .is_some_and(|(left, top, right, bottom)| {
                    (left - reach..right + reach).contains(&x)
                        && (top - reach..bottom + reach).contains(&y)
                }),
        }
    }
}

fn around(frames: impl Iterator<Item = Frame>) -> Option<Frame> {
    frames.reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crosshair::Shapes;

    #[test]
    fn layers_are_found_where_their_handles_are() {
        let mut crosshair = Crosshair::default();
        crosshair.dot.enabled = true;
        crosshair.outer.enabled = true;
        crosshair.circle.enabled = true;
        crosshair.circle.radius = 30;
        crosshair.shape.enabled = true;
        crosshair.shape.size = 45;
        for layer in Layer::ALL {
            for handle in layer.handles() {
                if let Some(place) = handle.position(&crosshair) {
                    assert_eq!(Layer::at(place, 0.5, &crosshair), Some(layer), "{handle:?}");
                }
            }
        }
        assert_eq!(Layer::at((12.0, 12.0), 0.5, &crosshair), None);
    }

    #[test]
    fn hidden_layers_have_no_frame() {
        let mut crosshair = Crosshair::default();
        for layer in Layer::ALL {
            if layer.is_on(&crosshair) {
                layer.toggle(&mut crosshair);
            }
            assert_eq!(layer.frame(&crosshair), None);
        }
    }

    #[test]
    fn frames_fit_what_is_drawn() {
        for template in crate::templates::all() {
            let drawn = Shapes::new(&template).bounds().unwrap();
            let layers = Layer::ALL.into_iter();
            let frame = around(layers.filter_map(|it| it.frame(&template))).unwrap();
            let edges = [
                (frame.0, drawn.left),
                (frame.1, drawn.top),
                (frame.2, drawn.right),
                (frame.3, drawn.bottom),
            ];
            for (edge, drawn) in edges {
                assert!((edge - drawn as f32).abs() <= 1.5, "{}", template.name);
            }
        }
    }
}
