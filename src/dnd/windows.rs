//! Windows 10/11 backend.
//!
//! Microsoft offers no public API to switch "Do not disturb" on. This uses the
//! COM object behind the Windows settings page, as documented by Rafael Rivera:
//! <https://gist.github.com/riverar/085d98ffb1343e92225a10817109b2e3>
//! It is undocumented, so a Windows update may break it; every failure is
//! therefore reported as an error instead of being assumed away.

use super::{Backend, Result};
use std::{
    thread,
    time::{Duration, Instant},
};
use windows::{
    Win32::System::Com::{
        CLSCTX_LOCAL_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
        CoTaskMemFree,
    },
    core::{GUID, HRESULT, HSTRING, IUnknown, PCWSTR, PWSTR, interface},
};

const QUIET_HOURS_SETTINGS: GUID = GUID::from_u128(0xf53321fa_34f8_4b7f_b9a3_361877cb94cf);

/// Only the first two methods are declared: the order matters (it is the
/// layout of the COM vtable), but the unused ones at the end can be left out.
#[interface("6bff4732-81ec-4ffb-ae67-b6c1bc29631f")]
unsafe trait IQuietHoursSettings: IUnknown {
    unsafe fn get_user_selected_profile(&self, profile_id: *mut PWSTR) -> HRESULT;
    unsafe fn put_user_selected_profile(&self, profile_id: PCWSTR) -> HRESULT;
}

/// Windows applies a change asynchronously and sometimes reverts it shortly
/// after, typically when another change came just before. A change therefore
/// counts as done only once it has held for this long.
const MUST_HOLD: Duration = Duration::from_millis(300);
const ATTEMPTS: u32 = 5;

pub struct SystemBackend;

impl SystemBackend {
    pub fn new() -> Self {
        // SAFETY: plain COM initialisation of the calling thread. It is fine if
        // the windowing library already did it, hence the ignored result.
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        Self
    }

    fn settings(&self) -> Result<IQuietHoursSettings> {
        // SAFETY: the CLSID and the requested interface belong together.
        unsafe { CoCreateInstance(&QUIET_HOURS_SETTINGS, None, CLSCTX_LOCAL_SERVER) }
            .map_err(|e| e.to_string())
    }

    fn write(&self, mode: &str) -> Result<()> {
        let mode = HSTRING::from(mode);
        // SAFETY: `mode` outlives the call.
        unsafe {
            self.settings()?
                .put_user_selected_profile(PCWSTR(mode.as_ptr()))
        }
        .ok()
        .map_err(|e| e.to_string())
    }

    /// Whether `mode` stays active during the whole `MUST_HOLD` period.
    fn holds(&self, mode: &str) -> Result<bool> {
        let start = Instant::now();
        while start.elapsed() < MUST_HOLD {
            if self.current()? != mode {
                return Ok(false);
            }
            thread::sleep(Duration::from_millis(20));
        }
        Ok(true)
    }
}

impl Backend for SystemBackend {
    fn current(&self) -> Result<String> {
        let settings = self.settings()?;
        let mut id = PWSTR::null();
        // SAFETY: on success `id` is a NUL-terminated string that we must free.
        unsafe {
            settings
                .get_user_selected_profile(&mut id)
                .ok()
                .map_err(|e| e.to_string())?;
            if id.is_null() {
                return Err("Windows returned no notification profile".into());
            }
            let text = id.to_string().map_err(|e| e.to_string());
            CoTaskMemFree(Some(id.0 as *const _));
            text
        }
    }

    /// Blocks for `MUST_HOLD`, or a little longer if Windows needs insisting.
    fn set(&self, mode: &str) -> Result<()> {
        for attempt in 1..=ATTEMPTS {
            self.write(mode)?;
            if self.holds(mode)? {
                return Ok(());
            }
            eprintln!("Windows reverted the notification mode (attempt {attempt})");
        }
        Err("Windows keeps reverting the notification mode".into())
    }

    /// Stricter than "priority only": nothing but alarms gets through.
    fn silent_mode(&self) -> &'static str {
        "Microsoft.QuietHoursProfile.AlarmsOnly"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dnd::DoNotDisturb;

    /// Really switches the system for a few seconds, so it only runs on demand:
    /// `cargo test -- --ignored`
    #[test]
    #[ignore = "changes the notification mode of this computer"]
    fn real_round_trip() {
        const NORMAL: &str = "Microsoft.QuietHoursProfile.Unrestricted";
        let file = std::env::temp_dir().join("another-timer-real-round-trip");
        let probe = SystemBackend::new();
        let before = probe.current().unwrap();
        // Known starting point: the test would prove nothing from silent mode.
        probe.set(NORMAL).unwrap();

        let mut dnd = DoNotDisturb::new(SystemBackend::new(), file);
        let engaged = dnd.engage();
        let released = dnd.release(); // immediately: the worst case
        thread::sleep(MUST_HOLD); // a lost change only shows after a while
        let after = probe.current();

        probe.set(&before).unwrap();
        assert_eq!((engaged, released), (Ok(()), Ok(())));
        assert_eq!(after.unwrap(), NORMAL);
        assert_eq!(probe.current().unwrap(), before);
    }
}
