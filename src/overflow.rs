//! Read-only snapshots of unpromoted icons. Never execute a registry path.
use crate::surfaces::{Identity, Item};
use std::{
    collections::{HashMap, HashSet},
    ptr::{null, null_mut},
};
use windows_sys::{
    Win32::System::{ProcessStatus::K32EnumProcesses, Registry::*},
    core::w,
};

use crate::signals::Key;
impl Key {
    fn string(&self, name: *const u16) -> Option<String> {
        let buf = self.value(name, RRF_RT_REG_SZ, 65536)?;
        let words = buf
            .as_chunks::<2>()
            .0
            .iter()
            .map(|p| u16::from_le_bytes([p[0], p[1]]))
            .take_while(|v| *v != 0)
            .collect::<Vec<_>>();
        String::from_utf16(&words).ok()
    }
}
const ICON_SETTINGS: *const u16 = w!("Control Panel\\NotifyIconSettings");

struct Signal(windows_sys::Win32::Foundation::HANDLE);
impl Drop for Signal {
    fn drop(&mut self) {
        unsafe {
            windows_sys::Win32::Foundation::CloseHandle(self.0);
        }
    }
}

/// Read-only metadata invalidation. The key must close before the event.
pub struct Watch {
    key: Key,
    signal: Signal,
}
impl Watch {
    pub fn open() -> Option<Self> {
        let key = Key::open(HKEY_CURRENT_USER, ICON_SETTINGS)?;
        let raw =
            unsafe { windows_sys::Win32::System::Threading::CreateEventW(null(), 0, 0, null()) };
        if raw.is_null() {
            return None;
        }
        let watch = Self {
            key,
            signal: Signal(raw),
        };
        watch.arm().then_some(watch)
    }
    fn arm(&self) -> bool {
        unsafe {
            RegNotifyChangeKeyValue(
                self.key.0,
                1,
                REG_NOTIFY_CHANGE_NAME | REG_NOTIFY_CHANGE_LAST_SET | REG_NOTIFY_THREAD_AGNOSTIC,
                self.signal.0,
                1,
            ) == 0
        }
    }
    pub fn changed(&self) -> Option<bool> {
        use windows_sys::Win32::{
            Foundation::{WAIT_OBJECT_0, WAIT_TIMEOUT},
            System::Threading::WaitForSingleObject,
        };
        match unsafe { WaitForSingleObject(self.signal.0, 0) } {
            WAIT_TIMEOUT => Some(false),
            WAIT_OBJECT_0 => self.arm().then_some(true),
            _ => None,
        }
    }
}

fn expand(path: &str) -> Option<String> {
    let (base, tail) = path.split_once('\\')?;
    let dir = match base.to_ascii_uppercase().as_str() {
        "{6D809377-6AF0-444B-8957-A3773F02200E}" => std::env::var("ProgramW6432").ok()?,
        "{7C5A40EF-A0FB-4BFC-874A-C0F2E0B9FA8E}" => std::env::var("ProgramFiles(x86)").ok()?,
        "{F38BF404-1D43-42F2-9305-67DE0B28FC23}" => std::env::var("SystemRoot").ok()?,
        "{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}" => {
            format!("{}\\System32", std::env::var("SystemRoot").ok()?)
        }
        _ if base.len() == 2 && base.ends_with(':') => base.to_owned(),
        _ => return None,
    };
    Some(format!("{dir}\\{tail}").to_lowercase())
}

/// Keep only scalar identifiers across worker threads. A recycled HWND must
/// still belong to the same process before it can count as live.
#[derive(Clone, Copy)]
pub struct LiveKey {
    window: isize,
    pid: u32,
    uid: u32,
    guid: windows::core::GUID,
}
impl LiveKey {
    #[cfg(test)]
    pub fn matches_guid(&self, guid: windows::core::GUID) -> bool {
        self.guid == guid
    }
    pub fn from_id(id: &NOTIFYICONIDENTIFIER) -> Self {
        let mut pid = 0;
        if !id.hWnd.0.is_null() {
            unsafe { GetWindowThreadProcessId(id.hWnd, Some(&mut pid)) };
        }
        Self {
            window: id.hWnd.0 as isize,
            pid,
            uid: id.uID,
            guid: id.guidItem,
        }
    }
    pub fn present(&self) -> bool {
        let id = NOTIFYICONIDENTIFIER {
            cbSize: size_of::<NOTIFYICONIDENTIFIER>() as u32,
            hWnd: HWND(self.window as _),
            uID: self.uid,
            guidItem: self.guid,
        };
        if self.window != 0 && (self.pid == 0 || Self::from_id(&id).pid != self.pid) {
            return false;
        }
        unsafe { Shell_NotifyIconGetRect(&id).is_ok() }
    }
}

