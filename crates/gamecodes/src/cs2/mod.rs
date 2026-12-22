// Ported from csgo-sharecode by AkiVer (MIT), src/index.ts, src/crosshair.ts,
// src/legacy-crosshair.ts and doc/code_layout.md.
// Copyright (c) 2017-present AkiVer. See the NOTICE file of this crate.

//! CS2 / CS:GO crosshair share codes.
//!
//! Two containers exist (see `doc/code_layout.md` upstream):
//!
//! * `legacy`: `CSGO-xxxxx-xxxxx-xxxxx-xxxxx-xxxxx`, 25 characters, 18 bytes,
//!   versions 1 (CS:GO era), 3 and 4 (CS2 September 2026). CS2 no longer
//!   imports these, but plenty are still published.
//! * `cs2`: `CS` followed by 44 characters, no dashes, 32 bytes, version 1
//!   (CS2 1.41.8.8, 30/09/2026).

pub mod base57;
mod legacy;
mod modern;

use crate::Error;
use crate::spec::{BLACK, CrosshairSpec, Dot, Lines, Outline, Rgba};

const LEGACY_PREFIX: &str = "CSGO";
const LEGACY_CHARS: usize = 25;
const CS2_PREFIX: &str = "CS";
const CS2_CHARS: usize = 44;

/// Which container a share code uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Container {
    /// `CSGO-xxxxx-xxxxx-xxxxx-xxxxx-xxxxx`.
    Legacy,
    /// `CS` + 44 characters.
    Cs2,
}

/// A decoded CS2 / CS:GO crosshair, in the layout its code was written with.
#[derive(Debug, Clone, PartialEq)]
pub enum Cs2Crosshair {
    /// CS:GO era codes and CS2 below 1.41.8.2.
    LegacyV1(LegacyV1),
    /// CS2 1.41.8.2 (23/09/2026).
    LegacyV3(LegacyV3),
    /// CS2 1.41.8.3 (24/09/2026).
    LegacyV4(LegacyV4),
    /// CS2 1.41.8.8 (30/09/2026) and later, the `CS...` codes.
    V1(Cs2V1),
}

/// The outline setting of the CS2 era formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OutlineMode {
    #[default]
    None,
    Full,
    Half,
}

impl OutlineMode {
    pub(crate) fn from_bits(bits: u8) -> Self {
        match bits {
            0 => Self::None,
            1 => Self::Full,
            _ => Self::Half,
        }
    }

    pub(crate) fn bits(self) -> u8 {
        match self {
            Self::None => 0,
            Self::Full => 1,
            Self::Half => 2,
        }
    }
}

/// `legacy-v1`: CS:GO ConVar values (`cl_crosshairsize`, `cl_crosshairgap`, ...).
///
/// Sizes are CS:GO units in 0.1 steps, not pixels.
#[derive(Debug, Clone, PartialEq)]
pub struct LegacyV1 {
    /// `cl_crosshairgap`, -12.8 to 12.7.
    pub gap: f32,
    /// `cl_crosshair_outlinethickness`, 0.5 steps.
    pub outline: f32,
    /// `cl_crosshaircolor_r/g/b` and `cl_crosshairalpha`.
    pub color: Rgba,
    /// `cl_crosshair_dynamic_splitdist`, 0 to 7.
    pub split_distance: u8,
    /// `cl_crosshair_recoil` (CS2 only).
    pub follow_recoil: bool,
    /// `cl_fixedcrosshairgap`.
    pub fixed_gap: f32,
    /// `cl_crosshaircolor`: 0 red, 1 green, 2 yellow, 3 blue, 4 cyan, 5 custom RGB.
    pub color_index: u8,
    /// `cl_crosshair_drawoutline`.
    pub outline_enabled: bool,
    pub inner_split_alpha: f32,
    pub outer_split_alpha: f32,
    pub split_size_ratio: f32,
    /// `cl_crosshairthickness`.
    pub thickness: f32,
    /// `cl_crosshairdot`.
    pub center_dot: bool,
    /// `cl_crosshairgap_useweaponvalue`.
    pub deployed_weapon_gap: bool,
    /// `cl_crosshairusealpha`.
    pub alpha_enabled: bool,
    /// `cl_crosshair_t`.
    pub t_style: bool,
    /// `cl_crosshairstyle`, 0 to 5.
    pub style: u8,
    /// `cl_crosshairsize`.
    pub length: f32,
}

