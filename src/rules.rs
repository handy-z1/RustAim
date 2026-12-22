//! Which crosshair to show, and where: it depends on the program in front and on whether the player aims.
//! No Windows calls here.

use std::borrow::Cow;

use crate::config::{AimAction, Config, Crosshair, Game};

/// The program whose window is in use.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Front {
    #[default]
    Unknown,
    /// RustAim's editor.
    Editor,
    /// The file name of another program, such as `cs2.exe`.
    Program(String),
}

/// The entry for the game in front.
pub fn game_in_front(config: &Config, front: &Front) -> Option<usize> {
    let Front::Program(exe) = front else {
        return None;
    };
    let is_it = |game: &Game| game.exe.to_lowercase() == exe.to_lowercase();
    config.games.iter().position(is_it)
}

/// The index of the preset to show, if any.
pub fn preset(config: &Config, front: &Front, aiming: bool) -> Option<usize> {
    // The editor shows what is being edited.
    if *front == Front::Editor {
        return Some(config.active);
    }
    let game = game_in_front(config, front).map(|index| &config.games[index]);
    // Without any games the crosshair would be gone for good.
    if config.only_in_games && !config.games.is_empty() && game.is_none() {
        return None;
    }
    let preset = game.and_then(|game| game.preset.0).unwrap_or(config.active);
    if game.is_some_and(|game| !game.aiming) {
        return Some(preset);
    }
    match (config.aiming.action, aiming) {
        (AimAction::Hide, true) | (AimAction::Show, false) => None,
        (AimAction::Switch, true) => Some(config.aiming.preset.0.unwrap_or(preset)),
        _ => Some(preset),
    }
}

/// The crosshair to show, if any, at its place in the program in front.
pub fn crosshair<'a>(
    config: &'a Config,
    front: &Front,
    aiming: bool,
) -> Option<Cow<'a, Crosshair>> {
    let crosshair = config.presets.get(preset(config, front, aiming)?)?;
    let game = game_in_front(config, front).map(|index| &config.games[index]);
    Some(match game {
        Some(game) => in_game(crosshair, game),
        None => Cow::Borrowed(crosshair),
    })
}

/// The crosshair as it is in `game`, whatever is in front.
pub fn preview<'a>(config: &'a Config, game: &Game) -> Option<Cow<'a, Crosshair>> {
    let index = game.preset.0.unwrap_or(config.active);
    Some(in_game(config.presets.get(index)?, game))
}

fn in_game<'a>(crosshair: &'a Crosshair, game: &Game) -> Cow<'a, Crosshair> {
    let mut crosshair = Cow::Borrowed(crosshair);
    if (game.offset_x, game.offset_y) != (0, 0) {
        let moved = crosshair.to_mut();
        moved.offset_x += game.offset_x;
        moved.offset_y += game.offset_y;
    }
    crosshair
}

/// Whether the crosshair hides because the mouse pointer shows, such as in a game's menu.
pub fn hidden_by_pointer(config: &Config, front: &Front, pointer: bool) -> bool {
    // The editor shows what is being edited, and needs the pointer.
    config.hide_with_pointer && pointer && *front != Front::Editor
}

/// Switches to another preset. A game with its own preset keeps the new one, too.
pub fn cycle(config: &mut Config, front: &Front, step: isize) {
    if let Some(game) = game_in_front(config, front)
        && let Some(preset) = config.games[game].preset.0
    {
        config.games[game].preset.0 = Some(config.after(preset, step));
    } else {
        config.active = config.after(config.active, step);
    }
}

/// Switches to the preset at `index`. A game with its own preset keeps it, too.
pub fn choose(config: &mut Config, front: &Front, index: usize) {
    if let Some(game) = game_in_front(config, front)
        && config.games[game].preset.0.is_some()
    {
        config.games[game].preset.0 = Some(index);
    } else {
        config.active = index;
    }
}

