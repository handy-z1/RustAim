//! RustAim's own crosshair codes: `RustAim:` and a preset as compressed text.
//!
//! Codes come from strangers, so reading one never does more than fill in a [`Crosshair`].

use anyhow::{Context as _, Result, bail};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use miniz_oxide::{deflate::compress_to_vec, inflate::decompress_to_vec_with_limit};

use crate::config::{Config, Crosshair, Image};

const PREFIX: &str = "RustAim:";
/// The most text a code may hold. A drawing that fills its whole area needs about 80 kB, and an
/// animation that much for every frame.
const LARGEST: usize = 1024 * 1024;

/// The code of `crosshair`. A picture isn't part of it.
pub fn encode(crosshair: &Crosshair) -> Result<String> {
    let crosshair = Crosshair {
        image: Image::default(),
        // Others have their own hotkeys.
        hotkey: String::new(),
        ..crosshair.clone()
    };
    let mut preset = toml::Table::try_from(&crosshair)?;
    // What is as usual needs no mention.
    remove_same(&mut preset, &toml::Table::try_from(Crosshair::default())?);
    let text = toml::to_string(&preset)?;
    if text.len() > LARGEST {
        bail!("the drawing has too many colors and frames for a code");
    }
    let packed = compress_to_vec(text.as_bytes(), 9);
    Ok(format!("{PREFIX}{}", URL_SAFE_NO_PAD.encode(packed)))
}

pub fn is_code(text: &str) -> bool {
    let text = text.trim();
    text.get(..PREFIX.len())
        .is_some_and(|start| start.eq_ignore_ascii_case(PREFIX))
}

pub fn decode(code: &str) -> Result<Crosshair> {
    if !is_code(code) {
        bail!("this is not a RustAim code");
    }
    // Chats break long lines.
    let letters = code.trim()[PREFIX.len()..].chars();
    let letters: String = letters.filter(|letter| !letter.is_whitespace()).collect();
    let damaged = "the code is damaged or incomplete";
    let packed = URL_SAFE_NO_PAD.decode(letters).context(damaged)?;
    let text = decompress_to_vec_with_limit(&packed, LARGEST)
        .ok()
        .context(damaged)?;
    let mut crosshair: Crosshair = toml::from_str(str::from_utf8(&text).context(damaged)?)
        .ok()
        .context("the code is from a newer RustAim, or damaged")?;
    // It could name any file on this computer.
    crosshair.image = Image::default();
    crosshair.name = crosshair.name.chars().take(40).collect();
    let mut config = Config {
        presets: vec![crosshair],
        ..Config::default()
    };
    config.sanitize();
    Ok(config.presets.remove(0))
}

fn remove_same(table: &mut toml::Table, usual: &toml::Table) {
    table.retain(|key, value| match (value, usual.get(key)) {
        (toml::Value::Table(value), Some(toml::Value::Table(usual))) => {
            remove_same(value, usual);
            !value.is_empty()
        }
        (value, usual) => Some(&*value) != usual,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::templates;

    #[test]
    fn every_template_survives_a_code() {
        for template in templates::all() {
            let code = encode(&template).unwrap();
            assert!(is_code(&code));
            assert_eq!(decode(&code).unwrap(), template, "{}", template.name);
            // Chats limit messages to 2000 letters.
            assert!(code.len() < 2000, "{}: {}", template.name, code.len());
        }
    }

    #[test]
    fn codes_are_short_and_can_be_broken_into_lines() {
        let code = encode(&Crosshair::default()).unwrap();
        assert!(code.len() < 20, "{code}");
        let crosshair = Crosshair {
            name: "Mine".into(),
            opacity: 0.5,
            ..Crosshair::default()
        };
        let code = encode(&crosshair).unwrap();
        let (start, end) = code.split_at(code.len() / 2);
        let broken = format!("  {start}\r\n {end}\n");
        assert_eq!(decode(&broken).unwrap(), crosshair);
        assert_eq!(
            decode(&code.replacen("RustAim", "rustaim", 1)).unwrap(),
            crosshair
        );
    }

    #[test]
    fn pictures_stay_out_both_ways() {
        let mut crosshair = Crosshair::default();
        crosshair.image.enabled = true;
        crosshair.image.file = "C:\\secret.png".into();
        let decoded = decode(&encode(&crosshair).unwrap()).unwrap();
        assert_eq!(decoded.image, Image::default());
        let text = toml::to_string(&crosshair).unwrap();
        let packed = URL_SAFE_NO_PAD.encode(compress_to_vec(text.as_bytes(), 9));
        let decoded = decode(&format!("{PREFIX}{packed}")).unwrap();
        assert_eq!(decoded.image, Image::default());
    }

    #[test]
    fn hotkeys_stay_out() {
        let crosshair = Crosshair {
            hotkey: "Ctrl+Alt+1".into(),
            scale: 2,
            ..Crosshair::default()
        };
        let decoded = decode(&encode(&crosshair).unwrap()).unwrap();
        assert_eq!(decoded.hotkey, "");
        assert_eq!(decoded.scale, 2);
    }

    #[test]
    fn bad_codes_are_refused() {
        let code = encode(&templates::all().remove(0)).unwrap();
        for bad in ["", "RustAim", "0;P;c;5", "RustAim:", "RustAim:%%%", "é"] {
            assert!(decode(bad).is_err(), "{bad}");
        }
        assert!(decode(&code[..code.len() - 6]).is_err());
        // A small code that unpacks into far too much.
        let bomb = compress_to_vec(&vec![b'#'; LARGEST * 4], 9);
        let bomb = format!("{PREFIX}{}", URL_SAFE_NO_PAD.encode(bomb));
        assert!(decode(&bomb).is_err());
        // Values no crosshair can have.
        let huge = compress_to_vec(b"lines.length = 2000000000\nopacity = nan", 9);
        let huge = format!("{PREFIX}{}", URL_SAFE_NO_PAD.encode(huge));
        let crosshair = decode(&huge).unwrap();
        assert_eq!((crosshair.lines.length, crosshair.opacity), (1000, 1.0));
    }
}
