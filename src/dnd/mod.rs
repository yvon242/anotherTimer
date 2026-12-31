//! "Do not disturb": silences the system notifications during a focus session.
//!
//! [`DoNotDisturb`] holds the rules; a [`Backend`] does the actual system calls.
//! The split lets the tests check the rules against a fake system.

use serde::{Deserialize, Serialize};
use std::{fmt::Display, fs, path::PathBuf};

mod windows;
pub use windows::SystemBackend;

pub type Result<T> = std::result::Result<T, Error>;

/// Worded for the user in [`crate::lang`].
#[derive(Debug, PartialEq)]
pub enum Error {
    /// The change was accepted but had no effect.
    Ignored,
    /// The change was undone each time.
    Reverted,
    NoProfile,
    /// Message from the system, already in its language.
    System(String),
}

impl Error {
    fn system(error: impl Display) -> Self {
        Self::System(error.to_string())
    }
}

pub trait Backend {
    /// Identifier of the notification mode currently active.
    fn current(&self) -> Result<String>;
    fn set(&self, mode: &str) -> Result<()>;
    /// Identifier of the mode that silences notifications.
    fn silent_mode(&self) -> &'static str;
}

/// What the user had before we changed it. Also written to disk, so that a
/// crash during a focus session cannot leave notifications off for good.
#[derive(Serialize, Deserialize)]
struct Saved {
    previous: String,
}

pub struct DoNotDisturb<B: Backend> {
    backend: B,
    recovery_file: PathBuf,
    saved: Option<Saved>,
}

impl<B: Backend> DoNotDisturb<B> {
    /// Also restores the notifications if a previous run did not end cleanly.
    pub fn new(backend: B, recovery_file: PathBuf) -> Self {
        let saved = fs::read(&recovery_file)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok());
        let mut dnd = Self {
            backend,
            recovery_file,
            saved,
        };
        if let Err(e) = dnd.release() {
            eprintln!("could not restore notifications: {e:?}");
        }
        dnd
    }

    pub fn engage(&mut self) -> Result<()> {
        if self.saved.is_some() {
            return Ok(());
        }
        let silent = self.backend.silent_mode();
        let saved = Saved {
            previous: self.backend.current()?,
        };

        // Written *before* the change: there is no moment where a crash loses it.
        let json = serde_json::to_vec(&saved).map_err(Error::system)?;
        fs::write(&self.recovery_file, json).map_err(Error::system)?;
        self.saved = Some(saved);

        let applied = self
            .backend
            .set(silent)
            .and_then(|()| self.backend.current());
        match applied {
            Ok(mode) if mode == silent => Ok(()),
            other => {
                let _ = self.release();
                Err(other.err().unwrap_or(Error::Ignored))
            }
        }
    }

    pub fn release(&mut self) -> Result<()> {
        let Some(saved) = &self.saved else {
            return Ok(());
        };
        // If the user changed the mode during the session, keep their choice.
        if self.backend.current()? == self.backend.silent_mode() {
            self.backend.set(&saved.previous)?;
        }
        self.saved = None;
        let _ = fs::remove_file(&self.recovery_file);
        Ok(())
    }
}

/// Runs on normal exit and also while unwinding from a panic.
impl<B: Backend> Drop for DoNotDisturb<B> {
    fn drop(&mut self) {
        let _ = self.release();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::RefCell, rc::Rc};

    #[derive(Clone)]
    struct Fake {
        mode: Rc<RefCell<String>>,
        ignores_changes: bool,
    }

    impl Fake {
        fn new(mode: &str) -> Self {
            Self {
                mode: Rc::new(RefCell::new(mode.into())),
                ignores_changes: false,
            }
        }
        fn mode(&self) -> String {
            self.mode.borrow().clone()
        }
    }

    impl Backend for Fake {
        fn current(&self) -> Result<String> {
            Ok(self.mode())
        }
        fn set(&self, mode: &str) -> Result<()> {
            if !self.ignores_changes {
                *self.mode.borrow_mut() = mode.into();
            }
            Ok(())
        }
        fn silent_mode(&self) -> &'static str {
            "silent"
        }
    }

    fn file(name: &str) -> PathBuf {
        let path =
            std::env::temp_dir().join(format!("another-timer-{}-{name}", std::process::id()));
        let _ = fs::remove_file(&path);
        path
    }

    #[test]
    fn restores_the_previous_mode() {
        let (fake, path) = (Fake::new("priority"), file("restore"));
        let mut dnd = DoNotDisturb::new(fake.clone(), path.clone());
        dnd.engage().unwrap();
        assert_eq!(fake.mode(), "silent");
        assert!(path.exists());
        dnd.release().unwrap();
        assert_eq!(fake.mode(), "priority");
        assert!(!path.exists());
    }

    #[test]
    fn restores_after_a_crash() {
        let (fake, path) = (Fake::new("normal"), file("crash"));
        let mut dnd = DoNotDisturb::new(fake.clone(), path.clone());
        dnd.engage().unwrap();
        std::mem::forget(dnd); // no Drop, as when the process is killed
        assert_eq!(fake.mode(), "silent");
        let _next_run = DoNotDisturb::new(fake.clone(), path);
        assert_eq!(fake.mode(), "normal");
    }

    #[test]
    fn keeps_a_change_made_by_the_user_during_the_session() {
        let fake = Fake::new("normal");
        let mut dnd = DoNotDisturb::new(fake.clone(), file("user"));
        dnd.engage().unwrap();
        fake.set("priority").unwrap();
        drop(dnd);
        assert_eq!(fake.mode(), "priority");
    }

    #[test]
    fn reports_a_request_the_system_ignored() {
        let (mut fake, path) = (Fake::new("normal"), file("ignored"));
        fake.ignores_changes = true;
        let mut dnd = DoNotDisturb::new(fake, path.clone());
        assert!(dnd.engage().is_err());
        assert!(!path.exists());
    }
}
