//! Ties everything together: application state and screens.
//!
//! egui is an "immediate mode" library: there is no tree of widgets to keep in
//! sync. `ui()` redraws the whole window from the state, and a click is simply
//! the return value of the call that draws the button.

use crate::{
    APP_NAME,
    dnd::{DoNotDisturb, SystemBackend},
    pomodoro::{Breaks, Phase, Pomodoro, SESSIONS_PER_CYCLE},
    settings::Settings,
    sound, theme,
    timer::{Countdown, Stopwatch, format_countdown, format_stopwatch},
    tray::{Command, Tray},
    widgets::{Icon, Look, icon_button, pill, switch},
};
use eframe::egui::{
    self, Align2, Color32, Id, Rect, Sense, Stroke, StrokeKind, Ui, UserAttentionType,
    ViewportCommand, WindowLevel, pos2, vec2,
};
use std::{
    path::PathBuf,
    sync::mpsc::Receiver,
    time::{Duration, Instant},
};

pub const WINDOW_SIZE: [f32; 2] = [494.0, 379.0];
const CENTER_X: f32 = WINDOW_SIZE[0] / 2.0;
/// Left edge of the central column (progress bar and buttons).
const COLUMN_X: f32 = 107.0;
const COLUMN_WIDTH: f32 = 281.0;
const PRESETS: [u64; 4] = [5, 10, 25, 45];
const ADJUSTMENTS: [(i64, &str); 4] =
    [(-5, "−5 min"), (-1, "−1 min"), (1, "+1 min"), (5, "+5 min")];

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Timer,
    Stopwatch,
    Focus,
}

pub struct TimerApp {
    tab: Tab,
    show_settings: bool,
    timer: Countdown,
    stopwatch: Stopwatch,
    focus: Pomodoro,
    dnd: DoNotDisturb<SystemBackend>,
    /// What we last asked of `dnd`, so as to act only when it changes.
    muted: bool,
    mute_error: Option<String>,
    settings: Settings,
    settings_file: PathBuf,
    tray: Option<Tray>,
    commands: Receiver<Command>,
    /// Set by "Quit": this time, closing the window must end the app.
    quitting: bool,
}

impl TimerApp {
    pub fn new(
        settings: Settings,
        dir: PathBuf,
        tray: Option<Tray>,
        commands: Receiver<Command>,
    ) -> Self {
        Self {
            tab: Tab::Timer,
            show_settings: false,
            timer: Countdown::from_minutes(settings.timer_minutes),
            stopwatch: Stopwatch::default(),
            focus: Pomodoro::new(settings.focus_minutes),
            dnd: DoNotDisturb::new(SystemBackend::new(), dir.join("dnd-recovery.json")),
            muted: false,
            mute_error: None,
            settings,
            settings_file: dir.join("settings.json"),
            tray,
            commands,
            quitting: false,
        }
    }

    fn save_settings(&self) {
        if let Err(e) = self.settings.save(&self.settings_file) {
            eprintln!("could not save the settings: {e}");
        }
    }

    /// Single rule: notifications are muted if, and only if, focus is running.
    fn sync_notifications(&mut self) {
        let wanted = self.settings.mute_during_focus && self.focus.is_focusing();
        if wanted != self.muted {
            self.muted = wanted;
            let result = if wanted {
                self.dnd.engage()
            } else {
                self.dnd.release()
            };
            self.mute_error = result.err();
        }
    }

    /// Stores the durations when the user picks new ones.
    fn remember_durations(&mut self, now: Instant) {
        let mut chosen = self.settings.clone();
        chosen.focus_minutes = self.focus.focus_minutes(now);
        if self.timer.is_fresh(now) {
            chosen.timer_minutes = self.timer.total().as_secs() / 60;
        }
        if chosen != self.settings {
            self.settings = chosen;
            self.save_settings();
        }
    }

    /// Handles the tray menu, and closing the window (button, Alt+F4…).
    fn handle_window_requests(&mut self, ctx: &egui::Context) {
        while let Ok(command) = self.commands.try_recv() {
            match command {
                Command::Show => {
                    ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(ViewportCommand::Focus);
                }
                Command::Quit => {
                    self.quitting = true;
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
            }
        }
        let stay = self.settings.close_to_tray && self.tray.is_some() && !self.quitting;
        if stay && ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        }
    }

