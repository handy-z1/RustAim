use thiserror::Error;

/// Everything that can go wrong while recognising, decoding or encoding a code.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum Error {
    /// The input is empty or only whitespace.
    #[error("the code is empty")]
    Empty,

    /// The input does not look like any supported crosshair code.
    #[error("not a recognised CS2 or Valorant crosshair code")]
    Unrecognized,

    /// A share code holds a character outside the base-57 dictionary.
    #[error("invalid share code character {0:?}")]
    InvalidCharacter(char),

    /// A share code has the wrong number of characters for its container.
    #[error("invalid share code length: expected {expected} characters, got {actual}")]
    InvalidLength { expected: usize, actual: usize },

    /// The base-57 number is too large for the byte length of its container.
    #[error("share code value overflows its container")]
    Overflow,

    /// The checksum byte does not match the sum of the payload bytes.
    #[error("crosshair share code checksum mismatch (stored {stored}, computed {computed})")]
    Checksum { stored: u8, computed: u8 },

    /// The version byte names a layout this crate does not know.
    #[error("unsupported crosshair share code version {0}")]
    UnsupportedVersion(u8),

    /// A field holds a value the game itself rejects (for example a CS2 screen height of 0).
    #[error("invalid value for {field}")]
    InvalidField { field: &'static str },
}
