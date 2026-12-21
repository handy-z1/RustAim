//! Colors and type: black, white and the grays between them, so that the crosshair is
//! what has color.
//!
//! Areas differ in tone instead of being divided by lines. Pure white marks what is on, chosen
//! or being dragged. The type is Bahnschrift, the DIN of road signs and gauges, which every
//! supported Windows has.

use gpui::{App, Hsla, rgb};
use gpui_base::{Theme, ThemeAppearance};

/// Behind the presets and the title.
pub const DEEP: u32 = 0x000000;
pub const PANEL: u32 = 0x151515;
/// Fields and tracks, set into a panel.
pub const WELL: u32 = 0x050505;
/// Buttons, and what the pointer is on.
pub const RAISED: u32 = 0x2C2C2C;
pub const HOVER: u32 = 0x444444;
/// The parts of a control that must be seen when it is off; 3:1 against the panel.
pub const MARK: u32 = 0x8C8C8C;
pub const TEXT: u32 = 0xFFFFFF;
pub const DIM: u32 = 0xABABAB;
/// What is on, chosen or being dragged.
pub const ACCENT: u32 = 0xFFFFFF;
/// The only color, so that problems are not missed.
pub const ERROR: u32 = 0xFF8A80;

pub const SANS: &str = "Bahnschrift";
/// Windows' own symbols, the same on Windows 10 and 11.
pub const ICONS: &str = "Segoe MDL2 Assets";

/// Sets up gpui-base, which draws the text inputs, with our colors.
pub fn init(cx: &mut App) {
    // Registering its key bindings again for every editor window would pile them up.
    if cx.has_global::<Theme>() {
        return;
    }
    gpui_base::init(cx);
    let theme = Theme::global_mut(cx);
    theme.appearance = ThemeAppearance::Dark;
    let color = |value: u32| Hsla::from(rgb(value));
    let colors = &mut theme.tokens.colors;
    colors.surface = color(WELL);
    colors.foreground = color(TEXT);
    colors.muted_foreground = color(DIM);
    colors.border = color(RAISED);
    colors.selection = color(ACCENT).opacity(0.3);
}
