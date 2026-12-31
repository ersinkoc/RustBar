//! User-initiated device controls. Read metadata only while the panel is visible.
use crate::{Bar, integrations::Apartment};
use gpui::Context;
use std::time::{Duration, Instant};
use windows::{
    Devices::Radios::{Radio, RadioAccessStatus, RadioKind, RadioState},
    Win32::{
        Devices::Display::*,
        Foundation::*,
        Graphics::Gdi::{MONITOR_DEFAULTTONEAREST, MonitorFromWindow},
        Media::Audio::{Endpoints::IAudioEndpointVolume, *},
        System::{
            Com::{StructuredStorage::*, *},
            LibraryLoader::*,
            Power::*,
            Registry::*,
        },
        UI::WindowsAndMessaging::*,
    },
    core::{GUID, s, w},
};

#[derive(Default)]
pub struct Panel {
    pub open: bool,
    pub mixer: bool,
    pub outputs: Vec<Output>,
    pub mixing: bool,
    pub busy: bool,
    pub status: Snapshot,
    pub sample: bool,
    pub pending: Option<(Action, Instant)>,
    pub next: Option<Instant>,
    pub queue: Option<Action>,
    pub access: bool,
}

#[derive(Default)]
pub struct Snapshot {
    pub wifi: Option<bool>,
    pub bluetooth: Option<bool>,
    pub dark: Option<bool>,
    pub mic_muted: Option<bool>,
    pub output: Option<String>,
    pub light: Option<u8>,
    pub mode: Option<usize>,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Read,
    Wifi(bool),
    Bluetooth(bool),
    Dark(bool),
    Mic(bool),
    Light(i8),
    Power(usize),
}
impl Action {
    pub fn disconnects(self) -> bool {
        matches!(self, Self::Wifi(false) | Self::Bluetooth(false))
    }
    fn radio(self) -> bool {
        matches!(self, Self::Wifi(_) | Self::Bluetooth(_))
    }
    fn matches(self, s: &Snapshot) -> bool {
        match self {
            Self::Read => true,
            Self::Wifi(v) => s.wifi == Some(v),
            Self::Bluetooth(v) => s.bluetooth == Some(v),
            Self::Dark(v) => s.dark == Some(v),
            Self::Mic(v) => s.mic_muted == Some(v),
            Self::Power(i) => s.mode == Some(i),
            Self::Light(_) => s.light.is_some(),
        }
    }
}

fn radios(action: Action, state: &mut Snapshot) {
    let Ok(items) = Radio::GetRadiosAsync().and_then(|op| op.join()) else {
        return;
    };
    for (kind, out, desired) in [
        (
            RadioKind::WiFi,
            &mut state.wifi,
            if let Action::Wifi(v) = action {
                Some(v)
            } else {
                None
            },
        ),
        (
            RadioKind::Bluetooth,
            &mut state.bluetooth,
            if let Action::Bluetooth(v) = action {
                Some(v)
            } else {
                None
            },
        ),
    ] {
        let mut candidates = (&items).into_iter().filter(|r| r.Kind().ok() == Some(kind));
        let Some(device) = candidates.next() else {
            continue;
        };
        if candidates.next().is_some() {
            continue;
        }
        let read = || match device.State().ok()? {
            RadioState::On => Some(true),
            RadioState::Off => Some(false),
            _ => None,
        };
        *out = read();
        if let (Some(v), Some(old)) = (desired, *out)
            && v != old
        {
            let target = if v { RadioState::On } else { RadioState::Off };
            if device.SetStateAsync(target).and_then(|o| o.join()).ok()
                == Some(RadioAccessStatus::Allowed)
            {
                for _ in 0..10 {
                    std::thread::sleep(Duration::from_millis(100));
                    *out = read();
                    if *out == Some(v) {
                        break;
                    }
                }
            }
        }
    }
}

fn theme(action: Action) -> Option<bool> {
    unsafe {
        let path = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");
        let key = w!("AppsUseLightTheme");
        let read = || {
            let mut value = 0u32;
            RegGetValueW(
                HKEY_CURRENT_USER,
                path,
                key,
                RRF_RT_REG_DWORD,
                None,
                Some(std::ptr::from_mut(&mut value).cast()),
                Some(&mut 4u32),
            )
            .ok()
            .ok()?;
            Some(value == 0)
        };
        let old = read()?;
        if let Action::Dark(enabled) = action
            && old != enabled
        {
            let value = u32::from(!enabled);
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                path,
                key,
                REG_DWORD.0,
                Some(std::ptr::from_ref(&value).cast()),
                4,
            )
            .ok()
            .ok()?;
            let _ = SendMessageTimeoutW(
                HWND_BROADCAST,
                WM_SETTINGCHANGE,
                WPARAM(0),
                LPARAM(w!("ImmersiveColorSet").as_ptr() as isize),
                SMTO_ABORTIFHUNG,
                100,
                None,
            );
            return read();
        }
        Some(old)
    }
}

