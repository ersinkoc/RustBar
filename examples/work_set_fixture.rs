//! Disposable desktop fixture for the opt-in Work Sets integration test.
#![windows_subsystem = "windows"]
use windows::{Win32::UI::WindowsAndMessaging::*, core::w};

fn main() {
    if std::env::var("RUSTBAR_PRIVATE_BENCH").as_deref() != Ok("1") {
        return;
    }
    unsafe {
        let Ok(window) = CreateWindowExW(
            WS_EX_APPWINDOW,
            w!("STATIC"),
            w!("RustBar disposable workspace"),
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            70,
            80,
            480,
            320,
            None,
            None,
            None,
            None,
        ) else {
            return;
        };
        let _ = ShowWindow(window, SW_SHOWNOACTIVATE);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        while IsWindow(Some(window)).as_bool() && std::time::Instant::now() < deadline {
            let mut message = MSG::default();
            while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                DispatchMessageW(&message);
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let _ = DestroyWindow(window);
    }
}