    fn update_tooltip(&mut self, now: Instant) {
        let Some(tray) = &mut self.tray else { return };
        let mut text = String::from(APP_NAME);
        if self.focus.countdown.is_running() {
            let name = match self.focus.phase() {
                Phase::Focus => "Focus",
                Phase::ShortBreak | Phase::LongBreak => "Break",
            };
            let time = format_countdown(self.focus.countdown.remaining(now));
            text += &format!("\n{name}: {time}");
        }
        if self.timer.is_running() {
            let time = format_countdown(self.timer.remaining(now));
            text += &format!("\nCountdown: {time}");
        }
        if self.stopwatch.is_running() {
            text += "\nStopwatch running";
        }
        tray.set_tooltip(text);
    }

    fn header(&mut self, ui: &Ui) {
        let title = if self.show_settings {
            "Settings"
        } else {
            APP_NAME
        };
        ui.painter().text(
            pos2(16.0, 27.0),
            Align2::LEFT_CENTER,
            title,
            theme::display(21.0),
            theme::TEXT,
        );
        if icon_button(
            ui,
            pos2(401.0, 28.0),
            Icon::Gear,
            "Settings",
            self.show_settings,
        )
        .clicked()
        {
            self.show_settings = !self.show_settings;
        }
        let pinned = self.settings.always_on_top;
        if icon_button(ui, pos2(434.0, 28.0), Icon::Pin, "Keep on top", pinned).clicked() {
            self.settings.always_on_top = !pinned;
            let level = if pinned {
                WindowLevel::Normal
            } else {
                WindowLevel::AlwaysOnTop
            };
            ui.ctx()
                .send_viewport_cmd(ViewportCommand::WindowLevel(level));
            self.save_settings();
        }
        if icon_button(ui, pos2(467.0, 28.0), Icon::Close, "Close", false).clicked() {
            ui.ctx().send_viewport_cmd(ViewportCommand::Close);
        }
    }

    fn settings_screen(&mut self, ui: &Ui) {
        let row = |i: f32| Rect::from_min_size(pos2(32.0, 66.0 + 44.0 * i), vec2(430.0, 36.0));
        let s = &mut self.settings;
        let mut changed = switch(ui, row(0.0), "Play a sound when time is up", &mut s.sound);
        changed |= switch(
            ui,
            row(1.0),
            "Mute all notifications during Focus",
            &mut s.mute_during_focus,
        );
        changed |= switch(
            ui,
            row(2.0),
            "Chain focus sessions and breaks",
            &mut s.auto_breaks,
        );
        changed |= switch(
            ui,
            row(3.0),
            "Keep running in the notification area when closed",
            &mut s.close_to_tray,
        );
        if changed {
            self.save_settings();
        }
        let done = Rect::from_min_size(pos2(CENTER_X - 80.0, 315.0), vec2(160.0, 43.0));
        if pill(ui, done, "Done", Look::Primary, true).clicked() {
            self.show_settings = false;
        }
    }

    fn tabs(&mut self, ui: &Ui) {
        let bar = Rect::from_min_size(pos2(17.0, 49.0), vec2(460.0, 34.0));
        ui.painter().rect_filled(bar, 17.0, theme::SURFACE);
        let inner = bar.shrink(3.0);
        let width = inner.width() / 3.0;
        let tabs = [
            (Tab::Timer, "Timer"),
            (Tab::Stopwatch, "Stopwatch"),
            (Tab::Focus, "Focus"),
        ];
        for (i, (tab, name)) in tabs.into_iter().enumerate() {
            let min = inner.min + vec2(width * i as f32, 0.0);
            let rect = Rect::from_min_size(min, vec2(width, inner.height()));
            let look = if self.tab == tab {
                Look::TabSelected
            } else {
                Look::Tab
            };
            if pill(ui, rect, name, look, true).clicked() {
                self.tab = tab;
            }
        }
    }

