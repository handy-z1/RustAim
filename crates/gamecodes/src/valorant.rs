//! Valorant crosshair profile codes, like `0;P;c;1;h;0;0l;4;0o;2;0a;1;0f;0;1b;0`.
//!
//! A code is a `;`-separated list. It starts with `0` (the general settings),
//! then optional sections `P` (primary), `A` (aim down sights) and `S`
//! (sniper scope centre dot). Inside a section, tokens alternate `key;value`.
//! Only values that differ from the game defaults are written, so a missing key
//! means the default. Key names (case sensitive):
//!
//! | Section | Key | Meaning | Default |
//! |---|---|---|---|
//! | `0` | `p` | ADS uses the primary crosshair | 1 |
//! | `0` | `c` | Override all primary crosshairs with mine | 0 |
//! | `0` | `s` | Use advanced options | 0 |
//! | `P`/`A` | `c` | Colour: 0 white, 1 green, 2 yellow-green, 3 green-yellow, 4 yellow, 5 cyan, 6 pink, 7 red, 8 custom | 0 |
//! | `P`/`A` | `u` | Custom colour `RRGGBBAA` (or `RRGGBB`), used when `c` is 8 | `FFFFFFFF` |
//! | `P`/`A` | `b` | Custom colour flag, written alongside `c;8` | 0 |
//! | `P`/`A` | `h` / `t` / `o` | Outlines on, thickness (1-6), opacity | 1 / 1 / 0.5 |
//! | `P`/`A` | `d` / `z` / `a` | Centre dot on, thickness (1-6), opacity | 0 / 2 / 1 |
//! | `P` | `f` | Fade crosshair with firing error | 1 |
//! | `P` | `s` | Show spectated player's crosshair | 1 |
//! | `P`/`A` | `m` | Override firing error offset with crosshair offset | 0 |
//! | `P`/`A` | `0x` / `1x` | Inner / outer lines, see below | |
//!
//! Line keys, prefixed with `0` for inner and `1` for outer lines
//! (defaults inner / outer): `b` shown (1 / 1), `t` thickness (2 / 2),
//! `l` length (6 / 2), `g` separate vertical length (0 / 0), `v` vertical
//! length (6 / 2), `o` offset (3 / 10), `a` opacity (0.8 / 0.35), `m` movement
//! error (0 / 1), `s` movement error multiplier (1 / 1), `f` firing error
//! (1 / 1), `e` firing error multiplier (1 / 1).
//!
//! Sniper section `S`: `d` centre dot on (1), `c` colour (7, red), `b` custom
//! colour flag (0), `t` custom colour hex, `s` thickness (1), `o` opacity (0.75).
//!
//! The parser is tolerant: unknown keys, unparsable values and a dangling key
//! are ignored, and out of range numbers are clamped to the game's sliders.

use std::fmt::Write as _;

use crate::Error;
use crate::spec::{BLACK, CrosshairSpec, Dot, Lines, Outline, Rgba, unit_to_u8};

/// Valorant's preset colours, by `c` index. Index 8 is the custom colour.
pub const PRESET_COLORS: [Rgba; 8] = [
    [255, 255, 255, 255], // 0 white
    [0, 255, 0, 255],     // 1 green
    [127, 255, 0, 255],   // 2 yellow-green
    [223, 255, 0, 255],   // 3 green-yellow
    [255, 255, 0, 255],   // 4 yellow
    [0, 255, 255, 255],   // 5 cyan
    [255, 0, 255, 255],   // 6 pink
    [255, 0, 0, 255],     // 7 red
];

/// The `c` index that selects the custom colour.
pub const CUSTOM_COLOR_INDEX: u8 = 8;

/// The default custom colour, opaque white.
pub const DEFAULT_CUSTOM_COLOR: Rgba = [255, 255, 255, 255];

/// A whole Valorant crosshair profile.
#[derive(Debug, Clone, PartialEq)]
pub struct ValorantProfile {
    /// Section `0`.
    pub general: General,
    /// Section `P`.
    pub primary: ValorantCrosshair,
    /// Section `A`, only used when [`General::ads_uses_primary`] is false.
    pub ads: ValorantCrosshair,
    /// Section `S`.
    pub sniper: SniperDot,
}

/// Section `0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct General {
    /// `p`: the ADS crosshair copies the primary one.
    pub ads_uses_primary: bool,
    /// `c`: override all primary crosshairs (spectated players) with mine.
    pub override_all_primary: bool,
    /// `s`: use advanced options.
    pub advanced_options: bool,
}

