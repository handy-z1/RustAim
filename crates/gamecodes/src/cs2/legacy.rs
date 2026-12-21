// Ported from csgo-sharecode by AkiVer (MIT), src/legacy-crosshair.ts.
// Copyright (c) 2017-present AkiVer. See the NOTICE file of this crate.

//! The `legacy` (`CSGO-...`) crosshair layouts: versions 1, 3 and 4.

use super::{Cs2Crosshair, LegacyV1, LegacyV3, LegacyV4, OutlineMode, PixelCrosshair, base57};
use crate::Error;

const BYTE_LENGTH: usize = 18;

// legacy-v3/v4 store the split alphas in 0.05 steps and the split size ratio in 0.01 steps.
const SPLIT_ALPHA_STEPS: f32 = 20.0;
const SPLIT_SIZE_RATIO_STEPS: f32 = 100.0;
// The outer split alpha starts at 0.3 (6 steps of 0.05); the stored value counts the steps above it.
const OUTER_SPLIT_ALPHA_MIN_STEPS: u32 = 6;

pub(super) fn decode(chars: &str) -> Result<Cs2Crosshair, Error> {
    let bytes = base57::chars_to_bytes::<BYTE_LENGTH>(chars)?;
    base57::verify_checksum(&bytes)?;
    match bytes[1] {
        1 => Ok(Cs2Crosshair::LegacyV1(decode_v1(&bytes))),
        // No version 2 was ever released and CS2 rejects it.
        3 => Ok(Cs2Crosshair::LegacyV3(LegacyV3 {
            base: decode_pixel(&bytes),
            outline_enabled: bytes[2] & 0x20 != 0,
        })),
        4 => Ok(Cs2Crosshair::LegacyV4(LegacyV4 {
            base: decode_pixel(&bytes),
            // Bits 28 and 29 of the bytes 10 to 13 bit field.
            outline_mode: OutlineMode::from_bits((bytes[13] >> 4) & 3),
        })),
        version => Err(Error::UnsupportedVersion(version)),
    }
}

fn tenths(byte: u8) -> f32 {
    f32::from(byte) / 10.0
}

fn signed_tenths(byte: u8) -> f32 {
    f32::from(byte as i8) / 10.0
}

fn decode_v1(b: &[u8; BYTE_LENGTH]) -> LegacyV1 {
    LegacyV1 {
        gap: signed_tenths(b[2]),
        outline: f32::from(b[3]) / 2.0,
        color: [b[4], b[5], b[6], b[7]],
        split_distance: b[8] & 7,
        follow_recoil: b[8] & 0x80 != 0,
        fixed_gap: signed_tenths(b[9]),
        color_index: b[10] & 7,
        outline_enabled: b[10] & 8 != 0,
        inner_split_alpha: tenths(b[10] >> 4),
        outer_split_alpha: tenths(b[11] & 0xf),
        split_size_ratio: tenths(b[11] >> 4),
        thickness: tenths(b[12]),
        center_dot: b[13] & 0x10 != 0,
        deployed_weapon_gap: b[13] & 0x20 != 0,
        alpha_enabled: b[13] & 0x40 != 0,
        t_style: b[13] & 0x80 != 0,
        style: (b[13] & 0xf) >> 1,
        length: tenths(b[14]),
    }
}

fn decode_pixel(b: &[u8; BYTE_LENGTH]) -> PixelCrosshair {
    // Bytes 10 to 13 are a little-endian bit field.
    let bits = u32::from_le_bytes([b[10], b[11], b[12], b[13]]);
    PixelCrosshair {
        style: b[2] & 0xf,
        follow_recoil: b[2] & 0x10 != 0,
        center_dot: b[2] & 0x40 != 0,
        t_style: b[2] & 0x80 != 0,
        color: [b[3], b[4], b[5], b[6]],
        gap: b[7],
        length: b[8],
        dynamic_spread_limit: b[9],
        split_distance: (bits & 0x7f) as u8,
        inner_split_alpha: ((bits >> 7) & 0x1f) as f32 / SPLIT_ALPHA_STEPS,
        outer_split_alpha: (((bits >> 12) & 0xf) + OUTER_SPLIT_ALPHA_MIN_STEPS) as f32
            / SPLIT_ALPHA_STEPS,
        split_size_ratio: ((bits >> 16) & 0x7f) as f32 / SPLIT_SIZE_RATIO_STEPS,
        thickness: ((bits >> 23) & 0x1f) as u8,
        screen_height: u16::from_le_bytes([b[14], b[15]]),
    }
}

