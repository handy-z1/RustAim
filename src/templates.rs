//! Ready-made crosshairs to start from.

use crate::{
    config::{Circle, Color, Crosshair, Dot, Figure, Lines, OuterLines, PartColor, Shape},
    drawing::Drawing,
};

const GREEN: u32 = 0x00FF00;
const CYAN: u32 = 0x00FFFF;
const WHITE: u32 = 0xFFFFFF;
const YELLOW: u32 = 0xFFEB3B;
const ORANGE: u32 = 0xFF8000;
const PINK: u32 = 0xFF4FD8;
const RED: u32 = 0xFF3B30;
const BLACK: u32 = 0x000000;
/// The color of the dot in RustAim's logo.
const OXIDE: u32 = 0xFF5A1F;
/// Rust's own rust color.
const RUST: u32 = 0xCE422B;
const CRAB: u32 = 0xFF6A2A;

/// Length, thickness and gap.
type Arms = (i32, i32, i32);

pub fn groups() -> Vec<(&'static str, Vec<Crosshair>)> {
    let lines = vec![
        cross("Classic", GREEN, (8, 2, 4)),
        cross("Compact", CYAN, (4, 2, 2)),
        without_outline(cross("Hairline", GREEN, (6, 1, 3))),
        cross("Solid plus", WHITE, (6, 2, 0)),
        cross("Wide open", YELLOW, (6, 2, 12)),
        cross("Heavy", RED, (10, 4, 5)),
        with_dot(cross("Cross and dot", CYAN, (6, 2, 5)), 2, None),
        with_dot(cross("Red center", WHITE, (7, 2, 5)), 4, Some(RED)),
        with_dot(cross("Pinpoint", PINK, (3, 2, 6)), 2, None),
        t_style(cross("T-style", GREEN, (8, 2, 4))),
        t_style(with_dot(cross("T and dot", WHITE, (8, 2, 5)), 2, None)),
        sides(cross("Bracket", YELLOW, (10, 2, 8)), 2),
        with_outer(cross("Double", CYAN, (5, 2, 3)), (3, 2, 12), None),
        with_outer(cross("Duplex", GREEN, (10, 1, 2)), (10, 4, 13), None),
        turned(cross("X", RED, (8, 2, 4)), 4, 45),
        turned(cross("Three way", WHITE, (9, 2, 4)), 3, 0),
        turned(cross("Upturned", ORANGE, (9, 2, 4)), 3, 60),
        turned(cross("Asterisk", YELLOW, (7, 2, 4)), 6, 0),
    ];
    let round = vec![
        dot("Micro dot", RED, 2),
        dot("Dot", GREEN, 4),
        dot("Big dot", WHITE, 8),
        with_circle(dot("Red dot sight", RED, 2), 14, 1, None),
        with_circle(dot("Circle", GREEN, 4), 12, 2, None),
        with_circle(cross("Scope", WHITE, (12, 1, 6)), 24, 1, None),
        with_circle(dot("Shotgun", YELLOW, 2), 34, 2, None),
        with_circle(cross("Target", RED, (4, 2, 14)), 12, 2, Some(WHITE)),
        with_circle(turned(cross("Wheel", CYAN, (8, 1, 4)), 8, 0), 16, 2, None),
        figure(dot("Broken ring", CYAN, 2), Figure::Arcs, 14, 2, None),
        figure(dot("Holographic", RED, 2), Figure::Arcs, 22, 3, None),
        with_circle(blank_in("Ring", WHITE), 8, 2, None),
    ];
    let shapes = vec![
        figure(blank_in("Chevron", RED), Figure::Chevron, 10, 3, None),
        figure(dot("Triangle", GREEN, 2), Figure::Triangle, 14, 2, None),
        figure(dot("Diamond", CYAN, 2), Figure::Diamond, 13, 2, None),
        figure(dot("Square", WHITE, 2), Figure::Square, 11, 2, None),
        figure(dot("Hexagon", ORANGE, 2), Figure::Hexagon, 13, 2, None),
        figure(dot("Corners", YELLOW, 2), Figure::Corners, 13, 2, None),
        figure(
            cross("Viewfinder", WHITE, (4, 2, 3)),
            Figure::Corners,
            16,
            2,
            None,
        ),
        figure(dot("Star", YELLOW, 2), Figure::Star, 16, 2, None),
        figure(blank_in("Heart", PINK), Figure::Heart, 12, 2, None),
        filled(figure(blank_in("Love", RED), Figure::Heart, 9, 2, None)),
        filled(figure(blank_in("Gem", CYAN), Figure::Diamond, 7, 2, None)),
        figure(
            cross("Arrow nest", GREEN, (6, 2, 6)),
            Figure::Diamond,
            20,
            2,
            Some(WHITE),
        ),
    ];
    let drawn = vec![
        picture("Smiley", YELLOW, &SMILEY, &[YELLOW, BLACK]),
        picture("Skull", WHITE, &SKULL, &[WHITE, BLACK]),
        picture("Cat", ORANGE, &CAT, &[ORANGE, BLACK, PINK]),
        picture("Flower", PINK, &FLOWER, &[PINK, YELLOW]),
        picture("Waffle", CYAN, &WAFFLE, &[CYAN]),
        picture("Pointer", WHITE, &POINTER, &[WHITE]),
        picture("RustAim", WHITE, &RUSTAIM, &[WHITE, OXIDE]),
        picture("Rust", RUST, &RUST_GEAR, &[RUST]),
        picture("Crab", CRAB, &CRAB_ART, &[CRAB, BLACK]),
    ];
    vec![
        ("Lines", lines),
        ("Dots and circles", round),
        ("Shapes", shapes),
        ("Drawings", drawn),
    ]
}

