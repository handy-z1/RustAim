//! The editor's numeric fields, and hotkey names. No drawing here.

use global_hotkey::hotkey::HotKey;
use gpui::Keystroke;

use crate::config::{Config, Crosshair, MAX_SCALE, MotionKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Field {
    Length,
    Thickness,
    Gap,
    Count,
    Rotation,
    OuterLength,
    OuterThickness,
    OuterGap,
    DotSize,
    OutlineThickness,
    CircleRadius,
    CircleThickness,
    ShapeSize,
    ShapeThickness,
    ShapeRotation,
    ImageSize,
    ImageRotation,
    Opacity,
    OffsetX,
    OffsetY,
    Scale,
    FrameSpeed,
    MotionSpeed,
    MotionReach,
    SpreadReach,
}

impl Field {
    pub const ALL: [Self; 25] = [
        Self::Length,
        Self::Thickness,
        Self::Gap,
        Self::Count,
        Self::Rotation,
        Self::OuterLength,
        Self::OuterThickness,
        Self::OuterGap,
        Self::DotSize,
        Self::OutlineThickness,
        Self::CircleRadius,
        Self::CircleThickness,
        Self::ShapeSize,
        Self::ShapeThickness,
        Self::ShapeRotation,
        Self::ImageSize,
        Self::ImageRotation,
        Self::Opacity,
        Self::OffsetX,
        Self::OffsetY,
        Self::Scale,
        Self::FrameSpeed,
        Self::MotionSpeed,
        Self::MotionReach,
        Self::SpreadReach,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Length | Self::OuterLength => "Length",
            Self::Thickness
            | Self::OuterThickness
            | Self::OutlineThickness
            | Self::CircleThickness
            | Self::ShapeThickness => "Thickness",
            Self::Gap | Self::OuterGap => "Gap",
            Self::Count => "Arms",
            Self::Rotation | Self::ShapeRotation | Self::ImageRotation => "Rotation",
            Self::DotSize | Self::ShapeSize | Self::ImageSize => "Size",
            Self::CircleRadius => "Radius",
            Self::Opacity => "Opacity",
            Self::OffsetX => "X",
            Self::OffsetY => "Y",
            Self::Scale => "Scale",
            Self::FrameSpeed => "Frames/s",
            Self::MotionSpeed => "Speed",
            Self::MotionReach | Self::SpreadReach => "Distance",
        }
    }

    /// What follows the number where it stands alone.
    pub fn unit(self) -> &'static str {
        match self {
            Self::Opacity => "%",
            Self::Scale => "×",
            Self::Rotation | Self::ShapeRotation | Self::ImageRotation => "°",
            _ => "",
        }
    }

    pub fn get(self, crosshair: &Crosshair) -> i32 {
        match self {
            Self::Length => crosshair.lines.length,
            Self::Thickness => crosshair.lines.thickness,
            Self::Gap => crosshair.lines.gap,
            Self::Count => crosshair.lines.count,
            Self::Rotation => crosshair.lines.rotation,
            Self::OuterLength => crosshair.outer.length,
            Self::OuterThickness => crosshair.outer.thickness,
            Self::OuterGap => crosshair.outer.gap,
            Self::ShapeSize => crosshair.shape.size,
            Self::ShapeThickness => crosshair.shape.thickness,
            Self::ShapeRotation => crosshair.shape.rotation,
            Self::ImageSize => crosshair.image.size,
            Self::ImageRotation => crosshair.image.rotation,
            Self::DotSize => crosshair.dot.size,
            Self::OutlineThickness => crosshair.outline.thickness,
            Self::CircleRadius => crosshair.circle.radius,
            Self::CircleThickness => crosshair.circle.thickness,
            Self::Opacity => (crosshair.opacity * 100.0).round() as i32,
            Self::OffsetX => crosshair.offset_x,
            Self::OffsetY => crosshair.offset_y,
            Self::Scale => crosshair.scale,
            Self::FrameSpeed => crosshair.animation.speed,
            Self::MotionSpeed => crosshair.motion.speed,
            Self::MotionReach => crosshair.motion.reach,
            Self::SpreadReach => crosshair.spread.reach,
        }
    }

    /// What the slider covers. Larger values are allowed.
    /// Offsets go both ways, so 0 pixels is in the middle.
    fn range(self) -> (i32, i32) {
        match self {
            Self::Length | Self::OuterLength | Self::CircleRadius | Self::ShapeSize => (0, 50),
            Self::Gap => (0, 30),
            Self::OuterGap => (0, 50),
            Self::Count => (1, 12),
            Self::Rotation | Self::ShapeRotation | Self::ImageRotation => (0, 359),
            Self::ImageSize => (0, 200),
            Self::DotSize => (0, 20),
            Self::Thickness
            | Self::OuterThickness
            | Self::CircleThickness
            | Self::ShapeThickness => (0, 10),
            Self::OutlineThickness => (0, 5),
            Self::Opacity => (0, 100),
            Self::OffsetX | Self::OffsetY => (-100, 100),
            Self::Scale => (1, MAX_SCALE),
            Self::FrameSpeed => (1, 30),
            Self::MotionSpeed => (0, 120),
            Self::MotionReach | Self::SpreadReach => (0, 30),
        }
    }

    /// Where the value sits in its range, from 0 to 1.
    pub fn level(self, crosshair: &Crosshair) -> f32 {
        let (low, high) = self.range();
        let level = (self.get(crosshair) - low) as f32 / (high - low) as f32;
        level.clamp(0.0, 1.0)
    }

    /// The value at a level, the other way around.
    pub fn at_level(self, level: f32) -> i32 {
        let (low, high) = self.range();
        low + (level.clamp(0.0, 1.0) * (high - low) as f32).round() as i32
    }

    /// The part this value belongs to is turned off, so changing it shows nothing.
    pub fn is_off(self, crosshair: &Crosshair) -> bool {
        match self {
            Self::DotSize => !crosshair.dot.enabled,
            Self::OutlineThickness => !crosshair.outline.enabled,
            Self::CircleRadius | Self::CircleThickness => !crosshair.circle.enabled,
            Self::Length | Self::Thickness | Self::Gap | Self::Count | Self::Rotation => {
                !crosshair.lines.any()
            }
            Self::OuterLength | Self::OuterThickness | Self::OuterGap => !crosshair.outer.enabled,
            Self::ShapeSize | Self::ShapeThickness | Self::ShapeRotation => {
                !crosshair.shape.enabled
            }
            Self::ImageSize | Self::ImageRotation => !crosshair.image.enabled,
            Self::FrameSpeed => !crosshair.drawing.enabled,
            Self::MotionSpeed => crosshair.motion.kind == MotionKind::None,
            Self::MotionReach => crosshair.motion.kind != MotionKind::Pulse,
            Self::SpreadReach => !crosshair.spread.enabled,
            Self::Opacity | Self::OffsetX | Self::OffsetY | Self::Scale => false,
        }
    }

    /// Like [`Self::set`], and turns on the part the value belongs to.
    pub fn adjust(self, crosshair: &mut Crosshair, value: i32) {
        self.set(crosshair, value);
        if !self.is_off(crosshair) {
            return;
        }
        match self {
            Self::Length | Self::Thickness | Self::Gap | Self::Count | Self::Rotation => {
                let lines = &mut crosshair.lines;
                (lines.top, lines.bottom, lines.left, lines.right) = (true, true, true, true);
            }
            Self::OuterLength | Self::OuterThickness | Self::OuterGap => {
                crosshair.outer.enabled = true;
            }
            Self::ShapeSize | Self::ShapeThickness | Self::ShapeRotation => {
                crosshair.shape.enabled = true;
            }
            Self::ImageSize | Self::ImageRotation => crosshair.image.enabled = true,
            Self::DotSize => crosshair.dot.enabled = true,
            Self::OutlineThickness => crosshair.outline.enabled = true,
            Self::CircleRadius | Self::CircleThickness => crosshair.circle.enabled = true,
            Self::FrameSpeed => crosshair.drawing.enabled = true,
            Self::MotionSpeed => crosshair.motion.kind = MotionKind::Spin,
            Self::MotionReach => crosshair.motion.kind = MotionKind::Pulse,
            Self::SpreadReach => crosshair.spread.enabled = true,
            Self::Opacity | Self::OffsetX | Self::OffsetY | Self::Scale => {}
        }
    }

    /// Out-of-range values are fixed by `Config::sanitize`.
    pub fn set(self, crosshair: &mut Crosshair, value: i32) {
        let target = match self {
            Self::Length => &mut crosshair.lines.length,
            Self::Thickness => &mut crosshair.lines.thickness,
            Self::Gap => &mut crosshair.lines.gap,
            Self::Count => &mut crosshair.lines.count,
            Self::Rotation => &mut crosshair.lines.rotation,
            Self::OuterLength => &mut crosshair.outer.length,
            Self::OuterThickness => &mut crosshair.outer.thickness,
            Self::OuterGap => &mut crosshair.outer.gap,
            Self::ShapeSize => &mut crosshair.shape.size,
            Self::ShapeThickness => &mut crosshair.shape.thickness,
            Self::ShapeRotation => &mut crosshair.shape.rotation,
            Self::ImageSize => &mut crosshair.image.size,
            Self::ImageRotation => &mut crosshair.image.rotation,
            Self::DotSize => &mut crosshair.dot.size,
            Self::OutlineThickness => &mut crosshair.outline.thickness,
            Self::CircleRadius => &mut crosshair.circle.radius,
            Self::CircleThickness => &mut crosshair.circle.thickness,
            Self::Opacity => {
                crosshair.opacity = value as f32 / 100.0;
                return;
            }
            Self::OffsetX => &mut crosshair.offset_x,
            Self::OffsetY => &mut crosshair.offset_y,
            Self::Scale => &mut crosshair.scale,
            Self::FrameSpeed => &mut crosshair.animation.speed,
            Self::MotionSpeed => &mut crosshair.motion.speed,
            Self::MotionReach => &mut crosshair.motion.reach,
            Self::SpreadReach => &mut crosshair.spread.reach,
        };
        *target = value;
    }
}

