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
    sequence: u64,
    notices: std::collections::VecDeque<String>,
}
#[derive(Clone, PartialEq, Eq)]
enum Key {
    Window(isize, u32),
    Guid([u8; 16]),
}
struct Entry {
    key: Key,
    serial: u64,
    hwnd: isize,
    pid: u32,
    id: u32,
    callback: u32,
    version: u32,
    hidden: bool,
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
    fn apply(&mut self, p: Packet) -> bool {
        let pid = owner(p.hwnd);
        if pid == 0 {
            return false;
        }
        let found = self.icons.iter().position(|v| v.key == p.key);
        if let Some(i) = found
            && (self.icons[i].pid != pid || self.icons[i].hwnd != p.hwnd)
        {
            return false;
        }
        match p.op {
            0 | 1 => {
                if p.flags & NIF_MESSAGE.0 != 0 && !(WM_USER..=0xffff).contains(&p.callback) {
                    return false;
                }
                let index = match found {
                    Some(i) if p.op == 1 => i,
                    None if p.op == 0 && self.icons.len() < CAPACITY => {
                        self.sequence = self.sequence.wrapping_add(1);
                        self.icons.push(Entry {
                            key: p.key,
                            serial: self.sequence,
                            hwnd: p.hwnd,
                            pid,
                            id: p.id,
                            callback: 0,
                            version: 0,
                            hidden: false,
                            title: String::new(),
                            picture: None,
                        });
                        self.icons.len() - 1
                    }
                    _ => return false,
                };
                if !p.info.is_empty() {
                    if self.notices.len() >= 24 {
                        self.notices.pop_front();
                    }
                    self.notices.push_back(p.info)
                }
                let e = &mut self.icons[index];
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
                    e.picture = crate::desktop::render_icon(HICON(p.icon as _))
                }
                true
            }
            2 => {
                if let Some(i) = found {
                    self.icons.remove(i);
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
                key: e.identity(),
                name: if e.title.is_empty() {
                    format!("App {} · {}", e.pid, e.id)
                } else {
                    e.title.clone()
                },
                crop: RECT::default(),
                overflow: false,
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
                let ok =
                    REGISTRY.with(|state| state.try_borrow_mut().is_ok_and(|mut s| s.apply(p)));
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
    window: HWND,
    pub standard: bool,
}
impl Host {
    pub fn start() -> Option<Self> {
        let standard = crate::taskbar::native().is_none();
        let name = if standard { SHELL } else { PRIVATE };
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
            if standard && !cfg!(test) {
                let created = RegisterWindowMessageW(w!("TaskbarCreated"));
                if created != 0 {
                    let _ = PostMessageW(Some(HWND_BROADCAST), created, WPARAM(0), LPARAM(0));
                }
            }
            Some(Self { window, standard })
        }
    }
    pub fn local(&self, window: HWND, icon: HICON, callback: u32) -> bool {
        let hwnd = window.0 as isize;
        REGISTRY.with(|s| {
            s.borrow_mut().apply(Packet {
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
            })
        })
    }
    pub fn drain_notices(&self) -> Vec<String> {
        REGISTRY.with(|s| s.borrow_mut().notices.drain(..).collect())
    }
    pub fn items(&self) -> Vec<Item> {
        REGISTRY.with(|s| s.borrow_mut().items())
    }
    pub fn click(&self, key: &Identity, context: bool) -> bool {
        REGISTRY.with(|s| s.borrow().click(key, context))
    }
}
impl Drop for Host {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.window);
        }
        REGISTRY.with(|s| {
            let mut registry = s.borrow_mut();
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
            let host = Host::start().unwrap();
            assert!(host.standard);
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
            let first = host.items().pop().unwrap();
            assert_eq!(first.name, "Alpha");
            assert!(first.picture.is_some());
            n.Anonymous.uVersion = 4;
            assert!(Shell_NotifyIconW(NIM_SETVERSION, &n).as_bool());
            n.uFlags = NIF_TIP;
            n.szTip[0] = 66;
            assert!(Shell_NotifyIconW(NIM_MODIFY, &n).as_bool());
            let item = host.items().pop().unwrap();
            assert_eq!(item.name, "Blpha");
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
            n.uFlags = NIF_INFO;
            n.szInfo[0] = 65;
            assert!(Shell_NotifyIconW(NIM_MODIFY, &n).as_bool());
            assert_eq!(host.drain_notices(), vec!["A"]);
            n.uFlags = NIF_STATE;
            n.dwStateMask = NIS_HIDDEN;
            n.dwState = NIS_HIDDEN;
            assert!(Shell_NotifyIconW(NIM_MODIFY, &n).as_bool());
            assert!(host.items().is_empty());
            n.dwState = NOTIFY_ICON_STATE(0);
            assert!(Shell_NotifyIconW(NIM_MODIFY, &n).as_bool());
            assert_eq!(host.items().len(), 1);
            assert!(Shell_NotifyIconW(NIM_DELETE, &n).as_bool());
            assert!(host.items().is_empty());
            assert!(!host.click(&first.key, false));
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
            loop {
                let mut m = MSG::default();
                while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                    DispatchMessageW(&m);
                }
                if !clicked && let Some(item) = host.items().first() {
                    assert_eq!(item.name, "Cross");
                    assert!(item.picture.is_some());
                    assert!(host.click(&item.key, false));
                    clicked = true;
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
            let mut m = MSG::default();
            assert!(GetMessageW(&mut m, Some(h), WM_APP + 109, WM_APP + 109).as_bool());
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
