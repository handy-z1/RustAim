//! Decode crosshair codes from games into a game-neutral [`CrosshairSpec`].
//!
//! Supported inputs:
//!
//! * CS2 share codes: the current `CS` + 44 character codes and the legacy
//!   `CSGO-xxxxx-xxxxx-xxxxx-xxxxx-xxxxx` codes (CS:GO era and early CS2).
//!   Encoding back to a code is supported for every layout.
//! * Valorant crosshair profile codes such as `0;P;c;1;h;0;0l;4;0o;2;0a;1;0f;0;1b;0`.
//!
//! ```
//! use rustaim_gamecodes::{Source, detect, parse};
//!
//! let code = "0;P;c;5;h;0;0l;4;0o;2;0a;1;0f;0;1b;0";
//! assert_eq!(detect(code), Ok(Source::Valorant));
//! let spec = parse(code).unwrap().to_spec();
//! assert_eq!(spec.color, [0, 255, 255, 255]);
//! assert_eq!((spec.thickness, spec.length, spec.gap), (2.0, 4.0, 2.0));
//! ```
//!
//! Going the other way, [`encode`] writes a [`CrosshairSpec`] as a code of either game, as
//! far as that game can show it.
//!
//! The CS2 code support is a port of [csgo-sharecode](https://github.com/akiver/csgo-sharecode)
//! by AkiVer, MIT licensed; see the `NOTICE` file.

pub mod cs2;
mod error;
mod spec;
pub mod valorant;

pub use cs2::Cs2Crosshair;
pub use error::Error;
pub use spec::{BLACK, CrosshairSpec, Dot, Lines, Outline, Rgba};
pub use valorant::ValorantProfile;

/// The format of a pasted code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// CS2 `CS` + 44 character share code.
    Cs2,
    /// `CSGO-xxxxx-xxxxx-xxxxx-xxxxx-xxxxx` share code (CS:GO or early CS2).
    Cs2Legacy,
    /// Valorant `0;P;...` profile code.
    Valorant,
}

/// Recognises which format a pasted string is, without validating its content.
///
/// Surrounding whitespace is ignored.
pub fn detect(code: &str) -> Result<Source, Error> {
    let code = code.trim();
    if code.is_empty() {
        return Err(Error::Empty);
    }
    match cs2::container(code) {
        Some(cs2::Container::Cs2) => return Ok(Source::Cs2),
        Some(cs2::Container::Legacy) => return Ok(Source::Cs2Legacy),
        None => {}
    }
    if valorant::looks_like(code) {
        return Ok(Source::Valorant);
    }
    Err(Error::Unrecognized)
}

/// A decoded code, in the shape of its own game.
#[derive(Debug, Clone, PartialEq)]
pub enum GameCrosshair {
    Cs2(Cs2Crosshair),
    Valorant(Box<ValorantProfile>),
}

impl GameCrosshair {
    /// The game-neutral description (Valorant: the primary crosshair).
    pub fn to_spec(&self) -> CrosshairSpec {
        match self {
            Self::Cs2(c) => c.to_spec(),
            Self::Valorant(p) => p.to_spec(),
        }
    }

    /// Writes the crosshair back to a code of its own format.
    pub fn to_code(&self) -> String {
        match self {
            Self::Cs2(c) => cs2::encode(c),
            Self::Valorant(p) => p.to_code(),
        }
    }
}

/// Detects the format of `code` and decodes it.
pub fn parse(code: &str) -> Result<GameCrosshair, Error> {
    match detect(code)? {
        Source::Cs2 | Source::Cs2Legacy => cs2::decode(code).map(GameCrosshair::Cs2),
        Source::Valorant => valorant::parse(code).map(|p| GameCrosshair::Valorant(Box::new(p))),
    }
}

/// The game to write a code for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Game {
    Cs2,
    Valorant,
}

/// Writes `spec` as a code that `game` imports, for a screen `screen_height` pixels high.
///
/// ```
/// use rustaim_gamecodes::{Game, decode, encode};
///
/// let spec = decode("0;P;c;5;h;0;0l;4;0o;2;0a;1;0f;0;1b;0").unwrap();
/// let code = encode(&spec, Game::Cs2, 1080);
/// assert!(code.starts_with("CS"));
/// assert_eq!(decode(&code).unwrap().length, 4.0);
/// ```
pub fn encode(spec: &CrosshairSpec, game: Game, screen_height: u16) -> String {
    match game {
        Game::Cs2 => cs2::encode(&Cs2Crosshair::V1(cs2::Cs2V1::from_spec(
            spec,
            screen_height,
        ))),
        Game::Valorant => ValorantProfile::from_spec(spec, screen_height).to_code(),
    }
}

/// Writes an old CS2 or CS:GO code as one that CS2 imports now. Since its update of
/// September 2026 it refuses codes that start with `CSGO-`.
///
/// ```
/// let code = rustaim_gamecodes::renew("CSGO-LibdP-VCVEd-ESayK-rSivi-2UBtG", 1080).unwrap();
/// assert_eq!(code.len(), 46);
/// assert!(rustaim_gamecodes::renew("0;P;c;5", 1080).is_err());
/// ```
pub fn renew(code: &str, screen_height: u16) -> Result<String, Error> {
    let new = cs2::decode(code)?.renewed(screen_height);
    Ok(cs2::encode(&Cs2Crosshair::V1(new)))
}

/// Detects, decodes and converts `code` to a [`CrosshairSpec`] in one call.
pub fn decode(code: &str) -> Result<CrosshairSpec, Error> {
    parse(code).map(|c| c.to_spec())
}