    fn stopwatch_screen(&mut self, ui: &Ui, now: Instant) {
        let elapsed = self.stopwatch.elapsed(now);
        big_display(
            ui,
            "ELAPSED",
            theme::TEXT_DIM,
            &format_stopwatch(elapsed),
            theme::TEXT,
        );
        let running = self.stopwatch.is_running();
        let started = !elapsed.is_zero();
        match action_buttons(ui, main_button_text(running, started), started) {
            Some(Action::Reset) => self.stopwatch.reset(),
            Some(Action::Toggle) if running => self.stopwatch.pause(now),
            Some(Action::Toggle) => self.stopwatch.start(now),
            None => {}
        }
    }

    fn focus_label(&self) -> (String, Color32) {
        let mut text = match self.focus.phase() {
            Phase::Focus if self.settings.auto_breaks => {
                format!("FOCUS {}/{SESSIONS_PER_CYCLE}", self.focus.session_number())
            }
            Phase::Focus => "FOCUS".into(),
            Phase::ShortBreak => "SHORT BREAK".into(),
            Phase::LongBreak => "LONG BREAK".into(),
        };
        if self.mute_error.is_some() {
            return (text + " · NOTIFICATION SETTING FAILED", theme::ACCENT);
        }
        if self.muted {
            text += " · NOTIFICATIONS OFF";
        }
        (text, theme::TEXT_DIM)
    }

    fn timer_screen(&mut self, ui: &Ui, now: Instant) {
        let label = ("COUNTDOWN", theme::TEXT_DIM);
        let c = &mut self.timer;
        let can_reset = !c.is_fresh(now);
        match countdown_screen(ui, c, label, true, can_reset, now) {
            Some(Action::Reset) => c.reset(),
            Some(Action::Toggle) if c.is_running() => c.pause(now),
            Some(Action::Toggle) => c.start(now),
            None => {}
        }
    }

    fn focus_screen(&mut self, ui: &Ui, now: Instant) {
        let (label, color) = self.focus_label();
        let focus = &mut self.focus;
        // The presets are focus lengths: they make no sense during a break.
        let presets = focus.phase() == Phase::Focus;
        let can_reset = !focus.is_fresh(now);
        let c = &mut focus.countdown;
        match countdown_screen(ui, c, (&label, color), presets, can_reset, now) {
            Some(Action::Reset) => focus.reset(),
            Some(Action::Toggle) if c.is_running() => c.pause(now),
            Some(Action::Toggle) => focus.start(now),
            None => {}
        }
        if let Some(error) = &self.mute_error {
            let area = Rect::from_center_size(pos2(CENTER_X, 107.0), vec2(280.0, 16.0));
            ui.interact(area, Id::unique("mute error"), Sense::hover())
                .on_hover_text(error);
        }
    }
}

fn main_button_text(running: bool, started: bool) -> &'static str {
    match (running, started) {
        (true, _) => "Pause",
        (false, true) => "Resume",
        (false, false) => "Start",
    }
}

enum Action {
    Reset,
    Toggle,
}

fn big_display(ui: &Ui, label: &str, label_color: Color32, time: &str, time_color: Color32) {
    let p = ui.painter();
    let center = Align2::CENTER_CENTER;
    p.text(
        pos2(CENTER_X, 107.0),
        center,
        label,
        theme::display(11.5),
        label_color,
    );
    p.text(
        pos2(CENTER_X, 155.0),
        center,
        time,
        theme::display(58.0),
        time_color,
    );
}

fn action_buttons(ui: &Ui, main_text: &str, can_reset: bool) -> Option<Action> {
    let reset = Rect::from_min_size(pos2(COLUMN_X, 315.0), vec2(107.0, 43.0));
    let main = Rect::from_min_size(pos2(COLUMN_X + 120.0, 315.0), vec2(161.0, 43.0));
    if pill(ui, reset, "Reset", Look::Secondary, can_reset).clicked() {
        Some(Action::Reset)
    } else if pill(ui, main, main_text, Look::Primary, true).clicked() {
        Some(Action::Toggle)
    } else {
        None
    }
}

