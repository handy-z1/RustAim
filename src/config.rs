//! User configuration: the TOML schema, loading, and first-run defaults.

use std::str::FromStr;

use anyhow::{Result, bail};
use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{DeserializeOwned, Error as _},
};
use toml_edit::{DocumentMut, Item, Table, TableLike};

use crate::{drawing::Drawing, monitor::Monitor, polygon};

const HEADER: &str = "\
# RustAim configuration. Saving this file updates the overlay immediately.
# All sizes are physical pixels. Colors are \"#RRGGBB\" or \"#RRGGBBAA\".
# monitor is \"primary\", \"follow-foreground\" or a number, counted from the left.

";

/// The most that [`Crosshair::scale`] can enlarge a crosshair.
pub const MAX_SCALE: i32 = 4;
/// The most frames a drawing can have.
pub const MAX_FRAMES: usize = 32;
/// How far a crosshair can be from the middle of the screen.
const MAX_OFFSET: i32 = 10_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl FromStr for Color {
    type Err = anyhow::Error;

    fn from_str(text: &str) -> Result<Self> {
        let hex = text.trim().trim_start_matches('#');
        if !hex.bytes().all(|b| b.is_ascii_hexdigit()) || !matches!(hex.len(), 6 | 8) {
            bail!("invalid color {text:?}, expected #RRGGBB or #RRGGBBAA");
        }
        let value = u32::from_str_radix(hex, 16)?;
        let rgba = if hex.len() == 6 {
            value << 8 | 0xff
        } else {
            value
        };
        let [r, g, b, a] = rgba.to_be_bytes();
        Ok(Self { r, g, b, a })
    }
}

impl Serialize for Color {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let Self { r, g, b, a } = self;
        serializer.collect_str(&format_args!("#{r:02X}{g:02X}{b:02X}{a:02X}"))
    }
}

impl<'de> Deserialize<'de> for Color {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer)?
            .parse()
            .map_err(D::Error::custom)
    }
}

/// The color of one part: its own, or the crosshair's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PartColor(pub Option<Color>);

const SAME: &str = "same";

impl Serialize for PartColor {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self.0 {
            Some(color) => color.serialize(serializer),
            None => serializer.serialize_str(SAME),
        }
    }
}

impl<'de> Deserialize<'de> for PartColor {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        if text.trim() == SAME {
            return Ok(Self(None));
        }
        let color = text.parse().map_err(D::Error::custom)?;
        Ok(Self(Some(color)))
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Index of the active preset, starting at 0.
    pub active: usize,
    pub monitor: Monitor,
    /// Shows the crosshair only while one of `games` is in front.
    pub only_in_games: bool,
    /// Hides the crosshair while the mouse pointer shows, such as in a game's menus.
    pub hide_with_pointer: bool,
    /// Keeps a picture of the crosshair up to date, for OBS.
    pub stream_picture: bool,
    /// What versions up to 0.5 had instead of `aiming`. [`Config::sanitize`] moves it there.
    #[serde(skip_serializing)]
    pub hide_while_aiming: bool,
    pub aiming: Aiming,
    pub hotkeys: Hotkeys,
    pub games: Vec<Game>,
    pub presets: Vec<Crosshair>,
}

/// An index into the presets, or `None` for the active one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PresetChoice(pub Option<usize>);

const ACTIVE: &str = "active";

impl Serialize for PresetChoice {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self.0 {
            Some(index) => serializer.serialize_u64(index as u64),
            None => serializer.serialize_str(ACTIVE),
        }
    }
}

impl<'de> Deserialize<'de> for PresetChoice {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Value {
            Index(usize),
            Name(String),
        }
        match Value::deserialize(deserializer) {
            Ok(Value::Index(index)) => Ok(Self(Some(index))),
            Ok(Value::Name(name)) if name == ACTIVE => Ok(Self(None)),
            _ => Err(D::Error::custom(
                "preset must be \"active\" or a number from 0",
            )),
        }
    }
}

