// No console window behind the app in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod dnd;
mod settings;
mod sound;
mod theme;
mod timer;
mod widgets;

use eframe::egui;
use std::{error::Error, fs};

fn main() -> Result<(), Box<dyn Error>> {
    let dir = dirs::config_dir()
        .ok_or("no configuration folder")?
        .join("rust-timer");
    fs::create_dir_all(&dir)?;

    // Single instance: a second one would "recover" the notifications that the
    // first is muting. The OS releases the lock by itself if we crash.
    let lock = fs::File::create(dir.join("instance.lock"))?;
    if lock.try_lock().is_err() {
        return Ok(());
    }

    let settings = settings::Settings::load(&dir.join("settings.json"));
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Timer")
        .with_inner_size(app::WINDOW_SIZE)
        .with_resizable(false)
        .with_decorations(false)
        .with_transparent(true)
        .with_icon(theme::icon());
    if settings.always_on_top {
        viewport = viewport.with_always_on_top();
    }

    eframe::run_native(
        "rust-timer",
        eframe::NativeOptions {
            viewport,
            ..Default::default()
        },
        Box::new(move |cc| {
            theme::install_fonts(&cc.egui_ctx);
            Ok(Box::new(app::TimerApp::new(settings, dir)))
        }),
    )?;
    Ok(())
}
