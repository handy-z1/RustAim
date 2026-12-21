// Ported from csgo-sharecode by AkiVer (MIT), src/share-code.ts.
// Copyright (c) 2017-present AkiVer. See the NOTICE file of this crate.

//! The base-57 container shared by every CS:GO / CS2 share code.
//!
//! A code is one big integer written least significant character first with
//! [`DICTIONARY`]. The integer is read back as a big-endian byte array, so the
//! byte 0 is the most significant one.

use crate::Error;

/// The 57 characters of a share code: the alphanumerics without `I`, `g`, `l`, `0` and `1`.
pub const DICTIONARY: &[u8; 57] = b"ABCDEFGHJKLMNOPQRSTUVWXYZabcdefhijkmnopqrstuvwxyz23456789";

const BASE: u32 = DICTIONARY.len() as u32;

/// Index of `c` in [`DICTIONARY`].
pub fn digit(c: char) -> Option<u8> {
    let byte = u8::try_from(c).ok()?;
    DICTIONARY.iter().position(|&d| d == byte).map(|i| i as u8)
}

/// Decodes base-57 characters (least significant first) into `N` big-endian bytes.
pub fn chars_to_bytes<const N: usize>(chars: &str) -> Result<[u8; N], Error> {
    let mut bytes = [0u8; N];
    for c in chars.chars().rev() {
        let d = digit(c).ok_or(Error::InvalidCharacter(c))?;
        // bytes = bytes * 57 + d, big-endian, carrying from the last byte.
        let mut carry = u32::from(d);
        for byte in bytes.iter_mut().rev() {
            let value = u32::from(*byte) * BASE + carry;
            *byte = (value & 0xff) as u8;
            carry = value >> 8;
        }
        if carry != 0 {
            return Err(Error::Overflow);
        }
    }
    Ok(bytes)
}

/// Encodes big-endian bytes into `char_count` base-57 characters, least significant first.
pub fn bytes_to_chars(bytes: &[u8], char_count: usize) -> String {
    let mut work = bytes.to_vec();
    let mut out = String::with_capacity(char_count);
    for _ in 0..char_count {
        // work = work / 57, remainder is the next character.
        let mut rem = 0u32;
        for byte in work.iter_mut() {
            let value = (rem << 8) | u32::from(*byte);
            *byte = (value / BASE) as u8;
            rem = value % BASE;
        }
        out.push(char::from(DICTIONARY[rem as usize]));
    }
    out
}

/// `sum(bytes[1..]) % 256`, the checksum every crosshair code stores in its byte 0.
pub fn checksum(bytes: &[u8]) -> u8 {
    bytes[1..].iter().fold(0u8, |acc, &b| acc.wrapping_add(b))
}

/// Fails unless the byte 0 holds the checksum of the rest.
pub fn verify_checksum(bytes: &[u8]) -> Result<(), Error> {
    let computed = checksum(bytes);
    if bytes[0] == computed {
        Ok(())
    } else {
        Err(Error::Checksum {
            stored: bytes[0],
            computed,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dictionary_has_57_unique_characters() {
        for (i, a) in DICTIONARY.iter().enumerate() {
            assert!(!DICTIONARY[i + 1..].contains(a));
        }
        for missing in ['I', 'g', 'l', '0', '1'] {
            assert_eq!(digit(missing), None);
        }
    }

    #[test]
    fn round_trips_bytes() {
        let bytes: [u8; 18] = [
            0x12, 0x01, 0xf3, 0x02, 0xaf, 0x51, 0xd5, 0x89, 0x06, 0x1e, 0x6d, 0x54, 0x0c, 0xfe,
            0x2e, 0, 0, 0,
        ];
        let chars = bytes_to_chars(&bytes, 25);
        assert_eq!(chars_to_bytes::<18>(&chars).unwrap(), bytes);
    }

    #[test]
    fn rejects_overflow() {
        // 25 times the largest digit is 57^25 - 1 > 2^144 - 1.
        assert_eq!(chars_to_bytes::<18>(&"9".repeat(25)), Err(Error::Overflow));
    }

    #[test]
    fn rejects_foreign_characters() {
        assert_eq!(
            chars_to_bytes::<18>("AAAA0"),
            Err(Error::InvalidCharacter('0'))
        );
    }
}
