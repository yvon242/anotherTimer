//! Pure timing logic: no UI, no OS calls.
//!
//! Every method receives `now` instead of reading the clock itself, so the
//! tests can simulate the passing of time without waiting.

use std::time::{Duration, Instant};

pub const MAX_MINUTES: u64 = 600;
const MAX_TOTAL: Duration = Duration::from_secs(MAX_MINUTES * 60);

/// Counts up. Used directly by the "Stopwatch" tab.
#[derive(Default)]
pub struct Stopwatch {
    /// Time accumulated before the last pause.
    accumulated: Duration,
    /// `Some` while running.
    started_at: Option<Instant>,
    /// Total elapsed time at the end of each lap.
    laps: Vec<Duration>,
}

/// A finished lap, numbered from 1.
#[derive(Debug, PartialEq)]
pub struct Lap {
    pub number: usize,
    pub duration: Duration,
    /// Time elapsed since the stopwatch was started.
    pub total: Duration,
}

impl Stopwatch {
    pub fn is_running(&self) -> bool {
        self.started_at.is_some()
    }

    pub fn elapsed(&self, now: Instant) -> Duration {
        let current = self
            .started_at
            .map_or(Duration::ZERO, |t| now.saturating_duration_since(t));
        self.accumulated + current
    }

    pub fn start(&mut self, now: Instant) {
        self.started_at.get_or_insert(now);
    }

    pub fn pause(&mut self, now: Instant) {
        self.accumulated = self.elapsed(now);
        self.started_at = None;
    }

    /// Ends the current lap. Does nothing unless running.
    pub fn lap(&mut self, now: Instant) {
        if self.is_running() {
            self.laps.push(self.elapsed(now));
        }
    }

    pub fn lap_count(&self) -> usize {
        self.laps.len()
    }

    /// The finished laps, latest first.
    pub fn laps(&self) -> impl Iterator<Item = Lap> {
        self.laps.iter().enumerate().rev().map(|(i, &total)| {
            let start = i.checked_sub(1).map_or(Duration::ZERO, |i| self.laps[i]);
            Lap {
                number: i + 1,
                duration: total - start,
                total,
            }
        })
    }

    /// Also forgets the laps.
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

/// Counts down from `total`. Used by the "Timer" and "Focus" tabs.
pub struct Countdown {
    total: Duration,
    clock: Stopwatch,
    finished: bool,
}

impl Countdown {
    pub fn from_minutes(minutes: u64) -> Self {
        Self {
            total: Duration::from_secs(minutes * 60),
            clock: Stopwatch::default(),
            finished: false,
        }
    }

    pub fn total(&self) -> Duration {
        self.total
    }

    pub fn is_running(&self) -> bool {
        self.clock.is_running()
    }

    pub fn is_finished(&self) -> bool {
        self.finished
    }

    /// True when nothing has been counted yet.
    pub fn is_fresh(&self, now: Instant) -> bool {
        !self.is_running() && self.clock.elapsed(now).is_zero()
    }

    pub fn remaining(&self, now: Instant) -> Duration {
        self.total.saturating_sub(self.clock.elapsed(now))
    }

    /// Share of the time already spent, from 0.0 to 1.0.
    pub fn progress(&self, now: Instant) -> f32 {
        1.0 - self.remaining(now).as_secs_f32() / self.total.as_secs_f32()
    }

    pub fn start(&mut self, now: Instant) {
        if self.finished {
            self.reset();
        }
        self.clock.start(now);
    }

    pub fn pause(&mut self, now: Instant) {
        self.clock.pause(now);
    }

    pub fn reset(&mut self) {
        self.clock.reset();
        self.finished = false;
    }

    /// The total after adding `minutes`, or `None` if that is out of bounds.
    fn adjusted_total(&self, minutes: i64, now: Instant) -> Option<Duration> {
        let delta = Duration::from_secs(minutes.unsigned_abs() * 60);
        if self.finished {
            None
        } else if minutes < 0 {
            (self.remaining(now) > delta).then(|| self.total - delta)
        } else {
            Some(self.total + delta).filter(|t| *t <= MAX_TOTAL)
        }
    }

    pub fn can_adjust(&self, minutes: i64, now: Instant) -> bool {
        self.adjusted_total(minutes, now).is_some()
    }

    pub fn adjust(&mut self, minutes: i64, now: Instant) {
        if let Some(total) = self.adjusted_total(minutes, now) {
            self.total = total;
        }
    }

