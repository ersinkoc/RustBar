use gpui::RenderImage;
use image::{Frame, RgbaImage};
use std::{collections::HashMap, mem::size_of, path::Path, sync::Arc};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::{Dwm::*, Gdi::*},
        System::{SystemInformation::*, Threading::*},
        UI::{HiDpi::*, Shell::ExtractIconExW, WindowsAndMessaging::*},
    },
    core::{BOOL, PCWSTR, PWSTR},
};

#[derive(Clone)]
pub struct Task {
    pub id: isize,
    pub pid: u32,
    pub title: String,
    pub name: String,
    pub path: String,
    pub icon: Option<Arc<RenderImage>>,
    pub active: bool,
    pub minimized: bool,
    pub monitor: Option<RECT>,
}

#[derive(Default)]
pub struct Snapshot {
    pub tasks: Vec<Task>,
    pub time: String,
    pub date: String,
    pub ram: u32,
    pub usage: Option<u8>,
}

#[derive(Default)]
pub struct Monitor {
    apps: HashMap<u32, AppInfo>,
    package_icons: HashMap<String, Option<Arc<RenderImage>>>,
    times: Option<(u64, u64)>,
    last: isize,
    order: Vec<isize>,
}

impl Monitor {
    pub fn read(&mut self) -> Snapshot {
        let mut tasks: Vec<Task> = vec![];
        // EnumWindows calls collect synchronously with this live, exclusive buffer.
        unsafe {
            let _ = EnumWindows(Some(collect), LPARAM((&raw mut tasks) as isize));
            let fg = GetForegroundWindow();
            if owner(fg) != std::process::id() {
                self.last = fg.0 as isize
            }
        }
        self.apps
            .retain(|pid, _| tasks.iter().any(|t| t.pid == *pid));
        self.order.retain(|id| tasks.iter().any(|t| t.id == *id));
        for t in &mut tasks {
            if !self.order.contains(&t.id) {
                self.order.push(t.id)
            }
            t.active = t.id == self.last && !t.minimized;
            (t.name, t.path, t.icon) = self
                .apps
                .entry(t.pid)
                .or_insert_with(|| app_info(t.pid))
                .clone();
            if crate::packaged::hosted(&t.path) {
                t.path = crate::packaged::resolve(t.id, t.pid).unwrap_or_default();
                if let Some(name) = crate::packaged::name(&t.path) {
                    t.name = name.to_owned();
                    t.icon = self
                        .package_icons
                        .entry(t.path.clone())
                        .or_insert_with(|| pin_icon(&t.path))
                        .clone();
                }
            }
        }
        self.package_icons
            .retain(|target, _| tasks.iter().any(|t| t.path == *target));
        tasks.sort_by_key(|t| self.order.iter().position(|id| *id == t.id));
        let now = unsafe { GetLocalTime() };
        let mut mem = MEMORYSTATUSEX {
            dwLength: size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        let _ = unsafe { GlobalMemoryStatusEx(&mut mem) };
        let usage = times().and_then(|next| {
            self.times
                .replace(next)
                .and_then(|prev| crate::model::cpu(prev, next))
        });

        Snapshot {
            tasks,
            usage,
            ram: mem.dwMemoryLoad,
            time: format!("{:02}:{:02}", now.wHour, now.wMinute),
            date: format!("{:02} / {:02}", now.wDay, now.wMonth),
        }
    }
}

fn times() -> Option<(u64, u64)> {
    let (mut idle, mut kernel, mut user) = Default::default();
    unsafe { GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)).ok()? };
    let n = |v: FILETIME| ((v.dwHighDateTime as u64) << 32) | v.dwLowDateTime as u64;
    Some((n(idle), n(kernel) + n(user)))
}

pub(crate) fn owner(h: HWND) -> u32 {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(h, Some(&mut pid)) };
    pid
}

unsafe extern "system" fn collect(h: HWND, data: LPARAM) -> BOOL {
    // Only the synchronous enumeration in Monitor::read supplies this pointer.
    unsafe {
        let pid = owner(h);
        let style = GetWindowLongPtrW(h, GWL_EXSTYLE) as u32;
        if pid == std::process::id()
            || !IsWindowVisible(h).as_bool()
            || h == GetShellWindow()
            || style & WS_EX_TOOLWINDOW.0 != 0
            || (style & WS_EX_APPWINDOW.0 == 0 && GetWindow(h, GW_OWNER).is_ok())
        {
            return BOOL(1);
        }
        let mut hidden = 0u32;
        let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, (&raw mut hidden).cast(), 4);
        let mut title = [0u16; 512];
        let len = GetWindowTextW(h, &mut title);
        if hidden == 0 && len > 0 {
            let out = &mut *(data.0 as *mut Vec<Task>);
            out.push(Task {
                id: h.0 as isize,
                pid,
                title: String::from_utf16_lossy(&title[..len as usize]),
                name: String::new(),
                path: String::new(),
                icon: None,
                active: false,
                minimized: IsIconic(h).as_bool(),
                monitor: {
                    let mut info = MONITORINFO {
                        cbSize: size_of::<MONITORINFO>() as u32,
                        ..Default::default()
                    };
                    GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut info)
                        .as_bool()
                        .then_some(info.rcWork)
                },
            });
        }
        BOOL(1)
    }
}