impl Default for General {
    fn default() -> Self {
        Self {
            ads_uses_primary: true,
            override_all_primary: false,
            advanced_options: false,
        }
    }
}

/// Sections `P` and `A`.
#[derive(Debug, Clone, PartialEq)]
pub struct ValorantCrosshair {
    /// `c`: 0 to 7 a preset of [`PRESET_COLORS`], 8 the custom colour.
    pub color_index: u8,
    /// `u`: the custom colour, used when `color_index` is 8.
    pub custom_color: Rgba,
    /// `b`: the custom colour flag the game writes next to `c;8`.
    pub use_custom_color: bool,
    /// `h`.
    pub outlines: bool,
    /// `t`, 1 to 6.
    pub outline_thickness: f32,
    /// `o`, 0 to 1.
    pub outline_opacity: f32,
    /// `d`.
    pub center_dot: bool,
    /// `z`, 1 to 6.
    pub center_dot_thickness: f32,
    /// `a`, 0 to 1.
    pub center_dot_opacity: f32,
    /// `f` (primary only): fade the crosshair with firing error.
    pub fade_with_firing_error: bool,
    /// `s` (primary only): show the spectated player's crosshair.
    pub show_spectated_crosshair: bool,
    /// `m`: override the firing error offset with the crosshair offset.
    pub override_firing_error_offset: bool,
    /// `0x` keys.
    pub inner: LineSet,
    /// `1x` keys.
    pub outer: LineSet,
}

impl Default for ValorantCrosshair {
    fn default() -> Self {
        Self {
            color_index: 0,
            custom_color: DEFAULT_CUSTOM_COLOR,
            use_custom_color: false,
            outlines: true,
            outline_thickness: 1.0,
            outline_opacity: 0.5,
            center_dot: false,
            center_dot_thickness: 2.0,
            center_dot_opacity: 1.0,
            fade_with_firing_error: true,
            show_spectated_crosshair: true,
            override_firing_error_offset: false,
            inner: LineSet::INNER,
            outer: LineSet::OUTER,
        }
    }
}

/// Inner (`0x`) or outer (`1x`) lines.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineSet {
    /// `b`.
    pub shown: bool,
    /// `t`, 0 to 10.
    pub thickness: f32,
    /// `l`, 0 to 20.
    pub length: f32,
    /// `g`: the vertical arms use `vertical_length`.
    pub separate_vertical_length: bool,
    /// `v`, 0 to 20.
    pub vertical_length: f32,
    /// `o`, 0 to 40.
    pub offset: f32,
    /// `a`, 0 to 1.
    pub opacity: f32,
    /// `m`.
    pub movement_error: bool,
    /// `s`, 0 to 3.
    pub movement_error_multiplier: f32,
    /// `f`.
    pub firing_error: bool,
    /// `e`, 0 to 3.
    pub firing_error_multiplier: f32,
}

impl LineSet {
    /// Valorant's default inner lines.
    pub const INNER: Self = Self {
        shown: true,
        thickness: 2.0,
        length: 6.0,
        separate_vertical_length: false,
        vertical_length: 6.0,
        offset: 3.0,
        opacity: 0.8,
        movement_error: false,
        movement_error_multiplier: 1.0,
        firing_error: true,
        firing_error_multiplier: 1.0,
    };

    /// Valorant's default outer lines.
    pub const OUTER: Self = Self {
        shown: true,
        thickness: 2.0,
        length: 2.0,
        separate_vertical_length: false,
        vertical_length: 2.0,
        offset: 10.0,
        opacity: 0.35,
        movement_error: true,
        movement_error_multiplier: 1.0,
        firing_error: true,
        firing_error_multiplier: 1.0,
    };

    /// The length of the vertical arms the game draws.
    pub fn effective_vertical_length(&self) -> f32 {
        if self.separate_vertical_length {
            self.vertical_length
        } else {
            self.length
        }
    }

    /// The neutral lines, `None` when nothing would be visible.
    pub fn to_lines(&self) -> Option<Lines> {
        let vertical = self.effective_vertical_length();
        let visible = self.shown
            && self.thickness > 0.0
            && self.opacity > 0.0
            && (self.length > 0.0 || vertical > 0.0);
        visible.then_some(Lines {
            thickness: self.thickness,
            length: self.length,
            vertical_length: vertical,
            offset: self.offset,
            alpha: self.opacity,
            movement_error: self
                .movement_error
                .then_some(self.movement_error_multiplier),
            firing_error: self.firing_error.then_some(self.firing_error_multiplier),
        })
    }
}

