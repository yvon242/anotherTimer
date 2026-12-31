//! User preferences, stored as JSON in the user's configuration folder.

use crate::{lang::Language, timer::MAX_MINUTES};
use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path};

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)] // a missing field takes its default: old files keep working
pub struct Settings {
    pub sound: bool,
    pub mute_during_focus: bool,
    pub always_on_top: bool,
    /// Chain focus sessions and breaks.
    pub auto_breaks: bool,
    /// Closing the window keeps the app in the notification area.
    pub close_to_tray: bool,
    /// `None` until the user picks one: follow Windows.
    pub language: Option<Language>,
    /// Last durations chosen, in minutes.
    pub timer_minutes: u64,
    pub focus_minutes: u64,
    /// Not in the settings screen: edit the file to change them.
    pub short_break_minutes: u64,
    pub long_break_minutes: u64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            sound: true,
            mute_during_focus: true,
            always_on_top: false,
            auto_breaks: true,
            close_to_tray: true,
            language: None,
            timer_minutes: 25,
            focus_minutes: 25,
            short_break_minutes: 5,
            long_break_minutes: 15,
        }
    }
}

impl Settings {
    /// Falls back to the defaults if the file is missing or damaged.
    pub fn load(path: &Path) -> Self {
        fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Self>(&bytes).ok())
            .unwrap_or_default()
            .with_valid_durations()
    }

    /// The file can be edited by hand: a duration of 0 would make no sense.
    fn with_valid_durations(mut self) -> Self {
        for minutes in [
            &mut self.timer_minutes,
            &mut self.focus_minutes,
            &mut self.short_break_minutes,
            &mut self.long_break_minutes,
        ] {
            *minutes = (*minutes).clamp(1, MAX_MINUTES);
        }
        self
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        fs::write(path, serde_json::to_vec_pretty(self)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn absurd_durations_are_corrected() {
        let s: Settings =
            serde_json::from_str(r#"{"timer_minutes":0,"focus_minutes":99999}"#).unwrap();
        let s = s.with_valid_durations();
        assert_eq!((s.timer_minutes, s.focus_minutes), (1, MAX_MINUTES));
    }

    #[test]
    fn missing_fields_take_their_default() {
        let s: Settings = serde_json::from_str(r#"{"sound":false}"#).unwrap();
        assert_eq!(
            s,
            Settings {
                sound: false,
                ..Default::default()
            }
        );
    }
}
