//! The points on the crosshair that can be pulled to change it.
//!
//! Positions are in crosshair pixels from the aim point, as in `crosshair.rs`.

use super::fields::Field;
use crate::{
    config::Crosshair,
    images,
    polygon::{self, Point, middle},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handle {
    Length,
    Gap,
    Thickness,
    OuterLength,
    OuterGap,
    OuterThickness,
    Dot,
    Circle,
    Shape,
    Image,
}

/// The arm that has the handles: its direction away from the centre, then its length,
/// thickness and gap.
type Arm = (Point, i32, i32, i32);

impl Handle {
    /// When two are equally close, the first one wins.
    pub const ALL: [Self; 10] = [
        Self::Length,
        Self::Gap,
        Self::Dot,
        Self::Thickness,
        Self::OuterLength,
        Self::OuterGap,
        Self::OuterThickness,
        Self::Circle,
        Self::Shape,
        Self::Image,
    ];

    pub fn field(self) -> Field {
        match self {
            Self::Length => Field::Length,
            Self::Gap => Field::Gap,
            Self::Thickness => Field::Thickness,
            Self::Dot => Field::DotSize,
            Self::Circle => Field::CircleRadius,
            Self::OuterLength => Field::OuterLength,
            Self::OuterGap => Field::OuterGap,
            Self::OuterThickness => Field::OuterThickness,
            Self::Shape => Field::ShapeSize,
            Self::Image => Field::ImageSize,
        }
    }

    pub fn of(field: Field) -> Option<Self> {
        Self::ALL.into_iter().find(|handle| handle.field() == field)
    }

    /// `None` if the crosshair doesn't have this part.
    pub fn position(self, crosshair: &Crosshair) -> Option<(f32, f32)> {
        match self {
            Self::Length
            | Self::Gap
            | Self::Thickness
            | Self::OuterLength
            | Self::OuterGap
            | Self::OuterThickness => {
                let ((dx, dy), length, thickness, gap) = self.arm(crosshair)?;
                // Odd widths are centred on the middle of a pixel.
                let half = middle(thickness);
                let start = half + gap as f32;
                let length = length as f32;
                let (along, across) = match self {
                    Self::Length | Self::OuterLength => (start + length, 0.0),
                    Self::Gap | Self::OuterGap => (start, 0.0),
                    _ => (start + length / 2.0, thickness as f32 / 2.0),
                };
                // Turning the direction to the left puts the side of a right arm on top.
                Some((
                    half + dx * along + dy * across,
                    half + dy * along - dx * across,
                ))
            }
            Self::Dot => crosshair.dot.enabled.then(|| {
                let corner = (crosshair.dot.size - crosshair.dot.size / 2) as f32;
                (corner, corner)
            }),
            Self::Circle => crosshair.circle.enabled.then(|| {
                let circle = &crosshair.circle;
                let reach = circle.radius as f32 + circle.thickness as f32 / 2.0;
                let side = reach * std::f32::consts::FRAC_1_SQRT_2;
                (side, -side)
            }),
            Self::Shape => {
                let (x, y) = furthest_corner(crosshair)?;
                let centre = middle(crosshair.lines.thickness);
                Some((centre + x, centre + y))
            }
            Self::Image => {
                let ((width, height), (x, y)) = picture_corner(crosshair)?;
                Some((middle(width) + x, middle(height) + y))
            }
        }
    }

    /// How much pulling from one place to another by `(x, y)` adds to the value.
    pub fn pull(self, crosshair: &Crosshair, (x, y): (f32, f32)) -> i32 {
        let (dx, dy) = self.arm(crosshair).map_or((1.0, 0.0), |arm| arm.0);
        let change = match self {
            Self::Length | Self::Gap | Self::OuterLength | Self::OuterGap => x * dx + y * dy,
            // Both sides move, so the width changes twice as fast.
            Self::Thickness | Self::OuterThickness => 2.0 * (x * dy - y * dx),
            Self::Shape => {
                let (cx, cy) = furthest_corner(crosshair).unwrap_or((1.0, 0.0));
                let distance = cx * cx + cy * cy;
                (x * cx + y * cy) / distance * crosshair.shape.size as f32
            }
            Self::Image => {
                let (cx, cy) = picture_corner(crosshair).map_or((1.0, 0.0), |it| it.1);
                let distance = cx * cx + cy * cy;
                (x * cx + y * cy) / distance * crosshair.image.size as f32
            }
            Self::Dot => x + y,
            Self::Circle => (x - y) * std::f32::consts::FRAC_1_SQRT_2,
        };
        change.round() as i32
    }

    /// The one of `handles` closest to `point`, if one is within `reach`.
    pub fn at(
        point: (f32, f32),
        reach: f32,
        handles: &[Self],
        crosshair: &Crosshair,
    ) -> Option<Self> {
        let distance = |handle: &Self| {
            let (x, y) = handle.position(crosshair)?;
            Some((x - point.0).hypot(y - point.1))
        };
        handles
            .iter()
            .filter_map(|&handle| Some((handle, distance(&handle)?)))
            .filter(|(_, distance)| *distance <= reach)
            .min_by(|(_, a), (_, b)| a.total_cmp(b))
            .map(|(handle, _)| handle)
    }

    fn arm(self, crosshair: &Crosshair) -> Option<Arm> {
        let (lines, outer) = (&crosshair.lines, &crosshair.outer);
        if matches!(
            self,
            Self::OuterLength | Self::OuterGap | Self::OuterThickness
        ) {
            let first = *polygon::outer_directions(lines).first()?;
            let arm = (first, outer.length, outer.thickness, outer.gap);
            outer.enabled.then_some(arm)
        } else {
            let first = *polygon::arm_directions(lines).first()?;
            Some((first, lines.length, lines.thickness, lines.gap))
        }
    }
}

/// The shape's corner that is furthest from its centre, measured from there.
fn furthest_corner(crosshair: &Crosshair) -> Option<Point> {
    let centre = middle(crosshair.lines.thickness);
    // Only its outer edge grows with the size alone.
    let mut thin = crosshair.clone();
    thin.shape.thickness = 0;
    let corners = polygon::shape(&thin).into_iter().flatten();
    let corners = corners.map(|(x, y)| (x - centre, y - centre));
    corners.reduce(|a, b| {
        // Of equally far ones, always the same.
        let further = b.0.hypot(b.1) > a.0.hypot(a.1) * 1.001;
        if further { b } else { a }
    })
}

/// The room the picture takes, and its bottom right corner before it was turned, measured from
/// its middle.
fn picture_corner(crosshair: &Crosshair) -> Option<((i32, i32), Point)> {
    let image = &crosshair.image;
    let picture = images::load(&image.file, image.remove_background)?;
    let fitted = picture.fitted(image.size);
    let (x, y) = (fitted.0 as f32 / 2.0, fitted.1 as f32 / 2.0);
    let (sin, cos) = (image.rotation as f32).to_radians().sin_cos();
    let corner = (x * cos - y * sin, x * sin + y * cos);
    let room = images::turned_size(fitted, image.rotation);
    image.enabled.then_some((room, corner))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn every_part() -> Crosshair {
        let mut crosshair = Crosshair::default();
        crosshair.dot.enabled = true;
        crosshair.circle.enabled = true;
        crosshair.outer.enabled = true;
        crosshair.shape.enabled = true;
        crosshair.shape.size = 40;
        images::tests::use_test_folder();
        crosshair.image.file = images::add(&images::tests::png(80, 40), "handle").unwrap();
        crosshair.image.enabled = true;
        crosshair.image.size = 100;
        crosshair
    }

    #[test]
    fn pulling_a_handle_moves_it_with_the_pointer() {
        for arms in 0..4 {
            let mut crosshair = every_part();
            let lines = &mut crosshair.lines;
            (lines.right, lines.left, lines.bottom) = (arms < 1, arms < 2, arms < 3);
            for handle in Handle::ALL {
                let field = handle.field();
                let before = field.get(&crosshair);
                let from = handle.position(&crosshair).unwrap();
                let mut changed = crosshair.clone();
                field.set(&mut changed, before + 10);
                let to = handle.position(&changed).unwrap();
                let pulled = handle.pull(&crosshair, (to.0 - from.0, to.1 - from.1));
                assert_eq!(pulled, 10, "{handle:?} with arms {arms}");
            }
        }
    }

    #[test]
    fn turned_parts_can_be_pulled_too() {
        let mut crosshair = every_part();
        for (count, figure) in (1..).zip(crate::config::Figure::ALL) {
            (crosshair.lines.count, crosshair.lines.rotation) = (count, 25);
            (crosshair.shape.figure, crosshair.shape.rotation) = (figure, 70);
            crosshair.image.rotation = count * 37;
            for handle in Handle::ALL {
                let from = handle.position(&crosshair).unwrap();
                let mut changed = crosshair.clone();
                let field = handle.field();
                field.set(&mut changed, field.get(&crosshair) + 10);
                let to = handle.position(&changed).unwrap();
                let pulled = handle.pull(&crosshair, (to.0 - from.0, to.1 - from.1));
                // The middle of a picture moves by half a pixel when a side gets odd.
                let off = i32::from(handle == Handle::Image);
                assert!(
                    (pulled - 10).abs() <= off,
                    "{handle:?} of {figure:?}: {pulled}"
                );
            }
        }
    }

    #[test]
    fn only_parts_that_are_on_have_handles() {
        let mut crosshair = Crosshair::default();
        assert_eq!(Handle::Dot.position(&crosshair), None);
        assert_eq!(Handle::Circle.position(&crosshair), None);
        let lines = &mut crosshair.lines;
        (lines.top, lines.bottom, lines.left, lines.right) = (false, false, false, false);
        assert_eq!(
            Handle::at((0.0, 0.0), 1000.0, &Handle::ALL, &crosshair),
            None
        );
    }

    #[test]
    fn the_closest_handle_is_picked() {
        let crosshair = every_part();
        for handle in Handle::ALL {
            let position = handle.position(&crosshair).unwrap();
            assert_eq!(
                Handle::at(position, 1.0, &Handle::ALL, &crosshair),
                Some(handle)
            );
        }
        assert_eq!(
            Handle::at((200.0, 200.0), 5.0, &Handle::ALL, &crosshair),
            None
        );
    }
}
