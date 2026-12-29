//! Output peak history. Only amplitude readings leave the Core Audio worker.
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
use windows::Win32::Media::Audio::{Endpoints::IAudioMeterInformation, *};
use windows::Win32::System::Com::*;

pub const BINS: usize = 48;
#[derive(Clone, Copy, Debug)]
pub struct Peaks(pub [f32; BINS]);
impl Default for Peaks {
    fn default() -> Self {
        Self([0.; BINS])
    }
}
impl Peaks {
    fn push(&mut self, peak: f32) {
        let value = if peak.is_finite() {
            peak.clamp(0., 1.).sqrt()
        } else {
            0.
        };
        let tail = self.0[BINS - 1] * 0.75;
        self.0.rotate_left(1);
        self.0[BINS - 1] = value.max(tail);
    }
}
#[derive(Default)]
struct State {
    playing: AtomicBool,
    history: Mutex<Peaks>,
}
pub struct Meter(Arc<State>);
fn endpoint() -> windows::core::Result<IAudioMeterInformation> {
    unsafe {
        let devices: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_INPROC_SERVER)?;
        devices
            .GetDefaultAudioEndpoint(eRender, eMultimedia)?
            .Activate(CLSCTX_ALL, None)
    }
}
impl Meter {
    pub fn start() -> Self {
        let state = Arc::new(State::default());
        let weak = Arc::downgrade(&state);
        std::thread::spawn(move || {
            let Ok(_apt) = crate::integrations::Apartment::enter() else {
                return;
            };
            let mut device = None;
            let mut renew = Instant::now();
            while let Some(state) = weak.upgrade() {
                if !state.playing.load(Ordering::Relaxed) {
                    device = None;
                    renew = Instant::now();
                    std::thread::sleep(Duration::from_millis(220));
                    continue;
                }
                if Instant::now() >= renew {
                    device = endpoint().ok();
                    renew = Instant::now() + Duration::from_secs(4);
                }
                let peak = device
                    .as_ref()
                    .and_then(|d| unsafe { d.GetPeakValue().ok() })
                    .unwrap_or_default();
                if let Ok(mut peaks) = state.history.lock() {
                    peaks.push(peak)
                }
                std::thread::sleep(Duration::from_millis(40))
            }
        });
        Self(state)
    }
    pub fn enable(&self, active: bool) {
        if self.0.playing.swap(active, Ordering::Relaxed)
            && !active
            && let Ok(mut h) = self.0.history.lock()
        {
            *h = Peaks::default()
        }
    }
    pub fn levels(&self) -> Peaks {
        self.0.history.lock().map(|h| *h).unwrap_or_default()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn peaks_decay_without_overflow() {
        let mut p = Peaks::default();
        p.push(3.);
        p.push(f32::NAN);
        assert_eq!(&p.0[BINS - 2..], &[1., 0.75]);
        for _ in 0..80 {
            p.push(0.)
        }
        assert!(p.0.iter().all(|v| *v < 0.001));
    }
    #[test]
    #[ignore = "Requires a default Windows render device"]
    fn output_meter() {
        let _apt = crate::integrations::Apartment::enter().unwrap();
        let meter = endpoint().unwrap();
        for _ in 0..12 {
            let value = unsafe { meter.GetPeakValue().unwrap() };
            assert!((0.0..=1.0).contains(&value));
            std::thread::sleep(Duration::from_millis(40));
        }
    }
}
