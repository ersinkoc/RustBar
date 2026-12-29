//! Direct tray example for an Explorer desktop running rustbar.exe --standalone.
//! Registers a notification icon for 12 seconds without an Explorer dependency.
use std::time::{Duration, Instant};
use windows::{
    Win32::{
        Foundation::*,
        UI::{Shell::*, WindowsAndMessaging::*},
    },
    core::w,
};
use windows_sys::Win32::System::DataExchange::COPYDATASTRUCT;

fn update(host: HWND, client: HWND, op: u32, tip: &str) -> bool {
    let mut bytes = [0u8; 964];
    let icon = unsafe { LoadIconW(None, IDI_INFORMATION).unwrap() };
    for (offset, value) in [
        (0, 0x34753423u32),
        (4, op),
        (8, 956),
        (12, client.0 as usize as u32),
        (16, 1),
        (20, (NIF_ICON | NIF_TIP | NIF_MESSAGE).0),
        (24, WM_APP + 47),
        (28, icon.0 as usize as u32),
    ] {
        bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }
    for (i, c) in tip.encode_utf16().take(127).enumerate() {
        bytes[32 + i * 2..34 + i * 2].copy_from_slice(&c.to_le_bytes());
    }
    let packet = COPYDATASTRUCT {
        dwData: 1,
        cbData: bytes.len() as u32,
        lpData: bytes.as_mut_ptr().cast(),
    };
    let mut result = 0;
    unsafe {
        SendMessageTimeoutW(
            host,
            WM_COPYDATA,
            WPARAM(client.0 as usize),
            LPARAM((&raw const packet) as isize),
            SMTO_ABORTIFHUNG,
            2000,
            Some(&mut result),
        )
        .0 != 0
            && result == 1
    }
}
fn main() {
    unsafe {
        let host = FindWindowW(w!("RustBar_TrayHost"), None)
            .expect("Start RustBar with --standalone on an Explorer desktop");
        let client = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            w!("STATIC"),
            w!("RustBar direct example"),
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
        assert!(update(host, client, NIM_ADD.0, "Build monitor"));
        let start = Instant::now();
        let mut last = 0;
        while start.elapsed() < Duration::from_secs(12) {
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, Some(client), WM_APP + 47, WM_APP + 47, PM_REMOVE)
                .as_bool()
            {
                if msg.lParam.0 == WM_LBUTTONUP as isize {
                    println!("Activated")
                }
                if msg.lParam.0 == WM_RBUTTONUP as isize {
                    println!("Context menu requested")
                }
            }
            let sec = start.elapsed().as_secs();
            if sec != last {
                last = sec;
                assert!(update(
                    host,
                    client,
                    NIM_MODIFY.0,
                    &format!("Build monitor\nStep {sec} of 12")
                ));
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(update(host, client, NIM_DELETE.0, ""));
        let _ = DestroyWindow(client);
        println!("Registered, updated and removed the independent tray icon.");
    }
}
