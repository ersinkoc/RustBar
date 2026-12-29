//! Exercise Windows registration, automatic handoff, updates and return.
#[path = "../client/registration.rs"]
mod registration;
use registration::{Registration, Route};
use std::time::{Duration, Instant};
use windows::{
    Win32::UI::{Shell::*, WindowsAndMessaging::*},
    core::w,
};
fn main() {
    unsafe {
        let window = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            w!("STATIC"),
            w!("RustBar handoff demo"),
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
        let icon = LoadIconW(None, IDI_INFORMATION).unwrap();
        let mut data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: window,
            uID: 71,
            uFlags: NIF_ICON | NIF_TIP | NIF_MESSAGE,
            uCallbackMessage: WM_APP + 71,
            hIcon: icon,
            ..Default::default()
        };
        for (dst, c) in data
            .szTip
            .iter_mut()
            .zip("RustBar handoff demo".encode_utf16())
        {
            *dst = c;
        }
        assert!(Shell_NotifyIconW(NIM_ADD, &data).as_bool());
        data.Anonymous.uVersion = 4;
        assert!(Shell_NotifyIconW(NIM_SETVERSION, &data).as_bool());
        let mut client =
            Registration::adopt(data, 4).expect("Adopt the existing Windows registration");
        assert_eq!(client.route(), Route::Windows);
        println!("Windows registration confirmed");
        let start = Instant::now();
        let mut moved = false;
        let mut returned = false;
        let mut last = 0;
        let mut route = client.route();
        while start.elapsed() < Duration::from_secs(14) {
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                DispatchMessageW(&msg);
            }
            let sec = start.elapsed().as_secs();
            if sec >= 1 {
                assert!(client.follow(), "Host transition failed");
                if client.route() != route {
                    route = client.route();
                    println!("Active route {route:?}");
                    moved |= route == Route::RustBar;
                    returned |= route == Route::Windows;
                }
                if sec != last {
                    assert!(client.update(&format!("RustBar handoff demo\nStep {sec}")));
                    last = sec;
                }
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        assert!(moved, "Start RustBar while this example is running");
        if std::env::args().any(|a| a == "--expect-fallback") {
            assert!(returned, "Expected recovery after the host closed")
        }
        assert!(client.restore());
        assert_eq!(client.route(), Route::Windows);
        assert!(client.update("RustBar handoff demo"));
        drop(client);
        DestroyWindow(window).unwrap();
        println!("Windows update and cleanup confirmed");
    }
}
