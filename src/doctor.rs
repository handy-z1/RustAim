//! Finds what keeps the crosshair from showing. No Windows calls here.

use crate::{
    config::{AimAction, Config},
    monitor::{Monitor, Screen},
    rules::{self, Front},
};

/// What was noticed about other programs while they were in front.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Seen {
    /// The last one that could be a game. Only known while the config needs it.
    pub program: Option<String>,
    /// The one that looked like it had the screen for itself. Nothing shows over that.
    pub fullscreen: Option<String>,
}

/// Something that can hide the crosshair.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reason {
    /// Turned off, such as by its hotkey.
    Off,
    /// This program may be in exclusive fullscreen.
    Fullscreen(String),
    /// Only shows in the games on the list, and this program isn't there.
    NotListed(String),
    /// The preset draws nothing.
    Empty,
    /// The preset is moved off the screen.
    Outside,
    /// Only shows while the player aims.
    OnlyAiming,
    /// Hides while the mouse pointer shows, which some games never hide.
    Pointer,
    /// Always on one monitor, while the game may be on another.
    OtherMonitor,
}

/// Everything that can be the reason, the likeliest first. `empty` is whether the active
/// preset draws nothing.
pub fn reasons(
    config: &Config,
    visible: bool,
    empty: bool,
    seen: &Seen,
    screens: &[Screen],
) -> Vec<Reason> {
    let mut found = Vec::new();
    if !visible {
        found.push(Reason::Off);
    }
    if let Some(exe) = &seen.fullscreen {
        found.push(Reason::Fullscreen(exe.clone()));
    }
    if config.only_in_games
        && !config.games.is_empty()
        && let Some(exe) = &seen.program
        && rules::game_in_front(config, &Front::Program(exe.clone())).is_none()
    {
        found.push(Reason::NotListed(exe.clone()));
    }
    let crosshair = config.active_crosshair();
    if empty {
        found.push(Reason::Empty);
    } else if let Some(screen) = crate::monitor::choose(screens, config.monitor)
        && (crosshair.offset_x.abs() > screen.width() / 2
            || crosshair.offset_y.abs() > screen.height() / 2)
    {
        found.push(Reason::Outside);
    }
    if config.aiming.action == AimAction::Show {
        found.push(Reason::OnlyAiming);
    }
    if config.hide_with_pointer {
        found.push(Reason::Pointer);
    }
    if screens.len() > 1 && config.monitor != Monitor::FollowForeground {
        found.push(Reason::OtherMonitor);
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Game;

    fn screen(left: i32) -> Screen {
        Screen {
            left,
            top: 0,
            right: left + 1920,
            bottom: 1080,
            primary: left == 0,
            foreground: left == 0,
        }
    }

    #[test]
    fn a_plain_setup_has_nothing_to_find() {
        let config = Config::default();
        let found = reasons(&config, true, false, &Seen::default(), &[screen(0)]);
        assert_eq!(found, []);
    }

    #[test]
    fn everything_that_hides_the_crosshair_is_found() {
        let mut config = Config {
            hide_with_pointer: true,
            only_in_games: true,
            ..Config::default()
        };
        config.aiming.action = AimAction::Show;
        config.active_crosshair_mut().offset_x = -961;
        let seen = Seen {
            program: Some("other.exe".into()),
            fullscreen: Some("old.exe".into()),
        };
        let screens = [screen(0), screen(1920)];
        let found = |config: &Config| reasons(config, false, false, &seen, &screens);
        let mut expected = vec![
            Reason::Off,
            Reason::Fullscreen("old.exe".into()),
            Reason::Outside,
            Reason::OnlyAiming,
            Reason::Pointer,
            Reason::OtherMonitor,
        ];
        // Without games the crosshair shows everywhere.
        assert_eq!(found(&config), expected);
        config.games.push(Game {
            exe: "game.exe".into(),
            ..Game::default()
        });
        expected.insert(2, Reason::NotListed("other.exe".into()));
        assert_eq!(found(&config), expected);
        config.games[0].exe = "Other.exe".into();
        expected.remove(2);
        assert_eq!(found(&config), expected);
        config.active_crosshair_mut().offset_x = -960;
        config.monitor = Monitor::FollowForeground;
        expected.retain(|it| !matches!(it, Reason::Outside | Reason::OtherMonitor));
        assert_eq!(found(&config), expected);
    }
}