/// Section `S`: the centre dot inside sniper scopes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SniperDot {
    /// `d`.
    pub shown: bool,
    /// `c`: same palette as [`ValorantCrosshair::color_index`].
    pub color_index: u8,
    /// `b`.
    pub use_custom_color: bool,
    /// `t`.
    pub custom_color: Rgba,
    /// `s`.
    pub thickness: f32,
    /// `o`, 0 to 1.
    pub opacity: f32,
}

impl Default for SniperDot {
    fn default() -> Self {
        Self {
            shown: true,
            color_index: 7,
            use_custom_color: false,
            custom_color: DEFAULT_CUSTOM_COLOR,
            thickness: 1.0,
            opacity: 0.75,
        }
    }
}

impl SniperDot {
    /// The dot colour, custom colour resolved.
    pub fn color(&self) -> Rgba {
        resolve_color(self.color_index, self.custom_color)
    }
}

fn resolve_color(index: u8, custom: Rgba) -> Rgba {
    if index == CUSTOM_COLOR_INDEX {
        custom
    } else {
        PRESET_COLORS
            .get(usize::from(index))
            .copied()
            .unwrap_or(PRESET_COLORS[0])
    }
}

impl ValorantCrosshair {
    /// The line and dot colour, custom colour resolved.
    pub fn color(&self) -> Rgba {
        resolve_color(self.color_index, self.custom_color)
    }

    /// The game-neutral description of this crosshair.
    pub fn to_spec(&self) -> CrosshairSpec {
        let inner = self.inner.to_lines();
        let outer = self.outer.to_lines();
        let main = inner.or(outer);
        CrosshairSpec {
            color: self.color(),
            thickness: main.map_or(0.0, |l| l.thickness),
            length: main.map_or(0.0, |l| l.length),
            gap: main.map_or(0.0, |l| l.offset),
            dot: (self.center_dot && self.center_dot_opacity > 0.0).then_some(Dot {
                size: self.center_dot_thickness,
                alpha: self.center_dot_opacity,
            }),
            outline: (self.outlines && self.outline_opacity > 0.0).then(|| Outline {
                thickness: self.outline_thickness,
                color: [
                    BLACK[0],
                    BLACK[1],
                    BLACK[2],
                    unit_to_u8(self.outline_opacity),
                ],
            }),
            t_style: false,
            inner,
            outer,
            // Valorant draws its sizes in screen pixels at every resolution.
            reference_height: None,
        }
    }
}

impl ValorantProfile {
    /// The profile whose primary crosshair comes closest to `spec` on a screen
    /// `screen_height` pixels high, sizes clamped to the game's sliders. Valorant draws its
    /// sizes in screen pixels, so the same code looks smaller on a higher resolution.
    /// Aiming down sights uses the same crosshair.
    ///
    /// Valorant draws outlines in black only and gives the dot the lines' colour, so an
    /// outline keeps only its opacity and the dot only its own.
    pub fn from_spec(spec: &CrosshairSpec, screen_height: u16) -> Self {
        let scale = spec
            .reference_height
            .filter(|height| *height > 0 && screen_height > 0)
            .map_or(1.0, |height| f32::from(screen_height) / f32::from(height));
        let size = |value: f32, min: f32, max: f32| (value * scale).round().clamp(min, max);
        let [r, g, b, a] = spec.color;
        let alpha = f32::from(a) / 255.0;
        let opacity = |value: f32| ((value * alpha).clamp(0.0, 1.0) * 1000.0).round() / 1000.0;
        let lines = |lines: Option<Lines>, default: LineSet| match lines {
            Some(lines) => {
                let length = size(lines.length, 0.0, 20.0);
                let vertical_length = size(lines.vertical_length, 0.0, 20.0);
                LineSet {
                    shown: true,
                    thickness: size(lines.thickness, 0.0, 10.0),
                    length,
                    separate_vertical_length: vertical_length != length,
                    vertical_length,
                    offset: size(lines.offset, 0.0, 40.0),
                    opacity: opacity(lines.alpha),
                    movement_error: false,
                    firing_error: false,
                    ..default
                }
            }
            None => LineSet {
                shown: false,
                ..default
            },
        };
        let defaults = ValorantCrosshair::default();
        let primary = ValorantCrosshair {
            color_index: CUSTOM_COLOR_INDEX,
            custom_color: [r, g, b, 255],
            use_custom_color: true,
            outlines: spec.outline.is_some(),
            outline_thickness: spec
                .outline
                .map_or(defaults.outline_thickness, |o| size(o.thickness, 1.0, 6.0)),
            outline_opacity: spec.outline.map_or(defaults.outline_opacity, |o| {
                (f32::from(o.color[3]) / 255.0 * 1000.0).round() / 1000.0
            }),
            center_dot: spec.dot.is_some(),
            center_dot_thickness: spec.dot.map_or(defaults.center_dot_thickness, |dot| {
                size(dot.size, 1.0, 6.0)
            }),
            center_dot_opacity: spec.dot.map_or(1.0, |dot| opacity(dot.alpha)),
            fade_with_firing_error: false,
            inner: lines(spec.inner, LineSet::INNER),
            outer: lines(spec.outer, LineSet::OUTER),
            ..defaults
        };
        Self {
            general: General::default(),
            primary,
            ads: ValorantCrosshair::default(),
            sniper: SniperDot::default(),
        }
    }

