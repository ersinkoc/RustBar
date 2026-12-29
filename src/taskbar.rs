//! A short-lived sibling process owns Explorer visibility. EOF releases it even
//! if the GUI is killed without running destructors.
use std::{
    io::{Read, Write},
    process::{Child, Command, Stdio},
    time::Duration,
};
use windows::{
    Win32::{Foundation::*, UI::WindowsAndMessaging::*},
    core::w,
};

fn native() -> Option<HWND> {
    unsafe { FindWindowW(w!("Shell_TrayWnd"), None).ok() }
}
pub fn restore() {
    if let Some(h) = native() {
        unsafe {
            let _ = ShowWindowAsync(h, SW_SHOWNOACTIVATE);
        }
    }
}
pub fn guard() {
    let mut pipe = std::io::stdin().lock();
    let mut request = [0; 1];
    if pipe.read_exact(&mut request).is_err() || request != [1] {
        return;
    }
    let Some(h) = native() else { return };
    if !unsafe { IsWindowVisible(h) }.as_bool() {
        return;
    }
    if !unsafe { ShowWindowAsync(h, SW_HIDE) }.as_bool() {
        return;
    }
    for _ in 0..40 {
        if !unsafe { IsWindowVisible(h) }.as_bool() {
            if std::io::stdout()
                .write_all(b"R")
                .and_then(|_| std::io::stdout().flush())
                .is_ok()
            {
                let _ = pipe.read(&mut request);
            }
            break;
        }
        std::thread::sleep(Duration::from_millis(10))
    }
    if native() == Some(h) {
        restore()
    }
}

pub struct Lease {
    child: Child,
    pub bounds: RECT,
}
impl Lease {
    pub fn acquire() -> Option<Self> {
        let h = native()?;
        let mut bounds = RECT::default();
        unsafe { GetWindowRect(h, &mut bounds).ok()? }
        let screen = crate::desktop::screens()[0];
        let height = (bounds.bottom - bounds.top) as f32 / screen.scale;
        // Never take over an auto-hidden, vertical or unexpectedly located bar.
        if !(40.0..=96.0).contains(&height)
            || (bounds.top - screen.work.bottom).abs() > 3
            || !unsafe { IsWindowVisible(h) }.as_bool()
        {
            return None;
        }
        let child = Command::new(std::env::current_exe().ok()?)
            .arg("--visibility-guard")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .ok()?;
        let mut lease = Self { child, bounds };
        let mut output = lease.child.stdout.take()?;
        lease.child.stdin.as_mut()?.write_all(&[1]).ok()?;
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut data = [0; 1];
            let _ = tx.send(output.read_exact(&mut data).is_ok() && data == *b"R");
        });
        if rx.recv_timeout(Duration::from_secs(3)).unwrap_or(false) {
            Some(lease)
        } else {
            None
        }
    }
    pub fn healthy(&mut self) -> bool {
        self.child.try_wait().is_ok_and(|v| v.is_none())
            && native().is_some_and(|h| unsafe { !IsWindowVisible(h).as_bool() })
    }
}
impl Drop for Lease {
    fn drop(&mut self) {
        drop(self.child.stdin.take());
        for _ in 0..20 {
            if self.child.try_wait().is_ok_and(|v| v.is_some()) {
                return;
            }
            std::thread::sleep(Duration::from_millis(10))
        }
        restore()
    }
}
thread_local! {pub static AREA:std::cell::Cell<Option<RECT>>=const{std::cell::Cell::new(None)};}