pub fn scan(live: bool) -> (Vec<Item>, Vec<LiveKey>) {
    let mut list = vec![];
    let mut probes = Vec::new();
    let Some(root) = Key::open(HKEY_CURRENT_USER, ICON_SETTINGS) else {
        return (list, probes);
    };
    let running = WindowIndex::read(live);
    let mut seen = HashSet::new();
    let mut verified = HashSet::new();
    let mut paths = HashSet::new();
    for index in 0..4096 {
        let mut name = [0u16; 96];
        let mut len = 95;
        let result = unsafe {
            RegEnumKeyExW(
                root.0,
                index,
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
        let Some(k) = Key::open(root.0, name.as_ptr()) else {
            continue;
        };
        if k.value(w!("IsPromoted"), RRF_RT_REG_DWORD, 4)
            .is_some_and(|v| v != [0, 0, 0, 0])
        {
            continue;
        }
        let Some(path) = k.string(w!("ExecutablePath")).and_then(|p| expand(&p)) else {
            continue;
        };
        let Some(windows) = running.by_path.get(&path) else {
            continue;
        };
        let identities = if live {
            identifiers(&k, windows)
        } else {
            Vec::new()
        };
        let confirmed = identities.len() == 1;
        if confirmed {
            let id = &identities[0];
            if !verified.insert((id.hWnd.0 as isize, id.uID, id.guidItem.to_u128())) {
                continue;
            }
        } else if seen.contains(&path) {
            continue;
        }

        let picture = k
            .value(w!("IconSnapshot"), RRF_RT_REG_BINARY, 262144)
            .filter(|icon| {
                icon.starts_with(b"\x89PNG\r\n\x1a\n")
                    && icon.len() >= 24
                    && [16, 20].iter().all(|&i| {
                        (1..=256).contains(&u32::from_be_bytes(icon[i..i + 4].try_into().unwrap()))
                    })
            })
            .and_then(|icon| crate::workbench::picture(&icon));
        // A live Shell identity remains actionable without a cached bitmap.
        if !confirmed && picture.is_none() {
            continue;
        }
        let Some(stem) = std::path::Path::new(&path)
            .file_stem()
            .and_then(|s| s.to_str())
        else {
            continue;
        };
        let mut title = stem.to_owned();
        if let Some(first) = title.get_mut(..1) {
            first.make_ascii_uppercase()
        }
        if confirmed {
            probes.push(LiveKey::from_id(&identities[0]));
            paths.insert(path.clone());
        } else {
            seen.insert(path.clone());
        }
        list.push(Item {
            confirmed,
            snapshot: Some(path),
            native: false,
            overflow: true,
            wide: false,
            name: title,
            key: Identity {
                source: 0,
                runtime: name[..len as usize].iter().map(|&v| v as i32).collect(),
            },
            crop: Default::default(),
            picture,
            code: "\u{e74c}",
        });
        if list.len() == 128 {
            break;
        }
    }
    list.retain(|i| i.confirmed || i.snapshot.as_ref().is_none_or(|p| !paths.contains(p)));
    let mut totals = HashMap::new();
    for item in &list {
        *totals.entry(item.name.clone()).or_insert(0usize) += 1
    }
    let mut ordinals = HashMap::new();
    for item in &mut list {
        if totals[&item.name] > 1 {
            let ordinal = ordinals.entry(item.name.clone()).or_insert(0usize);
            *ordinal += 1;
            item.name = format!("{} · {}", item.name, ordinal)
        }
    }
    (list, probes)
}
/// Revalidate the cached record on the worker that also performs the UIA
/// operation. The cache alone never supplies a window or callback address.
fn record(id: &Identity, path: &str) -> Option<Key> {
    if id.source != 0 || id.runtime.is_empty() || id.runtime.len() > 95 {
        return None;
    }
    let mut name = id
        .runtime
        .iter()
        .map(|&v| u16::try_from(v).ok())
        .collect::<Option<Vec<_>>>()?;
    if !name.iter().all(|v| matches!(*v, 48..=57)) {
        return None;
    }
    name.push(0);
    let root = Key::open(HKEY_CURRENT_USER, ICON_SETTINGS)?;
    let key = Key::open(root.0, name.as_ptr())?;
    if expand(&key.string(w!("ExecutablePath"))?)? != path {
        return None;
    }
    Some(key)
}
fn icon_guid(text: &str) -> Option<windows::core::GUID> {
    let s = text.strip_prefix('{')?.strip_suffix('}')?;
    if s.len() != 36
        || !s.bytes().enumerate().all(|(i, c)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                c == b'-'
            } else {
                c.is_ascii_hexdigit()
            }
        })
    {
        return None;
    }
    let n = u128::from_str_radix(&s.replace('-', ""), 16).ok()?;
    (n != 0).then(|| windows::core::GUID::from_u128(n))
}
use windows::Win32::{
    Foundation::{HWND, LPARAM},
    UI::{
        Shell::{NOTIFYICONIDENTIFIER, Shell_NotifyIconGetRect},
        WindowsAndMessaging::*,
    },
};
#[derive(Default)]
struct WindowIndex {
    by_path: HashMap<String, Vec<HWND>>,
    owners: HashMap<u32, String>,
}
unsafe extern "system" fn collect_window(h: HWND, data: LPARAM) -> windows::core::BOOL {
    let index = unsafe { &mut *(data.0 as *mut WindowIndex) };
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(h, Some(&mut pid)) };
    if let Some(path) = index.owners.get(&pid)
        && let Some(windows) = index.by_path.get_mut(path)
        && windows.len() < 256
    {
        windows.push(h);
    }
    true.into()
}
impl WindowIndex {
    fn read(live: bool) -> Self {
        let mut pids = [0u32; 8192];
        let mut bytes = 0;
        let mut index = Self::default();
        if unsafe { K32EnumProcesses(pids.as_mut_ptr(), size_of_val(&pids) as u32, &mut bytes) }
            == 0
        {
            return index;
        }
        for &pid in pids.iter().take(bytes as usize / 4) {
            if let Some(path) = crate::desktop::executable(pid) {
                let p = path.to_lowercase();
                index.by_path.entry(p.clone()).or_default();
                if live {
                    index.owners.insert(pid, p);
                }
            }
        }
        if live {
            unsafe {
                let data = LPARAM((&raw mut index) as isize);
                let _ = EnumWindows(Some(collect_window), data);
                let mut last = None;
                for _ in 0..2048 {
                    let Ok(h) = FindWindowExW(Some(HWND_MESSAGE), last, None, None) else {
                        break;
                    };
                    if Some(h) == last {
                        break;
                    }
                    let _ = collect_window(h, data);
                    last = Some(h);
                }
            }
        }
        index
    }
}
fn identifiers(key: &Key, windows: &[HWND]) -> Vec<NOTIFYICONIDENTIFIER> {
    let base = NOTIFYICONIDENTIFIER {
        cbSize: size_of::<NOTIFYICONIDENTIFIER>() as u32,
        ..Default::default()
    };
    if let Some(text) = key.string(w!("IconGuid")) {
        return icon_guid(&text)
            .map(|guid| NOTIFYICONIDENTIFIER {
                guidItem: guid,
                ..base
            })
            .filter(|id| unsafe { Shell_NotifyIconGetRect(id) }.is_ok())
            .into_iter()
            .collect();
    }
    let Some(uid) = key
        .value(w!("UID"), RRF_RT_REG_DWORD, 4)
        .and_then(|v| v.try_into().ok())
        .map(u32::from_le_bytes)
    else {
        return vec![];
    };
    windows
        .iter()
        .copied()
        .filter_map(|h| {
            let id = NOTIFYICONIDENTIFIER {
                hWnd: h,
                uID: uid,
                ..base
            };
            unsafe { Shell_NotifyIconGetRect(&id) }
                .is_ok()
                .then_some(id)
        })
        .collect()
}
pub fn activate(id: &Identity, path: &str, title: &str, context: bool) -> bool {
    let Some(key) = record(id, path) else {
        return false;
    };
    let index = WindowIndex::read(true);
    let Some(windows) = index.by_path.get(path) else {
        return false;
    };
    let ids = identifiers(&key, windows);
    if ids.len() > 1 || (!context && ids.is_empty()) {
        return false;
    }
    let mut names = vec![title.to_owned()];
    if let Some(tip) = key.string(w!("InitialTooltip"))
        && !tip.trim().is_empty()
    {
        names.push(tip)
    }
    crate::surfaces::overflow_action(&names, &ids, context).is_ok()
}
/// Point-in-time comparison. A title hint never confers ownership.
pub struct Report {
    pub visible: usize,
    pub mapped: usize,
    pub entries: Vec<Check>,
}
pub struct Check {
    pub title: String,
    pub status: &'static str,
    pub mapped: bool,
    pub guid: bool,
    pub picture: Option<std::sync::Arc<gpui::RenderImage>>,
}
fn verdict(
    window_count: usize,
    guid: bool,
    ids: usize,
    location: bool,
    hints: usize,
) -> &'static str {
    if ids > 1 {
        return "Multiple registrations";
    }
    if location {
        return "Location verified";
    }
    if ids == 1 {
        return "Location unresolved";
    }
    if hints == 1 {
        return "Label only";
    }
    if hints > 1 {
        return "Ambiguous label";
    }
    if guid {
        return "Unresolved GUID";
    }
    if window_count == 0 {
        return "No owner window";
    }
    "No matching ID"
}
pub fn inspect() -> windows::core::Result<Report> {
    let (closed, _) = scan(true);
    crate::surfaces::inspect_overflow(|items| {
        let index = WindowIndex::read(true);
        let mut rows = Vec::new();
        let mut hits = HashMap::<Identity, usize>::new();
        for saved in closed {
            let Some(path) = saved.snapshot.as_ref() else {
                continue;
            };
            let Some(key) = record(&saved.key, path) else {
                continue;
            };
            let ws = index
                .by_path
                .get(path)
                .map(Vec::as_slice)
                .unwrap_or_default();
            let guid = key.string(w!("IconGuid")).is_some();
            let ids = identifiers(&key, ws);
            let found = if ids.len() == 1 {
                crate::surfaces::located_icon(items, &ids[0]).ok().flatten()
            } else {
                None
            };
            let tip = key.string(w!("InitialTooltip")).unwrap_or_default();
            let hints = items
                .iter()
                .filter(|v| {
                    v.overflow
                        && v.crop.right > 0
                        && (v.name.eq_ignore_ascii_case(&saved.name)
                            || (!tip.is_empty() && v.name.eq_ignore_ascii_case(&tip)))
                })
                .count();
            if let Some(id) = &found {
                *hits.entry(id.clone()).or_default() += 1
            }
            let status = verdict(ws.len(), guid, ids.len(), found.is_some(), hints);
            rows.push((
                found,
                Check {
                    title: saved.name,
                    status,
                    mapped: false,
                    guid,
                    picture: saved.picture,
                },
            ));
        }
        let mut entries: Vec<_> = rows
            .into_iter()
            .map(|(found, mut row)| {
                if let Some(id) = found {
                    row.mapped = hits.get(&id) == Some(&1);
                    if !row.mapped {
                        row.status = "Multiple registrations"
                    }
                }
                row
            })
            .collect();
        entries.sort_by_key(|row| (row.mapped, row.title.to_lowercase()));
        let visible = items
            .iter()
            .filter(|v| v.overflow && v.crop.right > 0)
            .count();
        let mapped = entries.iter().filter(|row| row.mapped).count();
        Report {
            visible,
            mapped,
            entries,
        }
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unverified_records_stay_separate() {
        assert_eq!(verdict(2, false, 0, false, 0), "No matching ID");
        assert_eq!(verdict(2, false, 0, false, 1), "Label only");
        assert_eq!(verdict(2, true, 0, false, 0), "Unresolved GUID");
        assert_eq!(verdict(0, false, 0, false, 0), "No owner window");
        assert_eq!(verdict(1, false, 1, true, 1), "Location verified");
        assert_eq!(verdict(1, false, 2, false, 1), "Multiple registrations");
    }
    #[test]
    #[ignore = "Inspects visible overflow controls without invoking applications"]
    fn verify_remaining() {
        // Compare keys only in memory. Never print labels, registry keys or paths.
        let inventory = || {
            scan(true)
                .0
                .into_iter()
                .map(|item| item.key)
                .collect::<std::collections::HashSet<_>>()
        };
        let before = inventory();
        let report = inspect().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(450));
        let after = inventory();
        eprintln!(
            "Current comparison: before={}, after={}, absent={}, new={}",
            before.len(),
            after.len(),
            before.difference(&after).count(),
            after.difference(&before).count()
        );
        assert!(report.mapped <= report.visible);
        let ambiguous = report
            .entries
            .iter()
            .filter(|r| matches!(r.status, "Multiple registrations" | "Ambiguous label"))
            .count();
        let unresolved = report
            .entries
            .iter()
            .filter(|r| r.status == "Location unresolved")
            .count();
        let cached = report.entries.len() - report.mapped - ambiguous - unresolved;
        eprintln!(
            "Verified={}, cache-only={}, ambiguous={}, unresolved={unresolved}, visible unmatched={}",
            report.mapped,
            cached,
            ambiguous,
            report.visible - report.mapped
        );
        for reason in [
            "No matching ID",
            "Label only",
            "Unresolved GUID",
            "No owner window",
        ] {
            eprintln!(
                "{reason}={}",
                report.entries.iter().filter(|r| r.status == reason).count()
            );
        }
        eprintln!(
            "Unmatched={}, visible overflow={}, mapped={}",
            report.entries.len() - report.mapped,
            report.visible,
            report.mapped
        );
    }
    #[test]
    fn accepts_canonical_nonzero_guids() {
        assert_eq!(
            icon_guid("{00112233-4455-6677-8899-aabbccddeeff}"),
            Some(windows::core::GUID::from_u128(
                0x00112233445566778899aabbccddeeff
            ))
        );
        assert!(icon_guid("{00000000-0000-0000-0000-000000000000}").is_none());
        assert!(icon_guid("not an identifier").is_none());
    }
    #[test]
    fn exact_local_paths_only() {
        assert_eq!(
            expand("C:\\Apps\\Test.exe").as_deref(),
            Some("c:\\apps\\test.exe")
        );
        assert!(expand("\\\\remote\\share\\app.exe").is_none());
        assert!(expand("{unknown}\\Test.exe").is_none());
    }
    #[test]
    #[ignore = "Uses the interactive user's local tray metadata"]
    fn closed_inventory() {
        let (cached, probes) = scan(true);
        assert_eq!(probes.len(), cached.iter().filter(|v| v.confirmed).count());
        eprintln!(
            "Rechecked live registrations={}",
            probes.iter().filter(|p| p.present()).count()
        );
        eprintln!(
            "Windows-confirmed overflow records={}",
            cached.iter().filter(|v| v.confirmed).count()
        );
        let live = crate::surfaces::tray(None).unwrap();
        eprintln!(
            "Overflow records={}, live overflow={}",
            cached.len(),
            live.iter().filter(|v| v.overflow).count()
        );
        assert!(
            cached
                .iter()
                .all(|i| i.snapshot.is_some() && (i.confirmed || i.picture.is_some()) && !i.native)
        );
        let mut cat = crate::tray_catalog::Catalog::default();
        cat.finish(0, Some(live));
        cat.snapshots = cached;
        let n = cat
            .merge(vec![], &[])
            .iter()
            .filter(|v| v.snapshot.is_some())
            .count();
        eprintln!("Additional overflow entries={n}");
    }
}
