//! Focus sessions, optionally chained with breaks (the "Pomodoro" technique).
//! Pure logic, like [`crate::timer`].

use crate::timer::Countdown;
use std::time::Instant;

/// A long break comes after this many focus sessions.
pub const SESSIONS_PER_CYCLE: u32 = 4;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    Focus,
    ShortBreak,
    LongBreak,
}

/// Durations, in minutes.
#[derive(Clone, Copy)]
pub struct Breaks {
    pub short: u64,
    pub long: u64,
}

pub struct Pomodoro {
    pub countdown: Countdown,
    phase: Phase,
    /// Length of the focus sessions, to come back to after a break.
    focus_minutes: u64,
    completed: u32,
}

impl Pomodoro {
    pub fn new(focus_minutes: u64) -> Self {
        Self {
            countdown: Countdown::from_minutes(focus_minutes),
            phase: Phase::Focus,
            focus_minutes,
            completed: 0,
        }
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// True while the user is supposed to concentrate.
    pub fn is_focusing(&self) -> bool {
        self.phase == Phase::Focus && self.countdown.is_running()
    }

    /// Position of the current focus session in the cycle, from 1.
    pub fn session_number(&self) -> u32 {
        self.completed % SESSIONS_PER_CYCLE + 1
    }

    pub fn is_fresh(&self, now: Instant) -> bool {
        self.phase == Phase::Focus && self.completed == 0 && self.countdown.is_fresh(now)
    }

    /// The length chosen for the focus sessions. Changing the countdown before
    /// it starts sets that length; once started, it is a one-off adjustment.
    pub fn focus_minutes(&mut self, now: Instant) -> u64 {
        if self.phase == Phase::Focus && self.countdown.is_fresh(now) {
            self.focus_minutes = self.countdown.total().as_secs() / 60;
        }
        self.focus_minutes
    }

    pub fn start(&mut self, now: Instant) {
        self.focus_minutes(now);
        self.countdown.start(now);
    }

    pub fn reset(&mut self) {
        *self = Self::new(self.focus_minutes);
    }

    /// Must be called regularly. Returns `true` when a phase has just ended.
    /// The next one starts by itself, unless `breaks` is `None`.
    pub fn tick(&mut self, now: Instant, breaks: Option<Breaks>) -> bool {
        if !self.countdown.tick(now) {
            return false;
        }
        if self.phase != Phase::Focus {
            self.phase = Phase::Focus;
            self.countdown = Countdown::from_minutes(self.focus_minutes);
        } else if let Some(breaks) = breaks {
            self.completed += 1;
            let (phase, minutes) = if self.completed.is_multiple_of(SESSIONS_PER_CYCLE) {
                (Phase::LongBreak, breaks.long)
            } else {
                (Phase::ShortBreak, breaks.short)
            };
            self.phase = phase;
            self.countdown = Countdown::from_minutes(minutes);
        }
        if breaks.is_some() {
            self.countdown.start(now);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    const BREAKS: Option<Breaks> = Some(Breaks { short: 5, long: 15 });

    fn minutes(n: u64) -> Duration {
        Duration::from_secs(n * 60)
    }

    #[test]
    fn four_sessions_then_a_long_break() {
        let mut now = Instant::now();
        let mut p = Pomodoro::new(25);
        p.start(now);
        for session in 1..=5 {
            assert_eq!(p.session_number(), if session == 5 { 1 } else { session });
            assert!(p.is_focusing());
            now += minutes(25);
            assert!(p.tick(now, BREAKS));
            assert!(!p.is_focusing() && p.countdown.is_running());
            let (phase, length) = if session == 4 {
                (Phase::LongBreak, 15)
            } else {
                (Phase::ShortBreak, 5)
            };
            assert_eq!((p.phase(), p.countdown.total()), (phase, minutes(length)));
            now += minutes(length);
            assert!(p.tick(now, BREAKS));
        }
    }

    #[test]
    fn without_breaks_it_stops_when_time_is_up() {
        let now = Instant::now();
        let mut p = Pomodoro::new(25);
        p.start(now);
        assert!(p.tick(now + minutes(25), None));
        assert!(p.countdown.is_finished());
        assert_eq!(p.phase(), Phase::Focus);
        assert!(!p.tick(now + minutes(26), None));
    }

    #[test]
    fn adjusting_a_running_session_does_not_change_the_next_ones() {
        let now = Instant::now();
        let mut p = Pomodoro::new(25);
        p.countdown.adjust(5, now); // before the start: the chosen length
        p.start(now);
        p.countdown.adjust(1, now); // after: this session only
        assert_eq!(p.focus_minutes(now), 30);
        assert!(p.tick(now + minutes(31), BREAKS));
        assert!(p.tick(now + minutes(36), BREAKS));
        assert_eq!(p.countdown.total(), minutes(30));
    }

    #[test]
    fn reset_during_a_break_goes_back_to_the_first_session() {
        let now = Instant::now();
        let mut p = Pomodoro::new(25);
        p.start(now);
        p.tick(now + minutes(25), BREAKS);
        p.reset();
        assert!(p.is_fresh(now));
        assert_eq!(p.countdown.total(), minutes(25));
    }
}
