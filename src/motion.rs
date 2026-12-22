//! Crosshairs that move: by themselves, or apart while the player fires.
//!
//! This only works out how a crosshair looks at one moment. Crosshairs without motion never
//! get here, so they cost nothing.

use std::time::{Duration, Instant};

use crate::{
    config::{self, Color, Crosshair, MAX_FRAMES, MotionKind},
    images,
};

/// How long it takes until firing has spread the lines all the way, and until they are back.
const APART: f32 = 0.35;
const BACK: f32 = 0.25;
/// A single shot moves them at least this far, so that a quick click can be seen.
const FIRST: f32 = 0.35;

/// How far firing has spread the crosshair, from 0 to 1.
#[derive(Debug)]
pub struct Spread {
    level: f32,
    firing: bool,
    /// When `level` was right.
    at: Instant,
}

impl Spread {
    pub fn new(now: Instant) -> Self {
        Self {
            level: 0.0,
            firing: false,
            at: now,
        }
    }

    pub fn fire(&mut self, firing: bool, now: Instant) {
        self.level = self.level(now);
        self.at = now;
        if firing && !self.firing {
            self.level = (self.level + FIRST).min(1.0);
        }
        self.firing = firing;
    }

    pub fn level(&self, now: Instant) -> f32 {
        let since = now.saturating_duration_since(self.at).as_secs_f32();
        let change = if self.firing {
            since / APART
        } else {
            -since / BACK
        };
        (self.level + change).clamp(0.0, 1.0)
    }

    /// Whether it will look different in a moment.
    pub fn is_moving(&self, now: Instant) -> bool {
        let level = self.level(now);
        if self.firing {
            level < 1.0
        } else {
            level > 0.0
        }
    }
}

/// Whether `crosshair` moves by itself.
pub fn moves(crosshair: &Crosshair) -> bool {
    let config::Motion { kind, speed, .. } = crosshair.motion;
    let animated = crosshair.drawing.enabled && crosshair.frame_count() > 1;
    animated
        || (kind != MotionKind::None && speed > 0)
        || images::shown_by(&crosshair.image).is_some_and(|picture| picture.moves())
}

/// Goes to the frames of the drawing and the picture that show at `time`.
pub fn play(crosshair: &mut Crosshair, time: Duration) {
    if let Some(picture) = images::shown_by(&crosshair.image) {
        crosshair.image.frame = picture.frame_at(time);
    }
    let count = crosshair.frame_count();
    if count > 1 {
        let frame = time.as_secs_f64() * f64::from(crosshair.animation.speed);
        *crosshair = crosshair.at_frame((frame as u64 % count as u64) as usize);
    }
}

/// When to look at a crosshair to see all its frames, and how many a second that makes. More
/// than a drawing can have are spread over the whole time.
pub fn samples(crosshair: &Crosshair) -> (Vec<Duration>, i32) {
    let speed = crosshair.animation.speed;
    let drawing = crosshair.frame_count();
    let picture = images::shown_by(&crosshair.image).filter(|picture| picture.moves());
    let (count, length) = match picture {
        Some(picture) => (picture.frame_count().min(MAX_FRAMES), picture.length()),
        None if crosshair.drawing.enabled && drawing > 1 => (
            drawing,
            Duration::from_secs_f64(drawing as f64 / f64::from(speed)),
        ),
        None => return (vec![Duration::ZERO], speed),
    };
    let one = length.div_f64(count as f64);
    // The middle of each frame.
    let times = (0..count).map(|index| one.mul_f64(index as f64 + 0.5));
    let speed = (1.0 / one.as_secs_f64()).round() as i32;
    (times.collect(), speed.clamp(1, 60))
}

/// `crosshair` as it looks `time` after it began to move, spread by `spread` from 0 to 1.
pub fn at(crosshair: &Crosshair, time: Duration, spread: f32) -> Crosshair {
    let mut moved = crosshair.clone();
    play(&mut moved, time);
    let motion = &crosshair.motion;
    let rounds = time.as_secs_f64() * f64::from(motion.speed) / 60.0;
    let round = rounds.fract() as f32;
    // Starts and ends at 0, and is 1 in the middle.
    let wave = (1.0 - (round * std::f32::consts::TAU).cos()) / 2.0;
    match motion.kind {
        MotionKind::None => {}
        MotionKind::Spin => {
            let turn = (round * 360.0) as i32;
            for rotation in [&mut moved.lines.rotation, &mut moved.shape.rotation] {
                *rotation = (*rotation + turn) % 360;
            }
        }
        MotionKind::Pulse => push(&mut moved, wave * motion.reach as f32),
        MotionKind::Fade => moved.opacity *= 1.0 - wave,
        MotionKind::Rainbow => turn_hue(&mut moved, round),
    }
    if crosshair.spread.enabled {
        push(&mut moved, spread * crosshair.spread.reach as f32);
    }
    moved
}

/// Moves the lines away from the centre, and the circle with them.
fn push(crosshair: &mut Crosshair, by: f32) {
    let by = by.round() as i32;
    crosshair.lines.gap += by;
    crosshair.outer.gap += by;
    crosshair.circle.radius += by;
}

fn turn_hue(crosshair: &mut Crosshair, by: f32) {
    let parts = [
        &mut crosshair.outer.color,
        &mut crosshair.dot.color,
        &mut crosshair.circle.color,
        &mut crosshair.shape.color,
    ];
    let own = parts.into_iter().filter_map(|part| part.0.as_mut());
    for color in own.chain([&mut crosshair.color]) {
        *color = with_hue(*color, by);
    }
}

