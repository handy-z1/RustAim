//! Undo and redo for the presets and what refers to them. Settings such as hotkeys are left out.

use super::{fields::Field, layers::Layer};
use crate::config::{Aiming, Config, Crosshair, Game};

const LIMIT: usize = 100;

/// Changes of the same kind in a row undo as one, such as every step of a drag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Number(Field),
    Color,
    OutlineColor,
    PartColor(Layer),
    /// One stroke, or moving the drawing once.
    Drawing,
    Name,
    /// Moving the crosshair in the game at this index.
    GamePosition(usize),
    /// Never merged with the change before it.
    Step,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot {
    active: usize,
    presets: Vec<Crosshair>,
    games: Vec<Game>,
    aiming: Aiming,
}

impl Snapshot {
    pub fn of(config: &Config) -> Self {
        Self {
            active: config.active,
            presets: config.presets.clone(),
            games: config.games.clone(),
            aiming: config.aiming.clone(),
        }
    }

    /// Whether more than the active preset is different.
    pub fn differs(&self, config: &Config) -> bool {
        self.presets != config.presets || self.games != config.games || self.aiming != config.aiming
    }

    fn swap(&mut self, config: &mut Config) {
        std::mem::swap(&mut self.active, &mut config.active);
        std::mem::swap(&mut self.presets, &mut config.presets);
        std::mem::swap(&mut self.games, &mut config.games);
        std::mem::swap(&mut self.aiming, &mut config.aiming);
    }
}

#[derive(Default)]
pub struct History {
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
    last: Option<Kind>,
}

impl History {
    /// Remembers how the presets were `before` a change that has just been made.
    pub fn record(&mut self, before: Snapshot, kind: Kind) {
        self.redo.clear();
        if kind != Kind::Step && self.last == Some(kind) {
            return;
        }
        self.last = Some(kind);
        if self.undo.len() == LIMIT {
            self.undo.remove(0);
        }
        self.undo.push(before);
    }

    /// The next change starts a new step, whatever its kind.
    pub fn seal(&mut self) {
        self.last = None;
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Returns whether there was something to undo.
    pub fn undo(&mut self, config: &mut Config) -> bool {
        self.seal();
        step(&mut self.undo, &mut self.redo, config)
    }

    pub fn redo(&mut self, config: &mut Config) -> bool {
        self.seal();
        step(&mut self.redo, &mut self.undo, config)
    }
}

fn step(from: &mut Vec<Snapshot>, to: &mut Vec<Snapshot>, config: &mut Config) -> bool {
    let Some(mut snapshot) = from.pop() else {
        return false;
    };
    snapshot.swap(config);
    to.push(snapshot);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set_length(config: &mut Config, history: &mut History, length: i32) {
        let before = Snapshot::of(config);
        config.presets[0].lines.length = length;
        history.record(before, Kind::Number(Field::Length));
    }

    #[test]
    fn a_drag_is_one_step() {
        let mut config = Config::default();
        let original = config.clone();
        let mut history = History::default();
        for length in 10..20 {
            set_length(&mut config, &mut history, length);
        }
        history.seal();
        set_length(&mut config, &mut history, 40);
        assert!(history.undo(&mut config));
        assert_eq!(config.presets[0].lines.length, 19);
        assert!(history.undo(&mut config));
        assert_eq!(config, original);
        assert!(!history.undo(&mut config) && !history.can_undo());
        assert!(history.redo(&mut config) && history.redo(&mut config));
        assert_eq!(config.presets[0].lines.length, 40);
        assert!(!history.redo(&mut config));
    }

    #[test]
    fn a_new_change_drops_what_was_undone() {
        let mut config = Config::default();
        let mut history = History::default();
        set_length(&mut config, &mut history, 20);
        history.undo(&mut config);
        set_length(&mut config, &mut history, 30);
        assert!(!history.can_redo());
        history.undo(&mut config);
        assert_eq!(config, Config::default());
    }

    #[test]
    fn old_steps_are_forgotten() {
        let mut config = Config::default();
        let mut history = History::default();
        for length in 0..LIMIT as i32 * 2 {
            set_length(&mut config, &mut history, length);
            history.seal();
        }
        assert_eq!(history.undo.len(), LIMIT);
    }
}