    /// The crosshair shown while aiming down sights.
    pub fn effective_ads(&self) -> &ValorantCrosshair {
        if self.general.ads_uses_primary {
            &self.primary
        } else {
            &self.ads
        }
    }

    /// The game-neutral description of the primary crosshair.
    pub fn to_spec(&self) -> CrosshairSpec {
        self.primary.to_spec()
    }

    /// Writes the profile back to a code, omitting every default value like the game does.
    pub fn to_code(&self) -> String {
        let mut out = String::from("0");
        let g = &self.general;
        let d = General::default();
        push_bool(&mut out, "p", g.ads_uses_primary, d.ads_uses_primary);
        push_bool(
            &mut out,
            "c",
            g.override_all_primary,
            d.override_all_primary,
        );
        push_bool(&mut out, "s", g.advanced_options, d.advanced_options);
        write_section(&mut out, "P", &self.primary, true);
        write_section(&mut out, "A", &self.ads, false);
        let mut sniper = String::new();
        let s = &self.sniper;
        let ds = SniperDot::default();
        push_bool(&mut sniper, "d", s.shown, ds.shown);
        push_num(
            &mut sniper,
            "c",
            f32::from(s.color_index),
            f32::from(ds.color_index),
        );
        push_bool(&mut sniper, "b", s.use_custom_color, ds.use_custom_color);
        push_hex(&mut sniper, "t", s.custom_color);
        push_num(&mut sniper, "s", s.thickness, ds.thickness);
        push_num(&mut sniper, "o", s.opacity, ds.opacity);
        if !sniper.is_empty() {
            out.push_str(";S");
            out.push_str(&sniper);
        }
        out
    }
}

fn write_section(out: &mut String, name: &str, c: &ValorantCrosshair, primary: bool) {
    let d = ValorantCrosshair::default();
    let mut s = String::new();
    push_num(
        &mut s,
        "c",
        f32::from(c.color_index),
        f32::from(d.color_index),
    );
    push_hex(&mut s, "u", c.custom_color);
    push_bool(&mut s, "h", c.outlines, d.outlines);
    push_num(&mut s, "t", c.outline_thickness, d.outline_thickness);
    push_num(&mut s, "o", c.outline_opacity, d.outline_opacity);
    push_bool(&mut s, "d", c.center_dot, d.center_dot);
    push_bool(&mut s, "b", c.use_custom_color, d.use_custom_color);
    push_num(&mut s, "z", c.center_dot_thickness, d.center_dot_thickness);
    push_num(&mut s, "a", c.center_dot_opacity, d.center_dot_opacity);
    if primary {
        push_bool(
            &mut s,
            "f",
            c.fade_with_firing_error,
            d.fade_with_firing_error,
        );
        push_bool(
            &mut s,
            "s",
            c.show_spectated_crosshair,
            d.show_spectated_crosshair,
        );
    }
    push_bool(
        &mut s,
        "m",
        c.override_firing_error_offset,
        d.override_firing_error_offset,
    );
    write_lines(&mut s, '0', &c.inner, &LineSet::INNER);
    write_lines(&mut s, '1', &c.outer, &LineSet::OUTER);
    if !s.is_empty() {
        out.push(';');
        out.push_str(name);
        out.push_str(&s);
    }
}

