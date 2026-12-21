//! Shapes with slanted or curved edges: turned lines, triangles, stars, hearts and others.
//!
//! Places are in pixels from the aim point, with y going down.

use std::f32::consts::{FRAC_1_SQRT_2, PI, TAU};

use crate::config::{Crosshair, Figure, Lines};

pub type Point = (f32, f32);
pub type Polygon = Vec<Point>;

/// The unit vector `degrees` clockwise from straight up.
pub fn direction(degrees: f32) -> Point {
    let (sin, cos) = degrees.to_radians().sin_cos();
    // Straight lines have to stay exactly straight.
    let exact = |value: f32| if value.abs() < 1e-5 { 0.0 } else { value };
    (exact(sin), exact(-cos))
}

/// Where the arms of `lines` point. The right one comes first if there is one, as that is
/// where handles are easiest to reach.
pub fn arm_directions(lines: &Lines) -> Vec<Point> {
    let turn = lines.rotation as f32;
    if lines.count == 4 {
        let arms = [
            (lines.right, 90.0),
            (lines.left, 270.0),
            (lines.bottom, 180.0),
            (lines.top, 0.0),
        ];
        let shown = arms.into_iter().filter(|(on, _)| *on);
        return shown.map(|(_, angle)| direction(angle + turn)).collect();
    }
    if !lines.any() {
        return Vec::new();
    }
    let step = 360.0 / lines.count.max(1) as f32;
    (0..lines.count)
        .map(|arm| direction(arm as f32 * step + turn))
        .collect()
}

/// Outer lines point where the inner ones do, or in all four directions without them.
pub fn outer_directions(lines: &Lines) -> Vec<Point> {
    if lines.any() {
        return arm_directions(lines);
    }
    let all = Lines {
        top: true,
        bottom: true,
        left: true,
        right: true,
        ..lines.clone()
    };
    arm_directions(&all)
}

/// Half a pixel for odd widths, which are centred on the middle of one.
pub fn middle(width: i32) -> f32 {
    (width % 2) as f32 / 2.0
}

/// One bar for each direction, starting `gap` from the centre.
fn bars(directions: &[Point], length: i32, thickness: i32, gap: i32) -> Vec<Polygon> {
    if length <= 0 || thickness <= 0 {
        return Vec::new();
    }
    let centre = middle(thickness);
    let side = thickness as f32 / 2.0;
    // Without a gap, the arms also cover the centre pixel that odd widths have.
    let near = if gap == 0 {
        -centre
    } else {
        centre + gap as f32
    };
    let far = centre + (gap + length) as f32;
    let bar = |&(dx, dy): &Point| {
        let corner = |along: f32, across: f32| {
            (
                centre + dx * along - dy * across,
                centre + dy * along + dx * across,
            )
        };
        vec![
            corner(near, -side),
            corner(far, -side),
            corner(far, side),
            corner(near, side),
        ]
    };
    directions.iter().map(bar).collect()
}

pub fn inner_lines(crosshair: &Crosshair) -> Vec<Polygon> {
    let lines = &crosshair.lines;
    let directions = arm_directions(lines);
    bars(&directions, lines.length, lines.thickness, lines.gap)
}

pub fn outer_lines(crosshair: &Crosshair) -> Vec<Polygon> {
    let outer = &crosshair.outer;
    if !outer.enabled {
        return Vec::new();
    }
    let directions = outer_directions(&crosshair.lines);
    bars(&directions, outer.length, outer.thickness, outer.gap)
}

/// The outside edges of the crosshair's shape.
pub fn shape(crosshair: &Crosshair) -> Vec<Polygon> {
    let shape = &crosshair.shape;
    if !shape.enabled || shape.size <= 0 {
        return Vec::new();
    }
    let centre = middle(crosshair.lines.thickness);
    let (right, down) = (
        direction(90.0 + shape.rotation as f32),
        direction(180.0 + shape.rotation as f32),
    );
    let size = shape.size as f32;
    let width = (shape.thickness as f32).clamp(0.0, size);
    let place = |(x, y): Point| {
        (
            centre + x * right.0 + y * down.0,
            centre + x * right.1 + y * down.1,
        )
    };
    let figure = figure(shape.figure, size, width);
    let polygons = figure.into_iter();
    polygons
        .map(|polygon| polygon.into_iter().map(place).collect())
        .collect()
}

/// Whether a figure is an area that can be filled or left hollow. The others are strokes.
pub fn is_area(figure: Figure) -> bool {
    !matches!(figure, Figure::Chevron | Figure::Corners | Figure::Arcs)
}

