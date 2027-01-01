use std::sync::atomic::{AtomicU8, Ordering};
use windows::Win32::{
    Foundation::*,
    Graphics::Dwm::*,
    UI::{Shell::*, WindowsAndMessaging::*},
};

// Session notifications go to the existing UI-thread subclass.
#[link(name = "wtsapi32")]
unsafe extern "system" {
    fn WTSRegisterSessionNotification(hwnd: HWND, flags: u32) -> i32;
    fn WTSUnRegisterSessionNotification(hwnd: HWND) -> i32;
}
static LOCKED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn locked() -> bool {
    LOCKED.load(Ordering::Acquire)
}
static EVENT: AtomicU8 = AtomicU8::new(0);
#[derive(Clone, Copy)]
struct Placement {
    screen: crate::desktop::Screen,
    expanded: bool,
    top: bool,
}
thread_local! {static PENDING:std::cell::Cell<Option<Placement>>=const{std::cell::Cell::new(None)};}
const REPOSITION: u32 = WM_APP + 212;
pub const RESTORE: u32 = WM_APP + 213;
const MESSAGE: u32 = WM_APP + 211;
pub fn event() -> u8 {
    EVENT.swap(0, Ordering::Relaxed)
}

unsafe extern "system" fn callback(
    h: HWND,
    m: u32,
    w: WPARAM,
    l: LPARAM,
    _: usize,
    _: usize,
) -> LRESULT {
    if m == WM_WTSSESSION_CHANGE {
        match w.0 as u32 {
            WTS_SESSION_LOCK => LOCKED.store(true, Ordering::Release),
            WTS_SESSION_UNLOCK => LOCKED.store(false, Ordering::Release),
            _ => {}
        }
    }
    if m == RESTORE {
        EVENT.store(3, Ordering::Relaxed);
        return LRESULT(0);
    }
    if m == REPOSITION {
        if let Some(p) = PENDING.take() {
            crate::desktop::place(h.0 as isize, p.expanded, p.top, p.screen);
        }
        return LRESULT(0);
    }
    if m == MESSAGE {
        match l.0 as u32 {
            WM_LBUTTONUP => EVENT.store(1, Ordering::Relaxed),
            WM_RBUTTONUP => EVENT.store(2, Ordering::Relaxed),
            _ => {}
        }
        return LRESULT(0);
    }
    unsafe { DefSubclassProc(h, m, w, l) }
}

pub struct Tray(NOTIFYICONDATAW);
impl Tray {
    pub fn reposition(&self, screen: crate::desktop::Screen, expanded: bool, top: bool) -> bool {
        // The UI thread owns both the tray subclass and the latest monitor snapshot.
        // Consume only the last placement when multiple input events arrive together.
        if PENDING
            .replace(Some(Placement {
                screen,
                expanded,
                top,
            }))
            .is_some()
        {
            return true;
        }
        let sent =
            unsafe { PostMessageW(Some(self.0.hWnd), REPOSITION, WPARAM(0), LPARAM(0)).is_ok() };
        if !sent {
            PENDING.set(None)
        }
        sent
    }
    pub fn install(id: isize, host: Option<&crate::native_tray::Host>) -> Option<Self> {
        let mut pixels = [0u32; 32 * 32];
        for (i, height) in [14, 26, 19, 10].into_iter().enumerate() {
            for x in 3 + i * 7..8 + i * 7 {
                for y in 16 - height / 2..16 + height / 2 {
                    pixels[y * 32 + x] = if i == 3 { 0xff56ebc4 } else { 0xffaa9aff };
                }
            }
        }
        unsafe {
            let icon = CreateIcon(
                None,
                32,
                32,
                1,
                32,
                [0u8; 128].as_ptr(),
                pixels.as_ptr().cast(),
            )
            .ok()?;
            let mut data = NOTIFYICONDATAW {
                cbSize: size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: HWND(id as _),
                uID: 1,
                uFlags: NIF_ICON | NIF_TIP | NIF_MESSAGE,
                uCallbackMessage: MESSAGE,
                hIcon: icon,
                ..Default::default()
            };
            for (dst, c) in data.szTip.iter_mut().zip("RustBar".encode_utf16()) {
                *dst = c
            }
            let tray = Self(data);
            if SetWindowSubclass(data.hWnd, Some(callback), 1, 0).as_bool()
                && host.is_some_and(|h| h.local(data.hWnd, icon, MESSAGE))
            {
                // NOTIFY_FOR_THIS_SESSION
                let _ = WTSRegisterSessionNotification(data.hWnd, 0);
                Some(tray)
            } else {
                None
            }
        }
    }
}
impl Drop for Tray {
    fn drop(&mut self) {
        unsafe {
            let _ = WTSUnRegisterSessionNotification(self.0.hWnd);
            let _ = RemoveWindowSubclass(self.0.hWnd, Some(callback), 1);
            let _ = DestroyIcon(self.0.hIcon);
        }
    }
}