/// Shared by the "Timer" and "Focus" tabs.
fn countdown_screen(
    ui: &Ui,
    c: &mut Countdown,
    label: (&str, Color32),
    presets: bool,
    can_reset: bool,
    now: Instant,
) -> Option<Action> {
    let (label, label_color) = if c.is_finished() {
        ("TIME'S UP", theme::ACCENT)
    } else {
        label
    };
    let time_color = if c.is_finished() {
        theme::ACCENT
    } else {
        theme::TEXT
    };
    let time = format_countdown(c.remaining(now));
    big_display(ui, label, label_color, &time, time_color);

    let mut bar = Rect::from_min_size(pos2(COLUMN_X, 198.5), vec2(COLUMN_WIDTH, 5.5));
    ui.painter().rect_filled(bar, 3.0, theme::TRACK);
    bar.set_width(COLUMN_WIDTH * c.progress(now));
    if bar.width() > 0.5 {
        ui.painter().rect_filled(bar, 3.0, theme::ACCENT);
    }

    let cell = |i: usize, y: f32| {
        Rect::from_min_size(pos2(COLUMN_X + 73.0 * i as f32, y), vec2(62.0, 32.5))
    };
    for (i, (minutes, text)) in ADJUSTMENTS.into_iter().enumerate() {
        let enabled = c.can_adjust(minutes, now);
        if pill(ui, cell(i, 222.0), text, Look::Normal, enabled).clicked() {
            c.adjust(minutes, now);
        }
    }
    for (i, minutes) in PRESETS.into_iter().enumerate() {
        let selected = presets && c.total() == Duration::from_secs(minutes * 60);
        let look = if selected {
            Look::Selected
        } else {
            Look::Normal
        };
        // Locked while running: a stray click must not lose the session.
        let enabled = presets && !c.is_running();
        if pill(ui, cell(i, 267.5), &minutes.to_string(), look, enabled).clicked() {
            *c = Countdown::from_minutes(minutes);
        }
    }

    let started = !c.is_fresh(now) && !c.is_finished();
    action_buttons(ui, main_button_text(c.is_running(), started), can_reset)
}

impl eframe::App for TimerApp {
    /// Also called while the window is minimised or hidden, unlike `ui`.
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = Instant::now();
        self.handle_window_requests(ctx);
        let breaks = self.settings.auto_breaks.then_some(Breaks {
            short: self.settings.short_break_minutes,
            long: self.settings.long_break_minutes,
        });
        let timer_done = self.timer.tick(now);
        let focus_done = self.focus.tick(now, breaks);
        self.sync_notifications();
        self.remember_durations(now);
        self.update_tooltip(now);

        if timer_done || focus_done {
            self.tab = if focus_done { Tab::Focus } else { Tab::Timer };
            self.show_settings = false;
            if self.settings.sound {
                sound::play_done();
            }
            ctx.send_viewport_cmd(ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(ViewportCommand::RequestUserAttention(
                UserAttentionType::Critical,
            ));
        }

        // egui sleeps when nothing happens: ask to be woken up while counting.
        let on_screen = ctx.input(|i| i.viewport().visible() != Some(false));
        if self.stopwatch.is_running() && self.tab == Tab::Stopwatch && on_screen {
            ctx.request_repaint_after(Duration::from_millis(33));
        } else if self.timer.is_running()
            || self.focus.countdown.is_running()
            || self.stopwatch.is_running()
        {
            ctx.request_repaint_after(Duration::from_millis(200));
        }
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let window = Rect::from_min_size(pos2(0.0, 0.0), WINDOW_SIZE.into());
        let border = Stroke::new(1.0, theme::BORDER);
        ui.painter()
            .rect(window, 18.0, theme::BACKGROUND, border, StrokeKind::Inside);

        // No title bar: the window moves by dragging any empty area.
        let background = ui.interact(window, Id::unique("background"), Sense::drag());
        if background.drag_started() {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        }

        self.header(ui);
        if self.show_settings {
            self.settings_screen(ui);
        } else {
            self.tabs(ui);
            let now = Instant::now();
            match self.tab {
                Tab::Timer => self.timer_screen(ui, now),
                Tab::Stopwatch => self.stopwatch_screen(ui, now),
                Tab::Focus => self.focus_screen(ui, now),
            }
        }
        // A click may have started or stopped the focus session.
        if ui.input(|i| i.pointer.any_released() || !i.events.is_empty()) {
            ui.ctx().request_repaint();
        }
    }

    /// The corners outside the rounded window are see-through.
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if let Err(e) = self.dnd.release() {
            eprintln!("could not restore notifications: {e}");
        }
    }
}