fn figure(figure: Figure, size: f32, width: f32) -> Vec<Polygon> {
    let regular = |corners: u8, first: f32| {
        let step = 360.0 / f32::from(corners);
        let corners = (0..corners).map(|corner| f32::from(corner) * step + first);
        corners
            .map(|angle| scaled(direction(angle), size))
            .collect()
    };
    match figure {
        Figure::Triangle => vec![regular(3, 0.0)],
        Figure::Diamond => vec![regular(4, 0.0)],
        Figure::Hexagon => vec![regular(6, 0.0)],
        Figure::Square => vec![vec![
            (-size, -size),
            (size, -size),
            (size, size),
            (-size, size),
        ]],
        Figure::Star => {
            let corners = (0..10).map(|corner| {
                let reach = if corner % 2 == 0 { size } else { size * 0.42 };
                scaled(direction(corner as f32 * 36.0), reach)
            });
            vec![corners.collect()]
        }
        Figure::Heart => {
            const STEPS: i32 = 40;
            let points = (0..STEPS).map(|step| {
                let t = step as f32 / STEPS as f32 * TAU;
                let x = 16.0 * t.sin().powi(3);
                let y = 13.0 * t.cos()
                    - 5.0 * (2.0 * t).cos()
                    - 2.0 * (3.0 * t).cos()
                    - (4.0 * t).cos();
                // The curve reaches from 12 above to 17 below its middle.
                (x / 16.0 * size, (-y - 2.5) / 16.0 * size)
            });
            vec![points.collect()]
        }
        // The tip is at the aim point.
        Figure::Chevron => {
            let depth = width / FRAC_1_SQRT_2;
            vec![vec![
                (0.0, 0.0),
                (size, size),
                (size, size + depth),
                (0.0, depth),
                (-size, size + depth),
                (-size, size),
            ]]
        }
        Figure::Corners => {
            let end = (size * 0.4).round();
            let corner = [
                (size, size),
                (end, size),
                (end, size - width),
                (size - width, size - width),
                (size - width, end),
                (size, end),
            ];
            [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
                .map(|(x, y)| {
                    corner
                        .iter()
                        .map(|point| (x * point.0, y * point.1))
                        .collect()
                })
                .into()
        }
        Figure::Arcs => {
            const STEPS: i32 = 10;
            let arc = |quarter: i32| {
                let point = |step: i32, reach: f32| {
                    let across = step as f32 / STEPS as f32 * 50.0 + 20.0;
                    scaled(direction(quarter as f32 * 90.0 + across), reach)
                };
                let outside = (0..=STEPS).map(|step| point(step, size));
                let inside = (0..=STEPS).rev().map(|step| point(step, size - width));
                outside.chain(inside).collect()
            };
            (0..4).map(arc).collect()
        }
    }
}

fn scaled((x, y): Point, by: f32) -> Point {
    (x * by, y * by)
}

/// How far `point` is from the edge of the closest polygon; negative inside.
pub fn distance(polygons: &[Polygon], point: Point) -> f32 {
    let each = polygons.iter().map(|polygon| signed(polygon, point));
    each.fold(f32::INFINITY, f32::min)
}

/// Like [`distance`], for one polygon.
pub fn signed(polygon: &[Point], (px, py): Point) -> f32 {
    let mut closest = f32::INFINITY;
    let mut inside = false;
    let mut from = polygon[polygon.len() - 1];
    for &to in polygon {
        let (ex, ey) = (to.0 - from.0, to.1 - from.1);
        let (wx, wy) = (px - from.0, py - from.1);
        let length = ex * ex + ey * ey;
        let along = if length > 0.0 {
            ((wx * ex + wy * ey) / length).clamp(0.0, 1.0)
        } else {
            0.0
        };
        closest = closest.min((wx - ex * along).hypot(wy - ey * along));
        if (from.1 > py) != (to.1 > py) && px < from.0 + (py - from.1) / ey * ex {
            inside = !inside;
        }
        from = to;
    }
    if inside { -closest } else { closest }
}

/// Left, top, right and bottom, or `None` without polygons.
pub fn frame(polygons: &[Polygon]) -> Option<(f32, f32, f32, f32)> {
    let points = polygons.iter().flatten();
    points
        .map(|&(x, y)| (x, y, x, y))
        .reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3)))
}

/// Keeps angles between 0 and 359.
pub fn full_turn(degrees: i32) -> i32 {
    degrees.rem_euclid((PI.to_degrees() * 2.0) as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distances_are_negative_inside() {
        let square = figure(Figure::Square, 4.0, 1.0);
        assert_eq!(distance(&square, (0.0, 0.0)), -4.0);
        assert_eq!(distance(&square, (6.0, 1.0)), 2.0);
        assert_eq!(distance(&[], (0.0, 0.0)), f32::INFINITY);
    }

    #[test]
    fn every_figure_stays_about_its_size() {
        for figure in Figure::ALL {
            let mut crosshair = Crosshair::default();
            crosshair.shape.enabled = true;
            crosshair.shape.figure = figure;
            crosshair.shape.size = 20;
            let (left, top, right, bottom) = frame(&shape(&crosshair)).unwrap();
            assert!(left >= -20.0 && right <= 20.0, "{figure:?}");
            assert!(top >= -20.0 && bottom <= 24.0, "{figure:?}");
            assert!((left + right).abs() < 0.01, "{figure:?} is even");
        }
    }

    #[test]
    fn any_number_of_arms() {
        let mut lines = Lines::default();
        for count in 1..=12 {
            lines.count = count;
            assert_eq!(arm_directions(&lines).len(), count as usize);
        }
        lines.count = 4;
        lines.top = false;
        assert_eq!(arm_directions(&lines).len(), 3);
        assert_eq!(full_turn(-90), 270);
    }
}
