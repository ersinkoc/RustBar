//! Non-activating desktop peek. Never minimize, hide, reorder or focus source windows.
use std::{cell::Cell, path::PathBuf};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::{Dwm::*, Gdi::*},
        UI::{Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
    },
    core::{BOOL, w},
};
const TIMER: usize = 0x5b71;
const DRAG: u32 = WM_APP + 261;
#[derive(Clone, Copy)]
struct Grip {
    window: isize,
    rect: RECT,
    top: bool,
    scale: f32,
}
thread_local! {
 static GRIP:Cell<Option<Grip>>=const{Cell::new(None)};
 static PULL:Cell<Option<Pull>>=const{Cell::new(None)};
 static FILE:Cell<Option<PathBuf>>=const{Cell::new(None)};
}
pub fn clear_grip() {
    GRIP.set(None)
}
pub fn grip(window: isize, rect: RECT, top: bool, scale: f32) {
    GRIP.set(Some(Grip {
        window,
        rect,
        top,
        scale,
    }))
}
pub fn start_drag(window: isize, path: PathBuf) {
    FILE.set(Some(path));
    if unsafe { PostMessageW(Some(HWND(window as _)), DRAG, WPARAM(0), LPARAM(0)) }.is_err() {
        FILE.set(None)
    }
}
struct Overlay {
    window: HWND,
    thumbs: Vec<isize>,
}
impl Drop for Overlay {
    fn drop(&mut self) {
        unsafe {
            for h in self.thumbs.drain(..) {
                let _ = DwmUnregisterThumbnail(h);
            }
            let _ = DestroyWindow(self.window);
        }
    }
}
unsafe extern "system" fn collect(h: HWND, data: LPARAM) -> BOOL {
    unsafe {
        if !IsWindowVisible(h).as_bool()
            || IsIconic(h).as_bool()
            || h == GetShellWindow()
            || crate::desktop::owner(h) == std::process::id()
            || GetWindowLongPtrW(h, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0 != 0
        {
            return BOOL(1);
        }
        let mut hidden = 0u32;
        if DwmGetWindowAttribute(h, DWMWA_CLOAKED, (&raw mut hidden).cast(), 4).is_err()
            || hidden != 0
        {
            return BOOL(1);
        }
        let rows = &mut *(data.0 as *mut Vec<HWND>);
        if rows.len() < 128 {
            rows.push(h)
        }
        BOOL(1)
    }
}
fn clipped(area: RECT, r: RECT) -> Option<(RECT, RECT)> {
    let x = area.left.max(r.left);
    let y = area.top.max(r.top);
    let u = area.right.min(r.right);
    let v = area.bottom.min(r.bottom);
    if x >= u || y >= v {
        return None;
    }
    let rect = |dx, dy| RECT {
        left: x - dx,
        top: y - dy,
        right: u - dx,
        bottom: v - dy,
    };
    Some((rect(area.left, area.top), rect(r.left, r.top)))
}
impl Overlay {
    fn create(owner: HWND, area: RECT, front: HWND, sources: &[HWND]) -> Option<Self> {
        unsafe {
            let window = CreateWindowExW(
                WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_TRANSPARENT,
                w!("STATIC"),
                w!("RustBar Desktop Peek"),
                WS_POPUP | WINDOW_STYLE(4),
                area.left,
                area.top,
                area.right - area.left,
                area.bottom - area.top,
                None,
                None,
                None,
                None,
            )
            .ok()?;
            let mut overlay = Self {
                window,
                thumbs: vec![],
            };
            for &source in sources.iter().rev() {
                if source == front || source == owner || source.0.is_null() {
                    continue;
                }
                let mut bounds = RECT::default();
                if GetWindowRect(source, &mut bounds).is_err() {
                    continue;
                }
                let Some((dest, crop)) = clipped(area, bounds) else {
                    continue;
                };
                let Ok(handle) = DwmRegisterThumbnail(window, source) else {
                    continue;
                };
                let props = DWM_THUMBNAIL_PROPERTIES {
                    dwFlags: DWM_TNP_RECTDESTINATION
                        | DWM_TNP_RECTSOURCE
                        | DWM_TNP_VISIBLE
                        | DWM_TNP_OPACITY,
                    rcDestination: dest,
                    rcSource: crop,
                    opacity: 255,
                    fVisible: true.into(),
                    ..Default::default()
                };
                if DwmUpdateThumbnailProperties(handle, &props).is_ok() {
                    overlay.thumbs.push(handle)
                } else {
                    let _ = DwmUnregisterThumbnail(handle);
                }
            }
            if overlay.thumbs.is_empty() {
                return None;
            }
            SetWindowPos(
                window,
                Some(owner),
                0,
                0,
                0,
                0,
                SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
            )
            .ok()?;
            Some(overlay)
        }
    }
    fn desktop(owner: HWND) -> Option<Self> {
        unsafe {
            let mut monitor = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            if !GetMonitorInfoW(
                MonitorFromWindow(owner, MONITOR_DEFAULTTONEAREST),
                &mut monitor,
            )
            .as_bool()
            {
                return None;
            }
            let mut sources = Vec::<HWND>::new();
            EnumWindows(Some(collect), LPARAM((&raw mut sources) as isize)).ok()?;
            let front = sources.iter().copied().find(|h| {
                let mut rect = RECT::default();
                GetWindowRect(*h, &mut rect).is_ok() && clipped(monitor.rcWork, rect).is_some()
            })?;
            sources.push(GetShellWindow());
            Self::create(owner, monitor.rcWork, front, &sources)
        }
    }
}
struct Pull {
    grip: Grip,
    start: i32,
    foreground: HWND,
    overlay: Option<Overlay>,
}
fn distance(start: i32, y: i32, top: bool, scale: f32) -> bool {
    let delta = if top { y - start } else { start - y };
    delta as f32 >= 18. * scale
}
fn finish(h: HWND) {
    let active = PULL.take();
    if active.is_none() {
        return;
    }
    unsafe {
        let _ = KillTimer(Some(h), TIMER);
        if GetCapture() == h {
            let _ = ReleaseCapture();
        }
    }
    drop(active)
}
fn contains(h: HWND) -> Option<(Grip, POINT)> {
    let g = GRIP.get().filter(|g| g.window == h.0 as isize)?;
    let mut p = POINT::default();
    unsafe {
        GetCursorPos(&mut p).ok()?;
        let mut client = p;
        if !ScreenToClient(h, &mut client).as_bool() {
            return None;
        }
        ((g.rect.left..g.rect.right).contains(&client.x)
            && (g.rect.top..g.rect.bottom).contains(&client.y))
        .then_some((g, p))
    }
}
unsafe extern "system" fn callback(
    h: HWND,
    m: u32,
    w: WPARAM,
    l: LPARAM,
    _: usize,
    _: usize,
) -> LRESULT {
    unsafe {
        match m {
            WM_MOUSEACTIVATE if contains(h).is_some() => return LRESULT(MA_NOACTIVATE as isize),
            WM_LBUTTONDOWN if let Some((grip, p)) = contains(h) => {
                finish(h);
                let foreground = GetForegroundWindow();
                let _ = SetCapture(h);
                if GetCapture() == h {
                    PULL.set(Some(Pull {
                        grip,
                        start: p.y,
                        foreground,
                        overlay: None,
                    }));
                    if SetTimer(Some(h), TIMER, 16, None) == 0 {
                        finish(h)
                    }
                }
                return LRESULT(0);
            }
            WM_TIMER if w.0 == TIMER => {
                if let Some(mut state) = PULL.take() {
                    let mut p = POINT::default();
                    let stop = GetCapture() != h
                        || GetForegroundWindow() != state.foreground
                        || GetAsyncKeyState(VK_LBUTTON.0 as i32) >= 0
                        || GetAsyncKeyState(VK_ESCAPE.0 as i32) < 0
                        || GetCursorPos(&mut p).is_err()
                        || GRIP.get().is_none();
                    if !stop
                        && state.overlay.is_none()
                        && distance(state.start, p.y, state.grip.top, state.grip.scale)
                    {
                        state.overlay = Overlay::desktop(h);
                        if state.overlay.is_none() {
                            PULL.set(Some(state));
                            finish(h);
                            return LRESULT(0);
                        }
                    }
                    PULL.set(Some(state));
                    if stop || GetCapture() != h {
                        finish(h)
                    }
                }
                return LRESULT(0);
            }
            WM_LBUTTONUP | WM_CAPTURECHANGED | WM_CANCELMODE | WM_KILLFOCUS | WM_NCDESTROY => {
                finish(h)
            }
            WM_KEYDOWN if w.0 == VK_ESCAPE.0 as usize => finish(h),
            DRAG => {
                if let Some(path) = FILE.take()
                    && GetAsyncKeyState(VK_LBUTTON.0 as i32) < 0
                {
                    let _ = crate::recent::drag(h, &path);
                }
                return LRESULT(0);
            }
            _ => {}
        }
        DefSubclassProc(h, m, w, l)
    }
}
pub fn install(window: isize) {
    unsafe {
        let _ = SetWindowSubclass(HWND(window as _), Some(callback), 0x5b70, 0);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn direction_threshold_and_negative_monitor_coordinates() {
        assert!(!distance(20, 40, true, 1.5));
        assert!(distance(20, 48, true, 1.5));
        assert!(distance(800, 764, false, 2.));
        assert!(!distance(800, 840, false, 1.));
        let (dest, src) = clipped(
            RECT {
                left: -1000,
                top: 0,
                right: 0,
                bottom: 800,
            },
            RECT {
                left: -1100,
                top: 20,
                right: -400,
                bottom: 500,
            },
        )
        .unwrap();
        assert_eq!(
            (dest.left, dest.right, src.left, src.right),
            (0, 600, 100, 700)
        );
    }
    #[test]
    #[ignore = "Uses a disposable Win32 desktop and three fixture windows"]
    fn native_peek_lifecycle() {
        assert_eq!(std::env::var("RUSTBAR_PRIVATE_BENCH").as_deref(), Ok("1"));
        unsafe {
            let create = || {
                CreateWindowExW(
                    WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                    w!("STATIC"),
                    w!("Peek fixture"),
                    WS_POPUP,
                    40,
                    40,
                    400,
                    260,
                    None,
                    None,
                    None,
                    None,
                )
                .unwrap()
            };
            let back = create();
            let front = create();
            let owner = create();
            for window in [back, front, owner] {
                let _ = ShowWindow(window, SW_SHOWNOACTIVATE);
            }
            install(owner.0 as isize);
            let area = RECT {
                left: 0,
                top: 0,
                right: 640,
                bottom: 400,
            };
            let before = GetForegroundWindow();
            let neighbor = GetWindow(front, GW_HWNDNEXT).unwrap();
            assert_eq!(neighbor, back);
            for msg in [WM_LBUTTONUP, WM_KEYDOWN, WM_CAPTURECHANGED, WM_CANCELMODE] {
                let overlay =
                    Overlay::create(owner, area, front, &[front, back]).expect("DWM overlay");
                assert_eq!(overlay.thumbs.len(), 1);
                let preview = overlay.window;
                assert!(IsWindowVisible(preview).as_bool());
                assert_eq!(GetForegroundWindow(), before);
                PULL.set(Some(Pull {
                    grip: Grip {
                        window: owner.0 as isize,
                        rect: area,
                        top: false,
                        scale: 1.,
                    },
                    start: 0,
                    foreground: before,
                    overlay: Some(overlay),
                }));
                let _ = SendMessageW(
                    owner,
                    msg,
                    Some(WPARAM(VK_ESCAPE.0 as usize)),
                    Some(LPARAM(0)),
                );
                assert!(!IsWindow(Some(preview)).as_bool());
                assert_eq!(GetForegroundWindow(), before);
                assert_eq!(GetWindow(front, GW_HWNDNEXT).unwrap(), neighbor);
                for h in [back, front] {
                    assert!(!IsIconic(h).as_bool() && IsWindowVisible(h).as_bool())
                }
            }
            for h in [owner, front, back] {
                let _ = DestroyWindow(h);
            }
        }
    }
}