#[cfg(test)]
pub fn all() -> Vec<Crosshair> {
    let groups = groups().into_iter();
    groups.flat_map(|(_, crosshairs)| crosshairs).collect()
}

const SMILEY: [&str; 12] = [
    "...AAAAAA...",
    ".AAAAAAAAAA.",
    ".AAAAAAAAAA.",
    "AAABBAABBAAA",
    "AAABBAABBAAA",
    "AAAAAAAAAAAA",
    "AAAAAAAAAAAA",
    "AABAAAAAABAA",
    "AAABAAAABAAA",
    ".AAABBBBAAA.",
    ".AAAAAAAAAA.",
    "...AAAAAA...",
];

const SKULL: [&str; 12] = [
    "..AAAAAAAA..",
    ".AAAAAAAAAA.",
    "AAAAAAAAAAAA",
    "AABBBAABBBAA",
    "AABBBAABBBAA",
    "AABBBAABBBAA",
    "AAAAABBAAAAA",
    ".AAAAAAAAAA.",
    "..AAAAAAAA..",
    "..ABABBABA..",
    "..AAAAAAAA..",
    "...AA..AA...",
];

const CAT: [&str; 12] = [
    "A..........A",
    "AA........AA",
    "AAA......AAA",
    "AAAAAAAAAAAA",
    "AAAAAAAAAAAA",
    "AABBAAAABBAA",
    "AABBAAAABBAA",
    "AAAAACCAAAAA",
    "AAABAAAABAAA",
    ".AAABBBBAAA.",
    "..AAAAAAAA..",
    "....AAAA....",
];

const FLOWER: [&str; 12] = [
    "....AAAA....",
    "...AAAAAA...",
    "...AAAAAA...",
    ".AAAAAAAAAA.",
    "AAAABBBBAAAA",
    "AAAABBBBAAAA",
    "AAAABBBBAAAA",
    "AAAABBBBAAAA",
    ".AAAAAAAAAA.",
    "...AAAAAA...",
    "...AAAAAA...",
    "....AAAA....",
];

const WAFFLE: [&str; 10] = [
    "AA..AA..AA",
    "AA..AA..AA",
    "..........",
    "..........",
    "AA..AA..AA",
    "AA..AA..AA",
    "..........",
    "..........",
    "AA..AA..AA",
    "AA..AA..AA",
];

/// Its tip is in the middle, so that it points at the aim point.
const POINTER: [&str; 22] = [
    "......................",
    "......................",
    "......................",
    "......................",
    "......................",
    "......................",
    "......................",
    "......................",
    "......................",
    "......................",
    "......................",
    "...........A..........",
    "...........AA.........",
    "...........AAA........",
    "...........AAAA.......",
    "...........AAAAA......",
    "...........AAAAAA.....",
    "...........AAAAAAA....",
    "...........AAAA.......",
    "...........AA.AA......",
    "...........A..AA......",
    "...............AA.....",
];

/// RustAim's logo: two crab claws closing on the aim point.
const RUSTAIM: [&str; 18] = [
    "....AAA....AAA....",
    "...AAA......AAA...",
    "..AAA........AAA..",
    ".AAA..........AAA.",
    ".AA............AA.",
    "AA..............AA",
    "AAA............AAA",
    "AAA....BBBB....AAA",
    "AAA....BBBB....AAA",
    "AAA....BBBB....AAA",
    "AAA....BBBB....AAA",
    "AAA............AAA",
    "AA..............AA",
    ".AA............AA.",
    ".AAA..........AAA.",
    "..AAA........AAA..",
    "...AAA......AAA...",
    "....AAA....AAA....",
];

/// Rust's gear and R, after the Rust logo by the Rust Foundation (CC BY), redrawn in pixels.
const RUST_GEAR: [&str; 21] = [
    ".........AAA.........",
    ".........AAA.........",
    "..AA..AAAAAAAAA..AA..",
    "..AAAAAAAAAAAAAAAAA..",
    "...AAAA.......AAAA...",
    "...AAA.........AAA...",
    "..AAA..AAAAAA...AAA..",
    "..AA...AA...AA...AA..",
    "..AA...AA...AA...AA..",
    "AAAA...AAAAAA....AAAA",
    "AAAA...AAAAA.....AAAA",
    "AAAA...AA.AA.....AAAA",
    "..AA...AA..AA....AA..",
    "..AA...AA...AA...AA..",
    "..AAA..AA...AA..AAA..",
    "...AAA.........AAA...",
    "...AAAA.......AAAA...",
    "..AAAAAAAAAAAAAAAAA..",
    "..AA..AAAAAAAAA..AA..",
    ".........AAA.........",
    ".........AAA.........",
];

