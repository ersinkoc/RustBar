//! Windows-reported accessory charge. No connections, pairing, active scans or device writes.
use crate::Bar;
use gpui::Context;
use std::{
    collections::{BTreeMap, BTreeSet},
    time::{Duration, Instant},
};
use windows_sys::{
    Win32::{
        Devices::{DeviceAndDriverInstallation::*, Properties::*},
        Foundation::DEVPROPKEY,
    },
    core::GUID,
};

const BATTERY: DEVPROPKEY = DEVPROPKEY {
    fmtid: GUID::from_u128(0x104ea319_6ee2_4701_bd47_8ddbf425bbe5),
    pid: 2,
};
type Id = [u8; 16];

#[derive(Default)]
pub struct Device {
    pub name: String,
    pub kind: &'static str,
    pub level: Option<u8>,
}
fn kind(s: &str) -> &'static str {
    let s = s.to_ascii_lowercase();
    for (name, keys) in [
        ("Mouse", &["mouse", "pointer", "trackball"][..]),
        ("Keyboard", &["keyboard", "keychron"][..]),
        (
            "Controller",
            &["controller", "gamepad", "xbox", "dualsense", "joystick"][..],
        ),
        (
            "Headphones",
            &[
                "headset",
                "headphone",
                "airpods",
                "buds",
                "audio",
                "earphone",
                "hands-free",
                "a2dp",
            ][..],
        ),
    ] {
        if keys.iter().any(|k| s.contains(k)) {
            return name;
        }
    }
    "Accessory"
}
fn property(node: u32, key: &DEVPROPKEY, expected: u32) -> Option<Vec<u8>> {
    let mut value = [0u8; 1024];
    let mut len = value.len() as u32;
    let mut ty = 0;
    let result =
        unsafe { CM_Get_DevNode_PropertyW(node, key, &mut ty, value.as_mut_ptr(), &mut len, 0) };
    if result != CR_SUCCESS || ty != expected {
        return None;
    }
    Some(value.get(..len as usize)?.to_vec())
}
fn text(node: u32, key: &DEVPROPKEY) -> Option<String> {
    let data = property(node, key, DEVPROP_TYPE_STRING)?;
    let utf: Vec<_> = data
        .as_chunks::<2>()
        .0
        .iter()
        .map(|p| u16::from_le_bytes([p[0], p[1]]))
        .take_while(|v| *v != 0)
        .take(100)
        .collect();
    let s = String::from_utf16_lossy(&utf);
    (!s.trim().is_empty()).then_some(s)
}
fn scan() -> Option<BTreeMap<Id, Device>> {
    let mut len = 0;
    let flags = CM_GETIDLIST_FILTER_PRESENT;
    if unsafe { CM_Get_Device_ID_List_SizeW(&mut len, std::ptr::null(), flags) } != CR_SUCCESS
        || !(1..=4_000_000).contains(&len)
    {
        return None;
    }
    let mut buf = vec![0u16; len as usize];
    if unsafe { CM_Get_Device_ID_ListW(std::ptr::null(), buf.as_mut_ptr(), len, flags) }
        != CR_SUCCESS
    {
        return None;
    }
    let mut groups = BTreeMap::<Id, Device>::new();
    let mut bluetooth = BTreeSet::new();
    for id in buf
        .split_inclusive(|v| *v == 0)
        .filter(|v| v.len() > 1 && v.last() == Some(&0))
    {
        let path = String::from_utf16_lossy(id).to_ascii_uppercase();
        let wireless = [
            "BTHENUM\\",
            "BTHLE\\",
            "BTHLEDEVICE\\",
            "BTHHFENUM\\",
            "BTHA2DP\\",
        ]
        .iter()
        .any(|s| path.starts_with(s));
        if !wireless && !path.starts_with("HID\\") {
            continue;
        }
        let mut node = 0;
        if unsafe { CM_Locate_DevNodeW(&mut node, id.as_ptr(), CM_LOCATE_DEVNODE_NORMAL) }
            != CR_SUCCESS
        {
            continue;
        }
        let Some(key) = property(node, &DEVPKEY_Device_ContainerId, DEVPROP_TYPE_GUID)
            .and_then(|b| Id::try_from(b).ok())
        else {
            continue;
        };
        if key == [0; 16] || key == [255; 16] {
            continue;
        }
        if wireless {
            bluetooth.insert(key);
        }
        let group = groups.entry(key).or_default();
        let label = text(node, &DEVPKEY_Device_FriendlyName)
            .or_else(|| text(node, &DEVPKEY_Device_DeviceDesc))
            .unwrap_or_default();
        let class = text(node, &DEVPKEY_Device_Class).unwrap_or_default();
        let category = kind(&format!("{label} {class}"));
        if group.kind.is_empty()
            || group.kind == "Accessory"
            || category == "Keyboard"
            || category == "Mouse"
        {
            group.kind = category
        }
        if group.name.is_empty()
            || path.starts_with("BTHENUM\\DEV_")
            || path.starts_with("BTHLE\\DEV_")
        {
            group.name = label
        }
        if let Some(percent) = property(node, &BATTERY, DEVPROP_TYPE_BYTE)
            .and_then(|v| v.first().copied())
            .filter(|v| *v <= 100)
        {
            group.level = Some(group.level.map_or(percent, |old| old.min(percent)))
        }
    }
    groups.retain(|id, d| bluetooth.contains(id) && (!d.name.is_empty() || d.level.is_some()));
    Some(groups)
}
#[derive(Default)]
pub struct Inventory {
    pub rows: Vec<Device>,
    pub busy: bool,
    pub available: Option<bool>,
    next: Option<Instant>,
    low: BTreeSet<Id>,
}
impl Inventory {
    fn replace(&mut self, rows: BTreeMap<Id, Device>) -> usize {
        let mut warnings = 0;
        self.low.retain(|id| rows.contains_key(id));
        for (id, d) in &rows {
            if let Some(value) = d.level {
                if value > 25 {
                    self.low.remove(id);
                }
                if value <= 20 && self.low.insert(*id) {
                    warnings += 1
                }
            }
        }
        self.rows = rows.into_values().collect();
        self.rows.sort_by_key(|d| d.level.unwrap_or(101));
        warnings
    }
}
impl Bar {
    pub fn poll_accessories(&mut self, cx: &mut Context<Self>) {
        if cfg!(feature = "visual-tests") && std::env::args().any(|v| v == "--visual-test") {
            return;
        }
        let foreground = self.tools.island.wide && matches!(self.tools.island.pane, 2 | 5);
        if !foreground && !self.prefs.island_popups {
            return;
        }
        let state = &mut self.tools.nearby;
        if state.busy || state.next.is_some_and(|t| t > Instant::now()) {
            return;
        }
        state.busy = true;
        cx.spawn(async move |this, cx| {
            let result = cx.background_executor().spawn(async { scan() }).await;
            let _ = this.update(cx, |bar, cx| {
                let state = &mut bar.tools.nearby;
                state.busy = false;
                state.available = Some(result.is_some());
                state.next = Some(Instant::now() + Duration::from_secs(30));
                if let Some(rows) = result {
                    let n = state.replace(rows);
                    if n > 0 {
                        bar.note(format!("{} · {n}", bar.tr("Low Bluetooth battery")))
                    }
                } else {
                    state.rows.clear()
                }
                cx.notify()
            });
        })
        .detach();
    }
}
#[cfg(any(test, feature = "visual-tests"))]
pub fn sample() -> Inventory {
    let mut s = Inventory {
        available: Some(true),
        ..Default::default()
    };
    for (name, kind, level) in [
        ("Studio One", "Headphones", Some(84)),
        ("Arc Mini", "Keyboard", Some(62)),
        ("Flow Pro", "Mouse", Some(16)),
        ("Orbit Pad", "Controller", None),
    ] {
        s.rows.push(Device {
            name: name.into(),
            kind,
            level,
        })
    }
    s
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn thresholds_and_unknown() {
        let mut i = Inventory::default();
        for (level, n) in [
            (Some(40), 0),
            (Some(20), 1),
            (Some(18), 0),
            (None, 0),
            (Some(22), 0),
            (Some(15), 0),
            (Some(28), 0),
            (Some(5), 1),
        ] {
            assert_eq!(
                i.replace(BTreeMap::from([(
                    [2; 16],
                    Device {
                        level,
                        ..Default::default()
                    }
                )])),
                n
            );
        }
        for d in sample().rows {
            assert_eq!(kind(d.kind), d.kind)
        }
    }
    #[test]
    #[ignore = "Read Windows device metadata without discovery"]
    fn windows_battery_properties() {
        let rows = scan().expect("Windows PnP inventory");
        assert!(rows.values().all(|d| d.level.is_none_or(|n| n <= 100)));
        println!(
            "Bluetooth containers {}, charge reported {}",
            rows.len(),
            rows.values().filter(|d| d.level.is_some()).count()
        )
    }
}
