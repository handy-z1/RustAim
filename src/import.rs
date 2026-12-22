//! Turns a Valorant or CS2 crosshair code into a RustAim crosshair.

use rustaim_gamecodes::{CrosshairSpec, Error, Source};

use crate::config::{Color, Crosshair, Dot, Lines, OuterLines, Outline, PartColor};

pub struct Imported {
    pub crosshair: Crosshair,
    /// What RustAim can't show, if the code uses it.
    pub note: Option<&'static str>,
}

pub fn is_code(text: &str) -> bool {
    rustaim_gamecodes::detect(text).is_ok()
}

pub fn is_cs2_code(text: &str) -> bool {
    matches!(
        rustaim_gamecodes::detect(text),
        Ok(Source::Cs2 | Source::Cs2Legacy)
    )
}

/// The code that CS2 takes now, if `code` is one it stopped taking in September 2026.
pub fn renewed_cs2(code: &str, screen_height: i32) -> Option<String> {
    if rustaim_gamecodes::detect(code) != Ok(Source::Cs2Legacy) {
        return None;
    }
    let height = screen_height.clamp(240, i32::from(u16::MAX)) as u16;
    rustaim_gamecodes::renew(code, height).ok()
}

/// `screen_height` scales codes whose sizes are meant for a particular resolution.
pub fn import(code: &str, screen_height: i32) -> Result<Imported, Error> {
    let source = rustaim_gamecodes::detect(code)?;
    let spec = rustaim_gamecodes::decode(code)?;
    let name = match source {
        Source::Cs2 | Source::Cs2Legacy => "CS2",
        Source::Valorant => "Valorant",
    };
    Ok(convert(&spec, name, screen_height))
}

fn convert(spec: &CrosshairSpec, name: &str, screen_height: i32) -> Imported {
    let scale = spec
        .reference_height
        .filter(|height| *height > 0)
        .map_or(1.0, |height| screen_height as f32 / f32::from(height));
    let pixels = |size: f32| (size * scale).round() as i32;
    // Scaling must not make something that is there disappear.
    let visible_pixels = |size: f32| if size > 0.0 { pixels(size).max(1) } else { 0 };
    let color = |[r, g, b, a]: [u8; 4]| Color { r, g, b, a };

    let show_lines = spec.inner.is_some();
    let alphas = [
        spec.inner.map(|lines| lines.alpha),
        spec.dot.map(|dot| dot.alpha),
        spec.outer.map(|lines| lines.alpha),
    ];
    // The opacity is everything's, so what is fainter gets a fainter color.
    let opacity = alphas.into_iter().flatten().fold(0.0, f32::max);
    let opacity = if opacity > 0.0 { opacity.min(1.0) } else { 1.0 };
    let base = color(spec.color);
    let faded = |alpha: f32| Color {
        a: (f32::from(base.a) * (alpha / opacity).clamp(0.0, 1.0)).round() as u8,
        ..base
    };
    let part_color = |alpha: f32| {
        let faded = faded(alpha);
        PartColor((faded != base).then_some(faded))
    };
    let uneven = spec
        .inner
        .into_iter()
        .chain(spec.outer)
        .any(|lines| lines.vertical_length != lines.length);
    let note = uneven.then_some("Vertical lines use the horizontal length: RustAim has one length");
    let crosshair = Crosshair {
        name: name.to_string(),
        color: spec.inner.map_or(base, |lines| faded(lines.alpha)),
        opacity,
        lines: Lines {
            length: visible_pixels(spec.length),
            thickness: visible_pixels(spec.thickness),
            // CS2 allows arms to overlap the centre; ours start at it.
            gap: pixels(spec.gap).max(0),
            top: show_lines && !spec.t_style,
            bottom: show_lines,
            left: show_lines,
            right: show_lines,
            ..Lines::default()
        },
        outer: spec
            .outer
            .map_or(OuterLines::default(), |lines| OuterLines {
                enabled: lines.alpha > 0.0,
                length: visible_pixels(lines.length),
                thickness: visible_pixels(lines.thickness),
                gap: pixels(lines.offset).max(0),
                color: part_color(lines.alpha),
            }),
        dot: spec.dot.map_or(Dot::default(), |dot| Dot {
            enabled: true,
            size: visible_pixels(dot.size),
            color: part_color(dot.alpha),
        }),
        outline: spec.outline.map_or(
            Outline {
                enabled: false,
                ..Outline::default()
            },
            |outline| Outline {
                enabled: true,
                thickness: visible_pixels(outline.thickness),
                color: color(outline.color),
            },
        ),
        ..Crosshair::default()
    };
    Imported { crosshair, note }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALORANT: &str = "0;P;c;5;h;0;0l;4;0o;2;0a;1;0f;0;1b;0";

    #[test]
    fn valorant_code() {
        let imported = import(VALORANT, 1080).unwrap();
        let crosshair = imported.crosshair;
        assert_eq!(crosshair.name, "Valorant");
        assert_eq!((crosshair.color.g, crosshair.color.b), (255, 255));
        let lines = &crosshair.lines;
        assert_eq!((lines.thickness, lines.length, lines.gap), (2, 4, 2));
        assert!(lines.top && !crosshair.outline.enabled);
        assert_eq!(imported.note, None);
        // Valorant draws the same pixels at every resolution.
        let big = import(VALORANT, 2160).unwrap().crosshair;
        assert_eq!(big.lines, crosshair.lines);
    }

    #[test]
    fn outer_lines_come_along() {
        let code = "0;P;c;1;0l;4;0o;2;0a;1;1b;1;1l;3;1o;9;1a;0.5";
        let crosshair = import(code, 1080).unwrap().crosshair;
        let outer = crosshair.outer;
        assert!(outer.enabled);
        assert_eq!((outer.length, outer.gap), (3, 9));
        assert_eq!(crosshair.color.a, 255);
        assert_eq!(outer.color.0.unwrap().a, 128);
    }

    #[test]
    fn sizes_scale_but_never_vanish() {
        let mut spec = rustaim_gamecodes::decode(VALORANT).unwrap();
        spec.reference_height = Some(1080);
        assert_eq!(convert(&spec, "", 2160).crosshair.lines.length, 8);
        assert_eq!(convert(&spec, "", 100).crosshair.lines.thickness, 1);
        spec.gap = -3.0;
        assert_eq!(convert(&spec, "", 1080).crosshair.lines.gap, 0);
    }

    #[test]
    fn other_text_is_not_a_code() {
        assert!(!is_code("hello") && !is_code("#FF0000"));
        assert!(is_code(VALORANT));
        assert!(import("hello", 1080).is_err());
    }
}
