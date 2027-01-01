// RustBar modification: wait on the Windows 11 compositor clock, retry a
// single short wake and retain a bounded fallback when the display sleeps.
#[link(name = "dcomp")]
unsafe extern "system" {
    fn DCompositionWaitForCompositorClock(
        count: u32,
        handles: *const std::ffi::c_void,
        timeout_ms: u32,
    ) -> u32;
}

use std::{
    sync::LazyLock,
    time::{Duration, Instant},
};

use anyhow::{Context, Result};
use gpui::FrameRequestSource;
use gpui_util::ResultExt;
use windows::Win32::{
    Foundation::HWND,
    Graphics::Dwm::{DWM_TIMING_INFO, DwmFlush, DwmGetCompositionTimingInfo},
    System::Performance::QueryPerformanceFrequency,
};

static QPC_TICKS_PER_SECOND: LazyLock<u64> = LazyLock::new(|| {
    let mut frequency = 0;
    // On systems that run Windows XP or later, the function will always succeed and
    // will thus never return zero.
    unsafe { QueryPerformanceFrequency(&mut frequency).unwrap() };
    frequency as u64
});

const VSYNC_INTERVAL_THRESHOLD: Duration = Duration::from_millis(1);
const DEFAULT_VSYNC_INTERVAL: Duration = Duration::from_micros(16_666); // ~60Hz

// Infer sustained high refresh from actual compositor signals. A slow
// primary display can otherwise mask a faster secondary display.
#[derive(Default)]
struct RefreshHint {
    registration: Option<windows::Win32::Foundation::HANDLE>,
    score: u8,
    high: bool,
}

impl RefreshHint {
    fn observe(&mut self, elapsed: Duration, native: bool) -> Option<bool> {
        if native && (VSYNC_INTERVAL_THRESHOLD..Duration::from_millis(12)).contains(&elapsed) {
            self.score = (self.score + 1).min(12);
        } else {
            self.score = self.score.saturating_sub(1);
        }
        if (!self.high && self.score == 12) || (self.high && self.score == 0) {
            self.high = !self.high;
            Some(self.high)
        } else {
            None
        }
    }

    fn apply(&mut self, high: bool) {
        // Only the mostly sleeping clock worker joins the playback task.
        // Leave the renderer and all other threads on their existing policy.
        if high && self.registration.is_none() {
            let mut index = 0;
            self.registration = unsafe {
                windows::Win32::System::Threading::AvSetMmThreadCharacteristicsW(
                    windows::core::w!("Playback"), &mut index,
                ).ok()
            };
            // The clock worker sleeps between compositor signals. Raise only
            // this task's relative priority for sustained fast displays.
            if let Some(task) = self.registration {
                use windows::Win32::System::Threading::{AvSetMmThreadPriority, AVRT_PRIORITY_HIGH};
                let raised = unsafe { AvSetMmThreadPriority(task, AVRT_PRIORITY_HIGH) }.is_ok();
                if raised {
                    #[cfg(feature = "test-support")]
                    crate::frame_probe::record("clock-high");
                }
            }
            #[cfg(feature = "test-support")]
            if self.registration.is_some() {
                crate::frame_probe::record("playback");
            }
        } else if !high {
            self.release();
        }
        use windows::Win32::System::Threading::{
            GetCurrentThread, SetThreadInformation, THREAD_POWER_THROTTLING_CURRENT_VERSION,
            THREAD_POWER_THROTTLING_EXECUTION_SPEED, THREAD_POWER_THROTTLING_STATE,
            ThreadPowerThrottling,
        };
        // This dedicated worker exits with the GPU session. Leave system
        // policy in control at ordinary refresh rates and on unsupported hosts.
        let hint = THREAD_POWER_THROTTLING_STATE {
            Version: THREAD_POWER_THROTTLING_CURRENT_VERSION,
            ControlMask: if high { THREAD_POWER_THROTTLING_EXECUTION_SPEED } else { 0 },
            StateMask: 0,
        };
        unsafe {
            let _ = SetThreadInformation(
                GetCurrentThread(), ThreadPowerThrottling, std::ptr::from_ref(&hint).cast(),
                std::mem::size_of_val(&hint) as u32,
            );
        }
    }
}

impl RefreshHint {
    fn release(&mut self) {
        if let Some(handle) = self.registration.take() {
            unsafe {
                let _ = windows::Win32::System::Threading::AvRevertMmThreadCharacteristics(handle);
            }
        }
    }
}

impl Drop for RefreshHint {
    fn drop(&mut self) {
        self.release();
    }
}

pub(crate) struct VSyncProvider {
    hint: std::cell::RefCell<RefreshHint>,
    interval: Duration,
    f: Box<dyn Fn() -> bool>,
}

