//! Explorer stays composited under the dock, so tray providers and native
//! overflow menus remain available. No persisted shell changes to recover.
use windows::{
    Win32::{Foundation::*, UI::WindowsAndMessaging::*},
    core::w,
};

pub fn native() -> Option<HWND> {
    unsafe { FindWindowW(w!("Shell_TrayWnd"), None).ok() }
}
pub fn restore() {
    // Limit this request to top-level windows owned by this executable.
    if let Some(ours) = crate::desktop::executable(std::process::id()) {
        unsafe {
            let mut last = None;
            while let Ok(h) = FindWindowExW(None, last, None, w!("RustBar")) {
                if Some(h) == last {
                    break;
                }
                last = Some(h);
                let mut pid = 0;
                GetWindowThreadProcessId(h, Some(&mut pid));
                if crate::desktop::executable(pid).as_ref() == Some(&ours) {
                    let _ = PostMessageW(Some(h), crate::shell::RESTORE, WPARAM(0), LPARAM(0));
                }
            }
        }
    }
    if let Some(h) = native()
        && !unsafe { IsWindowVisible(h) }.as_bool()
    {
        unsafe {
            let _ = ShowWindowAsync(h, SW_SHOWNOACTIVATE);
        }
    }
}
pub struct Lease {
    pub bounds: RECT,
    source: isize,
}
impl Lease {
    pub fn standalone(screen: crate::desktop::Screen) -> Self {
        let mut bounds = screen.work;
        bounds.top = bounds.bottom - (52. * screen.scale).round() as i32;
        Self { bounds, source: 0 }
    }
    pub fn acquire() -> Option<Self> {
        let h = native()?;
        let mut bounds = RECT::default();
        unsafe { GetWindowRect(h, &mut bounds).ok()? }
        let screen = crate::desktop::screens()[0];
        let height = (bounds.bottom - bounds.top) as f32 / screen.scale;
        if !(40.0..=96.0).contains(&height)
            || (bounds.top - screen.work.bottom).abs() > 3
            || !unsafe { IsWindowVisible(h) }.as_bool()
        {
            return None;
        }
        Some(Self {
            bounds,
            source: h.0 as isize,
        })
    }
    pub fn healthy(&self) -> bool {
        if self.source == 0 {
            return true;
        }
        let mut rect = RECT::default();
        native().is_some_and(|h| unsafe {
            self.source == h.0 as isize
                && IsWindowVisible(h).as_bool()
                && GetWindowRect(h, &mut rect).is_ok()
                && rect == self.bounds
        })
    }
    pub fn covered_by_explorer(&self) -> bool {
        if self.source == 0 {
            return false;
        }
        let p = POINT {
            x: self.bounds.left + 12,
            y: (self.bounds.top + self.bounds.bottom) / 2,
        };
        unsafe { GetAncestor(WindowFromPoint(p), GA_ROOT).0 as isize == self.source }
    }
}
thread_local! {pub static AREA:std::cell::Cell<Option<RECT>>=const{std::cell::Cell::new(None)};}
