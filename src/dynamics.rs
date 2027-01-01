//! Closed-form damped motion, sampled from the frame clock.
use std::time::{Duration, Instant};

/// Smooth isolated and consecutive long steps without losing elapsed time.
/// Neither the native callback trace nor any elapsed-time display uses this clock.
#[derive(Default)]
pub struct MotionClock {
    previous: Option<Instant>,
    intervals: [u32; 7],
    count: usize,
    carry: Duration,
}
impl MotionClock {
    pub fn sample(&mut self, now: Instant, enabled: bool) -> Instant {
        if !enabled {
            *self = Self::default();
            return now;
        }
        let Some(last) = self.previous.replace(now) else {
            return now;
        };
        let dt = now.saturating_duration_since(last);
        if dt >= Duration::from_millis(32) {
            self.count = 0;
            self.carry = Duration::ZERO;
            return now;
        }
        let micros = dt.as_micros() as u32;
        if micros >= 3000 {
            self.intervals[self.count % 7] = micros;
            self.count = self.count.wrapping_add(1);
        }
        if self.count < 7 {
            return now;
        }
        let mut sorted = self.intervals;
        sorted.sort_unstable();
        let period = Duration::from_micros(u64::from(sorted[3]));
        // A second stall should never repay the first one on top of it.
        // Consume deferred time only when the step has room, with at most
        // half a period of total lag and no changes to the platform clock.
        self.carry = if !self.carry.is_zero() || dt > period * 3 / 2 {
            (dt + self.carry)
                .saturating_sub(period * 5 / 4)
                .min(period / 2)
        } else {
            Duration::ZERO
        };
        now - self.carry
    }
}

