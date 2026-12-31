//! A finite in-memory sample of GPUI callback arrival times.
use std::time::{Duration, Instant};
pub const WINDOW: Duration = Duration::from_secs(12);
pub const BINS: usize = 96;
pub const RATES: [u32; 6] = [60, 90, 120, 144, 165, 240];

pub struct Meter {
    pub hz: u32,
    pub bins: [u64; BINS],
    pub late: usize,
    pub peak: u64,
    pub p95: u64,
    pub progress: f32,
    pub finished: bool,
    pub pending: bool,
    pub epoch: Instant,
    first: Option<Instant>,
    last: Option<Duration>,
    samples: Vec<u64>,
}
fn target(hz: u32) -> u32 {
    match hz {
        59 | 119 | 143 | 239 => hz + 1,
        20..=1000 => hz,
        _ => 60,
    }
}
impl Meter {
    pub fn on_display(id: isize) -> Self {
        use windows::{
            Win32::{Foundation::HWND, Graphics::Gdi::*},
            core::PCWSTR,
        };
        let mut info = MONITORINFOEXW::default();
        info.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;
        let mut mode = DEVMODEW {
            dmSize: std::mem::size_of::<DEVMODEW>() as u16,
            ..Default::default()
        };
        // The system resolves the current monitor. Never request a mode change.
        let read = unsafe {
            let monitor = MonitorFromWindow(HWND(id as _), MONITOR_DEFAULTTONEAREST);
            GetMonitorInfoW(monitor, &mut info.monitorInfo).as_bool()
                && EnumDisplaySettingsW(
                    PCWSTR(info.szDevice.as_ptr()),
                    ENUM_CURRENT_SETTINGS,
                    &mut mode,
                )
                .as_bool()
        };
        Self::new(target(if read { mode.dmDisplayFrequency } else { 0 }))
    }
    pub fn new(hz: u32) -> Self {
        Self {
            hz,
            bins: [0; BINS],
            late: 0,
            peak: 0,
            p95: 0,
            progress: 0.,
            finished: false,
            pending: false,
            epoch: Instant::now(),
            first: None,
            last: None,
            samples: Vec::with_capacity(4096),
        }
    }
    pub fn cycle(&mut self) {
        let next = RATES
            .into_iter()
            .find(|rate| *rate > self.hz)
            .unwrap_or(RATES[0]);
        *self = Self::new(next);
    }
    pub fn count(&self) -> usize {
        self.samples.len()
    }
    pub fn limit(&self) -> f32 {
        1500. / self.hz as f32
    }
    pub fn fps(&self) -> Option<f32> {
        let span = self.last?.as_secs_f32();
        (span > 0.).then(|| self.count() as f32 / span)
    }
    pub fn callback(&mut self, now: Instant) {
        self.pending = false;
        let start = *self.first.get_or_insert(now);
        self.tick(now.saturating_duration_since(start));
    }
    pub fn tick(&mut self, elapsed: Duration) {
        if self.finished {
            return;
        }
        self.progress = (elapsed.as_secs_f32() / WINDOW.as_secs_f32()).min(1.);
        if elapsed >= WINDOW {
            self.finished = true;
            if !self.samples.is_empty() {
                let pos = self.samples.len() * 95 / 100;
                self.p95 = *self.samples.select_nth_unstable(pos).1;
            }
            return;
        }
        let Some(prev) = self.last.replace(elapsed) else {
            return;
        };
        let dt = (elapsed - prev).as_nanos() as u64;
        let bin = (elapsed.as_nanos() * BINS as u128 / WINDOW.as_nanos()) as usize;
        self.bins[bin] = self.bins[bin].max(dt);
        self.late += usize::from(dt * u64::from(self.hz) > 1_500_000_000);
        self.peak = self.peak.max(dt);
        self.samples.push(dt);
    }
    #[cfg(feature = "visual-tests")]
    pub fn sample() -> Self {
        let mut m = Self::new(120);
        let times: Vec<u64> =
            serde_json::from_str(include_str!("../examples/frame-sample.json")).unwrap();
        for t in times {
            m.tick(Duration::from_nanos(t))
        }
        m.tick(WINDOW);
        m
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_boundary_and_last_interval() {
        let mut m = Meter::new(120);
        for ns in [0, 12_500_000, 25_000_001, 11_999_999_999] {
            m.tick(Duration::from_nanos(ns))
        }
        m.tick(WINDOW);
        m.tick(WINDOW + Duration::from_secs(1));
        assert_eq!((m.count(), m.late), (3, 2));
        assert_eq!(m.peak, m.p95);
        assert_eq!(m.bins[BINS - 1], m.peak);
        assert_eq!(m.bins[0], 12_500_001);
        assert!(m.finished);
        m.cycle();
        assert_eq!(m.hz, 144);
        assert_eq!(m.count(), 0);
        assert!(m.fps().is_none());
    }
    #[test]
    fn normalize_and_override_display_rates() {
        assert_eq!(
            [0, 1, 59, 75, 119, 144, 240, 1001].map(target),
            [60, 60, 60, 75, 120, 144, 240, 60]
        );
        let mut m = Meter::new(75);
        m.cycle();
        assert_eq!(m.hz, 90);
        m = Meter::new(360);
        m.cycle();
        assert_eq!(m.hz, 60);
    }
    #[test]
    fn matches_previous_capture() {
        let mut meter = Meter::new(120);
        let t: Vec<u64> =
            serde_json::from_str(include_str!("../examples/frame-sample.json")).unwrap();
        for ns in t {
            meter.tick(Duration::from_nanos(ns))
        }
        meter.tick(WINDOW);
        assert_eq!((meter.count(), meter.late), (1433, 19));
        assert_eq!(meter.peak / 10000, 2625);
    }
}