/// Fields shared by `legacy-v3` and `legacy-v4`. Sizes are whole pixels at `screen_height`.
#[derive(Debug, Clone, PartialEq)]
pub struct PixelCrosshair {
    /// 0 Dynamic Cross, 1 Dynamic Circle, 2 Dynamic Cross (Legacy), 3 Static Circle,
    /// 4 Static Cross, 5 Static Cross (Shot Feedback), 6 Dot Only, 7 Dynamic Quad, 8 Static Square.
    pub style: u8,
    pub follow_recoil: bool,
    pub center_dot: bool,
    pub t_style: bool,
    pub color: Rgba,
    pub gap: u8,
    pub length: u8,
    /// 0 to 31.
    pub thickness: u8,
    pub dynamic_spread_limit: u8,
    /// 0 to 127.
    pub split_distance: u8,
    /// 0 to 1 in 0.05 steps.
    pub inner_split_alpha: f32,
    /// 0.3 to 1 in 0.05 steps.
    pub outer_split_alpha: f32,
    /// 0 to 1 in 0.01 steps.
    pub split_size_ratio: f32,
    pub screen_height: u16,
}

/// `legacy-v3`: pixel sizes with an on/off outline.
#[derive(Debug, Clone, PartialEq)]
pub struct LegacyV3 {
    pub base: PixelCrosshair,
    pub outline_enabled: bool,
}

/// `legacy-v4`: `legacy-v3` with a three state outline and the Static Square style.
#[derive(Debug, Clone, PartialEq)]
pub struct LegacyV4 {
    pub base: PixelCrosshair,
    pub outline_mode: OutlineMode,
}

/// `cs2-v1`: the `CS...` codes CS2 produces since 1.41.8.8.
#[derive(Debug, Clone, PartialEq)]
pub struct Cs2V1 {
    /// 0 to 9: the `legacy-v4` styles plus 9 Static Quad.
    pub style: u8,
    pub follow_recoil: bool,
    pub center_dot: bool,
    pub t_style: bool,
    pub outline_mode: OutlineMode,
    pub color: Rgba,
    pub outline_color: Rgba,
    /// -3840 to 3840 pixels.
    pub gap: i16,
    pub length: u8,
    /// 0 to 32 pixels.
    pub thickness: u8,
    pub dynamic_spread_limit: u8,
    /// 0 to 127.
    pub split_distance: u8,
    /// 0 to 1 in 0.01 steps.
    pub inner_split_alpha: f32,
    /// 0.3 to 1 in 0.01 steps.
    pub outer_split_alpha: f32,
    /// 0 to 1 in 0.01 steps.
    pub split_size_ratio: f32,
    /// 240 to 65535.
    pub screen_height: u16,
    /// `cl_ironsight_dot_scale`, 0.1 to 2 in 0.01 steps.
    pub scope_dot_scale: f32,
    /// `cl_ironsight_usecrosshaircolor`.
    pub scope_dot_use_crosshair_color: bool,
}

/// `cl_crosshairstyle` "Classic Static": lines that never move.
const STYLE_CLASSIC_STATIC: u8 = 4;
/// "Dynamic Cross (Legacy)": lines that move apart as they did in CS:GO.
const STYLE_DYNAMIC_LEGACY: u8 = 2;
/// "Static Cross (Shot Feedback)".
const STYLE_SHOT_FEEDBACK: u8 = 5;

