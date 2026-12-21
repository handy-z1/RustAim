//! Global hotkeys through RegisterHotKey. No keyboard hooks.

use anyhow::{Context as _, Result};
use global_hotkey::{Error, GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState, hotkey::HotKey};

use crate::{app::Event, config};

pub struct Hotkeys {
    manager: GlobalHotKeyManager,
    registered: Vec<(HotKey, Event)>,
}

impl Hotkeys {
    /// `on_press` gets the id of each pressed hotkey; map it with [`Self::event`].
    pub fn new(on_press: impl Fn(u32) + Send + Sync + 'static) -> Result<Self> {
        let manager = GlobalHotKeyManager::new().context("setting up global hotkeys")?;
        GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
            if event.state() == HotKeyState::Pressed {
                on_press(event.id());
            }
        }));
        Ok(Self {
            manager,
            registered: Vec::new(),
        })
    }

    pub fn clear(&mut self) {
        for (hotkey, _) in self.registered.drain(..) {
            let _ = self.manager.unregister(hotkey);
        }
    }

    /// Replaces all hotkeys. Returns a message for each one that couldn't be registered.
    pub fn set(&mut self, config: &config::Config) -> Vec<String> {
        self.clear();
        let mut problems = Vec::new();
        for (text, event) in wanted(config) {
            // An empty string turns the hotkey off.
            if text.trim().is_empty() {
                continue;
            }
            let hotkey = match text.parse::<HotKey>() {
                Ok(hotkey) => hotkey,
                Err(error) => {
                    problems.push(format!("Hotkey {text}: {error}"));
                    continue;
                }
            };
            if self.registered.iter().any(|(other, _)| *other == hotkey) {
                problems.push(format!(
                    "{text} is set for two things; only the first works"
                ));
                continue;
            }
            let result = self.manager.register(hotkey).map_err(anyhow::Error::from);
            match result {
                Ok(()) => self.registered.push((hotkey, event)),
                Err(error) => problems.push(match error.downcast_ref() {
                    Some(Error::AlreadyRegistered(_)) => {
                        format!("{text} is already used by another app")
                    }
                    _ => format!("Hotkey {text}: {error}"),
                }),
            }
        }
        problems
    }

    pub fn event(&self, id: u32) -> Option<Event> {
        self.registered
            .iter()
            .find(|(hotkey, _)| hotkey.id() == id)
            .map(|(_, event)| event.clone())
    }
}

/// Every hotkey that the config asks for, and what it does.
fn wanted(config: &config::Config) -> impl Iterator<Item = (&str, Event)> {
    let hotkeys = &config.hotkeys;
    let general = [
        (hotkeys.toggle.as_str(), Event::ToggleVisible),
        (hotkeys.next_preset.as_str(), Event::NextPreset),
        (hotkeys.prev_preset.as_str(), Event::PrevPreset),
    ];
    let presets = config.presets.iter().enumerate();
    let presets = presets.map(|(index, preset)| (preset.hotkey.as_str(), Event::ShowPreset(index)));
    general.into_iter().chain(presets)
}

/// Whether `old` and `new` have different hotkeys, or the same ones for other things.
pub fn changed(old: &config::Config, new: &config::Config) -> bool {
    // What each one does follows from its place.
    let texts = |config| wanted(config).map(|(text, _)| text);
    !texts(old).eq(texts(new))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_hotkeys_parse() {
        let defaults = config::Hotkeys::default();
        for text in [defaults.toggle, defaults.next_preset, defaults.prev_preset] {
            assert!(text.parse::<HotKey>().is_ok(), "{text}");
        }
    }

    #[test]
    fn preset_hotkeys_follow_their_presets() {
        let mut config = config::Config::default();
        config.presets[2].hotkey = "Ctrl+Alt+3".into();
        let events: Vec<_> = wanted(&config)
            .filter(|(text, _)| !text.is_empty())
            .collect();
        assert!(matches!(
            events.last(),
            Some(("Ctrl+Alt+3", Event::ShowPreset(2)))
        ));
        let mut moved = config.clone();
        moved.move_preset(2, 0);
        assert!(changed(&config, &moved));
        moved.move_preset(0, 2);
        assert!(!changed(&config, &moved));
        moved.presets[1].name = "Renamed".into();
        assert!(!changed(&config, &moved));
    }
}
