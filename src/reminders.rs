//! Persist the schedule only. Deadlines are local to the running session.
use crate::Bar;
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};
#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub struct Schedule {
    pub enabled: [bool; 2],
    pub minutes: [u16; 2],
    pub quiet: bool,
    pub hours: [u16; 2],
}
impl Default for Schedule {
    fn default() -> Self {
        Self {
            enabled: [false; 2],
            minutes: [45, 60],
            quiet: true,
            hours: [1320, 480],
        }
    }
}
impl Schedule {
    pub fn normalize(&mut self) {
        for v in &mut self.minutes {
            *v = (*v).clamp(5, 180)
        }
        for h in &mut self.hours {
            *h = (*h).min(1439)
        }
    }
    pub fn silent(self, m: u16) -> bool {
        let [a, b] = self.hours;
        self.quiet
            && if a > b {
                m >= a || m < b
            } else {
                (a..b).contains(&m)
            }
    }
    pub fn adjust(&mut self, i: usize, up: bool) {
        if i < 2 {
            let v = &mut self.minutes[i];
            *v = if up {
                (*v + 5).min(180)
            } else {
                v.saturating_sub(5).max(5)
            }
        } else {
            let h = &mut self.hours[i - 2];
            *h = (*h + if up { 30 } else { 1410 }) % 1440
        }
    }
}
#[derive(Default)]
pub struct Session {
    pub next: [Option<Instant>; 2],
    pub paused: bool,
    pub preview: Option<u16>,
}
impl Session {
    pub fn restart(&mut self, i: usize, s: Schedule, now: Instant) {
        self.next[i] = (s.enabled[i] && !self.paused)
            .then(|| now + Duration::from_secs(s.minutes[i] as u64 * 60))
    }
    fn tick(
        &mut self,
        s: Schedule,
        now: Instant,
        minute: u16,
        blocked: bool,
    ) -> Option<&'static str> {
        self.paused = blocked || s.silent(minute);
        let mut due = 0;
        for i in 0..2 {
            if !s.enabled[i] || self.paused {
                self.next[i] = None;
                continue;
            }
            if let Some(t) = self.next[i] {
                if now < t {
                    continue;
                }
                // Avoid a burst of stale reminders after resume.
                if now.duration_since(t) < Duration::from_secs(60) {
                    due |= 1 << i
                }
            }
            self.restart(i, s, now)
        }
        match due {
            1 => Some("Time for water"),
            2 => Some("Time for a break"),
            3 => Some("Take a break and drink water"),
            _ => None,
        }
    }
}
impl Bar {
    pub fn reminder_tick(&mut self) {
        let s = self.prefs.reminders;
        if self.tools.reminders.preview.is_some() || s.enabled == [false; 2] {
            return;
        }
        let blocked = self.tools.fullscreen
            || self.tools.center.quiet()
            || matches!(self.focus, crate::model::Focus::Running(_));
        if let Some(msg) =
            self.tools
                .reminders
                .tick(s, Instant::now(), crate::planner::clock().1, blocked)
        {
            self.note(self.tr(msg).into())
        }
    }
    pub fn change_reminder(&mut self, i: usize, delta: i8) {
        let old = self.prefs.reminders;
        let s = &mut self.prefs.reminders;
        if delta == 0 {
            if i < 2 {
                s.enabled[i] = !s.enabled[i]
            } else {
                s.quiet = !s.quiet
            }
        } else {
            s.adjust(i, delta > 0)
        }
        if self.prefs.save().is_err() {
            self.prefs.reminders = old;
            self.note(self.tr("Could not save preferences").into());
            return;
        }
        if i < 2 {
            self.tools.reminders.next[i] = None
        }
        self.reminder_tick()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn midnight_boundaries_and_same_day() {
        let mut s = Schedule::default();
        for m in 0..1440 {
            assert_eq!(s.silent(m), !(480..1320).contains(&m))
        }
        s.hours = [600, 700];
        assert!(s.silent(600) && !s.silent(700));
        s.hours = [0, 0];
        assert!(!s.silent(0));
        s.adjust(2, false);
        assert_eq!(s.hours[0], 1410);
        s.adjust(2, true);
        assert_eq!(s.hours[0], 0);
    }
    #[test]
    fn no_backlog_or_duplicate() {
        let mut s = Schedule {
            enabled: [true; 2],
            minutes: [5, 10],
            ..Default::default()
        };
        let mut r = Session::default();
        let t = Instant::now();
        let mut tick = |s, sec, m, b| r.tick(s, t + Duration::from_secs(sec), m, b);
        assert_eq!(tick(s, 0, 500, false), None);
        assert_eq!(tick(s, 300, 505, false), Some("Time for water"));
        assert_eq!(
            tick(s, 600, 510, false),
            Some("Take a break and drink water")
        );
        assert_eq!(tick(s, 600, 510, false), None);
        assert_eq!(tick(s, 900, 515, true), None);
        assert_eq!(tick(s, 1200, 520, false), None);
        assert_eq!(tick(s, 1500, 1320, false), None);
        assert_eq!(tick(s, 36000, 480, false), None);
        s.enabled[0] = false;
        assert_eq!(tick(s, 36600, 490, false), Some("Time for a break"));
        assert_eq!(tick(s, 40000, 550, false), None);
    }
    #[test]
    fn settings_bounds_and_privacy() {
        let mut s = Schedule {
            minutes: [0, 65535],
            hours: [65535, 0],
            ..Default::default()
        };
        s.normalize();
        assert_eq!(s.minutes, [5, 180]);
        assert_eq!(s.hours, [1439, 0]);
        let text = serde_json::to_string(&s).unwrap();
        assert_eq!(serde_json::from_str::<Schedule>(&text).unwrap(), s);
        assert!(!text.contains("next"));
        assert_eq!(
            serde_json::from_str::<Schedule>("{}").unwrap(),
            Schedule::default()
        )
    }
}