const MODES: [GUID; 3] = [
    GUID::from_u128(0x961cc777_2547_4f9d_8174_7d86181b8a7a),
    GUID::from_u128(0),
    GUID::from_u128(0xded574b5_45a0_4f42_8737_46345c09c238),
];
fn power(action: Action) -> Option<usize> {
    unsafe {
        let mut supply = SYSTEM_POWER_STATUS::default();
        GetSystemPowerStatus(&mut supply).ok()?;
        let (get, set) = match supply.ACLineStatus {
            1 => (
                s!("PowerGetUserConfiguredACPowerMode"),
                s!("PowerSetUserConfiguredACPowerMode"),
            ),
            0 => (
                s!("PowerGetUserConfiguredDCPowerMode"),
                s!("PowerSetUserConfiguredDCPowerMode"),
            ),
            _ => return None,
        };
        // Resolve newer power-mode APIs at runtime so older Windows builds still start.
        let module = LoadLibraryExW(w!("powrprof.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
        let result = (|| {
            let read: unsafe extern "system" fn(*mut GUID) -> u32 =
                std::mem::transmute(GetProcAddress(module, get)?);
            let mut mode = GUID::default();
            if read(&mut mode) != 0 {
                return None;
            }
            if let Action::Power(i) = action {
                let write: unsafe extern "system" fn(*const GUID) -> u32 =
                    std::mem::transmute(GetProcAddress(module, set)?);
                if write(MODES.get(i)?) != 0 || read(&mut mode) != 0 {
                    return None;
                }
            }
            MODES.iter().position(|v| *v == mode)
        })();
        let _ = FreeLibrary(module);
        result
    }
}

fn scale(lo: u32, current: u32, hi: u32) -> Option<u8> {
    if hi <= lo || !(lo..=hi).contains(&current) {
        return None;
    }
    Some(((current - lo) as f64 * 100. / (hi - lo) as f64).round() as u8)
}
fn brightness(id: isize, action: Action) -> Option<u8> {
    unsafe {
        let monitor = MonitorFromWindow(HWND(id as _), MONITOR_DEFAULTTONEAREST);
        let mut count = 0;
        GetNumberOfPhysicalMonitorsFromHMONITOR(monitor, &mut count).ok()?;
        if count != 1 {
            return None;
        }
        let mut devices = [PHYSICAL_MONITOR::default()];
        GetPhysicalMonitorsFromHMONITOR(monitor, &mut devices).ok()?;
        let h = devices[0].hPhysicalMonitor;
        let result = (|| {
            let (mut min, mut current, mut max) = (0, 0, 0);
            if GetMonitorBrightness(h, &mut min, &mut current, &mut max) == 0 {
                return None;
            }
            let p = scale(min, current, max)?;
            if let Action::Light(step) = action {
                let next = (i16::from(p) + i16::from(step)).clamp(0, 100);
                let target = min + ((max - min) as f64 * f64::from(next) / 100.).round() as u32;
                if SetMonitorBrightness(h, target) == 0
                    || GetMonitorBrightness(h, &mut min, &mut current, &mut max) == 0
                {
                    return None;
                }
                return scale(min, current, max);
            }
            Some(p)
        })();
        let _ = DestroyPhysicalMonitors(&devices);
        result
    }
}

#[derive(Clone)]
pub struct Output {
    pub id: String,
    pub title: String,
    pub level: u8,
    pub muted: bool,
    pub default: bool,
}
fn device_id(d: &IMMDevice) -> Option<String> {
    unsafe {
        let id = d.GetId().ok()?;
        let text = id.to_string().ok();
        CoTaskMemFree(Some(id.0.cast()));
        text
    }
}
fn endpoint(
    d: &IMMDevice,
    default: Option<&str>,
    request: Option<&(String, i8)>,
) -> Option<Output> {
    unsafe {
        let id = device_id(d)?;
        let key = PROPERTYKEY {
            fmtid: GUID::from_u128(0xa45c254e_df1c_4efd_8020_67d146a850e0),
            pid: 14,
        };
        let mut value = d
            .OpenPropertyStore(STGM_READ)
            .and_then(|p| p.GetValue(&key))
            .ok()?;
        let name = PropVariantToStringAlloc(&value);
        let _ = PropVariantClear(&mut value);
        let name = name.ok()?;
        let title = name.to_string().ok();
        CoTaskMemFree(Some(name.0.cast()));
        let volume: IAudioEndpointVolume = d.Activate(CLSCTX_ALL, None).ok()?;
        if let Some((target, step)) = request
            && *target == id
        {
            if *step == 0 {
                volume
                    .SetMute(!volume.GetMute().ok()?.as_bool(), std::ptr::null())
                    .ok()?
            } else {
                volume
                    .SetMasterVolumeLevelScalar(
                        (volume.GetMasterVolumeLevelScalar().ok()? + f32::from(*step) / 100.)
                            .clamp(0., 1.),
                        std::ptr::null(),
                    )
                    .ok()?
            }
        }
        let level = (volume.GetMasterVolumeLevelScalar().ok()? * 100.).round() as u8;
        let muted = volume.GetMute().ok()?.as_bool();
        Some(Output {
            default: Some(id.as_str()) == default,
            id,
            title: title?,
            level,
            muted,
        })
    }
}
fn outputs(request: Option<(String, i8)>) -> Vec<Output> {
    let Ok(_apt) = Apartment::enter() else {
        return vec![];
    };
    unsafe {
        let Ok(devices): windows::core::Result<IMMDeviceEnumerator> =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_INPROC_SERVER)
        else {
            return vec![];
        };
        let default = devices
            .GetDefaultAudioEndpoint(eRender, eMultimedia)
            .ok()
            .and_then(|d| device_id(&d));
        let Ok(items) = devices.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE) else {
            return vec![];
        };
        let mut rows: Vec<_> = (0..items.GetCount().unwrap_or_default())
            .filter_map(|i| endpoint(&items.Item(i).ok()?, default.as_deref(), request.as_ref()))
            .collect();
        rows.sort_by_key(|r| !r.default);
        rows
    }
}
impl Bar {
    pub fn read_outputs(&mut self, request: Option<(String, i8)>, cx: &mut Context<Self>) {
        let p = &mut self.tools.quick;
        if p.mixing || self.levels.is_none() || p.sample || !p.mixer {
            return;
        }
        p.mixing = true;
        cx.spawn(async move |this, cx| {
            let target = request.as_ref().map(|(id, _)| id.clone());
            let rows = cx
                .background_executor()
                .spawn(async move { outputs(request) })
                .await;
            let _ = this.update(cx, |bar, cx| {
                let panel = &mut bar.tools.quick;
                panel.mixing = false;
                if !panel.mixer {
                    return;
                }
                let missing = target.is_some_and(|id| !rows.iter().any(|r| r.id == id));
                panel.outputs = rows;
                if missing {
                    bar.note(bar.tr("Audio unavailable").into())
                }
                bar.controls(crate::controls::Change::Read, cx);
                cx.notify()
            });
        })
        .detach()
    }
}

