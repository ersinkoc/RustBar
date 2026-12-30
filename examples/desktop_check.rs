//! Opt-in Windows integration check. Run only with permission to switch desktops.
use std::{
    process::Command,
    thread::sleep,
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, RECT, WPARAM},
        UI::WindowsAndMessaging::*,
    },
    core::{BOOL, w},
};
use windows_vd::{Win32::Foundation::HWND as ShellWindow, core::GUID};

fn current() -> GUID {
    winvd::get_current_desktop().unwrap().get_id().unwrap()
}
fn list() -> Vec<GUID> {
    winvd::get_desktops()
        .unwrap()
        .iter()
        .map(|d| d.get_id().unwrap())
        .collect()
}
fn pump(ms: u64) {
    let start = Instant::now();
    while start.elapsed() < Duration::from_millis(ms) {
        let mut m = MSG::default();
        unsafe {
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
        sleep(Duration::from_millis(10))
    }
}
unsafe extern "system" fn collect(h: HWND, p: LPARAM) -> BOOL {
    unsafe {
        if IsWindowVisible(h).as_bool() {
            (*(p.0 as *mut Vec<HWND>)).push(h);
        }
    }
    BOOL(1)
}
fn windows() -> Vec<HWND> {
    let mut out = Vec::new();
    unsafe { EnumWindows(Some(collect), LPARAM((&raw mut out) as isize)).unwrap() };
    out
}
fn owner(h: HWND) -> u32 {
    let mut pid = 0;
    unsafe {
        GetWindowThreadProcessId(h, Some(&mut pid));
    }
    pid
}
fn desktop(h: HWND) -> Option<GUID> {
    winvd::get_desktop_by_window(ShellWindow(h.0))
        .and_then(|d| d.get_id())
        .ok()
}
fn rect(h: HWND) -> RECT {
    let mut r = RECT::default();
    unsafe { GetWindowRect(h, &mut r).unwrap() };
    r
}
fn main() {
    let before = list();
    let original = current();
    let index = before.iter().position(|&id| id == original).unwrap();
    println!("Desktop count {}, current index {index}", before.len());
    if !std::env::args().any(|a| a == "--switch-test") {
        return;
    }
    assert!(before.len() < 4, "Test requires one page of desktop cards");
    let pid = std::process::id();
    let exe = format!(
        "target/RustBar-{}-windows-x64/rustbar.exe",
        env!("CARGO_PKG_VERSION")
    );
    assert!(std::path::Path::new(&exe).exists());
    let profile = std::env::temp_dir().join(format!(
        "RustBar-Desks-{pid}-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis()
    ));
    std::fs::create_dir(&profile).unwrap();
    std::fs::create_dir(profile.join("RustBar")).unwrap();
    std::fs::write(
        profile.join("RustBar/settings.json"),
        r#"{"motion":false,"top":false,"language":0,"screen":0,"density":1}"#,
    )
    .unwrap();
    let previous = unsafe { GetForegroundWindow() };
    let fixture = unsafe {
        CreateWindowExW(
            WS_EX_APPWINDOW,
            w!("STATIC"),
            w!("RustBar desktop verification"),
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            100,
            100,
            430,
            200,
            None,
            None,
            None,
            None,
        )
    }
    .unwrap();
    pump(450);
    assert_eq!(desktop(fixture), Some(original));
    let temp = winvd::create_desktop().unwrap().get_id().unwrap();
    assert!(!before.contains(&temp));
    let mut child = None;
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut expected = before.clone();
        expected.push(temp);
        assert_eq!(list(), expected);
        child = Some(
            Command::new(&exe)
                .env("LOCALAPPDATA", profile)
                .args([
                    "--standalone",
                    "--no-downloads",
                    "--no-audio",
                    "--overview",
                    "--bottom",
                    &format!("--overview-pid={pid}"),
                ])
                .spawn()
                .unwrap(),
        );
        pump(4400);
        let id = child.as_ref().unwrap().id();
        let bar = windows()
            .into_iter()
            .find(|h| owner(*h) == id && rect(*h).right - rect(*h).left >= 1220)
            .unwrap();
        let bounds = rect(bar);
        let shell = ShellWindow(bar.0);
        let pinned = || winvd::is_pinned_window(shell).unwrap_or(false);
        let click = |x: i32, y: i32| {
            assert_eq!(list(), expected);
            assert_eq!(owner(bar), id);
            let mut size = RECT::default();
            unsafe { GetClientRect(bar, &mut size).unwrap() };
            let expected_size = if (x, y) == (26, 34) {
                (1080, 68)
            } else {
                (1220, 650)
            };
            assert_eq!((size.right, size.bottom), expected_size);
            for msg in [WM_MOUSEMOVE, WM_LBUTTONDOWN, WM_LBUTTONUP] {
                unsafe {
                    PostMessageW(
                        Some(bar),
                        msg,
                        WPARAM(usize::from(msg == WM_LBUTTONDOWN)),
                        LPARAM(((y << 16) | x) as isize),
                    )
                    .unwrap()
                };
                pump(60)
            }
            pump(850);
        };
        let right = 1103;
        let step = 920 / expected.len() as i32;
        assert!(!pinned());
        click(930, 56);
        assert!(pinned(), "Pin button failed");
        println!("Pinned packaged RustBar");
        assert_eq!(desktop(fixture), Some(original));
        click(right - 97, 124);
        assert_eq!(desktop(fixture), Some(temp), "Move action failed");
        println!("Moved fixture using the selected preview");
        click(right - step / 2, 161);
        assert_eq!(current(), temp, "Switch failed");
        assert!(pinned());
        assert_eq!(rect(bar), bounds);
        pump(900);
        // A desktop switch may leave Explorer focused. Activate only the
        // PID-filtered test preview and verify its actual foreground handle.
        assert_eq!(desktop(fixture), Some(temp));
        // A posted message is not a user activation. Route one native click
        // only if our process still owns the hit target on the test desktop.
        let mut saved = windows::Win32::Foundation::POINT::default();
        let mut target = windows::Win32::Foundation::POINT { x: 500, y: 310 };
        let clicked = unsafe {
            use windows::Win32::{Graphics::Gdi::ClientToScreen, UI::Input::KeyboardAndMouse::*};
            assert!(ClientToScreen(bar, &mut target).as_bool());
            GetCursorPos(&mut saved).unwrap();
            let hit = WindowFromPoint(target);
            if hit == bar && owner(hit) == id && current() == temp {
                SetCursorPos(target.x, target.y).unwrap();
                pump(120);
                let mut actual = windows::Win32::Foundation::POINT::default();
                let ready = GetCursorPos(&mut actual).is_ok()
                    && actual == target
                    && WindowFromPoint(actual) == bar
                    && owner(bar) == id;
                let input = |flags| INPUT {
                    r#type: INPUT_MOUSE,
                    Anonymous: INPUT_0 {
                        mi: MOUSEINPUT {
                            dwFlags: flags,
                            ..Default::default()
                        },
                    },
                };
                let sent = ready
                    && SendInput(
                        &[input(MOUSEEVENTF_LEFTDOWN), input(MOUSEEVENTF_LEFTUP)],
                        std::mem::size_of::<INPUT>() as i32,
                    ) == 2;
                if actual == target {
                    let _ = SetCursorPos(saved.x, saved.y);
                }
                sent
            } else {
                false
            }
        };
        pump(900);
        let focused = unsafe { GetForegroundWindow() } == fixture;
        println!("Preview hit {clicked}, exact foreground {focused}");
        let collapsed = rect(bar).bottom - rect(bar).top < 130;
        if collapsed {
            click(26, 34);
            click(70, 132);
            pump(1000);
        }
        click(193 + step * index as i32 + step / 2, 161);
        assert_eq!(current(), original, "Return failed");
        assert_eq!(rect(bar), bounds);
        click(930, 56);
        assert!(!pinned(), "Unpin failed");
        assert_ne!(
            unsafe { GetWindowLongPtrW(bar, GWL_EXSTYLE) } & WS_EX_TOOLWINDOW.0 as isize,
            0,
            "Popup role not restored"
        );
        println!("Returned through Overview and verified original placement");
        assert!(clicked && focused && collapsed, "Preview focus failed");
    }));
    if current() == temp {
        winvd::switch_desktop(original).unwrap();
        pump(950);
    }
    if let Some(mut app) = child {
        for h in windows().into_iter().filter(|h| owner(*h) == app.id()) {
            unsafe {
                let _ = PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0));
            }
        }
        pump(800);
        if app.try_wait().unwrap().is_none() {
            let _ = app.kill();
        }
        let _ = app.wait();
    }
    unsafe {
        DestroyWindow(fixture).unwrap();
    }
    pump(500);
    assert_eq!(current(), original);
    assert!(
        !windows().into_iter().any(|h| desktop(h) == Some(temp)),
        "Temporary desktop has other windows; left intact"
    );
    winvd::remove_desktop(temp, original).unwrap();
    assert_eq!(list(), before);
    if unsafe { IsWindow(Some(previous)).as_bool() } {
        unsafe {
            let _ = SetForegroundWindow(previous);
        }
    }
    println!("Restored desktop list and removed the temporary desktop");
    if let Err(e) = result {
        std::panic::resume_unwind(e);
    }
}
