//! Allows a single running instance. Launching the app again shows the window
//! of the first one, which may be hidden in the notification area.

use std::{
    error::Error,
    fs::File,
    hash::{DefaultHasher, Hash, Hasher},
    path::Path,
    thread,
};
use windows::{
    Win32::{
        Foundation::HANDLE,
        System::Threading::{CreateEventW, INFINITE, SetEvent, WaitForSingleObject},
        UI::WindowsAndMessaging::{ASFW_ANY, AllowSetForegroundWindow},
    },
    core::HSTRING,
};

pub struct Instance {
    /// The OS releases the lock by itself if we crash.
    _lock: File,
    /// Signalled by the instances launched after this one.
    show_request: HANDLE,
}

impl Instance {
    /// Returns `None`, after waking up the first instance, if there is one.
    pub fn acquire(dir: &Path) -> Result<Option<Self>, Box<dyn Error>> {
        let mut hasher = DefaultHasher::new();
        dir.hash(&mut hasher);
        let name = HSTRING::from(format!("Local\\another-timer-show-{:x}", hasher.finish()));
        // SAFETY: `name` outlives the call. The handle is never closed: it
        // lives as long as the process. If the event exists, this opens it.
        let show_request = unsafe { CreateEventW(None, false, false, &name)? };

        let lock = File::create(dir.join("instance.lock"))?;
        if lock.try_lock().is_err() {
            // SAFETY: valid handle. Windows only lets the active program hand
            // over the foreground, hence the explicit permission.
            unsafe {
                let _ = AllowSetForegroundWindow(ASFW_ANY);
                SetEvent(show_request)?;
            }
            return Ok(None);
        }
        Ok(Some(Self {
            _lock: lock,
            show_request,
        }))
    }

    pub fn on_show_request(&self, callback: impl Fn() + Send + 'static) {
        let handle = self.show_request.0 as usize; // raw pointers cannot change thread
        thread::spawn(move || {
            // SAFETY: the handle stays valid until the process ends.
            while unsafe { WaitForSingleObject(HANDLE(handle as _), INFINITE) }.0 == 0 {
                callback();
            }
        });
    }
}