fn write_lines(out: &mut String, prefix: char, l: &LineSet, d: &LineSet) {
    let key = |k: char| format!("{prefix}{k}");
    push_bool(out, &key('b'), l.shown, d.shown);
    push_num(out, &key('t'), l.thickness, d.thickness);
    push_num(out, &key('l'), l.length, d.length);
    push_num(out, &key('v'), l.vertical_length, d.vertical_length);
    push_bool(
        out,
        &key('g'),
        l.separate_vertical_length,
        d.separate_vertical_length,
    );
    push_num(out, &key('o'), l.offset, d.offset);
    push_num(out, &key('a'), l.opacity, d.opacity);
    push_bool(out, &key('m'), l.movement_error, d.movement_error);
    push_num(
        out,
        &key('s'),
        l.movement_error_multiplier,
        d.movement_error_multiplier,
    );
    push_bool(out, &key('f'), l.firing_error, d.firing_error);
    push_num(
        out,
        &key('e'),
        l.firing_error_multiplier,
        d.firing_error_multiplier,
    );
}

fn push_bool(out: &mut String, key: &str, value: bool, default: bool) {
    if value != default {
        let _ = write!(out, ";{key};{}", u8::from(value));
    }
}

fn push_num(out: &mut String, key: &str, value: f32, default: f32) {
    if value != default {
        let _ = write!(out, ";{key};{}", format_number(value));
    }
}

fn push_hex(out: &mut String, key: &str, value: Rgba) {
    if value != DEFAULT_CUSTOM_COLOR {
        let [r, g, b, a] = value;
        let _ = write!(out, ";{key};{r:02X}{g:02X}{b:02X}{a:02X}");
    }
}