impl Cs2V1 {
    /// The crosshair that comes closest to `spec`, for a screen `screen_height` pixels high.
    /// Sizes are rounded to whole pixels on that screen and clamped to what the code holds.
    ///
    /// CS2 has one length for all arms, can only leave out the top arm (T-style), sizes the
    /// dot like the lines' thickness, and has no outer lines.
    pub fn from_spec(spec: &CrosshairSpec, screen_height: u16) -> Self {
        let screen_height = screen_height.max(240);
        let scale = spec
            .reference_height
            .filter(|height| *height > 0)
            .map_or(1.0, |height| f32::from(screen_height) / f32::from(height));
        let pixels = |value: f32| (value * scale).round();
        let inner = spec.inner;
        let [r, g, b, a] = spec.color;
        let alpha = inner.or(spec.outer).map_or(1.0, |lines| lines.alpha);
        let alpha = spec.dot.map_or(alpha, |dot| alpha.max(dot.alpha));
        let alpha = (f32::from(a) * alpha.clamp(0.0, 1.0)).round() as u8;
        let thickness = match (inner, spec.dot) {
            (Some(lines), _) => lines.thickness,
            (None, Some(dot)) => dot.size,
            (None, None) => 0.0,
        };
        Self {
            style: if inner.is_some() {
                STYLE_CLASSIC_STATIC
            } else {
                STYLE_DOT_ONLY
            },
            follow_recoil: false,
            center_dot: spec.dot.is_some(),
            t_style: spec.t_style,
            outline_mode: match spec.outline {
                None => OutlineMode::None,
                Some(outline) if outline.thickness < 1.0 => OutlineMode::Half,
                Some(_) => OutlineMode::Full,
            },
            color: [r, g, b, alpha],
            outline_color: spec.outline.map_or(BLACK, |outline| outline.color),
            gap: pixels(inner.map_or(0.0, |lines| lines.offset)).clamp(-3840.0, 3840.0) as i16,
            length: pixels(inner.map_or(0.0, |lines| lines.length)).clamp(0.0, 255.0) as u8,
            thickness: pixels(thickness).clamp(0.0, 32.0) as u8,
            // What CS2 writes for a new crosshair; static lines don't use them.
            dynamic_spread_limit: 181,
            split_distance: 3,
            inner_split_alpha: 1.0,
            outer_split_alpha: 0.35,
            split_size_ratio: 0.0,
            screen_height,
            scope_dot_scale: 1.0,
            scope_dot_use_crosshair_color: false,
        }
    }
}

/// Recognises the container of a share code without decoding it.
///
/// Surrounding whitespace is ignored. A `CS` + 44 dictionary characters code is
/// checked first because it may itself start with `CSGO`.
pub fn container(code: &str) -> Option<Container> {
    let code = code.trim();
    if is_cs2_code(code) {
        return Some(Container::Cs2);
    }
    legacy_chars(code).ok().map(|_| Container::Legacy)
}

/// Validates a legacy code like `^CSGO(-?[dictionary]{5}){5}$` and returns its 25 characters.
fn legacy_chars(code: &str) -> Result<String, Error> {
    let rest = code
        .strip_prefix(LEGACY_PREFIX)
        .ok_or(Error::Unrecognized)?;
    let mut chars = String::with_capacity(LEGACY_CHARS);
    let mut iter = rest.chars().peekable();
    for _ in 0..LEGACY_CHARS / 5 {
        iter.next_if_eq(&'-');
        for _ in 0..5 {
            let c = iter.next().ok_or(Error::InvalidLength {
                expected: LEGACY_CHARS,
                actual: chars.len(),
            })?;
            base57::digit(c).ok_or(Error::InvalidCharacter(c))?;
            chars.push(c);
        }
    }
    if iter.next().is_some() {
        return Err(Error::InvalidLength {
            expected: LEGACY_CHARS,
            actual: LEGACY_CHARS + 1 + iter.count(),
        });
    }
    Ok(chars)
}

fn is_cs2_code(code: &str) -> bool {
    code.strip_prefix(CS2_PREFIX).is_some_and(|rest| {
        rest.len() == CS2_CHARS && rest.chars().all(|c| base57::digit(c).is_some())
    })
}

/// Decodes any CS2 / CS:GO crosshair share code.
pub fn decode(code: &str) -> Result<Cs2Crosshair, Error> {
    let code = code.trim();
    if code.is_empty() {
        return Err(Error::Empty);
    }
    if is_cs2_code(code) {
        return modern::decode(&code[CS2_PREFIX.len()..]);
    }
    legacy::decode(&legacy_chars(code)?)
}