    /// Must be called regularly. Returns `true` exactly once, when time is up.
    pub fn tick(&mut self, now: Instant) -> bool {
        if self.is_running() && self.remaining(now).is_zero() {
            self.clock.pause(now);
            self.finished = true;
            return true;
        }
        false
    }
}

/// `25:00`, or `1:05:00` from one hour up. Rounds up, so that a countdown
/// shows `00:00` only when it is really over.
pub fn format_countdown(d: Duration) -> String {
    let secs = d.as_millis().div_ceil(1000);
    let (h, m, s) = (secs / 3600, secs / 60 % 60, secs % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}

/// `00:00.00`, or `1:00:00.00` from one hour up.
pub fn format_stopwatch(d: Duration) -> String {
    let secs = d.as_secs();
    let (h, m, s, cs) = (
        secs / 3600,
        secs / 60 % 60,
        secs % 60,
        d.subsec_millis() / 10,
    );
    if h > 0 {
        format!("{h}:{m:02}:{s:02}.{cs:02}")
    } else {
        format!("{m:02}:{s:02}.{cs:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIN: Duration = Duration::from_secs(60);

    #[test]
    fn paused_time_is_not_counted() {
        let t0 = Instant::now();
        let mut c = Countdown::from_minutes(25);
        c.start(t0);
        c.pause(t0 + 5 * MIN);
        assert_eq!(c.remaining(t0 + 60 * MIN), 20 * MIN);
        c.start(t0 + 60 * MIN);
        assert_eq!(c.remaining(t0 + 61 * MIN), 19 * MIN);
    }

    #[test]
    fn finishes_exactly_once_then_restarts_from_full() {
        let t0 = Instant::now();
        let mut c = Countdown::from_minutes(1);
        c.start(t0);
        assert!(!c.tick(t0 + MIN / 2));
        assert!(c.tick(t0 + 2 * MIN));
        assert!(!c.tick(t0 + 3 * MIN));
        assert!(c.is_finished() && !c.is_running());
        c.start(t0 + 5 * MIN);
        assert_eq!(c.remaining(t0 + 5 * MIN), MIN);
        assert!(!c.is_finished());
    }

    #[test]
    fn adjust_never_reaches_zero_or_exceeds_the_maximum() {
        let t0 = Instant::now();
        let mut c = Countdown::from_minutes(5);
        assert!(!c.can_adjust(-5, t0));
        c.adjust(-5, t0);
        assert_eq!(c.total(), 5 * MIN);
        c.adjust(-1, t0);
        assert_eq!(c.total(), 4 * MIN);
        c.start(t0);
        assert!(!c.can_adjust(-1, t0 + 3 * MIN));
        c.adjust(5, t0 + 3 * MIN);
        assert_eq!(c.remaining(t0 + 3 * MIN), 6 * MIN);
        assert!(!Countdown::from_minutes(600).can_adjust(1, t0));
    }

    #[test]
    fn stopwatch_accumulates_and_double_start_is_harmless() {
        let t0 = Instant::now();
        let mut s = Stopwatch::default();
        s.start(t0);
        s.start(t0 + MIN);
        s.pause(t0 + 2 * MIN);
        assert_eq!(s.elapsed(t0 + 9 * MIN), 2 * MIN);
        s.reset();
        assert_eq!(s.elapsed(t0 + 9 * MIN), Duration::ZERO);
    }

    #[test]
    fn laps_are_numbered_and_exclude_pauses() {
        let t0 = Instant::now();
        let mut s = Stopwatch::default();
        s.lap(t0); // not started: ignored
        s.start(t0);
        s.lap(t0 + MIN);
        s.pause(t0 + 2 * MIN);
        s.lap(t0 + 3 * MIN); // paused: ignored
        s.start(t0 + 10 * MIN);
        s.lap(t0 + 12 * MIN);
        let lap = |number, duration, total| Lap {
            number,
            duration,
            total,
        };
        assert_eq!(
            s.laps().collect::<Vec<_>>(),
            [lap(2, 3 * MIN, 4 * MIN), lap(1, MIN, MIN)]
        );
        s.reset();
        assert_eq!(s.lap_count(), 0);
        s.start(t0 + 20 * MIN);
        s.lap(t0 + 21 * MIN);
        assert_eq!(s.laps().collect::<Vec<_>>(), [lap(1, MIN, MIN)]);
    }

    #[test]
    fn formatting() {
        assert_eq!(format_countdown(25 * MIN), "25:00");
        assert_eq!(format_countdown(Duration::from_millis(59_001)), "01:00");
        assert_eq!(format_countdown(Duration::from_millis(1)), "00:01");
        assert_eq!(format_countdown(65 * MIN), "1:05:00");
        assert_eq!(format_stopwatch(Duration::from_millis(61_239)), "01:01.23");
    }
}
