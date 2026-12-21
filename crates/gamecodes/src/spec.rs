//! The game-neutral crosshair description every decoder converts into.

/// Straight RGBA colour, 8 bits per channel.
pub type Rgba = [u8; 4];

/// Opaque black, the outline colour of every game that does not store one.
pub const BLACK: Rgba = [0, 0, 0, 255];

/// A game-neutral crosshair: what to draw, not how a particular game names it.
///
/// Sizes are in pixels at [`CrosshairSpec::reference_height`]: a renderer scales
/// them by `screen_height / reference_height` (or draws them 1:1 when it is
/// `None`). The top-level `thickness`, `length` and `gap` mirror the primary
/// arms (CS2's cross, Valorant's inner lines) so a simple renderer can ignore
/// [`CrosshairSpec::inner`] and [`CrosshairSpec::outer`].
#[derive(Debug, Clone, PartialEq)]
pub struct CrosshairSpec {
    /// Colour of the lines and of the dot.
    pub color: Rgba,
    /// Line thickness of the primary arms.
    pub thickness: f32,
    /// Arm length of the primary arms (from its inner end to its outer end).
    pub length: f32,
    /// Distance from the centre to the inner end of the primary arms. Can be negative (CS2).
    pub gap: f32,
    /// Centre dot, when enabled.
    pub dot: Option<Dot>,
    /// Outline drawn around every element, when enabled.
    pub outline: Option<Outline>,
    /// T-style: the top arm is hidden.
    pub t_style: bool,
    /// Primary arms with their per-line opacity and error behaviour, when shown.
    pub inner: Option<Lines>,
    /// Secondary arms (Valorant outer lines), when shown.
    pub outer: Option<Lines>,
    /// Screen height the sizes were authored at, `None` for raw screen pixels.
    pub reference_height: Option<u16>,
}

/// A centre dot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dot {
    /// Width and height of the (square) dot.
    pub size: f32,
    /// Opacity multiplier from 0 to 1, applied on top of the colour alpha.
    pub alpha: f32,
}

/// An outline around the crosshair elements.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Outline {
    /// Outline width on each side of an element.
    pub thickness: f32,
    /// Outline colour, alpha included.
    pub color: Rgba,
}

/// A set of four arms (or three with T-style).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lines {
    pub thickness: f32,
    /// Length of the horizontal arms.
    pub length: f32,
    /// Length of the vertical arms (equal to `length` unless the game separates them).
    pub vertical_length: f32,
    /// Distance from the centre to the inner end of the arms.
    pub offset: f32,
    /// Opacity multiplier from 0 to 1, applied on top of the colour alpha.
    pub alpha: f32,
    /// Multiplier by which movement spreads the arms, `None` when they stay static.
    pub movement_error: Option<f32>,
    /// Multiplier by which firing spreads the arms, `None` when they stay static.
    pub firing_error: Option<f32>,
}

impl Lines {
    /// Static arms with the same horizontal and vertical length.
    pub fn fixed(thickness: f32, length: f32, offset: f32, alpha: f32) -> Self {
        Self {
            thickness,
            length,
            vertical_length: length,
            offset,
            alpha,
            movement_error: None,
            firing_error: None,
        }
    }
}

/// Converts an opacity from 0 to 1 to an 8-bit alpha channel.
pub(crate) fn unit_to_u8(value: f32) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0).round() as u8
}