/// Encodes a crosshair back into the share code of its own layout.
pub fn encode(crosshair: &Cs2Crosshair) -> String {
    match crosshair {
        Cs2Crosshair::LegacyV1(c) => legacy_code(legacy::encode_v1(c)),
        Cs2Crosshair::LegacyV3(c) => legacy_code(legacy::encode_v3(c)),
        Cs2Crosshair::LegacyV4(c) => legacy_code(legacy::encode_v4(c)),
        Cs2Crosshair::V1(c) => {
            let bytes = modern::encode(c);
            format!("{CS2_PREFIX}{}", base57::bytes_to_chars(&bytes, CS2_CHARS))
        }
    }
}

fn legacy_code(bytes: [u8; 18]) -> String {
    let chars = base57::bytes_to_chars(&bytes, LEGACY_CHARS);
    let mut out = String::from(LEGACY_PREFIX);
    for group in chars.as_bytes().chunks(5) {
        out.push('-');
        out.extend(group.iter().map(|&b| char::from(b)));
    }
    out
}

/// CS:GO `cl_crosshaircolor` presets 0 to 4; 5 uses the custom RGB.
const CSGO_PRESETS: [[u8; 3]; 5] = [
    [250, 50, 50],
    [50, 250, 50],
    [250, 250, 50],
    [50, 50, 250],
    [50, 250, 250],
];

/// CS:GO scaled every size by `screen_height / 480` (the `YRES` macro).
const CSGO_REFERENCE_HEIGHT: u16 = 480;

/// Style that draws no lines in the CS2 era formats.
const STYLE_DOT_ONLY: u8 = 6;

impl Cs2Crosshair {
    /// The game-neutral description of this crosshair.
    ///
    /// Circle and quad styles are approximated by a cross: the neutral spec has no shapes.
    pub fn to_spec(&self) -> CrosshairSpec {
        match self {
            Self::LegacyV1(c) => legacy_v1_spec(c),
            Self::LegacyV3(c) => pixel_spec(
                &c.base,
                if c.outline_enabled {
                    OutlineMode::Full
                } else {
                    OutlineMode::None
                },
                BLACK,
            ),
            Self::LegacyV4(c) => pixel_spec(&c.base, c.outline_mode, BLACK),
            Self::V1(c) => cs2_v1_spec(c),
        }
    }
}

impl Cs2Crosshair {
    /// The same crosshair in the layout CS2 imports now. Old CS:GO sizes become pixels on a
    /// screen `screen_height` pixels high; the other layouts already say what they are for.
    pub fn renewed(&self, screen_height: u16) -> Cs2V1 {
        match self {
            Self::LegacyV1(c) => renewed_v1(c, &self.to_spec(), screen_height),
            Self::LegacyV3(c) => {
                let outline = if c.outline_enabled {
                    OutlineMode::Full
                } else {
                    OutlineMode::None
                };
                renewed_pixels(&c.base, outline)
            }
            Self::LegacyV4(c) => renewed_pixels(&c.base, c.outline_mode),
            Self::V1(c) => c.clone(),
        }
    }
}

fn renewed_v1(c: &LegacyV1, spec: &CrosshairSpec, screen_height: u16) -> Cs2V1 {
    let new = Cs2V1::from_spec(spec, screen_height);
    Cs2V1 {
        style: match c.style {
            // Default and both classic styles that move.
            0 | 2 | 3 => STYLE_DYNAMIC_LEGACY,
            5 => STYLE_SHOT_FEEDBACK,
            _ => STYLE_CLASSIC_STATIC,
        },
        follow_recoil: c.follow_recoil,
        // CS:GO drew the thinnest lines one pixel wide.
        thickness: new.thickness.max(1),
        split_distance: c.split_distance,
        inner_split_alpha: c.inner_split_alpha.clamp(0.0, 1.0),
        outer_split_alpha: c.outer_split_alpha.clamp(0.3, 1.0),
        split_size_ratio: c.split_size_ratio.clamp(0.0, 1.0),
        ..new
    }
}