fn sound(action: Action, s: &mut Snapshot) {
    unsafe {
        let Ok(devices): windows::core::Result<IMMDeviceEnumerator> =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_INPROC_SERVER)
        else {
            return;
        };
        if let Ok(device) = devices.GetDefaultAudioEndpoint(eCapture, eCommunications)
            && let Ok(volume) = device.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None)
        {
            if let Action::Mic(muted) = action {
                let _ = volume.SetMute(muted, std::ptr::null());
            }
            s.mic_muted = volume.GetMute().ok().map(|b| b.as_bool());
        }
        let key = PROPERTYKEY {
            fmtid: GUID::from_u128(0xa45c254e_df1c_4efd_8020_67d146a850e0),
            pid: 14,
        };
        if let Ok(mut value) = devices
            .GetDefaultAudioEndpoint(eRender, eMultimedia)
            .and_then(|d| d.OpenPropertyStore(STGM_READ))
            .and_then(|p| p.GetValue(&key))
        {
            if let Ok(name) = PropVariantToStringAlloc(&value) {
                s.output = name.to_string().ok();
                CoTaskMemFree(Some(name.0.cast()));
            }
            let _ = PropVariantClear(&mut value);
        }
    }
}

fn probe(id: isize, action: Action, audio: bool) -> Snapshot {
    let mut state = Snapshot {
        dark: theme(action),
        mode: power(action),
        ..Default::default()
    };
    if let Ok(_apt) = Apartment::enter() {
        if audio {
            sound(action, &mut state)
        }
        radios(action, &mut state);
    }
    state.light = brightness(id, action);
    state
}

