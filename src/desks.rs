//! Windows virtual desktops. Resolve actions by ID even when desktop order changes.
use crate::Bar;
use gpui::Context;
use std::time::{Duration, Instant};
use windows_vd::{Win32::Foundation::HWND, core::GUID};
type Result<T> = std::result::Result<T, &'static str>;
const FAILED: &str = "Desktop action unavailable";
#[derive(Clone, Debug)]
pub struct Desk {
    pub id: GUID,
    pub name: String,
    pub current: bool,
}
#[derive(Default)]
pub struct Manager {
    pub list: Vec<Desk>,
    pub busy: bool,
    pub pinned: bool,
    shell_visible: bool,
    pub art: Vec<std::sync::Arc<gpui::RenderImage>>,
    loading_art: bool,
    pub next: Option<Instant>,
    pub error: Option<&'static str>,
    pub rename: Option<(GUID, String)>,
    pub remove: Option<GUID>,
    pub page: usize,
}
#[derive(Clone)]
pub enum Command {
    Read,
    PinBar(isize, bool),
    Create,
    Switch(GUID),
    Rename(GUID, String),
    Remove(GUID, GUID),
    Move(GUID, isize, u32),
}
// GPUI popups are tool windows and have no virtual desktop application view.
// Let the shell register our own window while pinned, then restore its normal role.
fn shell_role(id: isize, app: bool) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    unsafe {
        let hwnd = id as *mut std::ffi::c_void;
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid != std::process::id() {
            return false;
        }
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let role = if app {
            WS_EX_APPWINDOW
        } else {
            WS_EX_TOOLWINDOW
        };
        let new = (style & !((WS_EX_APPWINDOW | WS_EX_TOOLWINDOW) as isize)) | role as isize;
        if new == style {
            return true;
        }
        let visible = IsWindowVisible(hwnd) != 0;
        if visible {
            ShowWindow(hwnd, SW_HIDE);
        }
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, new);
        if visible {
            ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        }
        GetWindowLongPtrW(hwnd, GWL_EXSTYLE) & role as isize != 0
    }
}
fn snapshot() -> Result<Vec<Desk>> {
    let current = winvd::get_current_desktop()
        .and_then(|d| d.get_id())
        .map_err(|_| FAILED)?;
    let desks = winvd::get_desktops().map_err(|_| FAILED)?;
    let mut list = Vec::new();
    for d in desks {
        let id = d.get_id().map_err(|_| FAILED)?;
        list.push(Desk {
            id,
            name: d.get_name().unwrap_or_default(),
            current: id == current,
        });
    }
    if !list.iter().any(|d| d.current) {
        return Err(FAILED);
    }
    Ok(list)
}
fn execute(command: Command) -> Result<Vec<Desk>> {
    let desks = snapshot()?;
    let resolve = |id| desks.iter().find(|d| d.id == id).ok_or("Desktop changed");
    match command {
        Command::Read => return Ok(desks),
        Command::PinBar(id, pin) => {
            let mut pid = 0;
            unsafe {
                windows::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId(
                    windows::Win32::Foundation::HWND(id as _),
                    Some(&mut pid),
                );
            }
            if pid != std::process::id() {
                return Err(FAILED);
            }
            let h = HWND(id as _);
            if pin {
                winvd::pin_window(h)
            } else {
                winvd::unpin_window(h)
            }
            .map_err(|_| FAILED)?;
        }
        Command::Create => {
            winvd::create_desktop().map_err(|_| FAILED)?;
        }
        Command::Switch(id) => {
            resolve(id)?;
            winvd::switch_desktop(id).map_err(|_| FAILED)?
        }
        Command::Rename(id, name) => {
            resolve(id)?;
            let name = name.trim();
            if name.is_empty() || name.chars().count() > 40 || name.chars().any(char::is_control) {
                return Err("Invalid name");
            }
            winvd::get_desktop(id).set_name(name).map_err(|_| FAILED)?
        }
        Command::Remove(id, fallback) => {
            if resolve(id)?.current || !resolve(fallback)?.current || id == fallback {
                return Err("Desktop changed");
            }
            winvd::remove_desktop(id, fallback).map_err(|_| FAILED)?
        }
        Command::Move(id, handle, pid) => {
            if resolve(id)?.current || handle == 0 || pid == 0 {
                return Err("Desktop changed");
            }
            let mut owner = 0;
            unsafe {
                windows::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId(
                    windows::Win32::Foundation::HWND(handle as _),
                    Some(&mut owner),
                );
            }
            let h = HWND(handle as _);
            if owner != pid
                || !winvd::is_window_on_current_desktop(h).unwrap_or(false)
                || winvd::is_pinned_window(h).unwrap_or(false)
                || winvd::is_pinned_app(h).unwrap_or(false)
            {
                return Err("Window unavailable");
            }
            winvd::move_window_to_desktop(id, &h).map_err(|_| FAILED)?;
        }
    }
    snapshot()
}
impl Bar {
    pub(crate) fn desktop_command(&mut self, command: Command, cx: &mut Context<Self>) {
        let own = self.id;
        let state = &mut self.tools.desks;
        if state.art.is_empty() && !state.loading_art {
            state.loading_art = true;
            cx.spawn(async move |this, cx| {
                let images = cx
                    .background_executor()
                    .spawn(async {
                        [
                            include_bytes!("../assets/metro.png").as_slice(),
                            include_bytes!("../assets/aurora.png"),
                            include_bytes!("../assets/coast.png"),
                            include_bytes!("../assets/orbit.png"),
                        ]
                        .into_iter()
                        .filter_map(|bytes| {
                            let mut pixels = image::load_from_memory(bytes)
                                .ok()?
                                .thumbnail(490, 196)
                                .into_rgba8();
                            for p in pixels.pixels_mut() {
                                p.0.swap(0, 2)
                            }
                            Some(std::sync::Arc::new(gpui::RenderImage::new([
                                image::Frame::new(pixels),
                            ])))
                        })
                        .collect()
                    })
                    .await;
                let _ = this.update(cx, |bar, cx| {
                    bar.tools.desks.art = images;
                    cx.notify()
                });
            })
            .detach();
        }
        if state.busy {
            return;
        }
        #[cfg(feature = "visual-tests")]
        if std::env::args().any(|a| a == "--sample-shell-unavailable") {
            state.list.clear();
            state.error = Some(FAILED);
            state.next = Some(Instant::now() + Duration::from_secs(60));
            return;
        }
        #[cfg(feature = "visual-tests")]
        if std::env::args().any(|a| a == "--sample-windows") {
            state.list = ["Studio", "Development", "Research", "Personal"]
                .into_iter()
                .enumerate()
                .map(|(i, name)| Desk {
                    id: GUID::from_u128(i as u128 + 1),
                    name: name.into(),
                    current: i == 1,
                })
                .collect();
            state.next = Some(Instant::now() + Duration::from_secs(60));
            return;
        }
        let registering =
            matches!(command,Command::PinBar(id,true) if id==own) && !state.shell_visible;
        if registering {
            if !shell_role(own, true) {
                state.error = Some(FAILED);
                cx.notify();
                return;
            }
            state.shell_visible = true;
        }
        let read = matches!(command, Command::Read);
        state.busy = true;
        if !read {
            state.error = None;
            state.remove = None;
            state.rename = None
        }
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    if registering {
                        for _ in 0..15 {
                            if winvd::is_pinned_window(HWND(own as _)).is_ok() {
                                break;
                            }
                            std::thread::sleep(Duration::from_millis(25));
                        }
                    }
                    let result = execute(command);
                    (result, winvd::is_pinned_window(HWND(own as _)).ok())
                })
                .await;
            let _ = this.update(cx, |bar, cx| {
                let s = &mut bar.tools.desks;
                s.busy = false;
                s.next = Some(Instant::now() + Duration::from_secs(3));
                if let Some(pinned) = result.1 {
                    s.pinned = pinned;
                }
                if s.shell_visible
                    && (result.1 == Some(false)
                        || (registering && result.0.is_err() && result.1.is_none()))
                    && shell_role(own, false)
                {
                    s.shell_visible = false;
                    s.pinned = false;
                }
                match result.0 {
                    Ok(list) => {
                        if s.list.is_empty() {
                            s.error = None
                        }
                        if !read || s.list.is_empty() {
                            s.page = list.iter().position(|d| d.current).unwrap_or(0) / 4;
                        }
                        if list.len() > s.list.len() && !s.list.is_empty() {
                            s.page = (list.len() - 1) / 4
                        }
                        s.list = list;
                        s.page = s.page.min(s.list.len().saturating_sub(1) / 4);
                    }
                    Err(e) => {
                        s.error = Some(e);
                        if read {
                            s.list.clear()
                        }
                    }
                }
                cx.notify()
            });
        })
        .detach()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Read-only shell inventory"]
    fn read_desks() {
        let list = snapshot().unwrap();
        assert_eq!(list.iter().filter(|d| d.current).count(), 1);
        eprintln!("Windows desktops detected: {}", list.len());
        assert!(execute(Command::Switch(GUID::zeroed())).is_err());
    }
    #[test]
    #[ignore = "Moves only a temporary test window between two non-destructive targets"]
    fn move_fixture() {
        use windows::{Win32::UI::WindowsAndMessaging::*, core::w};
        let list = snapshot().unwrap();
        let other = list
            .iter()
            .find(|d| !d.current)
            .expect("Requires a second desktop");
        let h = unsafe {
            CreateWindowExW(
                WS_EX_NOACTIVATE | WS_EX_APPWINDOW,
                w!("STATIC"),
                w!("RustBar move test"),
                WS_POPUP | WS_VISIBLE,
                -30000,
                -30000,
                48,
                48,
                None,
                None,
                None,
                None,
            )
        }
        .unwrap();
        std::thread::sleep(Duration::from_millis(450));
        let pin = execute(Command::PinBar(h.0 as isize, true)).is_ok()
            && winvd::is_pinned_window(HWND(h.0)).unwrap_or(false);
        let unpin = execute(Command::PinBar(h.0 as isize, false)).is_ok()
            && !winvd::is_pinned_window(HWND(h.0)).unwrap_or(true);
        let result = execute(Command::Move(other.id, h.0 as isize, std::process::id()));
        let moved = winvd::get_desktop_by_window(HWND(h.0)).and_then(|d| d.get_id());
        unsafe { DestroyWindow(h).unwrap() };
        result.unwrap();
        assert_eq!(moved.unwrap(), other.id);
        assert!(pin && unpin)
    }
    #[test]
    #[ignore = "Creates, renames and removes only a temporary empty desktop"]
    fn temporary_desktop() {
        let before = snapshot().unwrap();
        let fallback = before.iter().find(|d| d.current).unwrap().id;
        let temp = winvd::create_desktop().unwrap().get_id().unwrap();
        assert!(!before.iter().any(|d| d.id == temp));
        let result = execute(Command::Rename(temp, "RustBar local test".into()));
        let after = execute(Command::Remove(temp, fallback)).unwrap();
        assert!(
            result
                .unwrap()
                .iter()
                .any(|d| d.id == temp && d.name == "RustBar local test")
        );
        assert!(!after.iter().any(|d| d.id == temp));
        assert!(before.iter().all(|d| after.iter().any(|a| a.id == d.id)));
    }
}
