//! Crosshairs drawn by hand: colored pixels around the aim point.
//!
//! In the config file a drawing is rows of letters, each standing for a color:
//!
//! ```toml
//! colors = ["#FF0000FF", "#FFFFFFFF"]   # A, B
//! left = -2
//! top = -1
//! rows = ["A..A", ".BB."]
//! ```

use std::{collections::BTreeMap, sync::Arc};

use serde::{Deserialize, Serialize};

use crate::config::Color;

/// How many pixels a drawing can reach from the aim point.
pub const REACH: i32 = 64;

const LETTERS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
const EMPTY: char = '.';

/// Column and row, counted from the aim point as in `crosshair.rs`.
pub type Place = (i32, i32);

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "Rows", into = "Rows")]
pub struct Drawing {
    pub enabled: bool,
    /// By row, then column. Shared with the undo history until it changes.
    pixels: Arc<BTreeMap<Place, Color>>,
}

impl Drawing {
    /// The same picture, on or off.
    pub fn with_enabled(self, enabled: bool) -> Self {
        Self { enabled, ..self }
    }

    pub fn is_empty(&self) -> bool {
        self.pixels.is_empty()
    }

    pub fn get(&self, (x, y): Place) -> Option<Color> {
        self.pixels.get(&(y, x)).copied()
    }

    /// Places outside the drawing's reach are ignored.
    pub fn set(&mut self, (x, y): Place, color: Option<Color>) {
        let inside = -REACH..REACH;
        if !inside.contains(&x) || !inside.contains(&y) || self.get((x, y)) == color {
            return;
        }
        let pixels = Arc::make_mut(&mut self.pixels);
        match color {
            Some(color) => pixels.insert((y, x), color),
            None => pixels.remove(&(y, x)),
        };
    }

    pub fn clear(&mut self) {
        self.pixels = Arc::default();
    }

    pub fn pixels(&self) -> impl Iterator<Item = (Place, Color)> {
        self.pixels.iter().map(|((y, x), color)| ((*x, *y), *color))
    }

    /// The same picture somewhere else. What ends up out of reach is lost.
    pub fn moved(&self, (dx, dy): Place) -> Self {
        let mut moved = Self {
            enabled: self.enabled,
            ..Self::default()
        };
        for ((x, y), color) in self.pixels() {
            moved.set((x + dx, y + dy), Some(color));
        }
        moved
    }

    /// The pixels that a fill at `start` would color: connected and all alike. `None` if
    /// they are empty ones that reach the edge, as filling those would fill everything.
    pub fn area(&self, start: Place) -> Option<Vec<Place>> {
        let inside = -REACH..REACH;
        let alike = self.get(start);
        let mut seen = std::collections::BTreeSet::from([start]);
        let mut next = vec![start];
        while let Some((x, y)) = next.pop() {
            for place in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                if !inside.contains(&place.0) || !inside.contains(&place.1) {
                    alike?;
                } else if self.get(place) == alike && seen.insert(place) {
                    next.push(place);
                }
            }
        }
        Some(seen.into_iter().collect())
    }

    /// Reads a picture from rows of letters, with its middle at the aim point.
    pub fn from_rows(rows: &[&str], colors: &[Color]) -> Self {
        let width = rows.iter().map(|row| row.len()).max().unwrap_or(0);
        Rows {
            enabled: true,
            left: -(width as i32 / 2),
            top: -(rows.len() as i32 / 2),
            colors: colors.to_vec(),
            rows: rows.iter().map(|row| row.to_string()).collect(),
        }
        .into()
    }
}

/// How a drawing is saved.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Rows {
    enabled: bool,
    left: i32,
    top: i32,
    colors: Vec<Color>,
    rows: Vec<String>,
}

/// The letter of each color, in order. Pictures with many colors go on in another alphabet.
fn letters() -> impl Iterator<Item = char> {
    LETTERS.chars().chain('\u{4E00}'..='\u{9FFF}')
}

impl From<Rows> for Drawing {
    fn from(saved: Rows) -> Self {
        let colors: BTreeMap<_, _> = letters().zip(saved.colors).collect();
        let mut drawing = Self {
            enabled: saved.enabled,
            ..Self::default()
        };
        // Offsets far outside must not overflow.
        let start = |value: i32| value.clamp(-10_000, 10_000);
        for (y, row) in (start(saved.top)..).zip(&saved.rows) {
            for (x, letter) in (start(saved.left)..).zip(row.chars()) {
                if let Some(color) = colors.get(&letter) {
                    drawing.set((x, y), Some(*color));
                }
            }
        }
        drawing
    }
}

impl From<Drawing> for Rows {
    fn from(drawing: Drawing) -> Self {
        let places = || drawing.pixels().map(|(place, _)| place);
        let range = |axis: fn(Place) -> i32| {
            let low = places().map(axis).min().unwrap_or(0);
            let high = places().map(axis).max().unwrap_or(-1);
            low..=high
        };
        let (columns, rows) = (range(|place| place.0), range(|place| place.1));
        let mut colors: Vec<Color> = Vec::new();
        let mut known = BTreeMap::new();
        let mut unused = letters();
        let mut letter = |color: Color| {
            let key = [color.r, color.g, color.b, color.a];
            *known.entry(key).or_insert_with(|| {
                colors.push(color);
                unused.next().unwrap_or(EMPTY)
            })
        };
        let rows_of_letters = rows
            .clone()
            .map(|y| {
                let row = columns.clone();
                row.map(|x| drawing.get((x, y)).map_or(EMPTY, &mut letter))
                    .collect()
            })
            .collect();
        Self {
            enabled: drawing.enabled,
            left: *columns.start(),
            top: *rows.start(),
            rows: rows_of_letters,
            colors,
        }
    }
}

