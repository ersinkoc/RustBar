//! Cooperative migration for an icon owned by the calling process.
//! The caller keeps its window and HICON alive until Registration is dropped.
use windows::{
    Win32::{
        Foundation::*,
        UI::{Shell::*, WindowsAndMessaging::*},
    },
    core::w,
};
use windows_sys::Win32::System::DataExchange::COPYDATASTRUCT;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    Windows,
    RustBar,
    Unavailable,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Endpoint {
    window: HWND,
    pid: u32,
}
impl Endpoint {
    fn current() -> Option<Self> {
        let window = unsafe { FindWindowW(w!("RustBar_TrayHost"), None) }.ok()?;
        let mut pid = 0;
        unsafe { GetWindowThreadProcessId(window, Some(&mut pid)) };
        (pid != 0).then_some(Self { window, pid })
    }
    fn send(self, data: &NOTIFYICONDATAW, op: NOTIFY_ICON_MESSAGE) -> bool {
        if Self::current() != Some(self) {
            return false;
        }
        let mut bytes = [0u8; 964];
        for (off, value) in [
            (0, 0x34753423u32),
            (4, op.0),
            (8, 956),
            (12, data.hWnd.0 as usize as u32),
            (16, data.uID),
            (20, data.uFlags.0),
            (24, data.uCallbackMessage),
            (28, data.hIcon.0 as usize as u32),
        ] {
            bytes[off..off + 4].copy_from_slice(&value.to_le_bytes());
        }
        for (i, c) in data.szTip.iter().enumerate() {
            bytes[32 + i * 2..34 + i * 2].copy_from_slice(&c.to_le_bytes())
        }
        if op == NIM_SETVERSION {
            bytes[808..812].copy_from_slice(&unsafe { data.Anonymous.uVersion }.to_le_bytes());
        }
        if data.uFlags.0 & NIF_GUID.0 != 0 {
            let g = data.guidItem;
            bytes[944..948].copy_from_slice(&g.data1.to_le_bytes());
            bytes[948..950].copy_from_slice(&g.data2.to_le_bytes());
            bytes[950..952].copy_from_slice(&g.data3.to_le_bytes());
            bytes[952..960].copy_from_slice(&g.data4);
        }
        let packet = COPYDATASTRUCT {
            dwData: 1,
            cbData: bytes.len() as u32,
            lpData: bytes.as_mut_ptr().cast(),
        };
        let mut result = 0;
        unsafe {
            SendMessageTimeoutW(
                self.window,
                WM_COPYDATA,
                WPARAM(data.hWnd.0 as usize),
                LPARAM((&raw const packet) as isize),
                SMTO_ABORTIFHUNG,
                1500,
                Some(&mut result),
            )
            .0 != 0
                && result == 1
        }
    }
}
pub struct Registration {
    data: NOTIFYICONDATAW,
    direct: Option<Endpoint>,
    windows: bool,
}
impl Registration {
    /// Adopt an existing, caller-owned icon using its complete registration.
    /// Supply the currently negotiated callback version for window/ID or GUID identities.
    /// The caller must stop submitting independent Shell_NotifyIcon updates.
    pub fn adopt(mut data: NOTIFYICONDATAW, version: u32) -> Option<Self> {
        let mut owner = 0;
        unsafe { GetWindowThreadProcessId(data.hWnd, Some(&mut owner)) };
        let required = (NIF_MESSAGE | NIF_ICON | NIF_TIP).0;
        if !matches!(version, 0 | 3 | 4)
            || owner != std::process::id()
            || data.uFlags.0 & required != required
            || data.uFlags.0 & !(required | NIF_GUID.0 | NIF_SHOWTIP.0) != 0
            || !(WM_USER..=0xffff).contains(&data.uCallbackMessage)
            || data.hIcon.0.is_null()
        {
            return None;
        }
        data.Anonymous.uVersion = version;
        data.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        let mut registration = Self {
            data,
            direct: None,
            windows: false,
        };
        // Validate the existing record without adding or removing anything.
        if !registration.shell(NIM_MODIFY) {
            return None;
        }
        registration.windows = true;
        Some(registration)
    }
    fn set_tip(&mut self, tip: &str) {
        self.data.szTip.fill(0);
        let mut n = 0;
        for c in tip.chars() {
            if c == '\0' || n + c.len_utf16() >= 128 {
                break;
            }
            n += c.encode_utf16(&mut self.data.szTip[n..]).len()
        }
    }
    fn shell(&self, op: NOTIFY_ICON_MESSAGE) -> bool {
        unsafe { Shell_NotifyIconW(op, &self.data).as_bool() }
    }
    pub fn route(&self) -> Route {
        if self.direct.is_some() {
            Route::RustBar
        } else if self.windows {
            Route::Windows
        } else {
            Route::Unavailable
        }
    }
    pub fn restore(&mut self) -> bool {
        if !self.windows {
            if !self.shell(NIM_ADD) {
                return false;
            }
            if unsafe { self.data.Anonymous.uVersion } != 0 && !self.shell(NIM_SETVERSION) {
                self.shell(NIM_DELETE);
                return false;
            }
            self.windows = true;
        }
        if let Some(old) = self.direct {
            if Endpoint::current() == Some(old) && !old.send(&self.data, NIM_DELETE) {
                return false;
            }
            self.direct = None;
        }
        true
    }
    /// Poll on the owning UI thread. A declined or unavailable destination
    /// leaves the original registration intact.
    pub fn follow(&mut self) -> bool {
        let target = Endpoint::current();
        if self.windows
            && let Some(h) = target
            && let Ok(shell) = unsafe { FindWindowW(w!("Shell_TrayWnd"), None) }
        {
            let mut pid = 0;
            unsafe { GetWindowThreadProcessId(shell, Some(&mut pid)) };
            if pid == h.pid {
                return true;
            }
        }
        if self.direct.is_some() && self.direct != target {
            self.direct = None;
            if !self.restore() {
                return false;
            }
        }
        let Some(host) = target else {
            return self.restore();
        };
        if self.direct.is_none() {
            if !host.send(&self.data, NIM_ADD) {
                return false;
            }
            if unsafe { self.data.Anonymous.uVersion } != 0
                && !host.send(&self.data, NIM_SETVERSION)
            {
                host.send(&self.data, NIM_DELETE);
                return false;
            }
            self.direct = Some(host);
        }
        if self.windows {
            if !self.shell(NIM_DELETE) {
                if host.send(&self.data, NIM_DELETE) {
                    self.direct = None
                }
                return false;
            }
            self.windows = false;
        }
        if Endpoint::current() != Some(host) {
            self.direct = None;
            return self.restore();
        }
        true
    }
    pub fn update(&mut self, tip: &str) -> bool {
        self.set_tip(tip);
        match self.direct {
            Some(h) => h.send(&self.data, NIM_MODIFY),
            None => self.windows && self.shell(NIM_MODIFY),
        }
    }
}
impl Drop for Registration {
    fn drop(&mut self) {
        if let Some(h) = self.direct {
            h.send(&self.data, NIM_DELETE);
        }
        if self.windows {
            self.shell(NIM_DELETE);
        }
    }
}
