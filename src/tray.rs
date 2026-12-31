//! Icon in the notification area of the taskbar.

use crate::{icon, lang::Texts};
use std::{error::Error, sync::Arc};
use tray_icon::{
    Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
    menu::{Menu, MenuEvent, MenuItem},
};

#[derive(Clone, Copy)]
pub enum Command {
    Show,
    Quit,
}

pub struct Tray {
    icon: TrayIcon,
    show: MenuItem,
    quit: MenuItem,
    tooltip: String,
}

impl Tray {
    /// `send` is called whenever the user acts on the icon.
    pub fn new(
        texts: &Texts,
        send: impl Fn(Command) + Clone + Send + Sync + 'static,
    ) -> Result<Self, Box<dyn Error>> {
        const SIZE: u32 = 32;
        let show = MenuItem::new(texts.open, true, None);
        let quit = MenuItem::new(texts.quit, true, None);
        let menu = Menu::with_items(&[&show, &quit])?;
        let icon = TrayIconBuilder::new()
            .with_icon(Icon::from_rgba(icon::rgba(SIZE), SIZE, SIZE)?)
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .build()?;

        let (show_id, quit_id) = (show.id().clone(), quit.id().clone());
        let send_from_menu = send.clone();
        MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
            if event.id == show_id {
                send_from_menu(Command::Show);
            } else if event.id == quit_id {
                send_from_menu(Command::Quit);
            }
        })));
        TrayIconEvent::set_event_handler(Some(move |event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                send(Command::Show);
            }
        }));
        Ok(Self {
            icon,
            show,
            quit,
            tooltip: String::new(),
        })
    }

    pub fn set_language(&self, texts: &Texts) {
        self.show.set_text(texts.open);
        self.quit.set_text(texts.quit);
    }

    pub fn set_tooltip(&mut self, text: String) {
        if text != self.tooltip {
            let _ = self.icon.set_tooltip(Some(&text));
            self.tooltip = text;
        }
    }
}