#[derive(Default)]
pub struct Preview {
    handle: isize,
    source: isize,
    rect: RECT,
    crop: Option<RECT>,
}
impl Preview {
    pub fn clear(&mut self) {
        if self.handle == 0 && self.source == 0 {
            return;
        }
        if self.handle != 0 {
            unsafe {
                let _ = DwmUnregisterThumbnail(self.handle);
            }
        }
        self.handle = 0;
        self.source = 0;
        self.rect = RECT::default();
        self.crop = None
    }
    pub fn draw(&mut self, dest: isize, source: isize, b: gpui::Bounds<gpui::Pixels>, scale: f32) {
        self.draw_region(dest, source, b, scale, None)
    }
    pub fn draw_region(
        &mut self,
        dest: isize,
        source: isize,
        b: gpui::Bounds<gpui::Pixels>,
        scale: f32,
        crop: Option<RECT>,
    ) {
        let px = |v: gpui::Pixels| (f32::from(v) * scale).round() as i32;
        let (x, y, w, h) = (
            px(b.origin.x),
            px(b.origin.y),
            px(b.size.width),
            px(b.size.height),
        );
        unsafe {
            if source != self.source {
                self.clear();
                let Ok(handle) = DwmRegisterThumbnail(HWND(dest as _), HWND(source as _)) else {
                    return;
                };
                self.source = source;
                self.handle = handle;
            }
            let Ok(mut size) = DwmQueryThumbnailSourceSize(self.handle) else {
                self.clear();
                return;
            };
            if let Some(r) = crop {
                size.cx = r.right - r.left;
                size.cy = r.bottom - r.top
            }
            if size.cx <= 0 || size.cy <= 0 {
                return;
            }
            let ratio = (w as f32 / size.cx as f32).min(h as f32 / size.cy as f32);
            let (a, b) = (
                (size.cx as f32 * ratio) as i32,
                (size.cy as f32 * ratio) as i32,
            );
            let left = x + (w - a) / 2;
            let top = y + (h - b) / 2;
            let rect = RECT {
                left,
                top,
                right: left + a,
                bottom: top + b,
            };
            if rect == self.rect && self.crop == crop {
                return;
            }
            let props = DWM_THUMBNAIL_PROPERTIES {
                dwFlags: DWM_TNP_RECTDESTINATION
                    | DWM_TNP_VISIBLE
                    | DWM_TNP_OPACITY
                    | if crop.is_some() {
                        DWM_TNP_RECTSOURCE
                    } else {
                        0
                    },
                rcSource: crop.unwrap_or_default(),
                rcDestination: rect,
                fVisible: true.into(),
                opacity: 255,
                ..Default::default()
            };
            if DwmUpdateThumbnailProperties(self.handle, &props).is_ok() {
                self.crop = crop;
                self.rect = rect
            } else {
                self.clear()
            }
        }
    }
}
impl Drop for Preview {
    fn drop(&mut self) {
        if self.handle == 0 && self.source == 0 {
            return;
        }
        if self.handle != 0 {
            unsafe {
                let _ = DwmUnregisterThumbnail(self.handle);
            }
        }
    }
}

#[test]
#[ignore = "Creates seven hidden disposable top-level windows for a DWM lifecycle check"]
fn six_window_previews() {
    use windows::core::w;
    unsafe {
        let create = || {
            CreateWindowExW(
                WS_EX_TOOLWINDOW,
                w!("STATIC"),
                w!("RustBar thumbnail fixture"),
                WS_POPUP,
                0,
                0,
                480,
                300,
                None,
                None,
                None,
                None,
            )
            .unwrap()
        };
        let dest = create();
        let sources: [HWND; 6] = std::array::from_fn(|_| create());
        let mut tiles: [Preview; 6] = std::array::from_fn(|_| Preview::default());
        let rect = gpui::Bounds::new(
            gpui::point(gpui::px(10.), gpui::px(20.)),
            gpui::size(gpui::px(160.), gpui::px(100.)),
        );
        for (i, tile) in tiles.iter_mut().enumerate() {
            tile.draw(dest.0 as isize, sources[i].0 as isize, rect, 1.);
        }
        let registered = tiles.iter().filter(|t| t.handle != 0).count();
        for (i, tile) in tiles.iter_mut().enumerate() {
            tile.draw(dest.0 as isize, sources[(i + 1) % 6].0 as isize, rect, 1.5);
        }
        let rebound = tiles
            .iter()
            .enumerate()
            .filter(|(i, t)| {
                t.source == sources[(*i + 1) % 6].0 as isize && t.rect.right - t.rect.left == 240
            })
            .count();
        for t in &mut tiles {
            t.clear();
        }
        for source in sources {
            let _ = DestroyWindow(source);
        }
        let _ = DestroyWindow(dest);
        eprintln!("DWM registered={registered}, rebound at 150%={rebound}");
        assert_eq!((registered, rebound), (6, 6));
        assert!(tiles.iter().all(|t| t.handle == 0));
    }
}