/// `value * scale`, rounded and clamped to `min..=max`.
fn steps(value: f32, scale: f32, min: f32, max: f32) -> i32 {
    (value * scale).round().clamp(min, max) as i32
}

fn finish(mut bytes: [u8; BYTE_LENGTH]) -> [u8; BYTE_LENGTH] {
    bytes[0] = base57::checksum(&bytes);
    bytes
}

pub(super) fn encode_v1(c: &LegacyV1) -> [u8; BYTE_LENGTH] {
    let signed = |v: f32| steps(v, 10.0, -128.0, 127.0) as i8 as u8;
    let byte = |v: f32, scale: f32| steps(v, scale, 0.0, 255.0) as u8;
    let nibble = |v: f32| steps(v, 10.0, 0.0, 15.0) as u8;
    finish([
        0,
        1,
        signed(c.gap),
        byte(c.outline, 2.0),
        c.color[0],
        c.color[1],
        c.color[2],
        c.color[3],
        (c.split_distance & 7) | (u8::from(c.follow_recoil) << 7),
        signed(c.fixed_gap),
        (c.color_index & 7)
            | (u8::from(c.outline_enabled) << 3)
            | (nibble(c.inner_split_alpha) << 4),
        nibble(c.outer_split_alpha) | (nibble(c.split_size_ratio) << 4),
        byte(c.thickness, 10.0),
        ((c.style & 7) << 1)
            | (u8::from(c.center_dot) << 4)
            | (u8::from(c.deployed_weapon_gap) << 5)
            | (u8::from(c.alpha_enabled) << 6)
            | (u8::from(c.t_style) << 7),
        byte(c.length, 10.0),
        0,
        0,
        0,
    ])
}

fn encode_pixel(c: &PixelCrosshair, max_style: u8) -> [u8; BYTE_LENGTH] {
    let inner = steps(
        c.inner_split_alpha,
        SPLIT_ALPHA_STEPS,
        0.0,
        SPLIT_ALPHA_STEPS,
    ) as u32;
    let outer = steps(
        c.outer_split_alpha,
        SPLIT_ALPHA_STEPS,
        OUTER_SPLIT_ALPHA_MIN_STEPS as f32,
        SPLIT_ALPHA_STEPS,
    ) as u32
        - OUTER_SPLIT_ALPHA_MIN_STEPS;
    let ratio = steps(
        c.split_size_ratio,
        SPLIT_SIZE_RATIO_STEPS,
        0.0,
        SPLIT_SIZE_RATIO_STEPS,
    ) as u32;
    let bits = u32::from(c.split_distance.min(127))
        | (inner << 7)
        | (outer << 12)
        | (ratio << 16)
        | (u32::from(c.thickness.min(31)) << 23);
    let [b10, b11, b12, b13] = bits.to_le_bytes();
    let [h0, h1] = c.screen_height.to_le_bytes();
    [
        0,
        0,
        c.style.min(max_style)
            | (u8::from(c.follow_recoil) << 4)
            | (u8::from(c.center_dot) << 6)
            | (u8::from(c.t_style) << 7),
        c.color[0],
        c.color[1],
        c.color[2],
        c.color[3],
        c.gap,
        c.length,
        c.dynamic_spread_limit,
        b10,
        b11,
        b12,
        b13,
        h0,
        h1,
        0,
        0,
    ]
}

pub(super) fn encode_v3(c: &LegacyV3) -> [u8; BYTE_LENGTH] {
    let mut bytes = encode_pixel(&c.base, 7);
    bytes[1] = 3;
    bytes[2] |= u8::from(c.outline_enabled) << 5;
    finish(bytes)
}

pub(super) fn encode_v4(c: &LegacyV4) -> [u8; BYTE_LENGTH] {
    let mut bytes = encode_pixel(&c.base, 8);
    bytes[1] = 4;
    bytes[13] |= c.outline_mode.bits() << 4;
    finish(bytes)
}
