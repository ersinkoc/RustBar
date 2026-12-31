//! Native notification area. The public Shell_NotifyIcon API is used by clients.
//! The private Windows wire layout is isolated here and tested on a separate desktop.
use crate::surfaces::{Identity, Item};
use std::{cell::RefCell, sync::Arc};
use windows::{
    Win32::{
        Foundation::*,
        UI::{Shell::*, WindowsAndMessaging::*},
    },
    core::{PCWSTR, w},
};
use windows_sys::Win32::System::{DataExchange::COPYDATASTRUCT, LibraryLoader::GetModuleHandleW};

pub const PRIVATE: PCWSTR = w!("RustBar_TrayHost");
const SHELL: PCWSTR = w!("Shell_TrayWnd");
const MAGIC: u32 = 0x34753423;
const CAPACITY: usize = 512;
thread_local! {static REGISTRY:RefCell<Registry>=RefCell::new(Registry::default());}

#[derive(Default)]
struct Registry {
    icons: Vec<Entry>,
    shell: Option<(isize, std::time::Instant)>,
    retired: Vec<Key>,
    sequence: u64,
    notices: std::collections::VecDeque<(u64, String)>,
}
#[derive(Clone, PartialEq, Eq)]
enum Key {
    Window(isize, u32),
    Guid([u8; 16]),
}
struct Entry {
    key: Key,
    standard: bool,
    recovered: bool,
    serial: u64,
    hwnd: isize,
    pid: u32,
    id: u32,
    callback: u32,
    version: u32,
    hidden: bool,
    overflow: bool,
    title: String,
    picture: Option<Arc<gpui::RenderImage>>,
}
struct Packet {
    info: String,
    op: u32,
    key: Key,
    hwnd: isize,
    id: u32,
    flags: u32,
    callback: u32,
    icon: isize,
    title: String,
    state: u32,
    mask: u32,
    version: u32,
}
fn word(buf: &[u8], i: usize) -> Option<u32> {
    Some(u32::from_le_bytes(buf.get(i..i + 4)?.try_into().ok()?))
}
fn decode(bytes: &[u8]) -> Option<Packet> {
    if word(bytes, 0)? != MAGIC {
        return None;
    }
    let op = word(bytes, 4)?;
    let data = bytes.get(8..)?;
    let size = word(data, 0)? as usize;
    let data = data.get(..size)?;
    let (h, id, icon, tip, state) = match size {
        152 | 936 | 952 | 956 => (4, 8, 20, 24, 280),
        168 | 968 | 976 => (8, 16, 32, 40, 296),
        _ => return None,
    };
    let hwnd = word(data, h)? as i32 as isize;
    let flags = word(data, id + 4)?;
    let id_value = word(data, id)?;
    let key = if flags & NIF_GUID.0 != 0 {
        let guid: [u8; 16] = data.get(state + 656..state + 672)?.try_into().ok()?;
        if guid == [0; 16] {
            return None;
        }
        Key::Guid(guid)
    } else {
        Key::Window(hwnd, id_value)
    };
    let title = if flags & NIF_TIP.0 != 0 {
        let raw = data[tip..state.min(size)]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|p| u16::from_le_bytes([p[0], p[1]]))
            .take_while(|v| *v != 0)
            .collect::<Vec<_>>();
        String::from_utf16_lossy(&raw)
    } else {
        String::new()
    };
    let info = if flags & NIF_INFO.0 != 0 && data.len() >= state + 656 {
        let text = |start: usize, len: usize| {
            let utf = data[start..start + len]
                .as_chunks::<2>()
                .0
                .iter()
                .map(|p| u16::from_le_bytes(*p))
                .take_while(|c| *c != 0)
                .collect::<Vec<_>>();
            String::from_utf16_lossy(&utf)
        };
        let body = text(state + 8, 512);
        let subject = text(state + 524, 128);
        if body.is_empty() {
            String::new()
        } else if subject.is_empty() {
            body
        } else {
            format!("{subject} · {body}")
        }
    } else {
        String::new()
    };
    Some(Packet {
        info,
        op,
        key,
        hwnd,
        id: id_value,
        flags,
        callback: word(data, id + 8)?,
        icon: word(data, icon)? as i32 as isize,
        title,
        state: word(data, state).unwrap_or_default(),
        mask: word(data, state + 4).unwrap_or_default(),
        version: word(data, state + 520).unwrap_or_default(),
    })
}
fn owner(h: isize) -> u32 {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(HWND(h as _), Some(&mut pid)) };
    pid
}
impl Entry {
    fn identity(&self) -> Identity {
        Identity {
            source: self.hwnd,
            runtime: vec![
                self.pid as i32,
                self.id as i32,
                self.serial as i32,
                (self.serial >> 32) as i32,
            ],
        }
    }
}
impl Registry {
    fn attach(&mut self, window: HWND) {
        self.shell = Some((window.0 as isize, std::time::Instant::now()));
        self.retired.clear();
    }
    fn detach(&mut self) {
        self.shell = None;
        self.retired.clear();
        self.icons.retain(|icon| !icon.standard);
    }
    fn apply(&mut self, receiver: isize, p: Packet) -> bool {
        let standard = self.shell.is_some_and(|(handle, _)| handle == receiver);

        let pid = owner(p.hwnd);
        if pid == 0 {
            return false;
        }
        let found = self.icons.iter().position(|v| v.key == p.key);
        if let Some(i) = found
            && (self.icons[i].pid != pid
                || self.icons[i].hwnd != p.hwnd
                || self.icons[i].standard != standard)
        {
            return false;
        }
        match p.op {
            0 | 1 => {
                if p.flags & NIF_MESSAGE.0 != 0 && !(WM_USER..=0xffff).contains(&p.callback) {
                    return false;
                }
                // Some clients refresh their entire icon instead of handling
                // TaskbarCreated. Only accept self-contained updates during startup.
                let recovering = found.is_none() && p.op == NIM_MODIFY.0;
                let mut recovered_picture = None;
                if recovering {
                    let required = (NIF_MESSAGE | NIF_TIP | NIF_ICON).0;
                    if !standard
                        || !self.shell.is_some_and(|(_, t)| t.elapsed().as_secs() < 60)
                        || p.flags & required != required
                        || p.icon == 0
                        || p.title.trim().is_empty()
                        || self.retired.len() >= CAPACITY
                        || self.retired.contains(&p.key)
                        || self.icons.len() >= CAPACITY
                    {
                        return false;
                    }
                    recovered_picture = crate::desktop::render_icon(HICON(p.icon as _));
                    if recovered_picture.is_none() {
                        return false;
                    }
                }
                let index = match found {
                    Some(i) if p.op == 1 => i,
                    Some(i) if p.op == NIM_ADD.0 && self.icons[i].recovered => {
                        self.icons[i].recovered = false;
                        i
                    }
                    None if (p.op == 0 || recovering) && self.icons.len() < CAPACITY => {
                        self.sequence = self.sequence.wrapping_add(1);
                        self.icons.push(Entry {
                            key: p.key,
                            standard,
                            recovered: recovering,
                            serial: self.sequence,
                            hwnd: p.hwnd,
                            pid,
                            id: p.id,
                            callback: 0,
                            version: 0,
                            hidden: false,
                            overflow: false,
                            title: String::new(),
                            picture: None,
                        });
                        self.icons.len() - 1
                    }
                    _ => return false,
                };
                let e = &mut self.icons[index];
                // An empty NIF_INFO cancels only this registration's pending balloon.
                // A later message supersedes a pending one before Activity drains it.
                if p.flags & NIF_INFO.0 != 0 {
                    self.notices.retain(|(serial, _)| *serial != e.serial);
                    if !p.info.is_empty() {
                        if self.notices.len() >= 24 {
                            self.notices.pop_front();
                        }
                        self.notices.push_back((e.serial, p.info))
                    }
                }
                if p.flags & NIF_MESSAGE.0 != 0 {
                    e.callback = p.callback
                }
                if p.flags & NIF_TIP.0 != 0 {
                    e.title = p.title
                }
                if p.flags & NIF_STATE.0 != 0 && p.mask & NIS_HIDDEN.0 != 0 {
                    e.hidden = p.state & NIS_HIDDEN.0 != 0
                }
                if p.flags & NIF_ICON.0 != 0 {
                    e.picture = recovered_picture
                        .or_else(|| crate::desktop::render_icon(HICON(p.icon as _)))
                }
                true
            }
            2 => {
                if let Some(i) = found {
                    if standard && self.retired.len() < CAPACITY && !self.retired.contains(&p.key) {
                        self.retired.push(p.key)
                    }
                    let removed = self.icons.remove(i);
                    self.notices.retain(|(serial, _)| *serial != removed.serial);
                    true
                } else {
                    false
                }
            }
            3 => found.is_some(),
            4 => {
                if let Some(i) = found
                    && p.version <= 4
                {
                    self.icons[i].version = p.version;
                    true
                } else {
                    false
                }
            }
            _ => false,
        }
    }
    fn items(&mut self) -> Vec<Item> {
        self.icons.retain(|e| owner(e.hwnd) == e.pid);
        self.icons
            .iter()
            .filter(|e| !e.hidden)
            .map(|e| Item {
                confirmed: false,
                snapshot: None,
                key: e.identity(),
                name: if e.title.is_empty() {
                    format!("App {} · {}", e.pid, e.id)
                } else {
                    e.title.clone()
                },
                crop: RECT::default(),
                overflow: e.overflow,
                wide: false,
                code: "\u{e74c}",
                native: true,
                picture: e.picture.clone(),
            })
            .collect()
    }
    fn click(&self, key: &Identity, context: bool) -> bool {
        let Some(e) = self
            .icons
            .iter()
            .find(|e| e.identity() == *key && !e.hidden)
        else {
            return false;
        };
        if e.callback < WM_USER || owner(e.hwnd) != e.pid {
            return false;
        }
        let h = HWND(e.hwnd as _);
        let mut pt = POINT::default();
        unsafe {
            let _ = GetCursorPos(&mut pt);
        }
        let coords = pt.x as u16 as usize | ((pt.y as u16 as usize) << 16);
        let events = if context {
            [WM_RBUTTONDOWN, WM_RBUTTONUP, WM_CONTEXTMENU]
        } else {
            [WM_LBUTTONDOWN, WM_LBUTTONUP, NIN_SELECT]
        };
        for event in events.into_iter().take(if e.version >= 3 { 3 } else { 2 }) {
            let (w, l) = if e.version == 4 {
                (coords, ((e.id & 0xffff) << 16) | event)
            } else {
                (e.id as usize, event)
            };
            if unsafe { PostMessageW(Some(h), e.callback, WPARAM(w), LPARAM(l as isize)) }.is_err()
            {
                return false;
            }
        }
        true
    }
}
// WM_COPYDATA owns its buffer only for the synchronous duration of the call.
unsafe extern "system" fn proc(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if msg == WM_COPYDATA && l.0 != 0 {
        let data = unsafe { &*(l.0 as *const COPYDATASTRUCT) };
        if data.dwData == 1 && !data.lpData.is_null() && (12..=4096).contains(&data.cbData) {
            let bytes = unsafe {
                std::slice::from_raw_parts(data.lpData.cast::<u8>(), data.cbData as usize)
            };

            if let Some(p) = decode(bytes) {
                let ok = REGISTRY.with(|state| {
                    state
                        .try_borrow_mut()
                        .is_ok_and(|mut s| s.apply(h.0 as isize, p))
                });
                return LRESULT(ok as isize);
            }
        }
        return LRESULT(0);
    }
    if msg == WM_CLOSE {
        return LRESULT(0);
    }
    unsafe { DefWindowProcW(h, msg, w, l) }
}

