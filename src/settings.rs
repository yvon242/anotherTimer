//! User preferences, stored as JSON in the user's configuration folder.

use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path};

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)] // a missing field takes its default: old files keep working
pub struct Settings {
    pub sound: bool,
    pub mute_during_focus: bool,
    pub always_on_top: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            sound: true,
            mute_during_focus: true,
            always_on_top: false,
        }
    }
}

impl Settings {
    /// Falls back to the defaults if the file is missing or damaged.
    pub fn load(path: &Path) -> Self {
        fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        fs::write(path, serde_json::to_vec_pretty(self)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