/// A crab with its claws up, for Rust's crab-loving community.
const CRAB_ART: [&str; 14] = [
    "A..A..............A..A",
    "AA.A..............A.AA",
    ".AAA..............AAA.",
    "..A................A..",
    "..A................A..",
    "...AAAAAAAAAAAAAAAA...",
    "..AAAAAAAAAAAAAAAAAA..",
    ".AAAAAABBAAAABBAAAAAA.",
    "AAAAAAABBAAAABBAAAAAAA",
    "AAAAAAAAAAAAAAAAAAAAAA",
    ".AAAAAAAAAAAAAAAAAAAA.",
    "..AAAAAAAAAAAAAAAAAA..",
    ".A..A..A......A..A..A.",
    "A..A..A........A..A..A",
];

fn color(value: u32) -> Color {
    let [_, r, g, b] = value.to_be_bytes();
    Color { r, g, b, a: 255 }
}

/// Nothing but a name and the outline, for a drawing or picture.
pub fn blank(name: &str) -> Crosshair {
    let mut crosshair = Crosshair {
        name: name.into(),
        ..Crosshair::default()
    };
    let lines = &mut crosshair.lines;
    (lines.top, lines.bottom, lines.left, lines.right) = (false, false, false, false);
    crosshair
}

fn blank_in(name: &str, value: u32) -> Crosshair {
    Crosshair {
        color: color(value),
        ..blank(name)
    }
}

fn cross(name: &str, value: u32, (length, thickness, gap): Arms) -> Crosshair {
    Crosshair {
        name: name.into(),
        color: color(value),
        lines: Lines {
            length,
            thickness,
            gap,
            ..Lines::default()
        },
        ..Crosshair::default()
    }
}

fn dot(name: &str, value: u32, size: i32) -> Crosshair {
    with_dot(blank_in(name, value), size, None)
}

fn with_dot(mut crosshair: Crosshair, size: i32, own: Option<u32>) -> Crosshair {
    crosshair.dot = Dot {
        enabled: true,
        size,
        color: PartColor(own.map(color)),
    };
    crosshair
}

fn with_circle(
    mut crosshair: Crosshair,
    radius: i32,
    thickness: i32,
    own: Option<u32>,
) -> Crosshair {
    crosshair.circle = Circle {
        enabled: true,
        radius,
        thickness,
        color: PartColor(own.map(color)),
    };
    crosshair
}

fn with_outer(
    mut crosshair: Crosshair,
    (length, thickness, gap): Arms,
    own: Option<u32>,
) -> Crosshair {
    crosshair.outer = OuterLines {
        enabled: true,
        length,
        thickness,
        gap,
        color: PartColor(own.map(color)),
    };
    crosshair
}

fn figure(
    mut crosshair: Crosshair,
    figure: Figure,
    size: i32,
    thickness: i32,
    own: Option<u32>,
) -> Crosshair {
    crosshair.shape = Shape {
        enabled: true,
        figure,
        size,
        thickness,
        color: PartColor(own.map(color)),
        ..Shape::default()
    };
    crosshair
}

fn filled(mut crosshair: Crosshair) -> Crosshair {
    crosshair.shape.filled = true;
    crosshair
}

/// Evenly spread arms.
fn turned(mut crosshair: Crosshair, count: i32, rotation: i32) -> Crosshair {
    (crosshair.lines.count, crosshair.lines.rotation) = (count, rotation);
    crosshair
}

fn picture(name: &str, value: u32, rows: &[&str], colors: &[u32]) -> Crosshair {
    let colors: Vec<_> = colors.iter().copied().map(color).collect();
    Crosshair {
        drawing: Drawing::from_rows(rows, &colors),
        ..blank_in(name, value)
    }
}

fn t_style(mut crosshair: Crosshair) -> Crosshair {
    crosshair.lines.top = false;
    crosshair
}

/// Only the left and right arms, with a dot between them.
fn sides(mut crosshair: Crosshair, dot: i32) -> Crosshair {
    (crosshair.lines.top, crosshair.lines.bottom) = (false, false);
    with_dot(crosshair, dot, None)
}

fn without_outline(mut crosshair: Crosshair) -> Crosshair {
    crosshair.outline.enabled = false;
    crosshair
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{config::Config, crosshair::Shapes};

    #[test]
    fn templates_are_visible_valid_and_different() {
        let templates = all();
        let mut config = Config {
            presets: templates.clone(),
            ..Config::default()
        };
        config.sanitize();
        assert_eq!(config.presets, templates);
        for (index, template) in templates.iter().enumerate() {
            assert!(Shapes::new(template).bounds().is_some());
            for other in &templates[..index] {
                assert_ne!(Shapes::new(template), Shapes::new(other), "{}", other.name);
                assert_ne!(template.name, other.name);
            }
        }
        let text = toml::to_string_pretty(&config).unwrap();
        assert_eq!(Config::parse(&text).unwrap(), config);
    }
}
