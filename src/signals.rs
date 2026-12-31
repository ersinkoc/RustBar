//! Read-only device indications. No capture, audio input, pairing or discovery.
use crate::BarTick;
use std::ptr::{null, null_mut};
use windows_sys::{
    Win32::{Devices::Bluetooth::*, System::Registry::*},
    core::w,
};
pub(crate) struct Key(pub(crate) HKEY);
impl Drop for Key {
    fn drop(&mut self) {
        unsafe {
            RegCloseKey(self.0);
        }
    }
}
impl Key {
    pub(crate) fn open(parent: HKEY, name: *const u16) -> Option<Self> {
        let mut h = null_mut();
        (unsafe { RegOpenKeyExW(parent, name, 0, KEY_READ, &mut h) } == 0).then(|| Self(h))
    }
    pub(crate) fn value(&self, name: *const u16, kind: u32, limit: u32) -> Option<Vec<u8>> {
        let mut size = 0;
        unsafe {
            if RegGetValueW(
                self.0,
                null(),
                name,
                kind,
                null_mut(),
                null_mut(),
                &mut size,
            ) != 0
                || size == 0
                || size > limit
            {
                return None;
            }
            let mut buf = vec![0u8; size as usize];
            if RegGetValueW(
                self.0,
                null(),
                name,
                kind,
                null_mut(),
                buf.as_mut_ptr().cast(),
                &mut size,
            ) != 0
            {
                return None;
            }
            buf.truncate(size as usize);
            Some(buf)
        }
    }
}

fn uses(root: &Key, recurse: bool) -> bool {
    for i in 0..512 {
        let mut name = [0u16; 512];
        let mut len = 511;
        let result = unsafe {
            RegEnumKeyExW(
                root.0,
                i,
                name.as_mut_ptr(),
                &mut len,
                null(),
                null_mut(),
                null_mut(),
                null_mut(),
            )
        };
        if result == 259 {
            break;
        }
        if result != 0 {
            continue;
        }
        let Some(key) = Key::open(root.0, name.as_ptr()) else {
            continue;
        };
        if recurse && String::from_utf16_lossy(&name[..len as usize]) == "NonPackaged" {
            if uses(&key, false) {
                return true;
            }
            continue;
        }
        let time = |n| {
            key.value(n, RRF_RT_REG_QWORD, 8)
                .and_then(|v| Some(u64::from_le_bytes(v.try_into().ok()?)))
        };
        if let (Some(start), Some(end)) =
            (time(w!("LastUsedTimeStart")), time(w!("LastUsedTimeStop")))
            && start > 0
            && end == 0
        {
            return true;
        }
    }
    false
}
fn bluetooth() -> usize {
    let query = BLUETOOTH_DEVICE_SEARCH_PARAMS {
        dwSize: std::mem::size_of::<BLUETOOTH_DEVICE_SEARCH_PARAMS>() as u32,
        fReturnConnected: 1,
        ..Default::default()
    };
    let mut device = BLUETOOTH_DEVICE_INFO {
        dwSize: std::mem::size_of::<BLUETOOTH_DEVICE_INFO>() as u32,
        ..Default::default()
    };
    let mut count = 0;
    unsafe {
        let handle = BluetoothFindFirstDevice(&query, &mut device);
        if !handle.is_null() {
            for _ in 0..128 {
                count += usize::from(device.fConnected != 0);
                if BluetoothFindNextDevice(handle, &mut device) == 0 {
                    break;
                }
            }
            BluetoothFindDeviceClose(handle);
        }
    }
    count
}
fn low_energy() -> Option<usize> {
    use windows::Devices::{
        Bluetooth::{BluetoothConnectionStatus, BluetoothLEDevice},
        Enumeration::DeviceInformation,
    };
    // WinRT completion callbacks may outlive the enumeration future.
    thread_local! {static BLE_APARTMENT:Option<crate::integrations::Apartment>=crate::integrations::Apartment::enter().ok();}
    if !BLE_APARTMENT.with(Option::is_some) {
        return None;
    }
    let selector = BluetoothLEDevice::GetDeviceSelectorFromConnectionStatus(
        BluetoothConnectionStatus::Connected,
    )
    .ok()?;
    let items = DeviceInformation::FindAllAsyncAqsFilter(&selector)
        .ok()?
        .join()
        .ok()?;
    Some(items.Size().ok()? as usize)
}
#[derive(Default, Clone, Copy)]
pub struct Signals {
    pub mic: Option<bool>,
    pub camera: Option<bool>,
    pub connected: usize,
    pub ble: Option<usize>,

