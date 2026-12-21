//! Tray icon and menu.

use std::sync::Arc;

use anyhow::Result;
use tray_icon::{
    Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
    menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem},
};

use windows::Win32::Foundation::HWND;

use crate::{app::Event, win32};

pub struct Tray {
    icon: TrayIcon,
    visible: CheckMenuItem,
    autostart: CheckMenuItem,
}

impl Tray {
    pub fn new(send: impl Fn(Event) + Send + Sync + 'static) -> Result<Self> {
        let send = Arc::new(send);
        let edit = MenuItem::new("Open editor", true, None);
        let visible = CheckMenuItem::new("Show crosshair", true, true, None);
        let open = MenuItem::new("Open config file", true, None);
        let autostart = CheckMenuItem::new("Start with Windows", true, false, None);
        let about = MenuItem::new("About RustAim", true, None);
        let quit = MenuItem::new("Quit", true, None);
        let menu = Menu::with_items(&[
            &edit,
            &visible,
            &PredefinedMenuItem::separator(),
            &autostart,
            &open,
            &PredefinedMenuItem::separator(),
            &about,
            &quit,
        ])?;

        let actions = [
            (edit.id().clone(), Event::OpenEditor),
            (visible.id().clone(), Event::ToggleVisible),
            (open.id().clone(), Event::OpenConfig),
            (autostart.id().clone(), Event::ToggleAutostart),
            (about.id().clone(), Event::About),
            (quit.id().clone(), Event::Quit),
        ];
        let on_click = Arc::clone(&send);
        TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                on_click(Event::OpenEditor);
            }
        }));
        MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
            if let Some((_, action)) = actions.iter().find(|(id, _)| *id == event.id) {
                send(action.clone());
            }
        })));

        let icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .with_icon(icon()?)
            .with_tooltip("RustAim")
            .build()?;
        Ok(Self {
            icon,
            visible,
            autostart,
        })
    }

    pub fn set_visible(&self, visible: bool) {
        self.visible.set_checked(visible);
    }

    pub fn set_autostart(&self, enabled: bool) {
        self.autostart.set_checked(enabled);
    }

    /// Shows `problem` in a notification and the tooltip, or clears the tooltip if there is none.
    pub fn set_status(&self, problem: Option<&str>) {
        if let Some(problem) = problem {
            // tray-icon numbers its icons from 1, and this is the only one.
            let hwnd = HWND(self.icon.window_handle().cast());
            win32::notify(hwnd, 1, "RustAim", problem);
        }
        let text = match problem {
            // Windows cuts tooltips at 127 UTF-16 units.
            Some(problem) => format!("RustAim - {problem}").chars().take(120).collect(),
            None => "RustAim".to_string(),
        };
        let _ = self.icon.set_tooltip(Some(text));
    }
}

/// The icon of the exe, in the size the taskbar shows it.
fn icon() -> Result<Icon> {
    let size = win32::small_icon_size();
    Ok(Icon::from_resource(1, Some((size, size)))?)
}