/// A program in which the crosshair is different.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Game {
    /// The file name, such as `cs2.exe`.
    pub exe: String,
    /// What the editor calls it.
    pub name: String,
    pub preset: PresetChoice,
    /// Whether `aiming` counts in this game.
    pub aiming: bool,
    /// Moves the crosshair in this game, on top of the preset's own position.
    pub offset_x: i32,
    pub offset_y: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AimAction {
    #[default]
    Nothing,
    /// Hides the crosshair while aiming.
    Hide,
    /// Shows it only while aiming.
    Show,
    /// Shows another preset while aiming.
    Switch,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AimButton {
    #[default]
    Right,
    Middle,
    /// The two on the side.
    Back,
    Forward,
}

/// What happens while the player aims.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Aiming {
    pub action: AimAction,
    pub button: AimButton,
    /// One press starts aiming and the next one ends it, instead of holding the button.
    pub toggle: bool,
    /// What `AimAction::Switch` shows.
    pub preset: PresetChoice,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Hotkeys {
    pub toggle: String,
    pub next_preset: String,
    pub prev_preset: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Crosshair {
    pub name: String,
    /// A global hotkey that switches to this preset, or empty for none.
    pub hotkey: String,
    pub color: Color,
    pub opacity: f32,
    /// Shows every pixel as this many in each direction, from 1 to [`MAX_SCALE`].
    pub scale: i32,
    pub offset_x: i32,
    pub offset_y: i32,
    pub lines: Lines,
    pub outer: OuterLines,
    pub dot: Dot,
    pub outline: Outline,
    pub circle: Circle,
    pub shape: Shape,
    pub image: Image,
    pub drawing: Drawing,
    pub animation: Animation,
    pub motion: Motion,
    pub spread: Spread,
}

/// What makes a drawing move: more pictures, shown one after the other.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Animation {
    /// Frames a second.
    pub speed: i32,
    /// What follows the drawing itself, which is the first frame.
    pub frames: Vec<Drawing>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MotionKind {
    #[default]
    None,
    /// Turns the lines and the shape.
    Spin,
    /// Moves the lines and the circle out and back in.
    Pulse,
    Fade,
    Rainbow,
}

/// What the crosshair does all the time.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Motion {
    pub kind: MotionKind,
    /// Rounds a minute.
    pub speed: i32,
    /// How far `MotionKind::Pulse` goes.
    pub reach: i32,
}

/// Moves the lines and the circle apart while the left mouse button is held.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Spread {
    pub enabled: bool,
    pub reach: i32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Lines {
    pub length: i32,
    pub thickness: i32,
    pub gap: i32,
    /// How many arms there are. The four switches below only count when it is 4.
    pub count: i32,
    /// Clockwise, in degrees.
    pub rotation: i32,
    pub top: bool,
    pub bottom: bool,
    pub left: bool,
    pub right: bool,
}

impl Lines {
    /// Whether any arm is on.
    pub fn any(&self) -> bool {
        self.top || self.bottom || self.left || self.right
    }
}

/// A second set of lines further out, pointing the same way.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct OuterLines {
    pub enabled: bool,
    pub length: i32,
    pub thickness: i32,
    pub gap: i32,
    pub color: PartColor,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Dot {
    pub enabled: bool,
    pub size: i32,
    pub color: PartColor,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Figure {
    #[default]
    Triangle,
    Square,
    Diamond,
    Hexagon,
    Star,
    Heart,
    Chevron,
    Corners,
    Arcs,
}

impl Figure {
    pub const ALL: [Self; 9] = [
        Self::Triangle,
        Self::Square,
        Self::Diamond,
        Self::Hexagon,
        Self::Star,
        Self::Heart,
        Self::Chevron,
        Self::Corners,
        Self::Arcs,
    ];
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Shape {
    pub enabled: bool,
    pub figure: Figure,
    /// From the centre to the outside.
    pub size: i32,
    pub thickness: i32,
    pub filled: bool,
    /// Clockwise, in degrees.
    pub rotation: i32,
    pub color: PartColor,
}

/// A picture from the `images` folder next to the config file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Image {
    pub enabled: bool,
    pub file: String,
    /// The longer side on the screen.
    pub size: i32,
    /// Clockwise, in degrees.
    pub rotation: i32,
    /// Shows it in shades of the crosshair's color.
    pub recolor: bool,
    pub remove_background: bool,
    /// Which frame of a picture that moves shows now. Only `motion` changes it.
    #[serde(skip)]
    pub frame: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Outline {
    pub enabled: bool,
    pub thickness: i32,
    pub color: Color,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Circle {
    pub enabled: bool,
    pub radius: i32,
    pub thickness: i32,
    pub color: PartColor,
}

impl Default for Hotkeys {
    fn default() -> Self {
        Self {
            toggle: "Ctrl+Alt+F9".into(),
            next_preset: "Ctrl+Alt+Right".into(),
            prev_preset: "Ctrl+Alt+Left".into(),
        }
    }
}

impl Default for Game {
    fn default() -> Self {
        Self {
            exe: String::new(),
            name: String::new(),
            preset: PresetChoice::default(),
            aiming: true,
            offset_x: 0,
            offset_y: 0,
        }
    }
}

impl Default for Animation {
    fn default() -> Self {
        Self {
            speed: 8,
            frames: Vec::new(),
        }
    }
}

impl Crosshair {
    /// How many frames the drawing has, at least 1.
    pub fn frame_count(&self) -> usize {
        self.animation.frames.len() + 1
    }

    /// One frame of the drawing, counted from 0.
    pub fn frame(&self, index: usize) -> &Drawing {
        let later = index.checked_sub(1);
        let later = later.and_then(|index| self.animation.frames.get(index));
        later.unwrap_or(&self.drawing)
    }

    pub fn frame_mut(&mut self, index: usize) -> &mut Drawing {
        let later = index.checked_sub(1);
        let later = later.and_then(|index| self.animation.frames.get_mut(index));
        later.unwrap_or(&mut self.drawing)
    }

    pub fn frames(&self) -> Vec<Drawing> {
        (0..self.frame_count())
            .map(|index| self.frame(index).clone())
            .collect()
    }

    /// Replaces all frames of the drawing. It stays shown or hidden.
    pub fn set_frames(&mut self, frames: Vec<Drawing>) {
        let mut frames = frames.into_iter();
        let enabled = self.drawing.enabled;
        self.drawing = frames.next().unwrap_or_default().with_enabled(enabled);
        self.animation.frames = frames.collect();
    }

    /// The crosshair with one frame of its drawing, standing still.
    pub fn at_frame(&self, index: usize) -> Self {
        let mut still = self.clone();
        still.drawing = self.frame(index).clone().with_enabled(self.drawing.enabled);
        still.animation.frames = Vec::new();
        still
    }
}

impl Default for Motion {
    fn default() -> Self {
        Self {
            kind: MotionKind::default(),
            speed: 30,
            reach: 6,
        }
    }
}

impl Default for Spread {
    fn default() -> Self {
        Self {
            enabled: false,
            reach: 8,
        }
    }
}

impl Default for Lines {
    fn default() -> Self {
        Self {
            length: 8,
            thickness: 2,
            gap: 4,
            count: 4,
            rotation: 0,
            top: true,
            bottom: true,
            left: true,
            right: true,
        }
    }
}

impl Default for OuterLines {
    fn default() -> Self {
        Self {
            enabled: false,
            length: 4,
            thickness: 2,
            gap: 18,
            color: PartColor::default(),
        }
    }
}

impl Default for Shape {
    fn default() -> Self {
        Self {
            enabled: false,
            figure: Figure::default(),
            size: 12,
            thickness: 2,
            filled: false,
            rotation: 0,
            color: PartColor::default(),
        }
    }
}

impl Default for Image {
    fn default() -> Self {
        Self {
            enabled: false,
            file: String::new(),
            size: 48,
            recolor: false,
            rotation: 0,
            remove_background: false,
            frame: 0,
        }
    }
}

impl Default for Dot {
    fn default() -> Self {
        Self {
            enabled: false,
            size: 2,
            color: PartColor::default(),
        }
    }
}

impl Default for Outline {
    fn default() -> Self {
        Self {
            enabled: true,
            thickness: 1,
            color: Color {
                r: 0,
                g: 0,
                b: 0,
                a: 255,
            },
        }
    }
}

impl Default for Circle {
    fn default() -> Self {
        Self {
            enabled: false,
            radius: 12,
            thickness: 2,
            color: PartColor::default(),
        }
    }
}

impl Default for Crosshair {
    fn default() -> Self {
        Self {
            name: "Classic".into(),
            hotkey: String::new(),
            color: Color {
                r: 0,
                g: 255,
                b: 0,
                a: 255,
            },
            opacity: 1.0,
            scale: 1,
            offset_x: 0,
            offset_y: 0,
            lines: Lines::default(),
            outer: OuterLines::default(),
            dot: Dot::default(),
            outline: Outline::default(),
            circle: Circle::default(),
            shape: Shape::default(),
            image: Image::default(),
            drawing: Drawing::default(),
            animation: Animation::default(),
            motion: Motion::default(),
            spread: Spread::default(),
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        let no_lines = Lines {
            top: false,
            bottom: false,
            left: false,
            right: false,
            ..Lines::default()
        };
        let dot = Dot {
            enabled: true,
            size: 4,
            ..Dot::default()
        };
        Self {
            active: 0,
            monitor: Monitor::default(),
            only_in_games: false,
            hide_with_pointer: false,
            stream_picture: false,
            hide_while_aiming: false,
            aiming: Aiming::default(),
            hotkeys: Hotkeys::default(),
            games: Vec::new(),
            presets: vec![
                Crosshair::default(),
                Crosshair {
                    name: "T-style".into(),
                    lines: Lines {
                        top: false,
                        ..Lines::default()
                    },
                    ..Crosshair::default()
                },
                Crosshair {
                    name: "Dot".into(),
                    lines: no_lines.clone(),
                    dot: dot.clone(),
                    ..Crosshair::default()
                },
                Crosshair {
                    name: "Circle".into(),
                    lines: no_lines,
                    dot,
                    circle: Circle {
                        enabled: true,
                        ..Circle::default()
                    },
                    ..Crosshair::default()
                },
            ],
        }
    }
}

impl Config {
    pub fn parse(text: &str) -> Result<Self> {
        let mut config: Self =
            toml::from_str(text.trim_start_matches('\u{feff}')).map_err(|error| {
                // The full error spans several lines; the status line and tray have one.
                let full = error.to_string();
                let place = full.lines().next().unwrap_or_default();
                anyhow::anyhow!("{place}: {}", error.message())
            })?;
        config.sanitize();
        Ok(config)
    }

    /// What can be used of a file that [`Self::parse`] refuses. Only the settings that are
    /// wrong get their defaults.
    pub fn rescue(text: &str) -> Option<Self> {
        let mut table: toml::Table = text.trim_start_matches('\u{feff}').parse().ok()?;
        let (presets, games) = (table.remove("presets"), table.remove("games"));
        let mut config: Self = usable(table);
        if let Some(presets) = presets.and_then(usable_list) {
            config.presets = presets;
        }
        config.games = games.and_then(usable_list).unwrap_or_default();
        config.sanitize();
        Some(config)
    }

    pub fn active_crosshair(&self) -> &Crosshair {
        &self.presets[self.active]
    }

    pub fn active_crosshair_mut(&mut self) -> &mut Crosshair {
        &mut self.presets[self.active]
    }

    /// The preset `step` places after `index`, wrapping around the list.
    pub fn after(&self, index: usize, step: isize) -> usize {
        (index as isize + step).rem_euclid(self.presets.len() as isize) as usize
    }

    /// The presets that games and aiming refer to.
    fn choices(&mut self) -> impl Iterator<Item = &mut PresetChoice> {
        let games = self.games.iter_mut().map(|game| &mut game.preset);
        games.chain([&mut self.aiming.preset])
    }

    /// Removes a preset. What showed it shows the active one instead.
    pub fn remove_preset(&mut self, index: usize) {
        self.presets.remove(index);
        let last = self.presets.len().saturating_sub(1);
        // The active one's place goes to the next.
        self.active = (self.active - usize::from(self.active > index)).min(last);
        for choice in self.choices() {
            choice.0 = match choice.0 {
                Some(chosen) if chosen == index => None,
                Some(chosen) => Some(chosen - usize::from(chosen > index)),
                None => None,
            };
        }
    }

    /// Moves a preset in the list. Everything that refers to one still does.
    pub fn move_preset(&mut self, from: usize, to: usize) {
        let preset = self.presets.remove(from);
        self.presets.insert(to, preset);
        self.active = moved(self.active, from, to);
        for choice in self.choices() {
            choice.0 = choice.0.map(|index| moved(index, from, to));
        }
    }

    /// Brings every value into a range the overlay can draw.
    pub fn sanitize(&mut self) {
        if self.presets.is_empty() {
            self.presets.push(Crosshair::default());
        }
        self.active = self.active.min(self.presets.len() - 1);
        let count = self.presets.len();
        for choice in self.choices() {
            choice.0 = choice.0.filter(|index| *index < count);
        }
        if std::mem::take(&mut self.hide_while_aiming) && self.aiming.action == AimAction::Nothing {
            self.aiming.action = AimAction::Hide;
        }
        for game in &mut self.games {
            // People may paste the whole path.
            if let Some(at) = game.exe.rfind(['\\', '/']) {
                game.exe.drain(..=at);
            }
            for offset in [&mut game.offset_x, &mut game.offset_y] {
                *offset = (*offset).clamp(-MAX_OFFSET, MAX_OFFSET);
            }
        }
        for preset in &mut self.presets {
            preset.opacity = if preset.opacity.is_finite() {
                preset.opacity.clamp(0.0, 1.0)
            } else {
                1.0
            };
            for offset in [&mut preset.offset_x, &mut preset.offset_y] {
                *offset = (*offset).clamp(-MAX_OFFSET, MAX_OFFSET);
            }
            for (value, max) in [
                (&mut preset.lines.length, 1000),
                (&mut preset.lines.thickness, 200),
                (&mut preset.lines.gap, 1000),
                (&mut preset.dot.size, 200),
                (&mut preset.outline.thickness, 50),
                (&mut preset.circle.radius, 1000),
                (&mut preset.circle.thickness, 200),
                (&mut preset.outer.length, 1000),
                (&mut preset.outer.thickness, 200),
                (&mut preset.outer.gap, 1000),
                (&mut preset.shape.size, 200),
                (&mut preset.shape.thickness, 200),
                (&mut preset.image.size, 1000),
                (&mut preset.motion.speed, 600),
                (&mut preset.motion.reach, 100),
                (&mut preset.spread.reach, 100),
            ] {
                *value = (*value).clamp(0, max);
            }
            preset.lines.count = preset.lines.count.clamp(1, 12);
            preset.animation.speed = preset.animation.speed.clamp(1, 60);
            preset.animation.frames.truncate(MAX_FRAMES - 1);
            for frame in &mut preset.animation.frames {
                // Only the first one says whether the drawing shows.
                frame.enabled = true;
            }
            preset.scale = preset.scale.clamp(1, MAX_SCALE);
            for turn in [
                &mut preset.lines.rotation,
                &mut preset.shape.rotation,
                &mut preset.image.rotation,
            ] {
                *turn = polygon::full_turn(*turn);
            }
        }
    }
}

/// Where the entry at `index` of a list ends up when the one at `from` moves to `to`.
fn moved(index: usize, from: usize, to: usize) -> usize {
    if index == from {
        return to;
    }
    let without = index - usize::from(index > from);
    without + usize::from(without >= to)
}

/// The tables in a list, each without the settings that don't fit.
fn usable_list<T: DeserializeOwned + Default>(list: toml::Value) -> Option<Vec<T>> {
    let toml::Value::Array(list) = list else {
        return None;
    };
    let tables = list.into_iter().filter_map(|entry| match entry {
        toml::Value::Table(table) => Some(usable(table)),
        _ => None,
    });
    Some(tables.collect())
}

/// Reads `table` without the settings that don't fit.
fn usable<T: DeserializeOwned + Default>(mut table: toml::Table) -> T {
    table.retain(|key, value| {
        let alone = toml::Table::from_iter([(key.to_string(), value.clone())]);
        alone.try_into::<T>().is_ok()
    });
    table.try_into().unwrap_or_default()
}

/// Writes `config` into the existing file `text`, keeping its comments and layout.
pub fn merge_into(text: &str, config: &Config) -> Result<String> {
    let mut document: DocumentMut = text.trim_start_matches('\u{feff}').parse()?;
    let new: DocumentMut = toml::to_string_pretty(config)?.parse()?;
    merge_tables(document.as_table_mut(), new.as_table());
    // Now in `aiming`; here it would come back when that is turned off.
    document.remove("hide_while_aiming");
    Ok(document.to_string())
}

/// The text of a new config file.
pub fn new_file(config: &Config) -> Result<String> {
    Ok(format!("{HEADER}{}", toml::to_string_pretty(config)?))
}

fn merge_tables(old: &mut dyn TableLike, new: &dyn TableLike) {
    for (key, new_item) in new.iter() {
        let was_value = old.get(key).is_some_and(Item::is_value);
        if old.contains_key(key)
            && was_value != new_item.is_value()
            && let Some(mut key) = old.key_mut(key)
        {
            // `games = []` becomes `[[games]]`, or the other way around. Only the first has a
            // space after the name.
            let space = if was_value { "" } else { " " };
            key.leaf_decor_mut().set_suffix(space);
        }
        match old.get_mut(key) {
            Some(old_item) => merge_items(old_item, new_item),
            None => {
                old.insert(key, unplaced(new_item.clone()));
            }
        }
    }
}

fn merge_items(old: &mut Item, new: &Item) {
    if let (Some(old), Some(new)) = (old.as_table_like_mut(), new.as_table_like()) {
        merge_tables(old, new);
    } else if let (Some(old), Some(new)) = (old.as_array_of_tables_mut(), new.as_array_of_tables())
    {
        while old.len() > new.len() {
            old.remove(old.len() - 1);
        }
        for (index, new) in new.iter().enumerate() {
            match old.get_mut(index) {
                Some(old) => merge_tables(old, new),
                None => {
                    let mut new = new.clone();
                    unplace(&mut new);
                    old.push(new);
                }
            }
        }
    } else if let (Some(old), Some(new)) = (old.as_value_mut(), new.as_value()) {
        // The decor holds the spacing and comments around a value.
        let decor = old.decor().clone();
        *old = new.clone();
        *old.decor_mut() = decor;
    } else {
        *old = unplaced(new.clone());
    }
}

/// Tables remember their place in the document they come from. Without it they follow
/// the table they are added to, instead of ending up in another preset.
fn unplaced(mut item: Item) -> Item {
    if let Some(table) = item.as_table_mut() {
        unplace(table);
    } else if let Some(tables) = item.as_array_of_tables_mut() {
        tables.iter_mut().for_each(unplace);
    }
    item
}

fn unplace(table: &mut Table) {
    table.set_position(None);
    for (_, item) in table.iter_mut() {
        *item = unplaced(std::mem::take(item));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_round_trip() {
        let text = toml::to_string_pretty(&Config::default()).unwrap();
        assert_eq!(Config::parse(&text).unwrap(), Config::default());
    }

    #[test]
    fn missing_fields_use_defaults() {
        let config = Config::parse("[[presets]]\nname = \"Mine\"\nlines.gap = 9").unwrap();
        assert_eq!(config.presets[0].lines.gap, 9);
        assert_eq!(
            config.presets[0].lines.length,
            Crosshair::default().lines.length
        );
        assert_eq!(config.hotkeys, Hotkeys::default());
    }

    #[test]
    fn colors() {
        let expected = Color {
            r: 0xff,
            g: 0x5a,
            b: 0x1f,
            a: 0x80,
        };
        assert_eq!("#FF5A1F80".parse::<Color>().unwrap(), expected);
        assert_eq!("ff5a1f".parse::<Color>().unwrap().a, 255);
        for bad in ["", "#fff", "#GG0000", "#+12345", "é12345"] {
            assert!(bad.parse::<Color>().is_err(), "{bad}");
        }
    }

    #[test]
    fn out_of_range_values_are_clamped() {
        let text = "active = 9\n[[presets]]\nopacity = 7.0\nlines.thickness = -3\nscale = 9";
        let config = Config::parse(text).unwrap();
        assert_eq!(config.active, 0);
        assert_eq!(config.presets[0].scale, MAX_SCALE);
        let small = Config::parse("[[presets]]\nscale = 0").unwrap();
        assert_eq!(small.presets[0].scale, 1);
        assert_eq!(config.presets[0].opacity, 1.0);
        assert_eq!(config.presets[0].lines.thickness, 0);
        assert_eq!(Config::parse("presets = []").unwrap().presets.len(), 1);
    }

    #[test]
    fn parts_can_have_their_own_color() {
        let text = "[[presets]]\ndot.color = \"#FF0000\"\nshape.color = \"same\"";
        let mut config = Config::parse(text).unwrap();
        let red = "#FF0000".parse().unwrap();
        assert_eq!(config.presets[0].dot.color, PartColor(Some(red)));
        assert_eq!(config.presets[0].shape.color, PartColor(None));
        // Going back to the crosshair's color has to survive merging, too.
        config.presets[0].dot.color = PartColor(None);
        let saved = merge_into(text, &config).unwrap();
        assert_eq!(Config::parse(&saved).unwrap(), config);
        assert!(Config::parse("[[presets]]\ndot.color = \"reddish\"").is_err());
    }

    #[test]
    fn one_mistake_costs_one_setting() {
        let text = "active = 1\nmonitor = \"left\"\n\
                    [[presets]]\nname = \"A\"\ncolor = \"reddish\"\nlines.gap = 9\n\
                    [[presets]]\nname = \"B\"\n[presets.shape]\nfigure = \"cube\"\n";
        assert!(Config::parse(text).is_err());
        let config = Config::rescue(text).unwrap();
        assert_eq!((config.active, config.monitor), (1, Monitor::Primary));
        let [a, b] = config.presets.as_slice() else {
            panic!("{:?}", config.presets);
        };
        assert_eq!((a.name.as_str(), b.name.as_str()), ("A", "B"));
        assert_eq!(a.color, Crosshair::default().color);
        assert_eq!(a.lines.gap, 9);
        assert_eq!(b.shape, Shape::default());
        assert_eq!(Config::rescue("active = = 1"), None);
        let fine = toml::to_string_pretty(&Config::default()).unwrap();
        assert_eq!(Config::rescue(&fine), Some(Config::default()));
    }

    #[test]
    fn cycling_wraps() {
        let config = Config::default();
        let last = config.presets.len() - 1;
        assert_eq!((config.after(0, -1), config.after(last, 1)), (last, 0));
        assert_eq!(config.after(1, 1), 2);
    }

    #[test]
    fn saving_keeps_comments_and_unknown_keys() {
        let text = "# mine\nactive = 0 # current\nextra = 1\n\n\
                    [[presets]]\nname = \"A\" # first\nlines.gap = 9 # wide\n";
        let mut config = Config::parse(text).unwrap();
        config.presets[0].lines.gap = 3;
        config.presets.push(Crosshair::default());
        config.active = 1;
        let saved = merge_into(text, &config).unwrap();
        for kept in [
            "# mine",
            "active = 1 # current",
            "extra = 1",
            "# first",
            "3 # wide",
        ] {
            assert!(saved.contains(kept), "{kept} missing from:\n{saved}");
        }
        assert_eq!(Config::parse(&saved).unwrap(), config);

        config.presets.remove(0);
        config.active = 0;
        let saved = merge_into(&saved, &config).unwrap();
        assert_eq!(Config::parse(&saved).unwrap(), config);
    }

    #[test]
    fn saving_into_other_layouts() {
        for text in ["", "presets = []", "hotkeys = { toggle = \"F6\" }"] {
            let config = Config::default();
            let saved = merge_into(text, &config).unwrap();
            assert_eq!(Config::parse(&saved).unwrap(), config, "{text}");
        }
        assert!(merge_into("active = = 1", &Config::default()).is_err());
    }

    #[test]
    fn saving_into_presets_with_short_keys() {
        let text = "[[presets]]\nname = \"A\"\n\n[presets.lines]\nlength = 3\n\n\
                    [[presets]]\nname = \"B\"\nlines.top = false\nlines.left = false\n\
                    image.enabled = true\nimage.file = \"x.png\"\n";
        let mut config = Config::parse(text).unwrap();
        config.presets[0].shape.enabled = true;
        let saved = merge_into(text, &config).unwrap();
        assert_eq!(Config::parse(&saved).unwrap(), config, "{saved}");
    }

    #[test]
    fn presets_of_older_versions_get_the_new_parts() {
        let preset =
            "[[presets]]\nname = \"A\"\n[presets.lines]\nlength = 3\n[presets.dot]\nsize = 3\n";
        let text = format!("active = 1\n{0}\n{0}\n{0}\n[hotkeys]\n", preset);
        let mut config = Config::parse(&text).unwrap();
        for (index, preset) in (1..).zip(&mut config.presets) {
            preset.shape.size = 10 + index;
            preset.outer.length = 20 + index;
        }
        config.presets.push(Crosshair::default());
        let saved = merge_into(&text, &config).unwrap();
        assert_eq!(Config::parse(&saved).unwrap(), config, "{saved}");
    }

    #[test]
    fn monitor_setting() {
        let parse = |text| Config::parse(text).map(|config| config.monitor);
        assert_eq!(parse("").unwrap(), Monitor::Primary);
        assert_eq!(parse("monitor = 2").unwrap(), Monitor::Number(2));
        assert_eq!(
            parse("monitor = \"follow-foreground\"").unwrap(),
            Monitor::FollowForeground
        );
        for bad in [
            "monitor = 0",
            "monitor = -1",
            "monitor = \"left\"",
            "monitor = true",
        ] {
            let error = parse(bad).unwrap_err().to_string();
            assert!(error.contains("monitor must be"), "{error}");
        }
    }

    #[test]
    fn new_settings_fit_into_an_older_file() {
        let old = "active = 0\n\n[hotkeys]\ntoggle = \"F6\"\n\n[[presets]]\nname = \"A\"\n";
        let mut config = Config::parse(old).unwrap();
        config.monitor = Monitor::Number(2);
        config.aiming.action = AimAction::Show;
        config.only_in_games = true;
        config.games = vec![Game::default(); 2];
        let saved = merge_into(old, &config).unwrap();
        assert_eq!(Config::parse(&saved).unwrap(), config, "{saved}");
    }

    #[test]
    fn hiding_while_aiming_moved() {
        let old = "hide_while_aiming = true # mine\n[[presets]]\nname = \"A\"\n";
        let mut config = Config::parse(old).unwrap();
        assert_eq!(config.aiming.action, AimAction::Hide);
        let saved = merge_into(old, &config).unwrap();
        assert_eq!(Config::parse(&saved).unwrap(), config, "{saved}");
        config.aiming.action = AimAction::Nothing;
        let saved = merge_into(&saved, &config).unwrap();
        assert_eq!(Config::parse(&saved).unwrap(), config, "{saved}");
        let config = Config::parse("hide_while_aiming = false").unwrap();
        assert_eq!(config.aiming, Aiming::default());
    }

    #[test]
    fn frames_come_and_go() {
        let color = Crosshair::default().color;
        let dot = |x| {
            let mut drawing = Drawing::default().with_enabled(true);
            drawing.set((x, 0), Some(color));
            drawing
        };
        let mut config = Config::default();
        let mut text = new_file(&config).unwrap();
        for count in [3, 1, 2, 40] {
            let frames: Vec<_> = (0..count).map(dot).collect();
            config.presets[1].drawing.enabled = true;
            config.presets[1].set_frames(frames);
            config.presets[1].animation.speed = 12;
            config.sanitize();
            text = merge_into(&text, &config).unwrap();
            assert_eq!(Config::parse(&text).unwrap(), config, "{text}");
            let tables = text.matches("[[presets.animation.frames]]").count();
            assert_eq!(tables, config.presets[1].animation.frames.len(), "{text}");
            let crosshair = &config.presets[1];
            assert_eq!(
                crosshair.frame_count(),
                count.min(MAX_FRAMES as i32) as usize
            );
            let last = crosshair.at_frame(crosshair.frame_count() - 1);
            assert!(last.drawing.enabled && last.animation.frames.is_empty());
            assert_eq!(last.drawing.pixels().count(), 1);
        }
        let alone = config.presets[1].at_frame(5);
        assert_eq!(alone.drawing, dot(5));
    }

    #[test]
    fn games_come_and_go() {
        let text = "[[games]]\nexe = 'C:\\Games\\cs2.exe' # mine\npreset = 2\n\n\
                    [[games]]\nexe = \"b.exe\"\npreset = 70\naiming = false\n";
        let mut config = Config::parse(&format!("{text}{FOUR}")).unwrap();
        let game = &config.games[0];
        assert_eq!((game.exe.as_str(), game.preset.0), ("cs2.exe", Some(2)));
        assert!(game.aiming);
        assert_eq!(config.games[1].preset, PresetChoice(None));
        config.games.pop();
        config.games[0].preset = PresetChoice(None);
        let saved = merge_into(text, &config).unwrap();
        assert_eq!(Config::parse(&saved).unwrap(), config, "{saved}");
        assert!(saved.contains("# mine"), "{saved}");
        // A comment above an empty list stays above it.
        let empty = "# Mine\ngames = [] # none\n";
        let merged = merge_into(empty, &config).unwrap();
        assert!(merged.starts_with("# Mine\n") || merged.contains("\n# Mine\n"));
        assert!(merged.contains("[[games]]"), "{merged}");
        assert_eq!(Config::parse(&merged).unwrap(), config);
        config.games.clear();
        let saved = merge_into(&saved, &config).unwrap();
        assert_eq!(Config::parse(&saved).unwrap(), config, "{saved}");
        config.games = vec![Game::default()];
        let saved = merge_into(&saved, &config).unwrap();
        assert_eq!(Config::parse(&saved).unwrap(), config, "{saved}");

        assert!(Config::parse("[[games]]\npreset = \"best\"").is_err());
        let rescued = Config::rescue("[[games]]\nexe = \"a.exe\"\npreset = \"best\"").unwrap();
        assert_eq!(rescued.games[0].exe, "a.exe");
        assert_eq!(rescued.presets, Config::default().presets);
    }

    const FOUR: &str = "\n[[presets]]\n[[presets]]\n[[presets]]\n[[presets]]\n";

    #[test]
    fn choices_follow_their_presets() {
        let names = |config: &Config| {
            let name = |index: usize| config.presets[index].name.clone();
            let choices = [config.games[0].preset, config.aiming.preset];
            (
                name(config.active),
                choices.map(|choice| choice.0.map(name)),
            )
        };
        let mut config = Config::parse(FOUR).unwrap();
        for (index, preset) in config.presets.iter_mut().enumerate() {
            preset.name = index.to_string();
        }
        config.active = 1;
        config.games.push(Game {
            preset: PresetChoice(Some(2)),
            ..Game::default()
        });
        config.aiming.preset = PresetChoice(Some(3));
        let before = names(&config);
        for (from, to) in (0..16).map(|n| (n / 4, n % 4)) {
            config.move_preset(from, to);
            assert_eq!(names(&config), before, "{from} to {to}");
        }
        let chosen = config.games[0].preset.0.unwrap();
        config.remove_preset(chosen);
        let (active, [game, aiming]) = names(&config);
        assert_eq!((active.as_str(), game), ("1", None));
        assert_eq!(aiming.as_deref(), Some("3"));
    }

    #[test]
    fn error_fits_one_line() {
        let error = Config::parse("active = = broken").unwrap_err().to_string();
        assert!(error.contains("line 1") && !error.contains('\n'), "{error}");
    }
}
