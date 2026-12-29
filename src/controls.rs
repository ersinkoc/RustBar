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

#[derive(Default)]
pub struct Status {
    pub audio: Option<(u8, bool)>,
    pub network: Option<&'static str>,
    pub power: Option<&'static str>,
    pub battery: Option<u8>,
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

fn read(change: Change) -> Status {
    let mut status = Status::default();
    let mut power = SYSTEM_POWER_STATUS::default();
    if unsafe { GetSystemPowerStatus(&mut power) }.is_ok() {
        status.power = match power.ACLineStatus {
            1 => Some("Plugged in"),
            0 => Some("On battery"),
            _ => None,
        };
        if power.BatteryFlag & 128 == 0 && power.BatteryLifePercent <= 100 {
            status.battery = Some(power.BatteryLifePercent)
        }
    }
    let Ok(_apt) = Apartment::enter() else {
        return status;
    };
    status.audio = mixer(change).ok();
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
                .spawn(async move { read(change) })
                .await;
            let _ = this.update(cx, |s, cx| {
                s.tools.polling = false;
                if !matches!(change, Change::Read) && status.audio.is_none() {
                    s.note(s.tr("Audio unavailable").into())
                }
                s.tools.controls = status;
                if let Some(next) = s.tools.audio_queue.pop_front() {
                    s.controls(next, cx)
                }
                cx.notify()
            });
        })
        .detach()
    }
}
#[test]
fn status_is_read_only() {
    let view = read(Change::Read);
    if let Some((volume, _)) = view.audio {
        assert!(volume <= 100)
    }
    assert!(view.battery.is_none_or(|v| v <= 100));
}
