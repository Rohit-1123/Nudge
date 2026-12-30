//! Pure timer state machine. The caller supplies elapsed time, so it is testable and never drifts.
use crate::settings::Settings;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Pomodoro,
    Deep,
    Custom,
    ShortBreak,
    LongBreak,
}

impl Kind {
    pub fn is_focus(self) -> bool {
        !matches!(self, Kind::ShortBreak | Kind::LongBreak)
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Pomodoro => "pomodoro",
            Kind::Deep => "deep",
            Kind::Custom => "custom",
            Kind::ShortBreak => "short_break",
            Kind::LongBreak => "long_break",
        }
    }
    pub fn minutes(self, s: &Settings) -> u32 {
        match self {
            Kind::Pomodoro => s.pomodoro_min,
            Kind::Deep => s.deep_min,
            Kind::Custom => s.custom_min,
            Kind::ShortBreak => s.short_break_min,
            Kind::LongBreak => s.long_break_min,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub kind: Kind,
    pub category: String,
    pub task_id: Option<i64>,
    pub started_at: i64,
    pub planned_ms: u64,
    pub elapsed_ms: u64,
    pub running: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Snooze {
    pub used: u32,
    /// The rule that is resting, and the Unix time it wakes.
    pub pattern: Option<String>,
    pub until: i64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Timer {
    pub session: Option<Session>,
    /// Focus sessions finished since the last long break.
    pub cycle: u32,
    /// The local day `cycle` was counted on. Each day starts a new round.
    pub cycle_day: String,
    /// The focus session to return to after a break.
    pub last_focus: Option<Session>,
    /// What to offer once a session has finished.
    pub next: Option<Kind>,
    /// Set when a session came back from disk after an unexpected exit.
    pub recovered: bool,
    pub snooze: Snooze,
}

/// A gap this long between one-second ticks means the PC slept; that time is not focus.
const SLEEP_GAP_MS: u64 = 30_000;

#[derive(Debug, PartialEq)]
pub enum Tick {
    Running,
    Slept,
    Finished,
}

impl Timer {
    pub fn focusing(&self) -> bool {
        self.session.as_ref().is_some_and(|s| s.running && s.kind.is_focus())
    }
    pub fn running(&self) -> bool {
        self.session.as_ref().is_some_and(|s| s.running)
    }
    pub fn tick(&mut self, delta_ms: u64) -> Tick {
        let Some(s) = self.session.as_mut().filter(|s| s.running) else {
            return Tick::Running;
        };
        if delta_ms > SLEEP_GAP_MS {
            s.running = false;
            return Tick::Slept;
        }
        s.elapsed_ms = (s.elapsed_ms + delta_ms).min(s.planned_ms);
        if s.elapsed_ms == s.planned_ms { Tick::Finished } else { Tick::Running }
    }
    pub fn new_day(&mut self, today: &str) {
        if self.cycle_day != today {
            self.cycle_day = today.into();
            self.cycle = 0;
        }
    }
    /// Adds time to the current session, up to eight hours in all.
    pub fn extend(&mut self, ms: u64) {
        if let Some(s) = &mut self.session {
            s.planned_ms = (s.planned_ms + ms).min(480 * 60_000).max(s.planned_ms);
        }
    }
    /// True once, when a snooze has run out.
    pub fn wake(&mut self, now: i64) -> bool {
        now >= self.snooze.until && self.snooze.pattern.take().is_some()
    }
    /// Takes the finished session and says what comes next.
    pub fn finish(&mut self, s: &Settings) -> Option<(Session, Kind)> {
        let done = self.session.take()?;
        self.recovered = false;
        let next = if done.kind.is_focus() {
            self.last_focus = Some(done.clone());
            self.cycle += 1;
            if self.cycle >= s.sessions_before_long {
                self.cycle = 0;
                Kind::LongBreak
            } else {
                Kind::ShortBreak
            }
        } else {
            self.last_focus.as_ref().map_or(Kind::Pomodoro, |f| f.kind)
        };
        self.next = Some(next);
        Some((done, next))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn timer(kind: Kind, planned_ms: u64) -> Timer {
        Timer {
            session: Some(Session {
                kind, category: "Study".into(), task_id: None, started_at: 0, planned_ms, elapsed_ms: 0, running: true,
            }),
            ..Default::default()
        }
    }

    #[test]
    fn counts_only_running_time_and_finishes_once() {
        let mut t = timer(Kind::Pomodoro, 3000);
        assert_eq!(t.tick(1000), Tick::Running);
        t.session.as_mut().unwrap().running = false;
        t.tick(1000);
        assert_eq!(t.session.as_ref().unwrap().elapsed_ms, 1000);
        t.session.as_mut().unwrap().running = true;
        assert_eq!(t.tick(5000), Tick::Finished);
        assert_eq!(t.session.as_ref().unwrap().elapsed_ms, 3000);
        assert!(t.finish(&Settings::default()).is_some());
        assert!(t.finish(&Settings::default()).is_none());
    }

    #[test]
    fn a_new_day_starts_a_new_round() {
        let mut t = Timer { cycle: 3, ..Default::default() };
        t.new_day("2026-12-30");
        assert_eq!(t.cycle, 0);
        t.cycle = 2;
        t.new_day("2026-12-30");
        assert_eq!(t.cycle, 2);
    }

    #[test]
    fn extending_adds_time_up_to_the_limit() {
        let mut t = timer(Kind::Custom, 60_000);
        t.extend(300_000);
        assert_eq!(t.tick(1000), Tick::Running);
        assert_eq!(t.session.as_ref().unwrap().planned_ms, 360_000);
        t.extend(u32::MAX as u64);
        assert_eq!(t.session.unwrap().planned_ms, 480 * 60_000);
    }

    #[test]
    fn snooze_wakes_once() {
        let mut t = timer(Kind::Pomodoro, 3000);
        assert!(!t.wake(100));
        t.snooze = Snooze { used: 1, pattern: Some("x.com".into()), until: 100 };
        assert!(!t.wake(99));
        assert!(t.wake(100));
        assert!(!t.wake(101));
        assert_eq!(t.snooze.used, 1);
    }

    #[test]
    fn sleep_pauses_instead_of_counting() {
        let mut t = timer(Kind::Deep, 3_600_000);
        assert_eq!(t.tick(1_800_000), Tick::Slept);
        assert!(!t.running());
        assert_eq!(t.session.unwrap().elapsed_ms, 0);
    }

    #[test]
    fn long_break_after_the_configured_cycle() {
        let s = Settings { sessions_before_long: 2, ..Default::default() };
        let mut t = Timer::default();
        let mut kinds = vec![];
        for _ in 0..3 {
            t.session = timer(Kind::Deep, 1).session;
            kinds.push(t.finish(&s).unwrap().1);
        }
        assert_eq!(kinds, [Kind::ShortBreak, Kind::LongBreak, Kind::ShortBreak]);
        t.session = timer(Kind::ShortBreak, 1).session;
        assert_eq!(t.finish(&s).unwrap().1, Kind::Deep);
    }
}
