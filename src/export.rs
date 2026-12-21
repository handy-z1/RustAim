//! Turns a RustAim crosshair into a Valorant or CS2 crosshair code, as far as the game can
//! show it. The other way around is in `import`.

use rustaim_gamecodes::{CrosshairSpec, Dot, Game, Lines, Outline};

use crate::config::{Color, Crosshair, MotionKind};

pub struct Exported {
    pub code: String,
    /// What the game can't show, such as "the circle", for a message.
    pub left_out: Vec<&'static str>,
}

/// `screen_height` is the monitor's, so that the crosshair has the same size in the game.
pub fn export(crosshair: &Crosshair, game: Game, screen_height: i32) -> Exported {
    let spec = spec(crosshair, screen_height);
    let height = screen_height.clamp(240, i32::from(u16::MAX)) as u16;
    Exported {
        code: rustaim_gamecodes::encode(&spec, game, height),
        left_out: left_out(crosshair, game),
    }
}

/// The crosshair in the shape both games share, in pixels of the screen.
fn spec(crosshair: &Crosshair, screen_height: i32) -> CrosshairSpec {
    let times = crosshair.scale.max(1) as f32;
    let size = |value: i32| value as f32 * times;
    let rgba = |Color { r, g, b, a }: Color| [r, g, b, a];
    let alpha_of = |color: Option<Color>| {
        let own = color.map_or(1.0, |color| {
            f32::from(color.a) / f32::from(crosshair.color.a.max(1))
        });
        own.min(1.0)
    };
    let lines = &crosshair.lines;
    let inner = (lines.any() && lines.length > 0 && lines.thickness > 0).then(|| {
        Lines::fixed(
            size(lines.thickness),
            size(lines.length),
            size(lines.gap),
            1.0,
        )
    });
    let outer = &crosshair.outer;
    let outer = (outer.enabled && outer.length > 0 && outer.thickness > 0).then(|| {
        let alpha = alpha_of(outer.color.0);
        Lines::fixed(
            size(outer.thickness),
            size(outer.length),
            size(outer.gap),
            alpha,
        )
    });
    let dot = &crosshair.dot;
    let dot = (dot.enabled && dot.size > 0).then(|| Dot {
        size: size(dot.size),
        alpha: alpha_of(dot.color.0),
    });
    let outline = &crosshair.outline;
    let outline = (outline.enabled && outline.thickness > 0).then(|| Outline {
        thickness: size(outline.thickness),
        color: rgba(Color {
            a: faded(outline.color.a, crosshair.opacity),
            ..outline.color
        }),
    });
    let main = inner.or(outer);
    CrosshairSpec {
        color: rgba(Color {
            a: faded(crosshair.color.a, crosshair.opacity),
            ..crosshair.color
        }),
        thickness: main.map_or(0.0, |lines| lines.thickness),
        length: main.map_or(0.0, |lines| lines.length),
        gap: main.map_or(0.0, |lines| lines.offset),
        dot,
        outline,
        t_style: inner.is_some() && !lines.top && lines.bottom && lines.left && lines.right,
        inner,
        outer,
        reference_height: Some(screen_height.clamp(1, i32::from(u16::MAX)) as u16),
    }
}

fn faded(alpha: u8, opacity: f32) -> u8 {
    (f32::from(alpha) * opacity.clamp(0.0, 1.0)).round() as u8
}

fn left_out(crosshair: &Crosshair, game: Game) -> Vec<&'static str> {
    let lines = &crosshair.lines;
    let all_arms = lines.top && lines.bottom && lines.left && lines.right;
    let t_style = !lines.top && lines.bottom && lines.left && lines.right;
    let arms_fit = match game {
        Game::Valorant => all_arms || !lines.any(),
        Game::Cs2 => all_arms || t_style || !lines.any(),
    };
    let own_color = |color: Option<Color>| {
        color.is_some_and(|color| {
            Color { a: 255, ..color }
                != Color {
                    a: 255,
                    ..crosshair.color
                }
        })
    };
    let black = Color {
        r: 0,
        g: 0,
        b: 0,
        a: crosshair.outline.color.a,
    };
    let outline = &crosshair.outline;
    let dot = &crosshair.dot;
    let image = &crosshair.image;
    let mut left_out = Vec::new();
    let mut leave = |out: bool, what| {
        if out {
            left_out.push(what);
        }
    };
    leave(
        lines.count != 4 || lines.rotation != 0,
        "turned or extra arms",
    );
    leave(!arms_fit, "single arms");
    leave(
        crosshair.outer.enabled && game == Game::Cs2,
        "the outer lines",
    );
    leave(
        game == Game::Cs2 && dot.enabled && lines.any() && dot.size != lines.thickness,
        "the dot's own size",
    );
    leave(
        own_color(dot.color.0) || own_color(crosshair.outer.color.0),
        "colors of single parts",
    );
    leave(
        outline.enabled && game == Game::Valorant && outline.color != black,
        "the outline color",
    );
    leave(
        outline.enabled && game == Game::Cs2 && outline.thickness > 1,
        "thicker outlines",
    );
    leave(crosshair.circle.enabled, "the circle");
    leave(crosshair.shape.enabled, "the shape");
    leave(image.enabled && !image.file.is_empty(), "the picture");
    leave(crosshair.drawing.enabled, "the drawing");
    leave(
        crosshair.motion.kind != MotionKind::None || crosshair.spread.enabled,
        "motion",
    );
    leave(
        crosshair.offset_x != 0 || crosshair.offset_y != 0,
        "the position",
    );
    left_out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::import::import;

    fn plain() -> Crosshair {
        let mut crosshair = Crosshair::default();
        crosshair.dot.enabled = true;
        crosshair.dot.size = 2;
        crosshair
    }

    #[test]
    fn codes_bring_the_same_crosshair_back() {
        for game in [Game::Valorant, Game::Cs2] {
            let crosshair = plain();
            let exported = export(&crosshair, game, 1080);
            assert!(
                exported.left_out.is_empty(),
                "{game:?} {:?}",
                exported.left_out
            );
            let back = import(&exported.code, 1080).unwrap().crosshair;
            assert_eq!(back.lines, crosshair.lines, "{game:?}");
            assert_eq!(back.dot.size, 2, "{game:?}");
            assert_eq!(back.outline, crosshair.outline, "{game:?}");
            assert_eq!(back.color, crosshair.color, "{game:?}");
        }
    }

    #[test]
    fn scale_and_screen_size_count() {
        let mut crosshair = plain();
        crosshair.scale = 2;
        let valorant = export(&crosshair, Game::Valorant, 2160).code;
        let cs2 = export(&crosshair, Game::Cs2, 2160).code;
        for code in [valorant, cs2] {
            assert_eq!(
                import(&code, 2160).unwrap().crosshair.lines.length,
                16,
                "{code}"
            );
        }
    }

    #[test]
    fn what_a_game_cant_show_is_named() {
        let mut crosshair = plain();
        crosshair.lines.top = false;
        crosshair.circle.enabled = true;
        crosshair.outer.enabled = true;
        let valorant = export(&crosshair, Game::Valorant, 1080).left_out;
        assert_eq!(valorant, ["single arms", "the circle"]);
        let cs2 = export(&crosshair, Game::Cs2, 1080).left_out;
        assert_eq!(cs2, ["the outer lines", "the circle"]);
        assert!(
            import(&export(&crosshair, Game::Cs2, 1080).code, 1080)
                .unwrap()
                .crosshair
                .lines
                .bottom
        );
    }
}