/// `color` with its hue turned by a part of the whole circle. Grays have no hue, so they start
/// from red.
fn with_hue(color: Color, by: f32) -> Color {
    let [r, g, b] = [color.r, color.g, color.b].map(f32::from);
    let (high, low) = (r.max(g).max(b), r.min(g).min(b));
    let range = high - low;
    let (hue, low) = if range < 1.0 {
        (0.0, 0.0)
    } else if high == r {
        ((g - b) / range, low)
    } else if high == g {
        ((b - r) / range + 2.0, low)
    } else {
        ((r - g) / range + 4.0, low)
    };
    let hue = (hue / 6.0 + by).rem_euclid(1.0) * 6.0;
    // Black would stay black.
    let high = if high < 1.0 { 255.0 } else { high };
    let channel = |offset: f32| {
        let place = (hue + offset).rem_euclid(6.0);
        let share = (place.min(4.0 - place)).clamp(0.0, 1.0);
        (low + (high - low) * share).round() as u8
    };
    Color {
        r: channel(2.0),
        g: channel(0.0),
        b: channel(4.0),
        ..color
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::drawing::Drawing;

    const MINUTE: Duration = Duration::from_secs(60);

    fn moving(kind: MotionKind) -> Crosshair {
        let mut crosshair = Crosshair::default();
        crosshair.motion.kind = kind;
        crosshair.motion.speed = 1;
        crosshair.motion.reach = 10;
        crosshair
    }

    #[test]
    fn every_round_ends_where_it_began() {
        let kinds = [
            MotionKind::None,
            MotionKind::Spin,
            MotionKind::Pulse,
            MotionKind::Fade,
            MotionKind::Rainbow,
        ];
        for kind in kinds {
            let crosshair = moving(kind);
            assert_eq!(at(&crosshair, Duration::ZERO, 0.0), crosshair, "{kind:?}");
            assert_eq!(at(&crosshair, MINUTE * 3, 0.0), crosshair, "{kind:?}");
            let changes = at(&crosshair, MINUTE / 3, 0.0) != crosshair;
            assert_eq!(changes, kind != MotionKind::None, "{kind:?}");
        }
    }

    #[test]
    fn drawings_play_their_frames() {
        let mut crosshair = Crosshair::default();
        let color = crosshair.color;
        let frames = (0..3).map(|x| {
            let mut drawing = Drawing::default();
            drawing.set((x, 0), Some(color));
            drawing
        });
        crosshair.set_frames(frames.collect());
        crosshair.animation.speed = 10;
        assert!(!moves(&crosshair));
        crosshair.drawing.enabled = true;
        assert!(moves(&crosshair));
        for (ms, x) in [(0, 0), (99, 0), (101, 1), (250, 2), (301, 0)] {
            let shown = at(&crosshair, Duration::from_millis(ms), 0.0);
            assert!(shown.drawing.get((x, 0)).is_some(), "{ms}");
            // Nothing is drawn again until the next frame.
            assert_eq!(shown, crosshair.at_frame(x as usize));
        }
    }

    #[test]
    fn halfway_round() {
        let half = |kind| at(&moving(kind), MINUTE / 2, 0.0);
        let before = Crosshair::default();
        assert_eq!(half(MotionKind::Spin).lines.rotation, 180);
        assert_eq!(half(MotionKind::Pulse).lines.gap, before.lines.gap + 10);
        assert!(half(MotionKind::Fade).opacity < 0.01);
        // The opposite of green.
        let color = half(MotionKind::Rainbow).color;
        assert_eq!((color.r, color.g, color.b), (255, 0, 255));
    }

    #[test]
    fn hues_go_round() {
        let red = Color {
            r: 255,
            g: 0,
            b: 0,
            a: 90,
        };
        let turned = |color, by| {
            let Color { r, g, b, a } = with_hue(color, by);
            [r, g, b, a]
        };
        assert_eq!(turned(red, 1.0 / 3.0), [0, 255, 0, 90]);
        assert_eq!(turned(red, 2.0 / 3.0), [0, 0, 255, 90]);
        assert_eq!(turned(red, 1.0 / 6.0), [255, 255, 0, 90]);
        let white = Color {
            r: 255,
            g: 255,
            b: 255,
            a: 255,
        };
        assert_eq!(turned(white, 0.0), [255, 0, 0, 255]);
    }

    #[test]
    fn firing_spreads_and_comes_back() {
        let start = Instant::now();
        let later = |ms| start + Duration::from_millis(ms);
        let mut spread = Spread::new(start);
        assert!(!spread.is_moving(later(50)));
        spread.fire(true, start);
        assert_eq!(spread.level(start), FIRST);
        assert!(spread.is_moving(later(50)));
        assert_eq!(spread.level(later(1000)), 1.0);
        assert!(!spread.is_moving(later(1000)));
        spread.fire(false, later(1000));
        assert!(spread.is_moving(later(1001)));
        assert_eq!(spread.level(later(2000)), 0.0);
        assert!(!spread.is_moving(later(2000)));

        let mut crosshair = Crosshair::default();
        crosshair.spread.reach = 8;
        assert_eq!(at(&crosshair, Duration::ZERO, 1.0), crosshair);
        crosshair.spread.enabled = true;
        let gap = at(&crosshair, Duration::ZERO, 1.0).lines.gap;
        assert_eq!(gap, crosshair.lines.gap + 8);
    }
}
