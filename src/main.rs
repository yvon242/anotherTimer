// No console window behind the app in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod dnd;
mod icon;
mod instance;
mod lang;
mod pomodoro;
mod settings;
mod sound;
mod theme;
mod timer;
mod tray;
mod widgets;

use eframe::egui;
use std::{error::Error, fs, path::PathBuf, sync::mpsc};

/// The name shown to the user.
pub const APP_NAME: &str = "anotherTimer";

fn main() -> Result<(), Box<dyn Error>> {
    // The variable lets a test run leave the user's settings alone.
    let dir = match std::env::var_os("ANOTHER_TIMER_DIR") {
        Some(dir) => PathBuf::from(dir),
        None => dirs::config_dir()
            .ok_or("no configuration folder")?
            .join("another-timer"),
    };
    fs::create_dir_all(&dir)?;

    // Single instance: a second one would "recover" the notifications that the
    // first is muting.
    let Some(instance) = instance::Instance::acquire(&dir)? else {
        return Ok(());
    };
    // Borrowed by the startup closure below, so that the lock is held until the end.
    let instance = &instance;

    let settings = settings::Settings::load(&dir.join("settings.json"));
    let language = settings.language.unwrap_or_else(lang::Language::of_system);
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(APP_NAME)
        .with_inner_size(app::WINDOW_SIZE)
        .with_resizable(false)
        .with_decorations(false)
        .with_transparent(true)
        .with_icon(theme::window_icon());
    if settings.always_on_top {
        viewport = viewport.with_always_on_top();
    }

    eframe::run_native(
        "another-timer",
        eframe::NativeOptions {
            viewport,
            ..Default::default()
        },
        Box::new(move |cc| {
            theme::install_fonts(&cc.egui_ctx);
            // The tray and the other instances talk to the app through this channel.
            let (sender, commands) = mpsc::channel();
            let ctx = cc.egui_ctx.clone();
            let send = move |command| {
                let _ = sender.send(command);
                ctx.request_repaint(); // wakes the app up, even when hidden
            };
            let tray = tray::Tray::new(language.texts(), send.clone())
                .inspect_err(|e| eprintln!("no icon in the notification area: {e}"))
                .ok();
            instance.on_show_request(move || send(tray::Command::Show));
            Ok(Box::new(app::TimerApp::new(
                settings, language, dir, tray, commands,
            )))
        }),
    )?;
    Ok(())
}