/// How many pixels of dragging change a value by one.
pub fn pixels_per_step(coarse: bool, fine: bool) -> f32 {
    match (coarse, fine) {
        (true, _) => 0.8,
        (_, true) => 24.0,
        _ => 6.0,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HotkeySlot {
    Toggle,
    Next,
    Previous,
    /// Switches to the preset at this index.
    Preset(usize),
}

impl HotkeySlot {
    pub const GENERAL: [Self; 3] = [Self::Toggle, Self::Next, Self::Previous];

    /// Every hotkey of `config`.
    pub fn all(config: &Config) -> impl Iterator<Item = Self> + use<> {
        let presets = (0..config.presets.len()).map(Self::Preset);
        Self::GENERAL.into_iter().chain(presets)
    }

    /// What it does, for the user.
    pub fn label(self, config: &Config) -> String {
        match self {
            Self::Toggle => "Show or hide".into(),
            Self::Next => "Next preset".into(),
            Self::Previous => "Previous preset".into(),
            Self::Preset(index) => match config.presets.get(index) {
                Some(preset) => format!("Switch to {}", preset.name),
                None => "Switch to a preset".into(),
            },
        }
    }

    pub fn get(self, config: &Config) -> &str {
        let hotkeys = &config.hotkeys;
        match self {
            Self::Toggle => &hotkeys.toggle,
            Self::Next => &hotkeys.next_preset,
            Self::Previous => &hotkeys.prev_preset,
            Self::Preset(index) => config.presets.get(index).map_or("", |it| &it.hotkey),
        }
    }

    /// Does nothing for a preset that is gone.
    pub fn set(self, config: &mut Config, text: String) {
        let hotkeys = &mut config.hotkeys;
        match self {
            Self::Toggle => hotkeys.toggle = text,
            Self::Next => hotkeys.next_preset = text,
            Self::Previous => hotkeys.prev_preset = text,
            Self::Preset(index) => {
                if let Some(preset) = config.presets.get_mut(index) {
                    preset.hotkey = text;
                }
            }
        }
    }
}

/// A hotkey as people know it. The config says Super for the Windows key, as the hotkey library
/// wants.
pub fn shown(hotkey: &str) -> String {
    hotkey.replace("Super", "Win")
}

/// The config text for a pressed key combination, such as "Ctrl+Alt+F9".
pub fn hotkey_text(keystroke: &Keystroke) -> Result<String, &'static str> {
    let modifiers = keystroke.modifiers;
    let key = &keystroke.key;
    let is_function_key = key.len() > 1
        && key
            .strip_prefix('f')
            .is_some_and(|number| number.parse::<u8>().is_ok());
    // Windows would take the key away from every other app, including games.
    if !is_function_key && !(modifiers.control || modifiers.alt || modifiers.platform) {
        return Err("Add Ctrl, Alt or Win to that key");
    }
    let mut parts = Vec::new();
    for (held, name) in [
        (modifiers.control, "Ctrl"),
        (modifiers.alt, "Alt"),
        (modifiers.shift, "Shift"),
        (modifiers.platform, "Super"),
    ] {
        if held {
            parts.push(name.to_string());
        }
    }
    let mut letters = key.chars();
    let name = letters
        .next()
        .map(|first| first.to_uppercase().chain(letters).collect());
    parts.extend(name);
    let text = parts.join("+");
    match text.parse::<HotKey>() {
        Ok(_) => Ok(text),
        Err(_) => Err("That key can't be used as a hotkey"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn fields_read_back_what_they_set() {
        let mut crosshair = Crosshair::default();
        for (value, field) in (11..).zip(Field::ALL) {
            field.set(&mut crosshair, value);
        }
        for (value, field) in (11..).zip(Field::ALL) {
            assert_eq!(field.get(&crosshair), value, "{field:?}");
        }
    }

    #[test]
    fn adjusting_turns_the_part_on() {
        let mut crosshair = Crosshair::default();
        crosshair.outline.enabled = false;
        for field in Field::ALL {
            field.adjust(&mut crosshair, 3);
            assert!(!field.is_off(&crosshair), "{field:?}");
        }
    }

    #[test]
    fn levels_cover_the_usual_range() {
        let mut crosshair = Crosshair::default();
        assert_eq!(Field::Opacity.level(&crosshair), 1.0);
        assert_eq!(Field::OffsetX.level(&crosshair), 0.5);
        Field::Length.set(&mut crosshair, 900);
        assert_eq!(Field::Length.level(&crosshair), 1.0);
        for field in Field::ALL {
            let (low, high) = field.range();
            for value in low..=high {
                field.set(&mut crosshair, value);
                assert_eq!(field.at_level(field.level(&crosshair)), value, "{field:?}");
            }
        }
    }

    #[test]
    fn every_opacity_percentage_survives_saving() {
        for percent in 0..=100 {
            let mut config = Config::default();
            Field::Opacity.set(&mut config.presets[0], percent);
            let text = toml::to_string(&config).unwrap();
            let loaded = Config::parse(&text).unwrap();
            assert_eq!(Field::Opacity.get(&loaded.presets[0]), percent);
            assert_eq!(loaded, config);
        }
    }

    #[test]
    fn hotkeys_from_keystrokes() {
        let text = |keys| hotkey_text(&Keystroke::parse(keys).unwrap());
        assert_eq!(text("ctrl-alt-f9").as_deref(), Ok("Ctrl+Alt+F9"));
        assert_eq!(text("ctrl-alt-right").as_deref(), Ok("Ctrl+Alt+Right"));
        assert_eq!(text("ctrl-shift-x").as_deref(), Ok("Ctrl+Shift+X"));
        assert_eq!(text("alt-5").as_deref(), Ok("Alt+5"));
        assert_eq!(text("f6").as_deref(), Ok("F6"));
        assert!(text("x").is_err());
        assert!(text("shift-f").is_err());
    }
}