/// Up to three decimals, trailing zeros trimmed, like the game writes (`0.847`, `1`).
fn format_number(value: f32) -> String {
    let s = format!("{value:.3}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.into() }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Section {
    General,
    Primary,
    Ads,
    Sniper,
}

fn section_marker(token: &str) -> Option<Section> {
    match token {
        "P" => Some(Section::Primary),
        "A" => Some(Section::Ads),
        "S" => Some(Section::Sniper),
        _ => None,
    }
}

fn tokens(code: &str) -> impl Iterator<Item = &str> {
    code.trim()
        .trim_matches(|c| c == '"' || c == '\'' || c == '`')
        .trim()
        .trim_end_matches(';')
        .split(';')
        .map(str::trim)
}

/// True when `code` has the shape of a Valorant profile code: it starts with the
/// general section `0` (or directly with a `P`, `A` or `S` section), every other
/// token is a short word without spaces, and at least one of them is a key Valorant
/// uses. `0` alone is Valorant's default crosshair.
pub fn looks_like(code: &str) -> bool {
    let mut iter = tokens(code);
    let Some(first) = iter.next() else {
        return false;
    };
    if first != "0" && section_marker(first).is_none() {
        return false;
    }
    let rest: Vec<&str> = iter.collect();
    if rest.is_empty() {
        return first == "0";
    }
    // Every other token must be a section marker, a short key or a value without spaces.
    let words = rest
        .iter()
        .all(|t| !t.is_empty() && t.len() <= 16 && !t.contains(char::is_whitespace));
    words && rest.iter().any(|t| is_key(t))
}

/// A key of any section.
fn is_key(token: &str) -> bool {
    match token.as_bytes() {
        [
            b'p' | b'c' | b's' | b'u' | b'b' | b'h' | b't' | b'o' | b'd' | b'z' | b'a' | b'f'
            | b'm',
        ] => true,
        [b'0' | b'1', field] => b"btlgvoamsfe".contains(field),
        _ => false,
    }
}

/// Parses a Valorant profile code. Missing keys keep Valorant's defaults.
pub fn parse(code: &str) -> Result<ValorantProfile, Error> {
    if code.trim().is_empty() {
        return Err(Error::Empty);
    }
    if !looks_like(code) {
        return Err(Error::Unrecognized);
    }
    let mut profile = ValorantProfile {
        general: General::default(),
        primary: ValorantCrosshair::default(),
        ads: ValorantCrosshair::default(),
        sniper: SniperDot::default(),
    };
    let mut section = Section::General;
    let mut iter = tokens(code).peekable();
    // The general section marker; a code may also start directly with `P`, `A` or `S`.
    let _ = iter.next_if_eq(&"0");
    while let Some(token) = iter.next() {
        if let Some(next) = section_marker(token) {
            section = next;
            continue;
        }
        // A key followed by a section marker (or nothing) has lost its value: skip it.
        let Some(value) = iter.next_if(|v| section_marker(v).is_none()) else {
            continue;
        };
        match section {
            Section::General => apply_general(&mut profile.general, token, value),
            Section::Primary => apply_crosshair(&mut profile.primary, token, value, true),
            Section::Ads => apply_crosshair(&mut profile.ads, token, value, false),
            Section::Sniper => apply_sniper(&mut profile.sniper, token, value),
        }
    }
    Ok(profile)
}

fn number(value: &str) -> Option<f32> {
    value.parse::<f32>().ok().filter(|v| v.is_finite())
}

fn set_bool(target: &mut bool, value: &str) {
    if let Some(v) = number(value) {
        *target = v != 0.0;
    }
}

fn set_num(target: &mut f32, value: &str, min: f32, max: f32) {
    if let Some(v) = number(value) {
        *target = v.clamp(min, max);
    }
}

fn set_index(target: &mut u8, value: &str) {
    if let Some(v) = number(value) {
        *target = v.clamp(0.0, f32::from(CUSTOM_COLOR_INDEX)) as u8;
    }
}

fn set_hex(target: &mut Rgba, value: &str) {
    if let Some(color) = parse_hex(value) {
        *target = color;
    }
}

/// `RRGGBB` or `RRGGBBAA`, with or without a leading `#`.
pub fn parse_hex(value: &str) -> Option<Rgba> {
    let hex = value.trim().trim_start_matches('#');
    if !(hex.len() == 6 || hex.len() == 8) || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let channel = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
    let alpha = if hex.len() == 8 { channel(6)? } else { 255 };
    Some([channel(0)?, channel(2)?, channel(4)?, alpha])
}

fn apply_general(g: &mut General, key: &str, value: &str) {
    match key {
        "p" => set_bool(&mut g.ads_uses_primary, value),
        "c" => set_bool(&mut g.override_all_primary, value),
        "s" => set_bool(&mut g.advanced_options, value),
        _ => {}
    }
}

fn apply_crosshair(c: &mut ValorantCrosshair, key: &str, value: &str, primary: bool) {
    match key {
        "c" => set_index(&mut c.color_index, value),
        "u" => set_hex(&mut c.custom_color, value),
        "b" => set_bool(&mut c.use_custom_color, value),
        "h" => set_bool(&mut c.outlines, value),
        "t" => set_num(&mut c.outline_thickness, value, 1.0, 6.0),
        "o" => set_num(&mut c.outline_opacity, value, 0.0, 1.0),
        "d" => set_bool(&mut c.center_dot, value),
        "z" => set_num(&mut c.center_dot_thickness, value, 1.0, 6.0),
        "a" => set_num(&mut c.center_dot_opacity, value, 0.0, 1.0),
        "f" if primary => set_bool(&mut c.fade_with_firing_error, value),
        "s" if primary => set_bool(&mut c.show_spectated_crosshair, value),
        "m" => set_bool(&mut c.override_firing_error_offset, value),
        _ => {
            let mut chars = key.chars();
            let (Some(set), Some(field), None) = (chars.next(), chars.next(), chars.next()) else {
                return;
            };
            let lines = match set {
                '0' => &mut c.inner,
                '1' => &mut c.outer,
                _ => return,
            };
            apply_line(lines, field, value);
        }
    }
}

fn apply_line(l: &mut LineSet, field: char, value: &str) {
    match field {
        'b' => set_bool(&mut l.shown, value),
        't' => set_num(&mut l.thickness, value, 0.0, 10.0),
        'l' => set_num(&mut l.length, value, 0.0, 20.0),
        'g' => set_bool(&mut l.separate_vertical_length, value),
        'v' => set_num(&mut l.vertical_length, value, 0.0, 20.0),
        'o' => set_num(&mut l.offset, value, 0.0, 40.0),
        'a' => set_num(&mut l.opacity, value, 0.0, 1.0),
        'm' => set_bool(&mut l.movement_error, value),
        's' => set_num(&mut l.movement_error_multiplier, value, 0.0, 3.0),
        'f' => set_bool(&mut l.firing_error, value),
        'e' => set_num(&mut l.firing_error_multiplier, value, 0.0, 3.0),
        _ => {}
    }
}

fn apply_sniper(s: &mut SniperDot, key: &str, value: &str) {
    match key {
        "d" => set_bool(&mut s.shown, value),
        "c" => set_index(&mut s.color_index, value),
        "b" => set_bool(&mut s.use_custom_color, value),
        "t" => set_hex(&mut s.custom_color, value),
        "s" => set_num(&mut s.thickness, value, 0.0, 10.0),
        "o" => set_num(&mut s.opacity, value, 0.0, 1.0),
        _ => {}
    }
}