pub struct Host {
    private: HWND,
    shell: Option<HWND>,
    external: Option<HWND>,
    missing_since: Option<std::time::Instant>,
}
impl Host {
    pub fn start() -> Option<Self> {
        #[cfg(feature = "visual-tests")]
        let endpoint = if std::env::args().any(|arg| {
            matches!(
                arg.as_str(),
                "--bench-native" | "--bench-meter" | "--visual-test"
            )
        }) {
            w!("RustBarPreviewNotificationHost")
        } else {
            PRIVATE
        };
        #[cfg(not(feature = "visual-tests"))]
        let endpoint = PRIVATE;
        let private = Self::endpoint(endpoint)?;
        let external = crate::taskbar::native();
        let mut host = Self {
            private,
            shell: None,
            external,
            missing_since: None,
        };
        if external.is_none() && unsafe { GetShellWindow() }.0.is_null() {
            host.claim_vacant_slot()
        }
        Some(host)
    }
    fn claim_vacant_slot(&mut self) {
        if self.shell.is_some() {
            return;
        }
        self.shell = Self::endpoint(SHELL);
        if let Some(window) = self.shell {
            REGISTRY.with(|s| s.borrow_mut().attach(window));
            if !cfg!(test) {
                self.announce(HWND_BROADCAST);
            }
        }
    }
    fn announce(&self, destination: HWND) -> bool {
        if self.shell.is_none() || self.shell != crate::taskbar::native() {
            return false;
        }
        unsafe {
            let created = RegisterWindowMessageW(w!("TaskbarCreated"));
            created != 0 && PostMessageW(Some(destination), created, WPARAM(0), LPARAM(0)).is_ok()
        }
    }
    pub fn owns_standard(&self) -> bool {
        self.shell.is_some()
    }
    pub fn standard_counts(&self) -> (usize, usize) {
        REGISTRY.with(|s| {
            let registry = s.borrow();
            registry
                .icons
                .iter()
                .filter(|v| v.standard && !v.hidden)
                .fold((0, 0), |(n, r), entry| {
                    (n + 1, r + usize::from(entry.recovered))
                })
        })
    }
    pub fn has_external(&self) -> bool {
        self.external.is_some()
    }
    /// Keep the private endpoint alive while Explorer starts or restarts.
    /// Only claim a vacant desktop after a grace period, never hide another tray.
    pub fn refresh(&mut self, now: std::time::Instant) -> bool {
        let first = crate::taskbar::native();
        let next = if first.is_some() && first == self.shell {
            unsafe { FindWindowExW(None, first, SHELL, None).ok() }
        } else {
            first
        };
        let changed = self.external != next;
        self.external = next;
        if next.is_some() {
            self.missing_since = None;
            if let Some(ours) = self.shell.take() {
                REGISTRY.with(|s| s.borrow_mut().detach());
                unsafe {
                    let _ = DestroyWindow(ours);
                }
            }
        } else if self.shell.is_none() && unsafe { GetShellWindow() }.0.is_null() {
            let since = *self.missing_since.get_or_insert(now);
            if now.saturating_duration_since(since) >= std::time::Duration::from_secs(6) {
                self.claim_vacant_slot();
            }
        } else {
            self.missing_since = None;
        }
        changed
    }
    fn endpoint(name: PCWSTR) -> Option<HWND> {
        unsafe {
            if FindWindowW(name, None).is_ok() {
                return None;
            }
            let instance = HINSTANCE(GetModuleHandleW(std::ptr::null()));
            let class = WNDCLASSW {
                lpfnWndProc: Some(proc),
                hInstance: instance,
                lpszClassName: name,
                ..Default::default()
            };
            if RegisterClassW(&class) == 0 && GetLastError() != ERROR_CLASS_ALREADY_EXISTS {
                return None;
            }
            let window = CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                name,
                w!("RustBar notification host"),
                WS_POPUP,
                0,
                0,
                0,
                0,
                None,
                None,
                Some(instance),
                None,
            )
            .ok()?;
            Some(window)
        }
    }
    pub fn local(&self, window: HWND, icon: HICON, callback: u32) -> bool {
        let hwnd = window.0 as isize;
        REGISTRY.with(|s| {
            s.borrow_mut().apply(
                self.private.0 as isize,
                Packet {
                    info: String::new(),
                    op: 0,
                    key: Key::Window(hwnd, 1),
                    hwnd,
                    id: 1,
                    flags: NIF_ICON.0 | NIF_TIP.0 | NIF_MESSAGE.0,
                    callback,
                    icon: icon.0 as isize,
                    title: "RustBar".into(),
                    state: 0,
                    mask: 0,
                    version: 0,
                },
            )
        })
    }
    pub fn drain_notices(&self) -> Vec<String> {
        REGISTRY.with(|s| {
            let mut registry = s.borrow_mut();
            let pending = std::mem::take(&mut registry.notices);
            pending
                .into_iter()
                .filter_map(|(serial, message)| {
                    registry
                        .icons
                        .iter()
                        .any(|e| e.serial == serial && owner(e.hwnd) == e.pid)
                        .then_some(message)
                })
                .collect()
        })
    }
    pub fn items(&self) -> Vec<Item> {
        REGISTRY.with(|s| s.borrow_mut().items())
    }
    pub fn set_overflow(&self, key: &Identity, overflow: bool) -> bool {
        REGISTRY.with(|state| {
            let mut registry = state.borrow_mut();
            let Some(entry) = registry
                .icons
                .iter_mut()
                .find(|e| e.identity() == *key && !e.hidden && owner(e.hwnd) == e.pid)
            else {
                return false;
            };
            entry.overflow = overflow;
            true
        })
    }
    pub fn click(&self, key: &Identity, context: bool) -> bool {
        REGISTRY.with(|s| s.borrow().click(key, context))
    }
}
impl Drop for Host {
    fn drop(&mut self) {
        unsafe {
            if let Some(h) = self.shell {
                let _ = DestroyWindow(h);
            }
            let _ = DestroyWindow(self.private);
        }
        REGISTRY.with(|s| {
            let mut registry = s.borrow_mut();
            registry.detach();
            registry.icons.clear();
            registry.notices.clear()
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn truncated_is_rejected() {
        let mut b = [0u8; 32];
        b[0..4].copy_from_slice(&MAGIC.to_le_bytes());
        b[8..12].copy_from_slice(&956u32.to_le_bytes());
        assert!(decode(&b).is_none());
    }
    #[test]
    #[ignore = "Observes Windows metadata while a disposable ordinary Shell icon is registered"]
    fn event_discovery() {
        let host = Host::start().unwrap();
        assert!(host.has_external());
        let watch = crate::overflow::Watch::open().expect("Windows notification settings");
        unsafe {
            let guid = windows::Win32::System::Com::CoCreateGuid().unwrap();
            let client = CreateWindowExW(
                WS_EX_TOOLWINDOW,
                w!("STATIC"),
                w!("RustBar discovery fixture"),
                WS_POPUP,
                0,
                0,
                0,
                0,
                None,
                None,
                None,
                None,
            )
            .unwrap();
            let mut n = NOTIFYICONDATAW {
                cbSize: size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: client,
                uID: 89,
                guidItem: guid,
                uFlags: NIF_GUID | NIF_TIP | NIF_ICON | NIF_MESSAGE,
                hIcon: LoadIconW(None, IDI_INFORMATION).unwrap(),
                uCallbackMessage: WM_APP + 89,
                ..Default::default()
            };
            n.szTip[0] = b'A' as u16;
            let start = std::time::Instant::now();
            let added = Shell_NotifyIconW(NIM_ADD, &n).as_bool();
            let mut first = None;
            let mut matched = false;
            while added && start.elapsed().as_secs() < 5 {
                if watch.changed() == Some(true) {
                    first.get_or_insert(start.elapsed().as_millis());
                    let (_, keys) = crate::overflow::scan(true);
                    matched = keys.iter().any(|k| k.matches_guid(guid) && k.present());
                    if matched {
                        break;
                    }
                }
                std::thread::sleep(std::time::Duration::from_millis(40));
            }
            n.szTip[0] = b'B' as u16;
            let modified = added && Shell_NotifyIconW(NIM_MODIFY, &n).as_bool();
            let count = host.items().len();
            let deleted = added && Shell_NotifyIconW(NIM_DELETE, &n).as_bool();
            let _ = DestroyWindow(client);
            eprintln!(
                "First metadata signal (ms)={first:?}, exact GUID located={matched}, modified={modified}, private registrations={count}, removed={deleted}"
            );
            assert!(added && modified && deleted && matched);
            assert_eq!(count, 0);
        }
    }
    #[test]
    #[ignore = "Checks independent GUID registrations using only a disposable local icon"]
    fn guid_mirror_lifecycle() {
        let host = Host::start().unwrap();
        assert!(host.has_external());
        unsafe {
            let guid = windows::Win32::System::Com::CoCreateGuid().unwrap();
            let client = CreateWindowExW(
                WS_EX_TOOLWINDOW,
                w!("STATIC"),
                w!("RustBar GUID fixture"),
                WS_POPUP,
                0,
                0,
                0,
                0,
                None,
                None,
                None,
                None,
            )
            .unwrap();
            let mut data = NOTIFYICONDATAW {
                cbSize: size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: client,
                uID: 91,
                guidItem: guid,
                uFlags: NIF_GUID | NIF_TIP | NIF_ICON | NIF_MESSAGE,
                hIcon: LoadIconW(None, IDI_INFORMATION).unwrap(),
                uCallbackMessage: WM_APP + 91,
                ..Default::default()
            };
            data.szTip[0] = b'A' as u16;
            let id = NOTIFYICONIDENTIFIER {
                cbSize: size_of::<NOTIFYICONIDENTIFIER>() as u32,
                guidItem: guid,
                ..Default::default()
            };
            assert!(Shell_NotifyIconW(NIM_ADD, &data).as_bool());
            let mirror = REGISTRY.with(|state| {
                state.borrow_mut().apply(
                    host.private.0 as isize,
                    Packet {
                        op: NIM_ADD.0,
                        key: Key::Guid(std::mem::transmute::<windows::core::GUID, [u8; 16]>(guid)),
                        hwnd: client.0 as isize,
                        id: data.uID,
                        flags: data.uFlags.0,
                        callback: data.uCallbackMessage,
                        icon: data.hIcon.0 as isize,
                        title: "A".into(),
                        info: String::new(),
                        state: 0,
                        mask: 0,
                        version: 0,
                    },
                )
            });
            data.szTip[0] = b'B' as u16;
            let modified = Shell_NotifyIconW(NIM_MODIFY, &data).as_bool();
            std::thread::sleep(std::time::Duration::from_millis(650));
            let probe = crate::overflow::LiveKey::from_id(&id);
            let located = probe.present();
            let updated = host.items().iter().any(|i| i.name == "B");
            let removed = Shell_NotifyIconW(NIM_DELETE, &data).as_bool();
            std::thread::sleep(std::time::Duration::from_millis(350));
            let gone = !probe.present();
            let retained = host.items().iter().any(|i| i.name == "A");
            let _ = DestroyWindow(client);
            eprintln!(
                "GUID mirror={mirror}, shell located={located}, modified={modified}, deleted={removed}, update reached mirror={updated}, stale mirror retained={retained}, loss detected={gone}"
            );
            assert!(mirror && located && modified && removed);
            assert!(!updated && retained && gone);
            assert!(host.items().is_empty());
        }
    }
    #[test]
    #[ignore = "Registers a temporary appbar and an ordinary icon with Explorer running"]
    fn secondary_appbar_routing() {
        use windows::Win32::UI::Shell::*;
        let host = Host::start().unwrap();
        let original = crate::taskbar::native().expect("Windows taskbar");
        assert!(host.has_external());
        unsafe {
            let client = CreateWindowExW(
                WS_EX_TOOLWINDOW,
                w!("STATIC"),
                w!("RustBar routing fixture"),
                WS_POPUP,
                0,
                0,
                0,
                0,
                None,
                None,
                None,
                None,
            )
            .unwrap();
            let icon = NOTIFYICONDATAW {
                cbSize: size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: client,
                uID: 73,
                uFlags: NIF_ICON | NIF_MESSAGE,
                uCallbackMessage: WM_APP + 73,
                hIcon: LoadIconW(None, IDI_INFORMATION).unwrap(),
                ..Default::default()
            };
            let id = NOTIFYICONIDENTIFIER {
                cbSize: size_of::<NOTIFYICONIDENTIFIER>() as u32,
                hWnd: client,
                uID: 73,
                ..Default::default()
            };
            let mut bar = APPBARDATA {
                cbSize: size_of::<APPBARDATA>() as u32,
                hWnd: host.private,
                uCallbackMessage: WM_APP + 74,
                ..Default::default()
            };
            let added = Shell_NotifyIconW(NIM_ADD, &icon).as_bool();
            let joined = SHAppBarMessage(ABM_NEW, &mut bar) != 0;
            let updated = added && Shell_NotifyIconW(NIM_MODIFY, &icon).as_bool();
            let renewed = added
                && Shell_NotifyIconW(NIM_DELETE, &icon).as_bool()
                && Shell_NotifyIconW(NIM_ADD, &icon).as_bool();
            std::thread::sleep(std::time::Duration::from_millis(700));
            let located = Shell_NotifyIconGetRect(&id).is_ok();
            let received = host.items().len();
            let unchanged = crate::taskbar::native() == Some(original);
            let _ = Shell_NotifyIconW(NIM_DELETE, &icon);
            if joined {
                SHAppBarMessage(ABM_REMOVE, &mut bar);
            }
            let _ = DestroyWindow(client);
            eprintln!(
                "Appbar registered={joined}, modified={updated}, re-added={renewed}, located={located}, original tray unchanged={unchanged}, private registrations={received}"
            );
            assert!(joined && updated && renewed && unchanged && located);
            assert_eq!(received, 0);
        }
    }
    #[test]
    #[ignore = "Requires a local release binary and a private Win32 desktop"]
    fn isolated_taskbar_crash() {
        use std::{
            ptr::null,
            time::{Duration, Instant},
        };
        use windows::Win32::UI::HiDpi::{
            DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext,
        };
        use windows_sys::Win32::{
            Foundation::CloseHandle,
            System::{
                StationsAndDesktops::*,
                Threading::{
                    CREATE_UNICODE_ENVIRONMENT, CreateProcessW, PROCESS_INFORMATION, STARTUPINFOW,
                    TerminateProcess, WaitForSingleObject,
                },
            },
        };
        let exe = std::fs::canonicalize("target/release/rustbar.exe").unwrap();
        let name = format!("RustBar.Crash.{}\0", std::process::id());
        let mut wide = name.encode_utf16().collect::<Vec<_>>();
        let desk = unsafe { CreateDesktopW(wide.as_ptr(), null(), null(), 0, 0x01ff, null()) };
        assert!(!desk.is_null());
        let raw = desk as usize;
        let result = std::thread::spawn(move || unsafe {
            assert_ne!(SetThreadDesktop(raw as _), 0);
            let _ = SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            assert!(crate::taskbar::native().is_none());
            let tray = Host::endpoint(SHELL).unwrap();
            let screen = crate::desktop::screens()[0];
            let work = screen.work;
            SetWindowPos(
                tray,
                None,
                work.left,
                work.bottom,
                work.right - work.left,
                (48. * screen.scale).round() as i32,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            )
            .unwrap();
            let expected = crate::taskbar::Lease::acquire()
                .expect("Test taskbar")
                .bounds;
            let root = std::env::temp_dir().join(format!("rb-crash-{}", std::process::id()));
            std::fs::create_dir(&root).unwrap();
            let mut env = std::collections::BTreeMap::new();
            for key in ["SystemRoot", "PATH", "WINDIR", "SystemDrive", "ComSpec"] {
                if let Ok(value) = std::env::var(key) {
                    env.insert(key, value);
                }
            }
            for key in ["APPDATA", "LOCALAPPDATA", "TEMP", "TMP", "USERPROFILE"] {
                env.insert(key, root.display().to_string());
            }
            let mut block = env
                .into_iter()
                .map(|(k, v)| format!("{k}={v}\0"))
                .collect::<String>()
                .encode_utf16()
                .collect::<Vec<_>>();
            block.push(0);
            let mut command = format!(
                "\"{}\" --taskbar --auto --no-downloads --no-audio\0",
                exe.display()
            )
            .encode_utf16()
            .collect::<Vec<_>>();
            let startup = STARTUPINFOW {
                cb: std::mem::size_of::<STARTUPINFOW>() as u32,
                lpDesktop: wide.as_mut_ptr(),
                ..Default::default()
            };
            let mut child = PROCESS_INFORMATION::default();
            assert_ne!(
                CreateProcessW(
                    null(),
                    command.as_mut_ptr(),
                    null(),
                    null(),
                    0,
                    CREATE_UNICODE_ENVIRONMENT,
                    block.as_ptr().cast(),
                    null(),
                    &startup,
                    &mut child
                ),
                0
            );
            CloseHandle(child.hThread);
            let start = Instant::now();
            let mut seen = None;
            let mut last = RECT::default();
            while start.elapsed() < Duration::from_secs(20)
                && WaitForSingleObject(child.hProcess, 30) == 258
            {
                let mut msg = MSG::default();
                while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                    DispatchMessageW(&msg);
                }
                if let Ok(h) = FindWindowW(None, w!("RustBar")) {
                    let mut pid = 0;
                    GetWindowThreadProcessId(h, Some(&mut pid));
                    if pid == child.dwProcessId
                        && IsWindowVisible(h).as_bool()
                        && GetWindowRect(h, &mut last).is_ok()
                        && (last.top - expected.top).abs() <= 3
                        && last.left <= expected.left + 3
                        && last.right >= expected.right - 3
                    {
                        seen = Some(h);
                        break;
                    }
                }
            }
            let killed = TerminateProcess(child.hProcess, 91);
            let waited = WaitForSingleObject(child.hProcess, 5000);
            CloseHandle(child.hProcess);
            eprintln!("Taskbar {expected:?}, child {last:?}, forced termination {killed}");
            assert!(seen.is_some());
            assert_ne!(killed, 0);
            assert_eq!(waited, 0);
            assert!(!IsWindow(seen).as_bool());
            assert_eq!(crate::taskbar::native(), Some(tray));
            assert!(IsWindowVisible(tray).as_bool());
            assert_eq!(crate::desktop::screens()[0].work, work);
            // Exercise the visibility repair branch only against this fixture.
            let _ = ShowWindow(tray, SW_HIDE);
            crate::taskbar::restore();
            for _ in 0..50 {
                let mut msg = MSG::default();
                while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                    DispatchMessageW(&msg);
                }
                if IsWindowVisible(tray).as_bool() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(10))
            }
            assert!(IsWindowVisible(tray).as_bool());
            assert_eq!(crate::desktop::screens()[0].work, work);
            assert_eq!(crate::taskbar::Lease::acquire().unwrap().bounds, expected);
            DestroyWindow(tray).unwrap();
            std::fs::remove_dir_all(root).unwrap();
        })
        .join();
        unsafe {
            CloseDesktop(desk);
        }
        result.unwrap()
    }
    #[test]
    #[ignore = "Uses a disposable desktop and one ordinary icon on the interactive desktop"]
    fn parallel_tray_desktops() {
        use windows_sys::Win32::System::StationsAndDesktops::*;
        let name = format!("RustBar.Parallel.{}\0", std::process::id())
            .encode_utf16()
            .collect::<Vec<_>>();
        let desk = unsafe {
            CreateDesktopW(
                name.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                0,
                0x01ff,
                std::ptr::null(),
            )
        };
        assert!(!desk.is_null());
        let shell = crate::taskbar::native().expect("Interactive Windows taskbar");
        let (ready, online) = std::sync::mpsc::channel();
        let (done, finish) = std::sync::mpsc::channel();
        let (ack, checked) = std::sync::mpsc::channel();
        let raw = desk as usize;
        let worker = std::thread::spawn(move || unsafe {
            assert_ne!(SetThreadDesktop(raw as _), 0);
            let host = Host::start().expect("Isolated tray");
            assert!(host.owns_standard());
            assert!(host.items().is_empty());
            let h = CreateWindowExW(
                WS_EX_TOOLWINDOW,
                w!("STATIC"),
                w!("RustBar isolated fixture"),
                WS_POPUP,
                0,
                0,
                0,
                0,
                None,
                None,
                None,
                None,
            )
            .unwrap();
            let mut n = NOTIFYICONDATAW {
                cbSize: size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: h,
                uID: 71,
                uFlags: NIF_ICON | NIF_TIP | NIF_MESSAGE,
                uCallbackMessage: WM_APP + 71,
                hIcon: LoadIconW(None, IDI_INFORMATION).unwrap(),
                ..Default::default()
            };
            n.szTip[0] = b'I' as u16;
            let registered = Shell_NotifyIconW(NIM_ADD, &n).as_bool();
            let before = host.standard_counts().0;
            ready.send((registered, before)).unwrap();
            let start = std::time::Instant::now();
            while finish.try_recv().is_err() && start.elapsed().as_secs() < 8 {
                let mut m = MSG::default();
                while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                    DispatchMessageW(&m);
                }
                std::thread::sleep(std::time::Duration::from_millis(10))
            }
            let after = host.standard_counts().0;
            let _ = ack.send(());
            let routed = host
                .items()
                .first()
                .is_some_and(|item| host.click(&item.key, false));
            let mut m = MSG::default();
            let clicked = routed
                && PeekMessageW(&mut m, Some(h), WM_APP + 71, WM_APP + 71, PM_REMOVE).as_bool()
                && m.wParam.0 == 71;
            let _ = Shell_NotifyIconW(NIM_DELETE, &n);
            let _ = DestroyWindow(h);
            (after, clicked)
        });
        let (registered, before) = online
            .recv_timeout(std::time::Duration::from_secs(8))
            .unwrap();
        let (added, updated, located, removed) = unsafe {
            let h = CreateWindowExW(
                WS_EX_TOOLWINDOW,
                w!("STATIC"),
                w!("RustBar interactive fixture"),
                WS_POPUP,
                0,
                0,
                0,
                0,
                None,
                None,
                None,
                None,
            )
            .unwrap();
            let mut n = NOTIFYICONDATAW {
                cbSize: size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: h,
                uID: 72,
                uFlags: NIF_ICON | NIF_TIP | NIF_MESSAGE,
                uCallbackMessage: WM_APP + 72,
                hIcon: LoadIconW(None, IDI_INFORMATION).unwrap(),
                ..Default::default()
            };
            n.szTip[0] = b'E' as u16;
            let added = Shell_NotifyIconW(NIM_ADD, &n).as_bool();
            n.szTip[0] = b'F' as u16;
            let updated = added && Shell_NotifyIconW(NIM_MODIFY, &n).as_bool();
            std::thread::sleep(std::time::Duration::from_millis(600));
            let located = Shell_NotifyIconGetRect(&NOTIFYICONIDENTIFIER {
                cbSize: size_of::<NOTIFYICONIDENTIFIER>() as u32,
                hWnd: h,
                uID: 72,
                ..Default::default()
            })
            .is_ok();
            let _ = done.send(());
            let simultaneous = checked
                .recv_timeout(std::time::Duration::from_secs(5))
                .is_ok();
            let removed = added && Shell_NotifyIconW(NIM_DELETE, &n).as_bool();
            let _ = DestroyWindow(h);
            (added, updated, located && simultaneous, removed)
        };
        let result = worker.join();
        unsafe {
            CloseDesktop(desk);
        }
        let (after, clicked) = result.unwrap();
        eprintln!(
            "Isolated standard registration={registered}, original callback={clicked}, count={before}->{after}. Interactive add={added}, update={updated}, location={located}, delete={removed}"
        );
        assert_eq!(crate::taskbar::native(), Some(shell));
        assert!(registered && clicked && added && updated && located && removed);
        assert_eq!((before, after), (1, 1));
    }
    #[test]
    #[ignore = "Uses a disposable, never displayed Windows desktop"]
    fn native_shell_cycle() {
        use windows_sys::Win32::System::StationsAndDesktops::*;
        let desktop = unsafe {
            let name = format!("RustBar.TrayTest.{}\0", std::process::id())
                .encode_utf16()
                .collect::<Vec<_>>();
            CreateDesktopW(
                name.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                0,
                0x01ff,
                std::ptr::null(),
            )
        };
        assert!(!desktop.is_null());
        let raw = desktop as usize;
        let result = std::thread::spawn(move || unsafe {
            assert_ne!(SetThreadDesktop(raw as _), 0);
            assert!(crate::taskbar::native().is_none());
            let foreign = Host::endpoint(SHELL).unwrap();
            let mut host = Host::start().unwrap();
            assert!(host.has_external());
            let start = std::time::Instant::now();
            let private = host.private;
            DestroyWindow(foreign).unwrap();
            assert!(host.refresh(start));
            assert!(host.shell.is_none());
            assert!(!host.refresh(start + std::time::Duration::from_secs(7)));
            assert_eq!(host.private, private);
            assert!(host.shell.is_some());
            assert_eq!(FindWindowW(PRIVATE, None).ok(), Some(host.private));

            let client = CreateWindowExW(
                WS_EX_TOOLWINDOW,
                w!("STATIC"),
                w!("RustBar fixture"),
                WS_POPUP,
                0,
                0,
                0,
                0,
                None,
                None,
                None,
                None,
            )
            .unwrap();
            let mut n = NOTIFYICONDATAW {
                cbSize: size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: client,
                uID: 57,
                uFlags: NIF_ICON | NIF_TIP | NIF_MESSAGE,
                uCallbackMessage: WM_APP + 98,
                hIcon: LoadIconW(None, IDI_INFORMATION).unwrap(),
                ..Default::default()
            };
            n.szTip[..5].copy_from_slice(&[65, 108, 112, 104, 97]);
            assert!(
                Shell_NotifyIconW(NIM_ADD, &n).as_bool(),
                "native registration failed"
            );
            // Non-mutating probes on the disposable desktop. Do not reserve work area.
            let locator=NOTIFYICONIDENTIFIER {
                cbSize:size_of::<NOTIFYICONIDENTIFIER>() as u32,hWnd:client,uID:57,..Default::default()
            };
            let rect=Shell_NotifyIconGetRect(&locator);
            let mut bar=APPBARDATA{cbSize:size_of::<APPBARDATA>() as u32,hWnd:client,uCallbackMessage:WM_APP+100,uEdge:ABE_BOTTOM,..Default::default()};
            let registered=SHAppBarMessage(ABM_NEW,&mut bar)!=0;
            let position=SHAppBarMessage(ABM_GETTASKBARPOS,&mut bar)!=0;
            let queried=registered && SHAppBarMessage(ABM_QUERYPOS,&mut bar)!=0;
            if registered {assert_ne!(SHAppBarMessage(ABM_REMOVE,&mut bar),0);}
            eprintln!("Private shell: rect={rect:?}, appbar registered={registered}, taskbar position={position}, query={queried}");
            assert!(rect.is_err() && !registered && !position && !queried,"Review newly supported shell behavior");
            let first = host.items().pop().unwrap();
            assert_eq!(first.name, "Alpha");
            assert!(first.picture.is_some());
            assert!(host.set_overflow(&first.key, true));
            n.Anonymous.uVersion = 4;
            assert!(Shell_NotifyIconW(NIM_SETVERSION, &n).as_bool());
            n.uFlags = NIF_TIP;
            n.szTip[0] = 66;
            assert!(Shell_NotifyIconW(NIM_MODIFY, &n).as_bool());
            let item = host.items().pop().unwrap();
            assert_eq!(item.name, "Blpha");
            assert!(item.overflow);
            assert!(item.picture.is_some());
            for menu in [false, true] {
                assert!(host.click(&item.key, menu));
                let mut m = MSG::default();
                for _ in 0..3 {
                    assert!(
                        PeekMessageW(&mut m, Some(client), WM_APP + 98, WM_APP + 98, PM_REMOVE)
                            .as_bool()
                    )
                }
                assert_eq!(m.lParam.0 >> 16, 57);
                assert_eq!(
                    (m.lParam.0 as u32) & 0xffff,
                    if menu { WM_CONTEXTMENU } else { NIN_SELECT }
                );
            }
            assert!(host.set_overflow(&item.key, false));
            assert!(!host.items()[0].overflow);
            n.uFlags = NIF_INFO;
            n.szInfo[0] = 65;
            assert!(Shell_NotifyIconW(NIM_MODIFY, &n).as_bool());
            assert_eq!(host.drain_notices(), vec!["A"]);
            for ch in [66,67] {
                n.szInfo[0]=ch;
                assert!(Shell_NotifyIconW(NIM_MODIFY, &n).as_bool());
            }
            assert_eq!(host.drain_notices(),vec!["C"]);
            for ch in [68,0] {
                n.szInfo[0]=ch;
                assert!(Shell_NotifyIconW(NIM_MODIFY, &n).as_bool());
            }
            assert!(host.drain_notices().is_empty());
            // Activity entries have no native balloon, lifetime or click target.
            let mut balloon=MSG::default();
            while PeekMessageW(&mut balloon,Some(client),WM_APP+98,WM_APP+98,PM_REMOVE).as_bool(){
                assert!(![NIN_BALLOONSHOW,NIN_BALLOONHIDE,NIN_BALLOONTIMEOUT,NIN_BALLOONUSERCLICK].contains(&(balloon.lParam.0 as u32 & 0xffff)));
            }
            n.uFlags = NIF_STATE;
            n.dwStateMask = NIS_HIDDEN;
            n.dwState = NIS_HIDDEN;
            assert!(Shell_NotifyIconW(NIM_MODIFY, &n).as_bool());
            assert!(host.items().is_empty());
            n.dwState = NOTIFY_ICON_STATE(0);
            assert!(Shell_NotifyIconW(NIM_MODIFY, &n).as_bool());
            assert_eq!(host.items().len(), 1);
            n.uFlags=NIF_INFO;
            n.szInfo[0]=69;
            assert!(Shell_NotifyIconW(NIM_MODIFY,&n).as_bool());
            assert!(Shell_NotifyIconW(NIM_DELETE, &n).as_bool());
            assert!(host.items().is_empty());
            assert!(host.drain_notices().is_empty());
            assert!(!host.click(&first.key, false));
            assert!(!host.set_overflow(&first.key, true));
            // Simulate a pre-existing, unmodified client with no RustBar protocol.
            // Post only to this fixture, never to the user's other windows.
            let taskbar_created = RegisterWindowMessageW(w!("TaskbarCreated"));
            assert!(host.announce(client));
            let mut msg = MSG::default();
            assert!(
                PeekMessageW(
                    &mut msg,
                    Some(client),
                    taskbar_created,
                    taskbar_created,
                    PM_REMOVE
                )
                .as_bool()
            );
            n.uFlags = NIF_ICON | NIF_TIP | NIF_MESSAGE;
            if msg.message == taskbar_created {
                assert!(Shell_NotifyIconW(NIM_ADD, &n).as_bool());
            }
            assert_eq!(host.standard_counts(), (1, 0));
            assert!(Shell_NotifyIconW(NIM_DELETE, &n).as_bool());
            assert!(
                !Shell_NotifyIconW(NIM_MODIFY, &n).as_bool(),
                "Deleted icon must stay deleted"
            );
            n.uID = 100;
            n.uFlags = NIF_TIP;
            assert!(!Shell_NotifyIconW(NIM_MODIFY, &n).as_bool());
            n.uFlags = NIF_ICON | NIF_TIP | NIF_MESSAGE;
            assert!(
                Shell_NotifyIconW(NIM_MODIFY, &n).as_bool(),
                "Complete refresh should recover an icon"
            );
            assert_eq!(host.standard_counts(), (1, 1));
            let recovered = host.items()[0].key.clone();
            assert!(host.click(&recovered, true));
            assert!(
                PeekMessageW(&mut msg, Some(client), WM_APP + 98, WM_APP + 98, PM_REMOVE).as_bool()
            );
            assert_eq!(msg.wParam.0, 100);
            assert_eq!(msg.lParam.0, WM_RBUTTONDOWN as isize);
            assert!(Shell_NotifyIconW(NIM_ADD, &n).as_bool());
            assert_eq!(host.standard_counts(), (1, 0));
            assert_eq!(host.items()[0].key, recovered);
            assert!(Shell_NotifyIconW(NIM_DELETE, &n).as_bool());
            eprintln!(
                "Verified standard re-registration, full refresh recovery and original callback"
            );
            let _ = DestroyWindow(client);
            // A second process owns its icon, posts no delete and exits on a verified click.
            use std::os::windows::process::CommandExt;
            let mut child = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "native_tray::tests::another_process",
                    "--ignored",
                    "--nocapture",
                ])
                .env("RUSTBAR_TEST_HOST", std::process::id().to_string())
                .creation_flags(0x08000000)
                .spawn()
                .unwrap();
            let start = std::time::Instant::now();
            let mut clicked = false;
            let mut old_key = None;
            loop {
                let mut m = MSG::default();
                while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                    DispatchMessageW(&m);
                }
                if !clicked && let Some(item) = host.items().first() {
                    assert_eq!(item.name, "Cross");
                    assert!(item.picture.is_some());
                    if let Some(ref previous) = old_key {
                        assert_ne!(previous, &item.key);
                        assert!(!host.click(previous, false));
                        assert!(host.click(&item.key, false));
                        clicked = true;
                    } else {
                        old_key = Some(item.key.clone());
                        let lost = host.shell.take().unwrap();
                        REGISTRY.with(|state| state.borrow_mut().detach());
                        DestroyWindow(lost).unwrap();
                        host.claim_vacant_slot();
                        assert!(host.owns_standard());
                        assert!(host.items().is_empty());
                        assert!(host.announce(HWND(item.key.source as _)));
                    }
                }
                if let Some(status) = child.try_wait().unwrap() {
                    assert!(status.success());
                    break;
                }
                if start.elapsed().as_secs() > 20 {
                    let _ = child.kill();
                    panic!("Second process timed out")
                }
                std::thread::sleep(std::time::Duration::from_millis(10))
            }
            assert!(clicked);
            assert!(host.items().is_empty());
            // A second tray owner returns while a private client stays registered.
            let foreign = CreateWindowExW(
                WS_EX_TOOLWINDOW,
                SHELL,
                w!("Returning shell fixture"),
                WS_POPUP,
                0,
                0,
                0,
                0,
                None,
                None,
                Some(HINSTANCE(GetModuleHandleW(std::ptr::null()))),
                None,
            )
            .unwrap();
            assert!(host.local(
                private,
                LoadIconW(None, IDI_INFORMATION).unwrap(),
                WM_APP + 88
            ));
            let registered = host.items()[0].key.clone();
            assert!(host.refresh(std::time::Instant::now()));
            assert!(host.shell.is_none() && host.has_external());
            assert_eq!(host.items()[0].key, registered);
            assert_eq!(crate::taskbar::native(), Some(foreign));
            DestroyWindow(foreign).unwrap();
            assert!(host.refresh(std::time::Instant::now()));
            assert_eq!(host.items()[0].key, registered);
        })
        .join();
        unsafe {
            CloseDesktop(desktop);
        }
        result.unwrap();
    }
    #[test]
    #[ignore = "Child process for native_shell_cycle only"]
    fn another_process() {
        use windows_sys::Win32::System::StationsAndDesktops::*;
        let pid = std::env::var("RUSTBAR_TEST_HOST")
            .unwrap()
            .parse::<u32>()
            .unwrap();
        let name = format!("RustBar.TrayTest.{pid}\0")
            .encode_utf16()
            .collect::<Vec<_>>();
        let desk = unsafe { OpenDesktopW(name.as_ptr(), 0, 0, 0x01ff) };
        assert!(!desk.is_null());
        let raw = desk as usize;
        let result = std::thread::spawn(move || unsafe {
            assert_ne!(SetThreadDesktop(raw as _), 0);
            let host = crate::taskbar::native().unwrap();
            assert_eq!(owner(host.0 as isize), pid);
            let h = CreateWindowExW(
                WS_EX_TOOLWINDOW,
                w!("STATIC"),
                w!("RustBar child client"),
                WS_POPUP,
                0,
                0,
                0,
                0,
                None,
                None,
                None,
                None,
            )
            .unwrap();
            let mut n = NOTIFYICONDATAW {
                cbSize: size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: h,
                uID: 89,
                uFlags: NIF_ICON | NIF_TIP | NIF_MESSAGE,
                uCallbackMessage: WM_APP + 109,
                hIcon: LoadIconW(None, IDI_WARNING).unwrap(),
                ..Default::default()
            };
            n.szTip[..5].copy_from_slice(&[67, 114, 111, 115, 115]);
            assert!(Shell_NotifyIconW(NIM_ADD, &n).as_bool());
            let restart=RegisterWindowMessageW(w!("TaskbarCreated"));
            let mut m=MSG::default();
            let mut restored=false;
            loop{
                assert!(GetMessageW(&mut m,Some(h),0,0).as_bool());
                if m.message==restart{
                    assert!(Shell_NotifyIconW(NIM_ADD,&n).as_bool());
                    restored=true;
                }else if m.message==WM_APP+109{break}
                else{DispatchMessageW(&m);}
            }
            assert!(restored);
            eprintln!("Windows-only client registered before host replacement, re-registered and received callback");
            assert_eq!(m.wParam.0, 89);
            assert_eq!(m.lParam.0, WM_LBUTTONDOWN as isize);
            let _ = DestroyWindow(h);
        })
        .join();
        unsafe {
            CloseDesktop(desk);
        }
        result.unwrap()
    }
}