fn renewed_pixels(c: &PixelCrosshair, outline_mode: OutlineMode) -> Cs2V1 {
    Cs2V1 {
        style: c.style,
        follow_recoil: c.follow_recoil,
        center_dot: c.center_dot,
        t_style: c.t_style,
        outline_mode,
        color: c.color,
        outline_color: BLACK,
        gap: i16::from(c.gap),
        length: c.length,
        thickness: c.thickness,
        dynamic_spread_limit: c.dynamic_spread_limit,
        split_distance: c.split_distance,
        inner_split_alpha: c.inner_split_alpha,
        outer_split_alpha: c.outer_split_alpha,
        split_size_ratio: c.split_size_ratio,
        // The oldest of these codes can have none.
        screen_height: c.screen_height.max(240),
        scope_dot_scale: 1.0,
        scope_dot_use_crosshair_color: false,
    }
}

fn legacy_v1_spec(c: &LegacyV1) -> CrosshairSpec {
    let [r, g, b] = CSGO_PRESETS
        .get(usize::from(c.color_index))
        .copied()
        .unwrap_or([c.color[0], c.color[1], c.color[2]]);
    let alpha = if c.alpha_enabled { c.color[3] } else { 255 };
    // CS:GO draws a static gap of `4 + cl_crosshairgap` units at 1200 lines, i.e. 0.4 of a 480 line unit.
    let gap = (4.0 + c.gap) * 0.4;
    let lines = Lines::fixed(c.thickness, c.length, gap, 1.0);
    CrosshairSpec {
        color: [r, g, b, alpha],
        thickness: c.thickness,
        length: c.length,
        gap,
        dot: c.center_dot.then_some(Dot {
            size: c.thickness,
            alpha: 1.0,
        }),
        outline: c.outline_enabled.then_some(Outline {
            thickness: c.outline,
            color: BLACK,
        }),
        t_style: c.t_style,
        inner: Some(lines),
        outer: None,
        reference_height: Some(CSGO_REFERENCE_HEIGHT),
    }
}

fn outline_for(mode: OutlineMode, color: Rgba) -> Option<Outline> {
    match mode {
        OutlineMode::None => None,
        OutlineMode::Full => Some(Outline {
            thickness: 1.0,
            color,
        }),
        OutlineMode::Half => Some(Outline {
            thickness: 0.5,
            color,
        }),
    }
}

fn pixel_spec(c: &PixelCrosshair, outline: OutlineMode, outline_color: Rgba) -> CrosshairSpec {
    shared_pixel_spec(PixelFields {
        style: c.style,
        center_dot: c.center_dot,
        t_style: c.t_style,
        color: c.color,
        gap: f32::from(c.gap),
        length: f32::from(c.length),
        thickness: f32::from(c.thickness),
        screen_height: c.screen_height,
        outline: outline_for(outline, outline_color),
    })
}

fn cs2_v1_spec(c: &Cs2V1) -> CrosshairSpec {
    shared_pixel_spec(PixelFields {
        style: c.style,
        center_dot: c.center_dot,
        t_style: c.t_style,
        color: c.color,
        gap: f32::from(c.gap),
        length: f32::from(c.length),
        thickness: f32::from(c.thickness),
        screen_height: c.screen_height,
        outline: outline_for(c.outline_mode, c.outline_color),
    })
}

struct PixelFields {
    style: u8,
    center_dot: bool,
    t_style: bool,
    color: Rgba,
    gap: f32,
    length: f32,
    thickness: f32,
    screen_height: u16,
    outline: Option<Outline>,
}

fn shared_pixel_spec(f: PixelFields) -> CrosshairSpec {
    let dot_only = f.style == STYLE_DOT_ONLY;
    CrosshairSpec {
        color: f.color,
        thickness: f.thickness,
        length: f.length,
        gap: f.gap,
        dot: (f.center_dot || dot_only).then_some(Dot {
            size: f.thickness,
            alpha: 1.0,
        }),
        outline: f.outline,
        t_style: f.t_style,
        inner: (!dot_only).then_some(Lines::fixed(f.thickness, f.length, f.gap, 1.0)),
        outer: None,
        reference_height: Some(f.screen_height),
    }
}