impl VSyncProvider {
    pub(crate) fn new() -> Self {
        let interval = get_dwm_interval()
            .context("Failed to get DWM interval")
            .log_err()
            .unwrap_or(DEFAULT_VSYNC_INTERVAL);
        // Keep the signal thread above background load. It blocks on the compositor
        // between ticks and never renders or requests real-time scheduling.
        use windows::Win32::System::Threading::{
            GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_HIGHEST,
        };
        unsafe {
            let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);
        }
        let f = Box::new(|| unsafe {
            // No event handles. Success means the compositor signalled a tick.
            if DCompositionWaitForCompositorClock(0, std::ptr::null(), 80) == 0 {
                true
            } else {
                DwmFlush().is_ok()
            }
        });
        Self { interval, f, hint: Default::default() }
    }

    pub(crate) fn wait_for_vsync(&self) -> FrameRequestSource {
        let vsync_start = Instant::now();
        let mut wait_succeeded = (self.f)();
        if wait_succeeded && vsync_start.elapsed() < VSYNC_INTERVAL_THRESHOLD {
            wait_succeeded = (self.f)();
        }
        let elapsed = vsync_start.elapsed();
        let mut hint = self.hint.borrow_mut();
        if let Some(high) = hint.observe(elapsed, wait_succeeded) {
            hint.apply(high);
        }
        // DwmFlush and DCompositionWaitForCompositorClock returns very early
        // instead of waiting until vblank when the monitor goes to sleep or is
        // unplugged (nothing to present due to desktop occlusion). We use 1ms as
        // a threshold for the duration of the wait functions and fallback to
        // Sleep() if it returns before that. This could happen during normal
        // operation for the first call after the vsync thread becomes non-idle,
        // but it shouldn't happen often.
        if !wait_succeeded || elapsed < VSYNC_INTERVAL_THRESHOLD {
            log::trace!("VSyncProvider::wait_for_vsync() took less time than expected");
            std::thread::sleep(self.interval);
            FrameRequestSource::LocalSchedule
        } else {
            FrameRequestSource::NativeCallback
        }
    }
}

fn get_dwm_interval() -> Result<Duration> {
    let mut timing_info = DWM_TIMING_INFO {
        cbSize: std::mem::size_of::<DWM_TIMING_INFO>() as u32,
        ..Default::default()
    };
    unsafe { DwmGetCompositionTimingInfo(HWND::default(), &mut timing_info) }?;
    let interval = retrieve_duration(timing_info.qpcRefreshPeriod, *QPC_TICKS_PER_SECOND);
    // Check for interval values that are impossibly low. A 29 microsecond
    // interval was seen (from a qpcRefreshPeriod of 60).
    if interval < VSYNC_INTERVAL_THRESHOLD {
        Ok(retrieve_duration(
            timing_info.rateRefresh.uiDenominator as u64,
            timing_info.rateRefresh.uiNumerator as u64,
        ))
    } else {
        Ok(interval)
    }
}

#[inline]
fn retrieve_duration(counts: u64, ticks_per_second: u64) -> Duration {
    // rateRefresh is a rational such as 120/1, not a QPC frequency.
    if ticks_per_second == 0 || counts == 0 || counts >= ticks_per_second {
        return DEFAULT_VSYNC_INTERVAL;
    }
    Duration::from_nanos((u128::from(counts) * 1_000_000_000 / u128::from(ticks_per_second)) as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refresh_hint_uses_hysteresis_and_releases_on_fallback() {
        let mut hint = RefreshHint::default();
        for _ in 0..11 {
            assert_eq!(hint.observe(Duration::from_millis(8), true), None);
        }
        assert_eq!(hint.observe(Duration::from_millis(8), true), Some(true));
        assert_eq!(hint.observe(Duration::from_millis(17), true), None);
        for _ in 0..10 {
            assert_eq!(hint.observe(Duration::from_millis(8), false), None);
        }
        assert_eq!(hint.observe(Duration::ZERO, true), Some(false));
        assert_eq!(hint.observe(Duration::from_millis(16), true), None);
    }

    #[test]
    fn rational_refresh_periods_and_invalid_clocks() {
        assert_eq!(retrieve_duration(1, 120), Duration::from_nanos(8_333_333));
        assert_eq!(retrieve_duration(1001, 60000), Duration::from_nanos(16_683_333));
        assert_eq!(retrieve_duration(0, 0), DEFAULT_VSYNC_INTERVAL);
        assert_eq!(retrieve_duration(1, 0), DEFAULT_VSYNC_INTERVAL);
    }

    #[test]
    fn successful_compositor_wait_reports_native_callback() {
        let provider = VSyncProvider {
            hint: Default::default(),
            interval: Duration::ZERO,
            f: Box::new(|| {
                std::thread::sleep(VSYNC_INTERVAL_THRESHOLD * 2);
                true
            }),
        };

        assert_eq!(
            provider.wait_for_vsync(),
            FrameRequestSource::NativeCallback
        );
    }

    #[test]
    fn failed_compositor_wait_reports_local_schedule_even_after_threshold() {
        let provider = VSyncProvider {
            hint: Default::default(),
            interval: Duration::ZERO,
            f: Box::new(|| {
                std::thread::sleep(VSYNC_INTERVAL_THRESHOLD * 2);
                false
            }),
        };

        assert_eq!(provider.wait_for_vsync(), FrameRequestSource::LocalSchedule);
    }
}
