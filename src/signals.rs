//! Read-only device indications. No capture, audio input, pairing or discovery.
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
#[derive(Default, Clone, Copy)]
pub struct Signals {
    pub mic: Option<bool>,
    pub camera: Option<bool>,
    pub connected: usize,
    pub copy: Option<u32>,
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
            copy: crate::surfaces::file_progress(),
            sampled: true,
        }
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
                    if prev.sampled && current.connected != prev.connected {
                        s.note(format!(
                            "Bluetooth  ·  {} {}",
                            current.connected,
                            s.tr("connected")
                        ));
                    }
                    if prev.sampled && prev.copy.is_none() && current.copy.is_some() {
                        s.flash_activity(crate::dynamics::Activity::Live)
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
#[ignore = "Read-only Windows indicators"]
fn read_signals() {
    assert!(Signals::read().sampled)
}