    pub sampled: bool,
}
impl Signals {
    fn read() -> Self {
        let status = |path| Key::open(HKEY_CURRENT_USER, path).map(|k| uses(&k, true));
        Self {
            mic: status(w!(
                r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\microphone"
            )),
            camera: status(w!(
                r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\webcam"
            )),
            connected: bluetooth(),
            ble: low_energy(),

            sampled: true,
        }
    }
    fn bluetooth_changed(self, previous: Self) -> bool {
        previous.sampled
            && self.sampled
            && (self.connected != previous.connected
                || matches!((self.ble,previous.ble),(Some(a),Some(b)) if a!=b))
    }
    pub fn privacy(&self) -> bool {
        self.mic == Some(true) || self.camera == Some(true)
    }
}
pub fn watch(cx: &mut gpui::Context<crate::Bar>) {
    #[cfg(feature = "visual-tests")]
    if std::env::args().any(|a| a == "--visual-test") {
        return;
    }
    cx.spawn(async move |this, cx| {
        let mut busy = false;
        loop {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(if busy {
                    500
                } else {
                    1500
                }))
                .await;
            let Ok(enabled) = this.read_with(cx, |bar, _| {
                bar.tools.island.page.is_some() || bar.prefs.island_popups
            }) else {
                break;
            };
            let next = if enabled {
                cx.background_executor()
                    .spawn(async { crate::surfaces::file_operations() })
                    .await
            } else if busy {
                Vec::new()
            } else {
                continue;
            };
            busy = !next.is_empty();
            if this
                .apply_tick(cx, |bar, cx| {
                    let empty = bar.tools.operations.rows.is_empty();
                    if bar.tools.operations.update(next) {
                        if empty && busy {
                            bar.flash_activity(crate::dynamics::Activity::Live)
                        }
                        cx.notify()
                    }
                })
                .await
                .is_err()
            {
                break;
            }
        }
    })
    .detach();
    cx.spawn(async move |this, cx| {
        loop {
            cx.background_executor()
                .timer(std::time::Duration::from_secs(3))
                .await;
            let Ok(enabled) = this.read_with(cx, |s, _| {
                s.tools.island.page.is_some() || s.prefs.island_popups
            }) else {
                break;
            };
            if !enabled {
                continue;
            }
            let current = cx
                .background_executor()
                .spawn(async { Signals::read() })
                .await;
            if this
                .update(cx, |s, cx| {
                    let prev = s.tools.signals;
                    s.tools.signals = current;
                    if current.bluetooth_changed(prev) {
                        s.note(format!(
                            "Bluetooth  ·  {} + {} LE  ·  {}",
                            current.connected,
                            current
                                .ble
                                .map_or_else(|| "—".to_string(), |n| n.to_string()),
                            s.tr("connected")
                        ));
                    }
                    cx.notify()
                })
                .is_err()
            {
                break;
            }
        }
    })
    .detach()
}
#[test]
fn privacy_indicators_follow_independent_inputs() {
    for mic in [None, Some(false), Some(true)] {
        for camera in [None, Some(false), Some(true)] {
            let state = Signals {
                sampled: true,
                mic,
                camera,
                ..Default::default()
            };
            assert_eq!(
                state.privacy(),
                [mic, camera].into_iter().flatten().any(|v| v)
            );
        }
    }
    let changes = [
        (false, false),
        (true, false),
        (true, true),
        (false, true),
        (false, false),
    ];
    assert_eq!(
        changes.map(|(mic, camera)| Signals {
            sampled: true,
            mic: Some(mic),
            camera: Some(camera),
            ..Default::default()
        }
        .privacy()),
        [false, true, true, true, false]
    );
}

#[test]
fn bluetooth_recovery_does_not_duplicate_transitions() {
    let mut previous = Signals::default();
    let mut notices = Vec::new();
    for (i, (connected, ble)) in [
        (1, Some(2)),
        (1, Some(2)),
        (1, None),
        (1, Some(2)),
        (0, Some(1)),
        (0, Some(1)),
        (1, Some(2)),
        (1, Some(2)),
    ]
    .into_iter()
    .enumerate()
    {
        let next = Signals {
            connected,
            ble,
            sampled: true,
            ..Default::default()
        };
        if next.bluetooth_changed(previous) {
            notices.push(i)
        }
        previous = next;
    }
    assert_eq!(notices, [4, 6]);
}

#[test]
fn connection_transitions() {
    let sample = |connected, ble| Signals {
        sampled: true,
        connected,
        ble,
        ..Default::default()
    };
    let idle = sample(0, Some(0));
    let headset = sample(1, Some(0));
    let mouse = sample(1, Some(1));
    assert!(!idle.bluetooth_changed(Signals::default()));
    assert!(!idle.bluetooth_changed(idle));
    assert!(headset.bluetooth_changed(idle));
    assert!(mouse.bluetooth_changed(headset));
    assert!(headset.bluetooth_changed(mouse));
    assert!(idle.bluetooth_changed(headset));
    assert!(!sample(0, None).bluetooth_changed(idle));
    assert!(!idle.bluetooth_changed(sample(0, None)));
}

#[test]
#[ignore = "Read-only Windows indicators"]
fn read_signals() {
    let status = Signals::read();
    for _ in 0..15 {
        std::thread::sleep(std::time::Duration::from_millis(150));
        assert!(low_energy().is_some());
    }
    eprintln!(
        "Classic count: {}, LE count: {:?}",
        status.connected, status.ble
    );
    assert!(status.sampled && status.ble.is_some())
}

#[test]
#[ignore = "Read-only Bluetooth connection sampling for 120 seconds"]
fn bluetooth_watch() {
    // Keep the worker apartment alive across the WinRT completion callbacks.
    let _worker = crate::integrations::Apartment::enter().unwrap();
    let mut prev = (bluetooth(), low_energy());
    assert!(prev.1.is_some());
    let mut transitions = 0;
    eprintln!("Bluetooth (classic, LE): {prev:?}");
    for i in 1..=120 {
        std::thread::sleep(std::time::Duration::from_secs(1));
        let current = (bluetooth(), low_energy());
        assert!(current.1.is_some());
        if current != prev {
            transitions += 1;
            eprintln!("After {i}s: {prev:?} -> {current:?}");
            prev = current
        }
    }
    eprintln!("Live transition count: {transitions}");
    assert!(transitions > 0, "No physical connection changes observed")
}

#[test]
#[ignore = "Run with packaging/test-copy.ps1"]
fn explorer_copy() {
    let mut samples = Vec::new();
    let start = std::time::Instant::now();
    while start.elapsed().as_secs() < 40 {
        let v = crate::surfaces::file_progress();
        if let Some(percent) = v {
            assert!(percent <= 100);
            if samples.last() != Some(&percent) {
                samples.push(percent)
            }
        } else if samples.len() > 1 {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    eprintln!("Explorer progress samples: {samples:?}");
    assert!(samples.windows(2).any(|p| p[1] > p[0]));
}
