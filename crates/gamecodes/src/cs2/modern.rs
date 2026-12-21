// Ported from csgo-sharecode by AkiVer (MIT), src/crosshair.ts.
// Copyright (c) 2017-present AkiVer. See the NOTICE file of this crate.

//! The `cs2` (`CS...`) crosshair layout, version 1.

use super::{Cs2Crosshair, Cs2V1, OutlineMode, base57};
use crate::Error;

const BYTE_LENGTH: usize = 32;

// Every fractional value is a number of 0.01 steps.
const STEPS: f32 = 100.0;
// The outer split alpha starts at 0.3 and the scope dot scale at 0.1; stored values count the steps above.
const OUTER_SPLIT_ALPHA_MIN_STEPS: u32 = 30;
const SCOPE_DOT_SCALE_MIN_STEPS: u8 = 10;

// CS2 sanitizes an imported code before applying it; decoding mirrors that.
const SCREEN_HEIGHT_MIN: u16 = 240;
const STYLE_MAX: u8 = 9;
const THICKNESS_MAX: u8 = 32;
const GAP_MIN: i16 = -3840;
const GAP_MAX: i16 = 3840;
const SPLIT_STEPS_MAX: u32 = 100;
const OUTER_SPLIT_ALPHA_STEPS_MAX: u32 = 70;
const SCOPE_DOT_SCALE_MIN: f32 = 0.1;
const SCOPE_DOT_SCALE_MAX: f32 = 2.0;

pub(super) fn decode(chars: &str) -> Result<Cs2Crosshair, Error> {
    let bytes = base57::chars_to_bytes::<BYTE_LENGTH>(chars)?;
    base57::verify_checksum(&bytes)?;
    match bytes[1] {
        1 => decode_v1(&bytes).map(Cs2Crosshair::V1),
        version => Err(Error::UnsupportedVersion(version)),
    }
}

fn decode_v1(b: &[u8; BYTE_LENGTH]) -> Result<Cs2V1, Error> {
    let screen_height = u16::from_le_bytes([b[2], b[3]]);
    if screen_height == 0 {
        return Err(Error::InvalidField {
            field: "screen_height",
        });
    }
    // Bytes 18 to 21: four 7-bit values, then the scope dot colour flag at bit 28.
    let bits = u32::from_le_bytes([b[18], b[19], b[20], b[21]]);
    Ok(Cs2V1 {
        style: (b[4] & 0x1f).min(STYLE_MAX),
        follow_recoil: b[4] & 0x20 != 0,
        center_dot: b[4] & 0x40 != 0,
        t_style: b[4] & 0x80 != 0,
        outline_mode: OutlineMode::from_bits(b[13] >> 6),
        color: [b[5], b[6], b[7], b[8]],
        outline_color: [b[9], b[10], b[11], b[12]],
        gap: i16::from_le_bytes([b[14], b[15]]).clamp(GAP_MIN, GAP_MAX),
        length: b[16],
        thickness: (b[13] & 0x3f).min(THICKNESS_MAX),
        dynamic_spread_limit: b[17],
        split_distance: (bits & 0x7f) as u8,
        inner_split_alpha: ((bits >> 7) & 0x7f).min(SPLIT_STEPS_MAX) as f32 / STEPS,
        outer_split_alpha: (((bits >> 14) & 0x7f).min(OUTER_SPLIT_ALPHA_STEPS_MAX)
            + OUTER_SPLIT_ALPHA_MIN_STEPS) as f32
            / STEPS,
        split_size_ratio: ((bits >> 21) & 0x7f).min(SPLIT_STEPS_MAX) as f32 / STEPS,
        screen_height: screen_height.max(SCREEN_HEIGHT_MIN),
        scope_dot_scale: (f32::from(u16::from(b[22]) + u16::from(SCOPE_DOT_SCALE_MIN_STEPS))
            / STEPS)
            .min(SCOPE_DOT_SCALE_MAX),
        scope_dot_use_crosshair_color: (bits >> 28) & 1 == 1,
    })
}

/// `value * STEPS`, rounded and clamped to `min..=max` steps.
fn steps(value: f32, min: f32, max: f32) -> u32 {
    (value.clamp(min, max) * STEPS).round() as u32
}

pub(super) fn encode(c: &Cs2V1) -> [u8; BYTE_LENGTH] {
    let inner = steps(c.inner_split_alpha, 0.0, 1.0);
    let outer = steps(c.outer_split_alpha, 0.3, 1.0) - OUTER_SPLIT_ALPHA_MIN_STEPS;
    let ratio = steps(c.split_size_ratio, 0.0, 1.0);
    let bits = u32::from(c.split_distance.min(127))
        | (inner << 7)
        | (outer << 14)
        | (ratio << 21)
        | (u32::from(c.scope_dot_use_crosshair_color) << 28);
    let scope_dot = steps(c.scope_dot_scale, SCOPE_DOT_SCALE_MIN, SCOPE_DOT_SCALE_MAX)
        - u32::from(SCOPE_DOT_SCALE_MIN_STEPS);

    let mut b = [0u8; BYTE_LENGTH];
    b[1] = 1;
    b[2..4].copy_from_slice(&c.screen_height.to_le_bytes());
    b[4] = c.style.min(STYLE_MAX)
        | (u8::from(c.follow_recoil) << 5)
        | (u8::from(c.center_dot) << 6)
        | (u8::from(c.t_style) << 7);
    b[5..9].copy_from_slice(&c.color);
    b[9..13].copy_from_slice(&c.outline_color);
    b[13] = c.thickness.min(THICKNESS_MAX) | (c.outline_mode.bits() << 6);
    b[14..16].copy_from_slice(&c.gap.clamp(GAP_MIN, GAP_MAX).to_le_bytes());
    b[16] = c.length;
    b[17] = c.dynamic_spread_limit;
    b[18..22].copy_from_slice(&bits.to_le_bytes());
    b[22] = scope_dot as u8;
    b[0] = base57::checksum(&b);
    b
}