/// Every preset that may show without changing the config.
pub fn presets_in_use(config: &Config) -> impl Iterator<Item = usize> {
    let games = config.games.iter().filter_map(|game| game.preset.0);
    let aiming = config.aiming.preset.0;
    let aiming = aiming.filter(|_| config.aiming.action == AimAction::Switch);
    std::iter::once(config.active).chain(games).chain(aiming)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::PresetChoice;

    fn config() -> Config {
        let game = |exe: &str, preset, aiming| Game {
            exe: exe.into(),
            preset: PresetChoice(preset),
            aiming,
            ..Game::default()
        };
        Config {
            active: 1,
            games: vec![
                game("CS2.exe", Some(2), true),
                game("slow.exe", None, false),
            ],
            ..Config::default()
        }
    }

    fn program(exe: &str) -> Front {
        Front::Program(exe.into())
    }

    #[test]
    fn games_have_their_own_preset() {
        let mut config = config();
        assert_eq!(preset(&config, &program("cs2.EXE"), false), Some(2));
        assert_eq!(preset(&config, &program("slow.exe"), false), Some(1));
        assert_eq!(preset(&config, &program("notepad.exe"), false), Some(1));
        assert_eq!(preset(&config, &Front::Unknown, false), Some(1));
        config.only_in_games = true;
        assert_eq!(preset(&config, &program("slow.exe"), false), Some(1));
        assert_eq!(preset(&config, &program("notepad.exe"), false), None);
        assert_eq!(preset(&config, &Front::Unknown, false), None);
        assert_eq!(preset(&config, &Front::Editor, false), Some(1));
        config.games.clear();
        assert_eq!(preset(&config, &program("notepad.exe"), false), Some(1));
    }

    #[test]
    fn aiming_changes_what_shows() {
        let mut config = config();
        let other = program("notepad.exe");
        let mut shown = |action, front: &Front| {
            config.aiming.action = action;
            config.aiming.preset = PresetChoice(Some(3));
            [false, true].map(|aiming| preset(&config, front, aiming))
        };
        assert_eq!(shown(AimAction::Nothing, &other), [Some(1), Some(1)]);
        assert_eq!(shown(AimAction::Hide, &other), [Some(1), None]);
        assert_eq!(shown(AimAction::Show, &other), [None, Some(1)]);
        assert_eq!(shown(AimAction::Switch, &other), [Some(1), Some(3)]);
        assert_eq!(shown(AimAction::Hide, &program("cs2.exe")), [Some(2), None]);
        // This game is left out, and so is the editor.
        for front in [program("slow.exe"), Front::Editor] {
            assert_eq!(shown(AimAction::Hide, &front), [Some(1), Some(1)]);
            assert_eq!(shown(AimAction::Show, &front), [Some(1), Some(1)]);
        }
    }

    #[test]
    fn switching_changes_what_shows() {
        let mut config = config();
        for exe in ["cs2.exe", "slow.exe", "notepad.exe"] {
            let front = program(exe);
            let before = preset(&config, &front, false).unwrap();
            cycle(&mut config, &front, 1);
            assert_eq!(preset(&config, &front, false), Some(before + 1), "{exe}");
        }
        assert_eq!((config.active, config.games[0].preset.0), (3, Some(3)));
    }

    #[test]
    fn the_pointer_hides_the_crosshair_when_asked() {
        let mut config = config();
        let game = program("cs2.exe");
        assert!(!hidden_by_pointer(&config, &game, true));
        config.hide_with_pointer = true;
        assert!(hidden_by_pointer(&config, &game, true));
        assert!(!hidden_by_pointer(&config, &game, false));
        assert!(!hidden_by_pointer(&config, &Front::Editor, true));
    }

    #[test]
    fn choosing_changes_what_shows() {
        let mut config = config();
        choose(&mut config, &program("cs2.exe"), 0);
        assert_eq!(preset(&config, &program("cs2.exe"), false), Some(0));
        assert_eq!(config.active, 1);
        choose(&mut config, &program("notepad.exe"), 3);
        assert_eq!(preset(&config, &program("notepad.exe"), false), Some(3));
        assert_eq!(config.games[0].preset.0, Some(0));
    }

    #[test]
    fn all_presets_in_use_are_found() {
        let mut config = config();
        config.aiming.preset = PresetChoice(Some(3));
        assert!(presets_in_use(&config).eq([1, 2]));
        config.aiming.action = AimAction::Switch;
        assert!(presets_in_use(&config).eq([1, 2, 3]));
    }

    #[test]
    fn games_move_the_crosshair() {
        let mut config = config();
        config.presets[2].offset_x = 5;
        config.games[0].offset_x = 10;
        config.games[0].offset_y = -20;
        let place = |config: &Config, front: &Front, aiming| {
            crosshair(config, front, aiming).map(|it| (it.offset_x, it.offset_y))
        };
        let cs2 = Front::Program("cs2.exe".into());
        assert_eq!(place(&config, &cs2, false), Some((15, -20)));
        assert_eq!(place(&config, &Front::Editor, false), Some((0, 0)));
        assert_eq!(place(&config, &Front::Unknown, false), Some((0, 0)));
        let shown = preview(&config, &config.games[0]).unwrap();
        assert_eq!((shown.offset_x, shown.offset_y), (15, -20));
        // The preset for aiming moves, too.
        config.aiming.action = AimAction::Switch;
        config.aiming.preset = PresetChoice(Some(0));
        assert_eq!(place(&config, &cs2, true), Some((10, -20)));
    }
}
