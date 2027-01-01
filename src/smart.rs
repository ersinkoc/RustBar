//! Adaptive rendering only. User preferences remain unchanged on resume.
use crate::Bar;
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};
use windows::Win32::{
    System::SystemInformation::GetTickCount64,
    UI::{
        Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO},
        WindowsAndMessaging::*,
    },
};

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(default)]
pub struct Policy {
    pub fullscreen: bool,
    pub idle: bool,
    pub battery: bool,
    pub seconds: u32,
}
impl Default for Policy {
    fn default() -> Self {
        Self {
            fullscreen: true,
            idle: true,
            battery: true,
            seconds: 30,
        }
    }
}
impl Policy {
    pub fn normalize(&mut self) {
        if !matches!(self.seconds, 15 | 30 | 60) {
            self.seconds = 30
        }
    }
    fn motion(self, requested: bool, reduced: bool, saver: bool) -> bool {
        requested && !reduced && !(saver && self.battery)
    }
    fn resting(self, age: u32, interactive: bool) -> bool {
        self.idle && !interactive && age >= self.seconds.saturating_mul(1000)
    }
}
#[derive(Default)]
pub struct Runtime {
    pub idle: bool,
    pub reduced: bool,
    pub locked: bool,
    pub input_at: Option<Instant>,
    pub redraw: Option<Instant>,
    pub last_wake: Option<u32>,
}
impl Runtime {
    pub fn due(&mut self, now: Instant) -> bool {
        if self.locked {
            return false;
        }
        if self.idle && self.redraw.is_some_and(|t| t > now) {
            return false;
        }
        self.redraw = Some(now + Duration::from_secs(5));
        true
    }
    pub fn wake(&mut self) {
        if self.idle {
            self.idle = false;
            self.input_at = Some(Instant::now());
            self.redraw = None;
        }
    }
    pub fn painted(&mut self) {
        if let Some(t) = self.input_at.take() {
            self.last_wake = Some(t.elapsed().as_micros().min(u32::MAX as u128) as u32)
        }
    }
}
fn elapsed_input() -> u32 {
    let mut info = LASTINPUTINFO {
        cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
        ..Default::default()
    };
    unsafe {
        if GetLastInputInfo(&mut info).as_bool() {
            (GetTickCount64() as u32).wrapping_sub(info.dwTime)
        } else {
            0
        }
    }
}
pub fn system_reduced() -> bool {
    let mut enabled = 1i32;
    unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some((&raw mut enabled).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
        .is_ok()
            && enabled == 0
    }
}
impl Bar {
    pub fn motion_allowed(&self) -> bool {
        self.prefs.smart.motion(
            self.prefs.motion,
            self.tools.smart.reduced,
            self.tools.controls.saver,
        ) && !self.tools.smart.idle
            && !self.tools.fullscreen
    }
    pub fn smart_tick(&mut self, cx: &mut gpui::Context<Self>) {
        let now = Instant::now();
        let policy = self.prefs.smart;
        let interactive = self.expanded
            || self.tools.island.page.is_some()
            || self.tools.feed.animating(now)
            || self.tools.motion_pending
            || self.tools.hover.is_some()
            || self.tools.fullscreen;
        let idle = policy.resting(
            if interactive || !policy.idle {
                0
            } else {
                elapsed_input()
            },
            interactive,
        );
        if idle != self.tools.smart.idle {
            if idle {
                self.tools.smart.idle = true;
                self.tools.smart.redraw = Some(now + Duration::from_secs(5));
                self.tools.motion_priority = None;
            } else {
                self.tools.smart.wake()
            }
            cx.notify()
        }
    }
    pub fn wake_dock(&mut self, cx: &mut gpui::Context<Self>) {
        if self.tools.smart.idle {
            self.tools.smart.wake();
            cx.notify()
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn power_policy_never_enables_disabled_motion() {
        let mut p = Policy::default();
        for saver in [false, true] {
            for opt in [false, true] {
                p.battery = opt;
                assert!(!p.motion(false, false, saver));
                assert!(!p.motion(true, true, saver));
                assert_eq!(p.motion(true, false, saver), !(opt && saver));
            }
        }
        let restored: Policy = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert_eq!(restored.battery, p.battery)
    }
    #[test]
    fn idle_boundary_and_wake() {
        let mut p = Policy::default();
        for seconds in [15, 30, 60] {
            p.seconds = seconds;
            assert!(!p.resting(seconds * 1000 - 1, false));
            assert!(p.resting(seconds * 1000, false));
            assert!(!p.resting(seconds * 1000, true))
        }
        p.seconds = 0;
        p.normalize();
        assert_eq!(p.seconds, 30);
        p.idle = false;
        assert!(!p.resting(u32::MAX, false))
    }
    #[test]
    fn redraw_budget_and_resume() {
        let t = Instant::now();
        let mut r = Runtime {
            idle: true,
            ..Default::default()
        };
        assert!(r.due(t));
        assert!(!r.due(t + Duration::from_secs(4)));
        assert!(r.due(t + Duration::from_secs(5)));
        r.wake();
        assert!(!r.idle);
        assert!(r.due(t));
        r.painted();
        assert!(r.last_wake.is_some());
        r.locked = true;
        assert!(!r.due(t + Duration::from_secs(60)));
        r.locked = false;
        assert!(r.due(t));
    }
}