type AppInfo = (String, String, Option<Arc<RenderImage>>);
pub(crate) fn executable(pid: u32) -> Option<String> {
    let mut buf = vec![0u16; 32768];
    let mut len = buf.len() as u32;
    unsafe {
        let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return None;
        };
        let result = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        );
        let _ = CloseHandle(handle);
        if result.is_err() {
            return None;
        }
        let path = String::from_utf16_lossy(&buf[..len as usize]);
        Some(path)
    }
}
pub fn shell_host(pid: u32) -> bool {
    let Some(path) = executable(pid) else {
        return false;
    };
    let Some(windows) = std::env::var_os("SystemRoot") else {
        return false;
    };
    let lower = path.to_ascii_lowercase();
    let path = Path::new(&lower);
    let Ok(relative) = path.strip_prefix(windows.to_ascii_lowercase()) else {
        return false;
    };
    let file = relative
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase();
    let folder = relative
        .parent()
        .unwrap_or_else(|| Path::new(""))
        .to_string_lossy()
        .to_ascii_lowercase();
    (folder.starts_with(r"systemapps\")
        && matches!(
            file.as_str(),
            "shellexperiencehost.exe" | "shellhost.exe" | "shellexperiencehostbroker.exe"
        ))
        || (folder == "system32" && file == "shellhost.exe")
}
fn app_info(pid: u32) -> AppInfo {
    let Some(path) = executable(pid) else {
        return ("App".into(), String::new(), None);
    };
    if path.to_ascii_lowercase().contains(r"\windowsapps\")
        && let Some(target) = crate::packaged::process_id(pid)
    {
        let name = crate::packaged::name(&target).unwrap_or("App").to_owned();
        let image = pin_icon(&target);
        return (name, target, image);
    }
    let buf = path.encode_utf16().chain([0]).collect::<Vec<_>>();
    {
        let name = Path::new(&path)
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        (name, path, path_icon(&buf))
    }
}
pub fn pin_icon(path: &str) -> Option<Arc<RenderImage>> {
    if let Some(id) = crate::packaged::id(path) {
        let _apt = crate::integrations::Apartment::enter().ok();
        return crate::launcher::shortcut_icon(Path::new(&format!(r"shell:AppsFolder\{id}")));
    }
    let buf = path.encode_utf16().chain([0]).collect::<Vec<_>>();
    path_icon(&buf)
}
fn path_icon(buf: &[u16]) -> Option<Arc<RenderImage>> {
    unsafe {
        let mut icon = HICON::default();
        if ExtractIconExW(PCWSTR(buf.as_ptr()), 0, Some(&mut icon), None, 1) != 1 {
            return None;
        }
        let image = render_icon(icon);
        let _ = DestroyIcon(icon);
        image
    }
}

pub(crate) fn render_icon(icon: HICON) -> Option<Arc<RenderImage>> {
    // A top-down 32-bit DIB uses GPUI's BGRA byte order. Copy before releasing GDI objects.
    unsafe {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: 32,
                biHeight: -32,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = std::ptr::null_mut();
        let bitmap = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0).ok()?;
        let dc = CreateCompatibleDC(None);
        let old = SelectObject(dc, bitmap.into());
        let mut result = None;
        if !bits.is_null() && !old.0.is_null() {
            bits.write_bytes(0, 4096);
            if DrawIconEx(dc, 0, 0, icon, 32, 32, 0, None, DI_NORMAL).is_ok() {
                let _ = GdiFlush();
                let bytes = std::slice::from_raw_parts(bits.cast::<u8>(), 4096);
                if bytes.as_chunks::<4>().0.iter().any(|p| p[3] != 0) {
                    result = RgbaImage::from_raw(32, 32, bytes.to_vec())
                        .map(|img| Arc::new(RenderImage::new([Frame::new(img)])));
                }
            }
            SelectObject(dc, old);
        }
        let _ = DeleteDC(dc);
        let _ = DeleteObject(bitmap.into());
        result
    }
}

pub fn select(task: &Task) -> bool {
    let h = HWND(task.id as _);
    if owner(h) != task.pid {
        return false;
    }
    unsafe {
        if IsIconic(h).as_bool() {
            let _ = ShowWindowAsync(h, SW_RESTORE);
        } else if task.active {
            return ShowWindowAsync(h, SW_MINIMIZE).as_bool();
        }
        SetForegroundWindow(h).as_bool()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Screen {
    pub identity: Option<[u8; 32]>,
    pub work: RECT,
    pub scale: f32,
    pub primary: bool,
}
unsafe extern "system" fn screen(h: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> BOOL {
    let mut extended = MONITORINFOEXW::default();
    extended.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    unsafe {
        if GetMonitorInfoW(h, &mut extended.monitorInfo).as_bool() {
            use sha2::{Digest, Sha256};
            let info = extended.monitorInfo;
            let mut device = DISPLAY_DEVICEW {
                cb: size_of::<DISPLAY_DEVICEW>() as u32,
                ..Default::default()
            };
            // EDD_GET_DEVICE_INTERFACE_NAME returns the monitor interface, independent of DISPLAYn.
            let identity =
                if EnumDisplayDevicesW(PCWSTR(extended.szDevice.as_ptr()), 0, &mut device, 1)
                    .as_bool()
                    && device.DeviceID[0] != 0
                {
                    let end = device
                        .DeviceID
                        .iter()
                        .position(|&x| x == 0)
                        .unwrap_or(device.DeviceID.len());
                    Some(
                        Sha256::digest(
                            String::from_utf16_lossy(&device.DeviceID[..end])
                                .to_uppercase()
                                .as_bytes(),
                        )
                        .into(),
                    )
                } else {
                    None
                };
            let (mut x, mut y) = (96, 96);
            let _ = GetDpiForMonitor(h, MDT_EFFECTIVE_DPI, &mut x, &mut y);
            let screens = &mut *(data.0 as *mut Vec<Screen>);
            screens.push(Screen {
                identity,
                work: info.rcWork,
                scale: x.max(1) as f32 / 96.,
                primary: info.dwFlags & 1 != 0,
            });
        }
    }
    BOOL(1)
}
pub fn screens() -> Vec<Screen> {
    let mut out: Vec<Screen> = vec![];
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(screen), LPARAM((&raw mut out) as isize));
        if out.is_empty() {
            out.push(Screen {
                identity: None,
                work: RECT {
                    left: 0,
                    top: 0,
                    right: GetSystemMetrics(SM_CXSCREEN),
                    bottom: GetSystemMetrics(SM_CYSCREEN),
                },
                primary: true,
                scale: GetDpiForSystem() as f32 / 96.,
            })
        }
    }
    out.sort_by_key(|s| (!s.primary, s.work.left, s.work.top));
    out
}

// Keep the actual input region aligned with the three floating surfaces.
thread_local! {pub static GLANCE:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
pub const LEFT: f32 = 246.;
pub const ISLAND_HEIGHT: f32 = 236.;
// Keep one swap chain size across compact and expanded Island layouts.
// The Win32 region excludes the unused band from painting and hit testing.
pub const ISLAND_SURFACE: f32 = 424.;
pub const ISLAND_WIDTH: f32 = 592.;
thread_local! {pub static WIDE:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
pub fn island_height() -> f32 {
    if WIDE.get() {
        ISLAND_SURFACE
    } else {
        ISLAND_HEIGHT
    }
}
pub fn island_width() -> f32 {
    if WIDE.get() { 822. } else { ISLAND_WIDTH }
}
thread_local! {pub static ISLAND:std::cell::Cell<Option<bool>>=const{std::cell::Cell::new(None)};}
thread_local! {pub static TUCKED:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}

pub fn dock_obstructs(screen: Screen, top: bool, mode: usize, hidden: bool) -> bool {
    let (x, y, w, h, scale) = geometry(false, top, screen);
    let mut pointer = POINT::default();
    unsafe {
        if GetCursorPos(&mut pointer).is_err() {
            return false;
        }
        let near = if hidden {
            let radius = (110. * scale) as i32;
            (pointer.x - x - w / 2).abs() <= radius
                && if top {
                    (screen.work.top..=y + h).contains(&pointer.y)
                } else {
                    (y..=screen.work.bottom).contains(&pointer.y)
                }
        } else {
            (x..=x + w).contains(&pointer.x) && (y..=y + h).contains(&pointer.y)
        };
        if near {
            return false;
        }
        if mode == 2 {
            return true;
        }
        let active = GetForegroundWindow();
        let mut r = RECT::default();
        owner(active) != std::process::id()
            && GetWindowRect(active, &mut r).is_ok()
            && (IsZoomed(active).as_bool()
                || (r.left <= screen.work.left
                    && r.top <= screen.work.top
                    && r.right >= screen.work.right
                    && r.bottom >= screen.work.bottom
                    && !shell_host(owner(active))))
            && (r.left..r.right).contains(&(x + w / 2))
            && (r.top..r.bottom).contains(&(y + h / 2))
    }
}

pub const RIGHT: f32 = 298.;
pub const GAP: f32 = 12.;
fn shape(hwnd: HWND, w: i32, h: i32, scale: f32, expanded: bool, full: bool, parked: Option<bool>) {
    unsafe {
        let island = ISLAND.get().filter(|_| !expanded);
        let mut origin = POINT::default();
        let mut frame = RECT::default();
        if !ClientToScreen(hwnd, &mut origin).as_bool() || GetWindowRect(hwnd, &mut frame).is_err()
        {
            return;
        }
        let x = origin.x - frame.left;
        let y = origin.y - frame.top;
        let scaled = |f: f32| (scale * f).round() as i32;
        if TUCKED.get() && !expanded && !full {
            let half = scaled(68.);
            let mid = x + w / 2;
            let cy = y + h / 2;
            let radius = scaled(8.);
            let tab = CreateRoundRectRgn(
                mid - half,
                cy - radius,
                mid + half + 1,
                cy + radius + 1,
                radius * 2,
                radius * 2,
            );
            if !tab.0.is_null() && SetWindowRgn(hwnd, Some(tab), true) == 0 {
                let _ = DeleteObject(tab.into());
            }
            return;
        }
        let panel = if island.is_some() {
            scaled(island_height())
        } else {
            0
        };
        let surface = island.or(parked);
        let reserved = if surface.is_some() {
            scaled(ISLAND_SURFACE)
        } else {
            0
        };
        let base_y = if island == Some(false) {
            y + reserved - panel
        } else {
            y
        };
        let y = if surface == Some(false) {
            y + reserved
        } else {
            y
        };
        let h = h - reserved;
        let split = !full && !expanded && w >= scaled(850.);
        let region = if full && !GLANCE.get() {
            // Exclude the dashboard wings from both composition and hit testing.
            let bar = y + if expanded { scaled(582.) } else { 0 };
            // The underlying shell strip extends through all four corners.
            let strip = CreateRectRgn(x, bar, x + w, y + h);
            if expanded && !strip.0.is_null() {
                let width = scaled(1220.).min(w);
                let left = x + (w - width) / 2;
                let dashboard = CreateRoundRectRgn(
                    left,
                    y,
                    left + width + 1,
                    bar + 1,
                    scaled(42.),
                    scaled(42.),
                );
                if !dashboard.0.is_null() {
                    let _ = CombineRgn(Some(strip), Some(strip), Some(dashboard), RGN_OR);
                    let _ = DeleteObject(dashboard.into());
                }
            }
            strip
        } else if split {
            let combined = CreateRectRgn(0, 0, 0, 0);
            if combined.0.is_null() {
                return;
            }
            for p in crate::forms::pieces(crate::forms::CURRENT.get(), w as f32 / scale) {
                let radius = scaled(p.radius * 2.);
                let part = CreateRoundRectRgn(
                    x + scaled(p.left),
                    y + scaled(p.top()),
                    x + scaled(p.right) + 1,
                    y + scaled(p.top() + p.height) + 1,
                    radius,
                    radius,
                );
                if part.0.is_null() {
                    let _ = DeleteObject(combined.into());
                    return;
                }
                let _ = CombineRgn(Some(combined), Some(combined), Some(part), RGN_OR);
                let _ = DeleteObject(part.into());
            }
            combined
        } else {
            CreateRoundRectRgn(x, y, x + w + 1, y + h + 1, scaled(42.), scaled(42.))
        };
        if region.0.is_null() {
            return;
        }
        if let Some(top) = island {
            let width = scaled(island_width()).min(w - 2);
            let left = x + (w - width) / 2;
            let panel_y = if top { base_y + h + scaled(8.) } else { base_y };
            let part = CreateRoundRectRgn(
                left,
                panel_y,
                left + width + 1,
                panel_y + panel - scaled(8.) + 1,
                scaled(54.),
                scaled(54.),
            );
            if !part.0.is_null() {
                let _ = CombineRgn(Some(region), Some(region), Some(part), RGN_OR);
                let _ = DeleteObject(part.into());
            }
        }
        // An Island transition already schedules a GPUI draw. Forcing a second
        // WM_PAINT here submits an intermediate layout between compositor ticks.
        if SetWindowRgn(hwnd, Some(region), island.is_none()) == 0 {
            let _ = DeleteObject(region.into());
        }
    }
}
#[cfg(feature = "visual-tests")]
pub fn check_islands(id: isize, scale: f32, top: bool) {
    unsafe {
        let hwnd = HWND(id as _);
        let mut origin = POINT::default();
        let mut frame = RECT::default();
        let mut client = RECT::default();
        assert!(ClientToScreen(hwnd, &mut origin).as_bool());
        GetWindowRect(hwnd, &mut frame).unwrap();
        GetClientRect(hwnd, &mut client).unwrap();
        if (client.right as f32) < 850. * scale {
            return;
        }
        let region = CreateRectRgn(0, 0, 0, 0);
        let _ = GetWindowRgn(hwnd, region);
        let hit = |x: i32| {
            PtInRegion(
                region,
                origin.x - frame.left + x,
                origin.y - frame.top
                    + if top {
                        (34. * scale) as i32
                    } else {
                        client.bottom - (34. * scale) as i32
                    },
            )
            .as_bool()
        };
        let gaps = [
            ((LEFT + GAP / 2.) * scale) as i32,
            client.right - ((RIGHT + GAP / 2.) * scale) as i32,
        ];
        assert!(hit(50) && hit(client.right / 2) && hit(client.right - 50));
        let form = crate::forms::CURRENT.get();
        assert_eq!(hit(gaps[0]), matches!(form, 2 | 3));
        assert_eq!(hit(gaps[1]), form == 2);
        let _ = DeleteObject(region.into());
    }
}
pub fn geometry(expanded: bool, top: bool, screen: Screen) -> (i32, i32, i32, i32, f32) {
    let r = screen.work;
    let scale = screen.scale;
    #[cfg(feature = "visual-tests")]
    let scale = crate::perf::dashboard_scale().unwrap_or(scale);
    let w = (((if expanded && GLANCE.get() {
        456.
    } else if expanded {
        #[cfg(feature = "visual-tests")]
        let width = crate::perf::dashboard_scale().map_or(1220., |s| 1360. - s * 320.);
        #[cfg(not(feature = "visual-tests"))]
        let width = 1220.;
        width
    } else {
        1080.
    }) * scale)
        .round() as i32)
        .min(r.right - r.left - 16);
    let h = (((if expanded && GLANCE.get() {
        592.
    } else if expanded {
        650.
    } else {
        68.
    }) * scale)
        .round() as i32)
        .min(r.bottom - r.top - 20);
    (
        (r.left + r.right - w) / 2,
        if top { r.top + 10 } else { r.bottom - h - 10 },
        w,
        h,
        scale,
    )
}
fn room_for_island(screen: Screen, scale: f32) -> bool {
    screen.work.bottom - screen.work.top >= ((ISLAND_SURFACE + 68.) * scale).ceil() as i32 + 20
}
pub fn initial_geometry(expanded: bool, top: bool, screen: Screen) -> (i32, i32, i32, i32, f32) {
    let (x, y, w, h, scale) = geometry(expanded, top, screen);
    // GPUI caches the initial viewport before installing its resize listener.
    if !expanded && room_for_island(screen, scale) {
        let extra = (ISLAND_SURFACE * scale).round() as i32;
        (x, if top { y } else { y - extra }, w, h + extra, scale)
    } else {
        (x, y, w, h, scale)
    }
}
pub fn snap(t: &Task, screen: Screen, position: usize) -> bool {
    let h = HWND(t.id as _);
    if owner(h) != t.pid {
        return false;
    }
    let r = screen.work;
    let mid = (r.left + r.right) / 2;
    let (left, right) = match position {
        0 => (r.left, mid),
        1 => (mid, r.right),
        _ => (r.left, r.right),
    };
    unsafe {
        if IsZoomed(h).as_bool() || IsIconic(h).as_bool() {
            let _ = ShowWindowAsync(h, SW_RESTORE);
        }
        SetWindowPos(
            h,
            None,
            left,
            r.top,
            right - left,
            r.bottom - r.top,
            SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS,
        )
        .is_ok()
    }
}
pub fn place(id: isize, expanded: bool, top: bool, screen: Screen) {
    let full = crate::taskbar::AREA.get().is_some();
    let (x, y, w, h, scale) = if let Some(r) = crate::taskbar::AREA.get().filter(|_| !GLANCE.get())
    {
        let scale = screen.scale;
        let h = r.bottom - r.top
            + if expanded {
                (582. * scale).round() as i32
            } else {
                0
            };
        (r.left, r.bottom - h, r.right - r.left, h, scale)
    } else {
        geometry(expanded, top, screen)
    };
    // Keep a single backing surface across dock and Island animation. Its
    // parked portion is completely outside the native hit and paint region.
    let room = room_for_island(screen, scale);
    let parked = (!expanded && !full && !TUCKED.get() && room).then_some(top);
    let extra = if !expanded && (ISLAND.get().is_some() || parked.is_some()) {
        (ISLAND_SURFACE * scale).round() as i32
    } else {
        0
    };
    let y = if top { y } else { y - extra };
    let h = h + extra;
    unsafe {
        let hwnd = HWND(id as _);
        let mut outer = RECT::default();
        let mut inner = RECT::default();
        // GPUI popup frames have invisible resize borders on Windows.
        let (dw, dh) =
            if GetWindowRect(hwnd, &mut outer).is_ok() && GetClientRect(hwnd, &mut inner).is_ok() {
                (
                    outer.right - outer.left - inner.right,
                    outer.bottom - outer.top - inner.bottom,
                )
            } else {
                (0, 0)
            };
        let same =
            outer.left == x - dw / 2 && outer.top == y && inner.right == w && inner.bottom == h;
        if !same || full || ISLAND.get().is_none() {
            let _ = SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                x - dw / 2,
                y,
                w + dw,
                h + dh,
                SWP_NOACTIVATE,
            );
        }
        #[cfg(feature = "visual-tests")]
        crate::perf::placement(if same { "clip" } else { "resize" });
        shape(hwnd, w, h, scale, expanded, full, parked);
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct Seat {
    // Keep repeated instances distinct during this run. Never persist window
    // handles, process IDs, or window titles in a layout.
    #[serde(skip)]
    pub(crate) live: Option<(isize, u32)>,
    #[serde(default)]
    pub(crate) display: Option<[u8; 32]>,
    pub(crate) path: String,
    pub(crate) monitor: usize,
    pub(crate) rect: [f32; 4],
    pub(crate) maximized: bool,
}
fn proportional(r: RECT, area: RECT) -> [f32; 4] {
    let x = |v: i32| (v - area.left) as f32 / (area.right - area.left).max(1) as f32;
    let y = |v: i32| (v - area.top) as f32 / (area.bottom - area.top).max(1) as f32;
    [x(r.left), y(r.top), x(r.right), y(r.bottom)]
}
pub fn capture(tasks: &[Task], screens: &[Screen]) -> Vec<Seat> {
    tasks
        .iter()
        .filter_map(|task| {
            if task.path.is_empty()
                || task.minimized
                || task.pid == 0
                || owner(HWND(task.id as _)) != task.pid
            {
                return None;
            }
            let h = HWND(task.id as _);
            let mut r = RECT::default();
            unsafe {
                GetWindowRect(h, &mut r).ok()?;
                let monitor = screens
                    .iter()
                    .enumerate()
                    .max_by_key(|(_, s)| {
                        let a = s.work;
                        (r.right.min(a.right) - r.left.max(a.left)).max(0) as i64
                            * (r.bottom.min(a.bottom) - r.top.max(a.top)).max(0) as i64
                    })?
                    .0;
                Some(Seat {
                    live: Some((task.id, task.pid)),
                    display: screens[monitor].identity,
                    monitor,
                    path: task.path.clone(),
                    rect: proportional(r, screens[monitor].work),
                    maximized: IsZoomed(h).as_bool(),
                })
            }
        })
        .collect()
}
pub fn restore_layout(seats: &[Seat], tasks: &[Task], screens: &[Screen]) -> usize {
    if screens.is_empty() {
        return 0;
    }
    let mut matched = std::collections::HashSet::new();
    let mut count = 0;
    // Reserve all exact matches before assigning unbound slots by executable.
    let mut assigned = vec![None; seats.len()];
    for exact in [true, false] {
        for (seat, target) in seats.iter().zip(&mut assigned) {
            if target.is_some() || seat.path.is_empty() {
                continue;
            }
            if let Some(t) = tasks.iter().find(|t| {
                t.path.eq_ignore_ascii_case(&seat.path)
                    && !matched.contains(&t.id)
                    && (!exact || seat.live == Some((t.id, t.pid)))
                    && t.pid != 0
                    && owner(HWND(t.id as _)) == t.pid
            }) {
                matched.insert(t.id);
                *target = Some(t);
            }
        }
    }
    for (seat, target) in seats.iter().zip(assigned) {
        let Some(t) = target else { continue };
        let h = HWND(t.id as _);
        if owner(h) != t.pid {
            continue;
        }
        let area = match seat.display {
            Some(id) => screens.iter().find(|s| s.identity == Some(id)),
            None => screens.get(seat.monitor),
        }
        .unwrap_or(&screens[0])
        .work;
        let [l, t, r, b] = seat.rect.map(|v| v.clamp(0., 1.));
        let width = (area.right - area.left) as f32;
        let height = (area.bottom - area.top) as f32;
        let x = area.left + (l * width).round() as i32;
        let y = area.top + (t * height).round() as i32;
        let w = ((r - l) * width).round() as i32;
        let height = ((b - t) * height).round() as i32;
        if w < 60 || height < 40 {
            continue;
        }
        unsafe {
            if IsZoomed(h).as_bool() || IsIconic(h).as_bool() {
                let _ = ShowWindowAsync(h, SW_RESTORE);
            }
            if SetWindowPos(
                h,
                None,
                x,
                y,
                w,
                height,
                SWP_NOACTIVATE | SWP_NOZORDER | SWP_ASYNCWINDOWPOS,
            )
            .is_ok()
            {
                if seat.maximized {
                    let _ = ShowWindowAsync(h, SW_MAXIMIZE);
                }
                count += 1;
            }
        }
    }
    count
}

#[test]
#[ignore = "Moves only two disposable local windows using a simulated monitor removal"]
fn restore_duplicate_instances_after_disconnect() {
    use windows::core::w;
    let display = |n: i32| Screen {
        identity: Some([n as u8; 32]),
        scale: 1.,
        primary: n == 0,
        work: RECT {
            left: n * 800,
            top: 0,
            right: (n + 1) * 800,
            bottom: 600,
        },
    };
    let primary = display(0);
    let secondary = display(1);
    let replacement = display(2);
    unsafe {
        let make = |x| {
            CreateWindowExW(
                WS_EX_TOOLWINDOW,
                w!("STATIC"),
                w!("RustBar layout test"),
                WS_POPUP,
                x,
                60,
                240,
                240,
                None,
                None,
                None,
                None,
            )
            .unwrap()
        };
        let a = make(880);
        let b = make(1200);
        let task = |h: HWND| Task {
            id: h.0 as isize,
            pid: std::process::id(),
            name: "Fixture".into(),
            path: "fixture.exe".into(),
            active: false,
            minimized: false,
            title: "Private".into(),
            icon: None,
            monitor: None,
        };
        let tasks = [task(a), task(b)];
        let seats = capture(&tasks, &[primary, secondary]);
        assert_eq!(seats.len(), 2);
        let saved = serde_json::to_string(&seats).unwrap();
        assert!(!saved.contains("live") && !saved.contains("Private"));
        let remaining = [primary, replacement];
        assert_eq!(restore_layout(&seats, &[task(b), task(a)], &remaining), 2);
        let bounds = |hwnd| {
            let mut rect = RECT::default();
            GetWindowRect(hwnd, &mut rect).unwrap();
            rect
        };
        assert_eq!(
            bounds(a),
            RECT {
                left: 80,
                top: 60,
                right: 320,
                bottom: 300
            }
        );
        assert_eq!(
            bounds(b),
            RECT {
                left: 400,
                top: 60,
                right: 640,
                bottom: 300
            }
        );
        DestroyWindow(a).unwrap();
        assert_eq!(restore_layout(&seats, &tasks, &remaining), 1);
        assert_eq!(bounds(b).left, 400);
        let loaded: Vec<Seat> = serde_json::from_str(&saved).unwrap();
        assert_eq!(restore_layout(&loaded, &[task(b)], &remaining), 1);
        let r = bounds(b);
        assert!(r.left >= 0 && r.right <= 800 && r.top >= 0 && r.bottom <= 600);
        DestroyWindow(b).unwrap();
    }
}

pub fn utc_offset() -> i32 {
    use windows::Win32::System::SystemInformation::{GetLocalTime, GetSystemTime};
    unsafe {
        let utc = GetSystemTime();
        let local = GetLocalTime();
        let minutes = |h: u16, m: u16| i32::from(h) * 60 + i32::from(m);
        let mut offset = minutes(local.wHour, local.wMinute) - minutes(utc.wHour, utc.wMinute);
        if local.wDay != utc.wDay {
            offset += if offset < 0 { 1440 } else { -1440 }
        }
        offset
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn aligns_to_negative_origin_monitor_with_scaling() {
        let screen = Screen {
            identity: None,
            work: RECT {
                left: -2560,
                right: 0,
                top: 0,
                bottom: 1400,
            },
            scale: 1.5,
            primary: false,
        };
        let (x, y, w, h, _) = geometry(true, false, screen);
        assert_eq!((x, y, w, h), (-2195, 415, 1830, 975));
        let (_, top, _, small, _) = geometry(false, true, screen);
        assert_eq!((top, small), (10, 102));
    }
    #[test]
    fn stays_in_small_work_area() {
        let screen = Screen {
            identity: None,
            work: RECT {
                left: 100,
                right: 900,
                top: 10,
                bottom: 510,
            },
            scale: 1.,
            primary: false,
        };
        assert_eq!(geometry(true, false, screen), (108, 20, 784, 480, 1.));
    }
}

#[test]
#[ignore = "Checks the floating dock hit region on a hidden test window"]
fn auto_hide_region() {
    use windows::core::w;
    unsafe {
        let h = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            w!("STATIC"),
            w!("RustBar region fixture"),
            WS_POPUP,
            0,
            0,
            1080,
            68,
            None,
            None,
            None,
            None,
        )
        .unwrap();
        let region = CreateRectRgn(0, 0, 0, 0);
        TUCKED.set(true);
        shape(h, 1080, 68, 1., false, false, None);
        let _ = GetWindowRgn(h, region);
        let handle = PtInRegion(region, 540, 34).as_bool();
        let outside = PtInRegion(region, 60, 34).as_bool();
        TUCKED.set(false);
        shape(h, 1080, 68, 1., false, false, None);
        let _ = GetWindowRgn(h, region);
        let restored = PtInRegion(region, 60, 34).as_bool();
        let _ = DeleteObject(region.into());
        let _ = DestroyWindow(h);
        assert!(handle && !outside && restored)
    }
}

// Render-to-image reads the entire swap chain, including pixels Windows clips.
// Keep the original RGBA inside the native region. Clear hidden RGB too so
// scaled previews and alpha-aware recordings do not acquire a colored fringe.
#[cfg(any(test, feature = "visual-tests"))]
pub fn apply_region(frame: &mut image::RgbaImage, mask: &[bool]) {
    assert_eq!(
        frame.as_raw().len() / 4,
        mask.len(),
        "Window region size changed"
    );
    for (pixel, &visible) in frame.pixels_mut().zip(mask) {
        if !visible {
            *pixel = image::Rgba([0; 4]);
        }
    }
}
#[test]
fn preview_preserves_glass_and_clears_the_gaps() {
    let glass = image::Rgba([14, 18, 30, 169]);
    let mut image = image::RgbaImage::from_pixel(3, 2, glass);
    let mask = [false, true, false, true, false, true];
    apply_region(&mut image, &mask);
    for (p, show) in image.pixels().zip(mask) {
        assert_eq!(*p, if show { glass } else { image::Rgba([0; 4]) })
    }
}

#[cfg(feature = "visual-tests")]
pub fn island_mask(id: isize, width: u32, height: u32) -> Vec<bool> {
    unsafe {
        let h = HWND(id as _);
        let mut origin = POINT::default();
        let mut frame = RECT::default();
        assert!(ClientToScreen(h, &mut origin).as_bool());
        GetWindowRect(h, &mut frame).unwrap();
        let region = CreateRectRgn(0, 0, 0, 0);
        let result = GetWindowRgn(h, region);
        if result.0 == 0 {
            let _ = DeleteObject(region.into());
            panic!("Missing native region for floating capture");
        }
        let mut mask = Vec::with_capacity(width as usize * height as usize);
        for y in 0..height as i32 {
            for x in 0..width as i32 {
                mask.push(
                    PtInRegion(region, origin.x - frame.left + x, origin.y - frame.top + y)
                        .as_bool(),
                )
            }
        }
        let _ = DeleteObject(region.into());
        mask
    }
}
#[test]
#[ignore = "Verifies island hit testing on a hidden disposable window"]
fn taskbar_region() {
    use windows::core::w;
    unsafe {
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            w!("STATIC"),
            w!("RustBar taskbar fixture"),
            WS_POPUP,
            0,
            0,
            3840,
            1300,
            None,
            None,
            None,
            None,
        )
        .unwrap();
        let region = CreateRectRgn(0, 0, 0, 0);
        for dpi in [1., 1.25, 1.5, 1.75, 2.] {
            let at = |n: f32| (dpi * n).round() as i32;
            for (open, island, height) in [
                (true, None, 634.),
                (false, None, 52.),
                (false, Some(false), 476.),
                (true, None, 634.),
            ] {
                ISLAND.set(island);
                shape(hwnd, 3840, at(height), dpi, open, true, None);
                let _ = GetWindowRgn(hwnd, region);
                let hit = |x, y| PtInRegion(region, x, at(y)).as_bool();
                assert!(hit(30, height - 26.) && hit(3810, height - 26.));
                assert_eq!(hit(0, 0.), !open && island.is_none());
                assert!(hit(0, height - 1.) && hit(3839, height - 1.));
                if open || island.is_some() {
                    assert!(!hit(60, 300.) && !hit(3780, 300.) && hit(1920, 300.));
                }
                if open {
                    assert!(hit(1920 - at(600.), 100.) && !hit(1920 + at(612.), 100.));
                }
            }
        }
        let _ = DeleteObject(region.into());
        DestroyWindow(hwnd).unwrap();
    }
}
#[test]
#[ignore = "Verifies island hit testing on a hidden disposable window"]
fn island_region() {
    use windows::core::w;
    unsafe {
        let h = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            w!("STATIC"),
            w!("RustBar island fixture"),
            WS_POPUP,
            0,
            0,
            1080,
            492,
            None,
            None,
            None,
            None,
        )
        .unwrap();
        let region = CreateRectRgn(0, 0, 0, 0);
        for (top, dock, panel) in [(true, 34, 186), (false, 458, 302)] {
            ISLAND.set(Some(top));
            shape(h, 1080, 492, 1., false, false, None);
            let _ = GetWindowRgn(h, region);
            let hit = |x, y| PtInRegion(region, x, y).as_bool();
            assert!(hit(540, panel) && hit(540, dock) && hit(30, dock));
            assert!(!hit(540, if top { 410 } else { 90 }));
            assert!(!hit(30, panel) && !hit(252, dock) && !hit(1000, panel));
        }
        WIDE.set(true);
        for top in [false, true] {
            ISLAND.set(Some(top));
            shape(h, 1080, 492, 1., false, false, None);
            let _ = GetWindowRgn(h, region);
            assert!(PtInRegion(region, 160, 240).as_bool());
            assert!(!PtInRegion(region, 55, 240).as_bool());
        }
        for dpi in [1., 1.25, 1.5, 1.75, 2.] {
            let at = |n: f32| (n * dpi).round() as i32;
            for top in [true, false] {
                ISLAND.set(None);
                shape(h, at(1080.), at(492.), dpi, false, false, Some(top));
                let _ = GetWindowRgn(h, region);
                assert!(PtInRegion(region, at(540.), at(if top { 34. } else { 458. })).as_bool());
                assert!(!PtInRegion(region, at(540.), at(230.)).as_bool());
                ISLAND.set(Some(top));
                for wide in [false, true, false] {
                    WIDE.set(wide);
                    shape(h, at(1080.), at(492.), dpi, false, false, None);
                    let _ = GetWindowRgn(h, region);
                    let hit = |x, y| PtInRegion(region, at(x), at(y)).as_bool();
                    assert!(hit(30., if top { 34. } else { 458. }));
                    assert_eq!(hit(540., if top { 412. } else { 80. }), wide);
                    assert_eq!(hit(172., 246.), wide);
                    assert!(!hit(40., 246.));
                }
            }
        }
        WIDE.set(false);
        ISLAND.set(None);
        let _ = DeleteObject(region.into());
        let _ = DestroyWindow(h);
    }
}

#[test]
#[ignore = "Checks five dock silhouettes on a private native window"]
fn dock_form_regions() {
    use windows::core::w;
    unsafe {
        let window = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            w!("STATIC"),
            w!("RustBar shape fixture"),
            WS_POPUP,
            0,
            0,
            2160,
            984,
            None,
            None,
            None,
            None,
        )
        .unwrap();
        let region = CreateRectRgn(0, 0, 0, 0);
        let mut count = 0;
        for form in 0..5 {
            crate::forms::CURRENT.set(form);
            for dpi in [1., 1.25, 1.5, 1.75, 2.] {
                let at = |n: f32| (dpi * n).round() as i32;
                for top in [true, false] {
                    for panel in [None, Some(false), Some(true)] {
                        ISLAND.set(panel.map(|_| top));
                        WIDE.set(panel == Some(true));
                        shape(window, at(1080.), at(492.), dpi, false, false, Some(top));
                        let _ = GetWindowRgn(window, region);
                        let hit = |x: f32, y: f32| {
                            PtInRegion(region, at(x), at(if top { y } else { 492. - y })).as_bool()
                        };
                        for x in [24., 216., 279., 540., 742., 810., 1038.] {
                            assert!(hit(x, 34.), "control {x} missing at {dpi}x in form {form}");
                        }
                        assert_eq!(hit(252., 34.), form == 2 || form == 3);
                        assert_eq!(hit(776., 34.), form == 2);
                        assert_eq!(hit(540., 2.), form == 4);
                        assert_eq!(hit(110., 7.), matches!(form, 1..=3));
                        assert!(!hit(2., 6.) && !hit(540., 69.) && !hit(34., 190.));
                        assert_eq!(hit(540., 180.), panel.is_some());
                        assert_eq!(hit(172., 230.), panel == Some(true));
                        count += 1;
                    }
                }
            }
        }
        crate::forms::CURRENT.set(0);
        ISLAND.set(None);
        WIDE.set(false);
        let _ = DeleteObject(region.into());
        let _ = DestroyWindow(window);
        assert_eq!(count, 150);
        println!("Verified {count} native region combinations");
    }
}
