//! The sound played when a countdown ends.

pub fn play_done() {
    use windows::Win32::{
        System::Diagnostics::Debug::MessageBeep, UI::WindowsAndMessaging::MB_ICONEXCLAMATION,
    };
    // SAFETY: no pointers involved; it plays the system sound asynchronously.
    let _ = unsafe { MessageBeep(MB_ICONEXCLAMATION) };
}
