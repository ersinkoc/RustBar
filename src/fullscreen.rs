//! Foreground coverage is independent of the dock's ordinary auto-hide mode.
use crate::desktop::{self, Screen};
use std::{mem::size_of, sync::LazyLock};
use windows::Win32::{
    Foundation::{HWND, POINT, RECT},
    Graphics::{Dwm::*, Gdi::*},
    UI::WindowsAndMessaging::*,
};

static KEEP_VISIBLE: LazyLock<bool> = LazyLock::new(|| {
    std::env::args_os().any(|a| a == "--show-dock" || a == "--visual-test" || a == "--bench-idle")
});

fn covers(client: RECT, monitor: RECT) -> bool {
    monitor.left < monitor.right
        && monitor.top < monitor.bottom
        && client.left <= monitor.left
        && client.top <= monitor.top
        && client.right >= monitor.right
        && client.bottom >= monitor.bottom
}

fn client_bounds(h: HWND) -> Option<RECT> {
    let mut rect = RECT::default();
    let mut origin = POINT::default();
    unsafe {
        GetClientRect(h, &mut rect).ok()?;
        ClientToScreen(h, &mut origin).ok().ok()?;
    }
    Some(RECT {
        left: origin.x,
        top: origin.y,
        right: origin.x.checked_add(rect.right)?,
        bottom: origin.y.checked_add(rect.bottom)?,
    })
}

fn physical_bounds(work: RECT) -> Option<RECT> {
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    unsafe {
        let monitor = MonitorFromRect(&work, MONITOR_DEFAULTTONULL);
        GetMonitorInfoW(monitor, &mut info)
            .as_bool()
            .then_some(info.rcMonitor)
    }
}

pub fn active(screen: Screen) -> bool {
    if *KEEP_VISIBLE {
        return false;
    }
    unsafe {
        let h = GetForegroundWindow();
        // Non-input desktops do not own the active foreground queue.
        // The isolated regression test substitutes only the fixture handle.
        #[cfg(feature = "visual-tests")]
        let h = if std::env::var_os("RUSTBAR_PRIVATE_BENCH").is_some()
            && std::env::args().any(|a| a == "--smart-fixture")
        {
            FindWindowW(
                windows::core::w!("Static"),
                windows::core::w!("RustBar coverage fixture"),
            )
            .unwrap_or_default()
        } else {
            h
        };
        if h.0.is_null()
            || h == GetShellWindow()
            || h == GetDesktopWindow()
            || IsIconic(h).as_bool()
            || !IsWindowVisible(h).as_bool()
        {
            return false;
        }
        let pid = desktop::owner(h);
        if pid == 0 || pid == std::process::id() {
            return false;
        }
        let Some(client) = client_bounds(h) else {
            return false;
        };
        if !covers(client, screen.work) {
            return false;
        }
        if !physical_bounds(screen.work).is_some_and(|bounds| covers(client, bounds)) {
            return false;
        }
        let mut class = [0u16; 128];
        let len = GetClassNameW(h, &mut class);
        if matches!(
            String::from_utf16_lossy(&class[..len as usize]).as_str(),
            "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
        ) {
            return false;
        }
        let mut cloaked = 0u32;
        let _ = DwmGetWindowAttribute(
            h,
            DWMWA_CLOAKED,
            (&raw mut cloaked).cast(),
            size_of::<u32>() as u32,
        );
        cloaked == 0 && !desktop::shell_host(pid)
    }
}

// Keep GPUI's window and the underlying Explorer taskbar intact.
pub fn set_hidden(id: isize, hidden: bool) -> bool {
    let hwnd = HWND(id as _);
    if desktop::owner(hwnd) != std::process::id() {
        return false;
    }
    let flag = if hidden {
        SWP_HIDEWINDOW
    } else {
        SWP_SHOWWINDOW
    };
    unsafe {
        SetWindowPos(
            hwnd,
            None,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | flag,
        )
        .is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn physical_coverage() {
        let a = RECT {
            left: 0,
            top: 0,
            right: 3840,
            bottom: 2160,
        };
        let b = RECT {
            left: -1920,
            top: 200,
            right: 0,
            bottom: 1280,
        };
        assert!(covers(a, a));
        assert!(!covers(RECT { bottom: 2112, ..a }, a));
        assert!(!covers(RECT { top: 1, ..a }, a));
        assert!(covers(b, b));
        assert!(!covers(a, b));
        let span = RECT { left: -1920, ..a };
        assert!(covers(span, a) && covers(span, b));
        assert!(!covers(span, RECT::default()));
    }
    #[test]
    fn native_work_area_is_not_fullscreen() {
        let screen = desktop::screens()[0];
        let bounds = physical_bounds(screen.work).unwrap();
        let work = RECT {
            bottom: bounds.bottom - 40,
            ..bounds
        };
        assert_eq!(physical_bounds(work), Some(bounds));
        assert!(!covers(work, bounds));
        assert!(covers(bounds, physical_bounds(work).unwrap()));
    }
    #[test]
    fn native_visibility_round_trip() {
        use windows::core::w;
        unsafe {
            let h = CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                w!("STATIC"),
                w!("RustBar visibility fixture"),
                WS_POPUP,
                -30000,
                -30000,
                32,
                32,
                None,
                None,
                None,
                None,
            )
            .unwrap();
            let before = client_bounds(h).unwrap();
            for hidden in [false, true, false] {
                assert!(set_hidden(h.0 as isize, hidden));
                assert_ne!(IsWindowVisible(h).as_bool(), hidden);
                assert_eq!(client_bounds(h), Some(before));
                assert_ne!(GetForegroundWindow(), h);
            }
            DestroyWindow(h).unwrap();
        }
    }
}
