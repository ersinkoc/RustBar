use crate::integrations::Apartment;
use gpui::Context;
use windows::{
    Networking::Connectivity::{NetworkConnectivityLevel, NetworkInformation},
    Win32::{
        Media::Audio::{Endpoints::IAudioEndpointVolume, *},
        System::{Com::*, Power::*},
    },
    core::Result,
};

#[derive(Default, PartialEq, Eq)]
pub struct Status {
    pub audio: Option<(u8, bool)>,
    pub network: Option<&'static str>,
    pub power: Option<&'static str>,
    pub battery: Option<u8>,
    pub charging: bool,
    pub absent: bool,
    pub saver: bool,
    pub remaining: Option<u32>,
}
#[derive(Clone, Copy)]
pub enum Change {
    Read,
    Mute,
    Adjust(f32),
}

fn mixer(change: Change) -> Result<(u8, bool)> {
    unsafe {
        let devices: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_INPROC_SERVER)?;
        let device = devices.GetDefaultAudioEndpoint(eRender, eMultimedia)?;
        let volume: IAudioEndpointVolume = device.Activate(CLSCTX_ALL, None)?;
        match change {
            Change::Mute => volume.SetMute(!volume.GetMute()?.as_bool(), std::ptr::null())?,
            Change::Adjust(step) => volume.SetMasterVolumeLevelScalar(
                (volume.GetMasterVolumeLevelScalar()? + step).clamp(0., 1.),
                std::ptr::null(),
            )?,
            Change::Read => {}
        }
        Ok((
            (100. * volume.GetMasterVolumeLevelScalar()?).round() as u8,
            volume.GetMute()?.as_bool(),
        ))
    }
}

impl Status {
    pub fn refresh_power(&mut self) {
        let mut power = SYSTEM_POWER_STATUS::default();
        if unsafe { GetSystemPowerStatus(&mut power) }.is_ok() {
            self.apply_power(power)
        }
    }
    fn apply_power(&mut self, power: SYSTEM_POWER_STATUS) {
        let flags = power.BatteryFlag;
        self.absent = flags != 255 && flags & 128 != 0;
        self.power = match power.ACLineStatus {
            1 => Some("Plugged in"),
            0 => Some("On battery"),
            _ => None,
        };
        self.battery =
            (!self.absent && power.BatteryLifePercent <= 100).then_some(power.BatteryLifePercent);
        self.charging = !self.absent && flags != 255 && flags & 8 != 0 && power.ACLineStatus != 0;
        self.saver = power.SystemStatusFlag == 1;
        self.remaining =
            (!self.absent && power.ACLineStatus == 0 && power.BatteryLifeTime != u32::MAX)
                .then_some(power.BatteryLifeTime);
    }
    pub fn power_label(&self) -> &'static str {
        if self.absent {
            "No battery"
        } else if self.charging {
            "Charging"
        } else if self.battery == Some(100) && self.power == Some("Plugged in") {
            "Fully charged"
        } else {
            self.power.unwrap_or("Unavailable")
        }
    }
}

fn read(change: Change, audio: bool) -> Status {
    let mut status = Status::default();
    let mut power = SYSTEM_POWER_STATUS::default();
    if unsafe { GetSystemPowerStatus(&mut power) }.is_ok() {
        status.apply_power(power);
    }
    let Ok(_apt) = Apartment::enter() else {
        return status;
    };
    if audio {
        status.audio = mixer(change).ok();
    }
    status.network = Some(
        match NetworkInformation::GetInternetConnectionProfile()
            .and_then(|profile| profile.GetNetworkConnectivityLevel())
        {
            Ok(level) if level == NetworkConnectivityLevel::InternetAccess => "Online",
            Ok(level) if level == NetworkConnectivityLevel::LocalAccess => "Local only",
            Ok(level) if level == NetworkConnectivityLevel::ConstrainedInternetAccess => "Limited",
            _ => "Offline",
        },
    );
    status
}
impl crate::Bar {
    pub fn controls(&mut self, change: Change, cx: &mut Context<Self>) {
        let audio = self.levels.is_some();
        if !audio && !matches!(change, Change::Read) {
            self.note(self.tr("Audio disabled for this session").into());
            cx.notify();
            return;
        }
        if self.tools.polling {
            if !matches!(change, Change::Read) && self.tools.audio_queue.len() < 24 {
                self.tools.audio_queue.push_back(change)
            }
            return;
        }
        self.tools.polling = true;
        cx.spawn(async move |this, cx| {
            let status = cx
                .background_executor()
                .spawn(async move { read(change, audio) })
                .await;
            let _ = this.update(cx, |s, cx| {
                s.tools.polling = false;
                if !matches!(change, Change::Read) && status.audio.is_none() {
                    s.note(s.tr("Audio unavailable").into())
                }
                let old=&s.tools.controls;
                let repaint=old!=&status || !matches!(change,Change::Read);
                let changed=old.power.is_some() && status.power.is_some() &&
                    (old.power!=status.power || old.charging!=status.charging ||
                     matches!((old.battery,status.battery),(Some(a),Some(b)) if (a>20 && b<=20) || (a>10 && b<=10)));
                s.tools.controls = status;
                if changed {s.flash_activity(crate::dynamics::Activity::Power)}
                if let Some(next) = s.tools.audio_queue.pop_front() {
                    s.controls(next, cx)
                }
                if repaint{cx.notify()}
            });
        })
        .detach()
    }
}
#[test]
fn disabled_audio_never_reads_the_mixer() {
    let view = read(Change::Read, false);
    assert!(view.audio.is_none());
    assert!(view.battery.is_none_or(|v| v <= 100));
}

#[test]
#[ignore = "Reads the Windows playback endpoint"]
fn status_is_read_only() {
    let view = read(Change::Read, true);
    if let Some((volume, _)) = view.audio {
        assert!(volume <= 100)
    }
    assert!(view.battery.is_none_or(|v| v <= 100));
}

#[test]
fn battery_states_are_distinct() {
    let mut s = Status::default();
    for (flags, pct, ac, expected) in [
        (8, 73, 1, "Charging"),
        (1, 100, 1, "Fully charged"),
        (128, 255, 1, "No battery"),
        (255, 255, 255, "Unavailable"),
        (0, 40, 1, "Plugged in"),
        (2, 12, 0, "On battery"),
    ] {
        s.apply_power(SYSTEM_POWER_STATUS {
            BatteryFlag: flags,
            BatteryLifePercent: pct,
            ACLineStatus: ac,
            BatteryLifeTime: 3600,
            ..Default::default()
        });
        assert_eq!(s.power_label(), expected);
        assert_eq!(s.remaining.is_some(), ac == 0);
        assert_eq!(s.battery.is_some(), pct <= 100);
    }
}
#[test]
#[ignore = "Read Windows battery status without touching audio devices"]
fn native_power_snapshot() {
    let status = read(Change::Read, false);
    eprintln!(
        "Windows power: {}, battery={:?}, charging={}",
        status.power_label(),
        status.battery,
        status.charging
    );
    assert!(!status.charging || !status.absent);
}