/// The pixels of a straight line, ends included.
pub fn line((x0, y0): Place, (x1, y1): Place) -> Vec<Place> {
    let steps = (x1 - x0).abs().max((y1 - y0).abs());
    let at = |from: i32, to: i32, step: i32| {
        from + ((to - from) as f32 * step as f32 / steps.max(1) as f32).round() as i32
    };
    (0..=steps)
        .map(|step| (at(x0, x1, step), at(y0, y1, step)))
        .collect()
}

/// The edge of the box between two corners.
pub fn rectangle(a: Place, b: Place) -> Vec<Place> {
    let corners = [a, (b.0, a.1), b, (a.0, b.1)];
    (0..4)
        .flat_map(|side| line(corners[side], corners[(side + 1) % 4]))
        .collect()
}

/// The ellipse that fills the box between two corners.
pub fn ellipse(a: Place, b: Place) -> Vec<Place> {
    let (left, right) = (a.0.min(b.0), a.0.max(b.0));
    let (top, bottom) = (a.1.min(b.1), a.1.max(b.1));
    let radius = |low: i32, high: i32| (high - low + 1) as f32 / 2.0;
    let (rx, ry) = (radius(left, right), radius(top, bottom));
    let inside = |x: i32, y: i32| {
        let across = (x - left) as f32 + 0.5 - rx;
        let down = (y - top) as f32 + 0.5 - ry;
        (across / rx).powi(2) + (down / ry).powi(2) <= 1.0
    };
    let mut edge = Vec::new();
    for y in top..=bottom {
        for x in left..=right {
            let surrounded = inside(x - 1, y) && inside(x + 1, y);
            if inside(x, y) && !(surrounded && inside(x, y - 1) && inside(x, y + 1)) {
                edge.push((x, y));
            }
        }
    }
    edge
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: Color = Color {
        r: 255,
        g: 0,
        b: 0,
        a: 255,
    };

    fn saved(drawing: &Drawing) -> String {
        toml::to_string(drawing).unwrap()
    }

    #[test]
    fn drawings_survive_saving() {
        let mut drawing = Drawing::default();
        assert_eq!(
            toml::from_str::<Drawing>(&saved(&drawing)),
            Ok(drawing.clone())
        );
        drawing.enabled = true;
        // More colors than there are letters.
        for index in 0..200 {
            let color = Color {
                r: index as u8,
                ..RED
            };
            drawing.set((index % 20 - 13, index / 20 - 3), Some(color));
        }
        drawing.set((40, 40), Some(RED));
        assert_eq!(toml::from_str::<Drawing>(&saved(&drawing)), Ok(drawing));
    }

    #[test]
    fn rows_can_be_written_by_hand() {
        let text = "enabled = true\nleft = -1\ntop = 0\ncolors = [\"#FF0000\"]\n\
                    rows = [\"A\", \".?A\"]";
        let drawing: Drawing = toml::from_str(text).unwrap();
        let places: Vec<_> = drawing.pixels().collect();
        assert_eq!(places, [((-1, 0), RED), ((1, 1), RED)]);
        let far = "left = -2147483648\ntop = 2147483647\ncolors = [\"#FF0000\"]\nrows = [\"AA\"]";
        assert!(toml::from_str::<Drawing>(far).unwrap().is_empty());
    }

    #[test]
    fn pixels_stay_in_reach() {
        let mut drawing = Drawing::default();
        drawing.set((REACH, 0), Some(RED));
        assert!(drawing.is_empty());
        drawing.set((REACH - 1, -REACH), Some(RED));
        assert_eq!(
            drawing.moved((-1, 1)).get((REACH - 2, 1 - REACH)),
            Some(RED)
        );
        assert!(drawing.moved((1, 0)).is_empty());
    }

    #[test]
    fn fills_stop_at_edges() {
        let mut drawing = Drawing::default();
        for place in rectangle((-3, -3), (3, 3)) {
            drawing.set(place, Some(RED));
        }
        assert_eq!(drawing.area((0, 0)).unwrap().len(), 25);
        assert_eq!(drawing.area((3, 0)).unwrap().len(), 24);
        assert_eq!(drawing.area((10, 0)), None);
    }

    #[test]
    fn lines_and_ellipses_are_closed() {
        assert_eq!(line((2, 2), (2, 2)), [(2, 2)]);
        assert_eq!(line((0, 0), (-3, 1)).len(), 4);
        assert_eq!(ellipse((4, 4), (4, 4)), [(4, 4)]);
        let round = ellipse((-5, -5), (4, 4));
        assert!(round.iter().all(|(x, y)| round.contains(&(-1 - x, -1 - y))));
        let mut drawing = Drawing::default();
        for place in round {
            drawing.set(place, Some(RED));
        }
        assert!(drawing.area((0, 0)).is_some());
    }
}
