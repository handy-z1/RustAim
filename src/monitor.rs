//! Which monitor the crosshair belongs on. No Windows calls here.

use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error as _};

const PRIMARY: &str = "primary";
const FOLLOW_FOREGROUND: &str = "follow-foreground";

/// The `monitor` setting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Monitor {
    #[default]
    Primary,
    /// The monitor with the window in use.
    FollowForeground,
    /// Counted from 1, from left to right.
    Number(u32),
}

impl Serialize for Monitor {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Primary => serializer.serialize_str(PRIMARY),
            Self::FollowForeground => serializer.serialize_str(FOLLOW_FOREGROUND),
            Self::Number(number) => serializer.serialize_u32(*number),
        }
    }
}

impl<'de> Deserialize<'de> for Monitor {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Value {
            Number(i64),
            Name(String),
        }
        let expected = || {
            D::Error::custom(
                "monitor must be \"primary\", \"follow-foreground\" or a number from 1",
            )
        };
        match Value::deserialize(deserializer).map_err(|_| expected())? {
            Value::Name(name) if name == PRIMARY => Ok(Self::Primary),
            Value::Name(name) if name == FOLLOW_FOREGROUND => Ok(Self::FollowForeground),
            Value::Number(number @ 1..=64) => Ok(Self::Number(number as u32)),
            _ => Err(expected()),
        }
    }
}

/// A monitor's area in physical pixels, whatever its scaling. Monitors left of or above
/// the primary one have negative coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Screen {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
    pub primary: bool,
    /// Has the window in use.
    pub foreground: bool,
}

impl Screen {
    pub fn width(&self) -> i32 {
        self.right - self.left
    }

    pub fn height(&self) -> i32 {
        self.bottom - self.top
    }

    /// The point crosshair coordinates are relative to.
    pub fn centre(&self) -> (i32, i32) {
        (self.left + self.width() / 2, self.top + self.height() / 2)
    }
}

/// Puts `screens` in the order their numbers count.
pub fn sort(screens: &mut [Screen]) {
    screens.sort_by_key(|screen| (screen.left, screen.top));
}

/// Falls back to the primary monitor if the wanted one isn't there, such as when it is
/// unplugged. `screens` must be sorted.
pub fn choose(screens: &[Screen], monitor: Monitor) -> Option<Screen> {
    let wanted = match monitor {
        Monitor::Primary => None,
        Monitor::FollowForeground => screens.iter().find(|screen| screen.foreground),
        Monitor::Number(number) => (number as usize)
            .checked_sub(1)
            .and_then(|index| screens.get(index)),
    };
    wanted
        .or_else(|| screens.iter().find(|screen| screen.primary))
        .or(screens.first())
        .copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen(left: i32, top: i32, width: i32, height: i32) -> Screen {
        Screen {
            left,
            top,
            right: left + width,
            bottom: top + height,
            primary: (left, top) == (0, 0),
            foreground: false,
        }
    }

    /// A 4K monitor left of the primary one and a smaller one to the right.
    fn desk() -> Vec<Screen> {
        let mut screens = vec![
            screen(0, 0, 1920, 1080),
            screen(1920, 200, 1366, 768),
            screen(-3840, -500, 3840, 2160),
        ];
        sort(&mut screens);
        screens
    }

    #[test]
    fn numbers_count_from_the_left() {
        let centre = |number| choose(&desk(), Monitor::Number(number)).unwrap().centre();
        assert_eq!(centre(1), (-1920, 580));
        assert_eq!(centre(2), (960, 540));
        assert_eq!(centre(3), (2603, 584));
    }

    #[test]
    fn a_missing_monitor_falls_back_to_the_primary_one() {
        for monitor in [
            Monitor::Number(4),
            Monitor::Primary,
            Monitor::FollowForeground,
        ] {
            assert!(choose(&desk(), monitor).unwrap().primary, "{monitor:?}");
        }
        assert_eq!(choose(&[], Monitor::Primary), None);
    }

    #[test]
    fn follows_the_foreground_window() {
        let mut screens = desk();
        screens[0].foreground = true;
        let chosen = choose(&screens, Monitor::FollowForeground);
        assert_eq!(chosen, Some(screens[0]));
    }

    #[test]
    fn odd_resolutions_round_towards_the_top_left() {
        assert_eq!(screen(0, 0, 1367, 769).centre(), (683, 384));
        assert_eq!(screen(-1367, -769, 1367, 769).centre(), (-684, -385));
    }
}