#[derive(Default, Clone, Copy)]
struct Spring {
    value: f32,
    velocity: f32,
}
// The whole dock shares one elapsed interval and one transition matrix.
struct Step {
    xx: f32,
    xv: f32,
    vx: f32,
    vv: f32,
}
impl Step {
    fn new(dt: f32) -> Self {
        let (d, w) = (17., 18.);
        let (sin, cos) = (w * dt).sin_cos();
        let k = (-d * dt).exp();
        let xv = k * sin / w;
        Self {
            xx: k * cos + d * xv,
            xv,
            vx: -(d * d + w * w) * xv,
            vv: k * cos - d * xv,
        }
    }
    fn apply(&self, s: &mut Spring, goal: f32) {
        let offset = s.value - goal;
        let v = s.velocity;
        s.value = goal + self.xx * offset + self.xv * v;
        s.velocity = self.vx * offset + self.vv * v;
    }
}
impl Spring {
    fn advance(&mut self, goal: f32, dt: f32) {
        Step::new(dt).apply(self, goal)
    }
}
pub fn entrance(t: f32) -> f32 {
    if t >= 1. {
        return 1.;
    }
    let mut spring = Spring::default();
    spring.advance(1., t.max(0.) * 0.46);
    spring.value
}
#[derive(Default)]
pub struct Light {
    spring: Spring,
    pub target: f32,
    last: Option<Instant>,
}
impl Light {
    pub fn tick(&mut self, now: Instant, enabled: bool) -> bool {
        if !enabled {
            *self = Self::default();
            return false;
        }
        let dt = self.last.map_or(1. / 60., |p| {
            now.saturating_duration_since(p).as_secs_f32().min(0.06)
        });
        self.spring.advance(self.target, dt);
        if (self.spring.value - self.target).abs() < 0.2 && self.spring.velocity.abs() < 1. {
            self.spring = Spring {
                value: self.target,
                velocity: 0.,
            };
            self.last = None;
            false
        } else {
            self.last = Some(now);
            true
        }
    }
    pub fn x(&self) -> f32 {
        self.spring.value
    }
}
#[derive(Default)]
pub struct Lens {
    slots: Vec<Spring>,
    target: Option<(usize, f32)>,
    previous: Option<Instant>,
}
impl Lens {
    pub fn point(&mut self, slot: usize, delta: f32) -> bool {
        let next = Some((slot, delta.clamp(-0.5, 0.5)));
        if next == self.target {
            return false;
        }
        self.target = next;
        true
    }
    pub fn leave(&mut self, slot: usize) {
        if self.target.is_some_and(|(active, _)| active == slot) {
            self.target = None;
        }
    }
    pub fn get(&self, slot: usize) -> f32 {
        self.slots.get(slot).map_or(0., |s| s.value.clamp(0., 1.06))
    }
    pub fn tick(&mut self, now: Instant, enabled: bool) -> bool {
        if !enabled {
            *self = Self::default();
            return false;
        }
        let dt = self.previous.map_or(1. / 60., |p| {
            now.saturating_duration_since(p).as_secs_f32().min(0.05)
        });
        if let Some((index, _)) = self.target {
            self.slots
                .resize(self.slots.len().max(index + 4), Spring::default())
        }
        let mut moving = false;
        let step = Step::new(dt);
        for (i, s) in self.slots.iter_mut().enumerate() {
            let goal = self.target.map_or(0., |(index, dx)| {
                let distance = (index as f32 + dx - i as f32).abs();
                if distance >= 2.6 {
                    0.
                } else {
                    (1. - (distance / 2.6).powi(2)).powi(4)
                }
            });
            if goal == s.value && s.velocity == 0. {
                continue;
            }
            step.apply(s, goal);
            if (s.value - goal).abs() < 0.001 && s.velocity.abs() < 0.02 {
                s.value = goal;
                s.velocity = 0.;
            } else {
                moving = true
            }
        }
        self.previous = moving.then_some(now);
        if !moving && self.target.is_none() {
            self.slots.clear()
        }
        moving
    }
    pub fn peak(&self) -> f32 {
        self.slots
            .iter()
            .map(|s| s.value)
            .fold(0., f32::max)
            .min(1.)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Activity {
    Media,
    Focus,
    System,
    Alerts,
    Downloads,
    Power,
    Agents,
    Live,
}
impl Activity {
    pub const ALL: [Self; 8] = [
        Self::Live,
        Self::Downloads,
        Self::Power,
        Self::Agents,
        Self::Media,
        Self::Focus,
        Self::System,
        Self::Alerts,
    ];
    pub fn next(self, forward: bool) -> Self {
        let i = Self::ALL.iter().position(|v| *v == self).unwrap();
        Self::ALL[(i + if forward { 1 } else { Self::ALL.len() - 1 }) % Self::ALL.len()]
    }
    pub fn preferred(alert: bool, focus: bool, media: bool) -> Self {
        if alert {
            Self::Alerts
        } else if focus {
            Self::Focus
        } else if media {
            Self::Media
        } else {
            Self::System
        }
    }
}
#[derive(Default)]
pub struct Island {
    pub artwork_ready: usize,
    pub artwork_pending: bool,
    pub previews_ready: usize,
    pub preview_pending: bool,
    pub quotas: bool,
    pub meter: Option<crate::frame_meter::Meter>,
    pub wide: bool,
    pub grip: Option<f32>,
    pub pane: usize,
    pub group: Option<crate::groups::Key>,
    pub offset: usize,
    pub wheel: Option<Instant>,
    pub page: Option<Activity>,
    pub transient: Option<Instant>,
    pub notice: usize,
    pub transfer: usize,
    pub agent: usize,
}
impl Island {
    pub fn resize(&mut self, wide: bool) {
        if !wide {
            self.previews_ready = 0;
            self.quotas = false;
            self.meter = None;
        }
        self.wide = wide;
        self.transient = None;
        self.grip = None;
    }
    pub fn drag(&mut self, y: f32, top: bool) -> bool {
        let Some(start) = self.grip else { return false };
        let travel = (y - start) * if top { 1. } else { -1. };
        if (!self.wide && travel > 12.) || (self.wide && travel < -12.) {
            self.resize(!self.wide);
            return true;
        }
        false
    }
    pub fn select(&mut self, page: Activity) {
        self.meter = None;
        self.quotas = false;
        self.page = Some(page);
        self.transient = None;
        self.notice = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn isolated_stall_preserves_elapsed_time_and_resets_after_idle() {
        let mut clock = MotionClock::default();
        let mut t = Instant::now();
        for _ in 0..10 {
            assert_eq!(clock.sample(t, true), t);
            t += Duration::from_millis(8);
        }
        let start = clock.sample(t, true);
        let late = clock.sample(t + Duration::from_millis(15), true);
        let early = clock.sample(t + Duration::from_millis(16), true);
        assert_eq!(late - start, Duration::from_millis(11));
        assert_eq!(early - late, Duration::from_millis(5));
        assert_eq!(early - start, Duration::from_millis(16));
        let idle = t + Duration::from_secs(2);
        assert_eq!(clock.sample(idle, true), idle);
        for i in 1..=12 {
            let now = idle + Duration::from_millis(i * 16);
            assert_eq!(clock.sample(now, true), now);
        }
        assert_eq!(clock.sample(idle, false), idle);
        assert!(clock.previous.is_none());
    }
    #[test]
    fn consecutive_stalls_never_stack_debt_on_a_late_step() {
        let mut clock = MotionClock::default();
        let start = Instant::now();
        for n in 0..=8 {
            clock.sample(start + Duration::from_millis(8 * n), true);
        }
        let base = start + Duration::from_millis(64);
        for (elapsed, visual) in [(15, 11), (31, 27), (39, 37), (47, 47)] {
            assert_eq!(
                clock.sample(base + Duration::from_millis(elapsed), true) - base,
                Duration::from_millis(visual)
            );
        }
    }
    #[test]
    fn light_settles_and_reduced_motion_resets() {
        let mut light = Light {
            target: 380.,
            ..Default::default()
        };
        let mut t = Instant::now();
        for _ in 0..180 {
            light.tick(t, true);
            t += std::time::Duration::from_secs_f32(1. / 120.)
        }
        assert!(!light.tick(t, true));
        assert_eq!(light.x(), 380.);
        assert!(!light.tick(t, false));
        assert_eq!(light.x(), 0.);
    }
    #[test]
    fn pull_direction_follows_edge() {
        for top in [true, false] {
            let sign = if top { 1. } else { -1. };
            let mut s = Island {
                grip: Some(50.),
                ..Default::default()
            };
            assert!(!s.drag(50. + sign * 5., top));
            assert!(s.drag(50. + sign * 20., top) && s.wide);
            assert!(!s.drag(50., top));
            s.grip = Some(50.);
            assert!(s.drag(50. - sign * 20., top) && !s.wide);
        }
    }
    #[test]
    fn shared_step_preserves_delayed_and_stationary_motion() {
        let mut a = Spring {
            value: 0.3,
            velocity: -2.,
        };
        let mut b = a;
        Step::new(0.016).apply(&mut a, 0.87);
        for dt in [0.002, 0.009, 0.005] {
            Step::new(dt).apply(&mut b, 0.87);
        }
        assert!((a.value - b.value).abs() < 0.00001);
        assert!((a.velocity - b.velocity).abs() < 0.00001);
        let mut lens = Lens::default();
        lens.point(2, 0.);
        let start = Instant::now();
        for n in 0..120 {
            lens.tick(start + std::time::Duration::from_millis(n * 9), true);
        }
        assert_eq!(lens.get(2), 1.);
        assert!(!lens.tick(start + std::time::Duration::from_secs(2), true));
    }
    #[test]
    fn exact_spring_is_frame_rate_independent() {
        let mut a = Spring::default();
        let mut b = a;
        for _ in 0..12 {
            a.advance(1., 1. / 60.)
        }
        for _ in 0..24 {
            b.advance(1., 1. / 120.)
        }
        assert!((a.value - b.value).abs() < 0.00001);
        assert!(a.value > 1. && a.value < 1.06);
        let v = a.velocity;
        a.advance(0., 0.);
        assert!((a.velocity - v).abs() < 0.00001);
        assert_eq!(entrance(1.), 1.);
    }
    #[test]
    fn neighbors_fall_off_and_springs_sleep() {
        let mut lens = Lens::default();
        let mut now = Instant::now();
        assert!(lens.point(4, 0.));
        assert!(!lens.point(4, 0.));
        lens.leave(3);
        for _ in 0..90 {
            now += std::time::Duration::from_millis(16);
            lens.tick(now, true);
        }
        assert_eq!(lens.get(4), 1.);
        assert_eq!(lens.get(3), lens.get(5));
        assert!(lens.get(3) > lens.get(2));
        assert_eq!(lens.get(1), 0.);
        assert!(!lens.tick(now, true));
        lens.leave(4);
        for _ in 0..90 {
            now += std::time::Duration::from_millis(16);
            lens.tick(now, true);
        }
        assert!(lens.slots.is_empty());
        lens.point(2, 0.);
        assert!(!lens.tick(now, false));
        assert_eq!(lens.peak(), 0.);
    }
    #[test]
    fn explicit_page_stops_dismissal() {
        let mut island = Island {
            transient: Some(Instant::now()),
            ..Default::default()
        };
        island.select(Activity::Focus);
        assert!(island.transient.is_none());
        assert_eq!(Activity::Alerts.next(true), Activity::Live);
        assert_eq!(Activity::Live.next(false), Activity::Alerts);
        assert_eq!(Activity::preferred(true, true, true), Activity::Alerts);
    }
}