impl Panel {
    fn confirm(&mut self, action: Action, now: Instant) -> bool {
        if !action.disconnects() || self.pending.is_some_and(|(a, t)| a == action && t > now) {
            self.pending = None;
            true
        } else {
            self.pending = Some((action, now + Duration::from_secs(5)));
            false
        }
    }
}

impl Bar {
    pub fn open_quick(&mut self, cx: &mut Context<Self>) {
        self.open_tab(12);
        self.tools.quick.open = true;
        self.tools.quick.next = None;
        self.quick_action(Action::Read, cx);
        cx.notify()
    }
    pub fn quick_action(&mut self, action: Action, cx: &mut Context<Self>) {
        let panel = &mut self.tools.quick;
        if !self.expanded || self.tab != 12 || !panel.open || panel.sample {
            return;
        }
        let now = Instant::now();
        if action == Action::Read && panel.next.is_some_and(|t| t > now) {
            return;
        }
        if panel.busy {
            if action != Action::Read && !action.disconnects() {
                panel.queue = Some(action)
            }
            return;
        }
        if action != Action::Read && !panel.confirm(action, now) {
            cx.notify();
            return;
        }
        let access = if action.radio() && !panel.access {
            Some(Radio::RequestAccessAsync())
        } else {
            None
        };
        panel.busy = true;
        let id = self.id;
        let audio = self.levels.is_some();
        cx.notify();
        cx.spawn(async move |this, cx| {
            let (result, allowed) = cx
                .background_executor()
                .spawn(async move {
                    let allowed = access.is_none_or(|op| {
                        op.and_then(|o| o.join()).ok() == Some(RadioAccessStatus::Allowed)
                    });
                    (
                        probe(id, if allowed { action } else { Action::Read }, audio),
                        allowed,
                    )
                })
                .await;
            let _ = this.update(cx, |bar, cx| {
                let panel = &mut bar.tools.quick;
                panel.busy = false;
                if action.radio() {
                    panel.access = allowed
                }
                if !panel.open || !bar.expanded || bar.tab != 12 {
                    return;
                }
                let ok = allowed && action.matches(&result);
                panel.status = result;
                panel.next = Some(Instant::now() + Duration::from_secs(5));
                let next = panel.queue.take();
                if !ok {
                    bar.note(bar.tr("Control unavailable").into())
                }
                if let Some(action) = next {
                    bar.quick_action(action, cx)
                }
                cx.notify()
            });
        })
        .detach();
    }
}

#[cfg(feature = "visual-tests")]
pub fn sample() -> Panel {
    Panel {
        open: true,
        sample: true,
        status: Snapshot {
            wifi: Some(true),
            bluetooth: Some(true),
            dark: Some(true),
            mic_muted: Some(true),
            mode: Some(1),
            light: Some(78),
            output: Some("Studio Headphones".into()),
        },
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn monitor_bounds_and_radio_confirmation() {
        assert_eq!(scale(10, 55, 100), Some(50));
        assert_eq!(scale(0, 0, 0), None);
        assert_eq!(scale(10, 8, 90), None);
        assert_eq!(scale(0, u32::MAX, u32::MAX), Some(100));
        let mut p = Panel::default();
        let t = Instant::now();
        let wifi = Action::Wifi(false);
        assert!(!p.confirm(wifi, t));
        assert!(!p.confirm(wifi, t + Duration::from_secs(6)));
        assert!(!p.confirm(Action::Bluetooth(false), t));
        assert!(!p.confirm(wifi, t));
        assert!(p.confirm(wifi, t));
        assert!(p.confirm(Action::Bluetooth(true), t));
        assert!(!wifi.matches(&Snapshot::default()));
    }
    #[test]
    #[ignore = "Read-only Windows desktop probe"]
    fn read_devices() {
        let items = outputs(None);
        println!(
            "Active audio outputs: {} Default: {}",
            items.len(),
            items.iter().filter(|v| v.default).count()
        );
        let hwnd = unsafe { GetDesktopWindow() };
        let s = probe(hwnd.0 as isize, Action::Read, true);
        println!(
            "Availability: Wi-Fi {} Bluetooth {} dark {} microphone {} output {} brightness {} power {}",
            s.wifi.is_some(),
            s.bluetooth.is_some(),
            s.dark.is_some(),
            s.mic_muted.is_some(),
            s.output.is_some(),
            s.light.is_some(),
            s.mode.is_some()
        );
    }
}
