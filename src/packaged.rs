//! Packaged Windows applications hosted by ApplicationFrameHost.
//! A host PID or path cannot identify which app to group, restore or activate.
use windows::{
    Win32::{
        Foundation::{CloseHandle, HWND, LPARAM},
        System::{Com::*, Threading::*},
        UI::{Shell::*, WindowsAndMessaging::*},
    },
    core::{BOOL, HSTRING, PCWSTR},
};

const PREFIX: &str = "appx:";
pub fn hosted(path: &str) -> bool {
    std::path::Path::new(path)
        .file_name()
        .is_some_and(|p| p.eq_ignore_ascii_case("ApplicationFrameHost.exe"))
}
pub fn id(target: &str) -> Option<&str> {
    let value = target.strip_prefix(PREFIX)?;
    let (family, entry) = value.split_once('!')?;
    let valid = |text: &str| {
        !text.is_empty()
            && text
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
    };
    (value.len() <= 130 && family.contains('_') && valid(family) && valid(entry)).then_some(value)
}
fn process_id(pid: u32) -> Option<String> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetApplicationUserModelId(
            process: *mut std::ffi::c_void,
            length: *mut u32,
            name: *mut u16,
        ) -> u32;
    }
    let mut buffer = [0u16; 132];
    let mut len = buffer.len() as u32;
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let status = GetApplicationUserModelId(handle.0, &mut len, buffer.as_mut_ptr());
        let _ = CloseHandle(handle);
        if status != 0 || len < 2 || len as usize > buffer.len() {
            return None;
        }
    }
    let target = format!(
        "{PREFIX}{}",
        String::from_utf16_lossy(&buffer[..len as usize - 1])
    );
    id(&target)?;
    Some(target)
}
unsafe extern "system" fn children(child: HWND, data: LPARAM) -> BOOL {
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(child, Some(&mut pid));
        let pids = &mut *(data.0 as *mut Vec<u32>);
        if pid != 0 && !pids.contains(&pid) {
            pids.push(pid);
        }
    }
    BOOL(1)
}
pub fn resolve(hwnd: isize, host: u32) -> Option<String> {
    let mut pids = Vec::<u32>::new();
    unsafe {
        let _ = EnumChildWindows(
            Some(HWND(hwnd as _)),
            Some(children),
            LPARAM((&raw mut pids) as isize),
        );
    }
    let mut ids = pids
        .into_iter()
        .filter(|&pid| pid != host)
        .filter_map(process_id);
    let first = ids.next()?;
    ids.all(|v| v == first).then_some(first)
}
pub fn name(target: &str) -> Option<&str> {
    id(target)?
        .split_once('!')?
        .0
        .rsplit_once('_')
        .map(|(family, _)| family.rsplit('.').next().unwrap_or(family))
}
pub fn launch(target: &str) -> bool {
    if let Some(value) = id(target) {
        let _apt = crate::integrations::Apartment::enter().ok();
        unsafe {
            let Ok(manager): windows::core::Result<IApplicationActivationManager> =
                CoCreateInstance(&ApplicationActivationManager, None, CLSCTX_LOCAL_SERVER)
            else {
                return false;
            };
            return manager
                .ActivateApplication(&HSTRING::from(value), PCWSTR::null(), AO_NONE)
                .is_ok();
        }
    }
    !target.starts_with(PREFIX)
        && !hosted(target)
        && std::process::Command::new(target).spawn().is_ok()
}
#[test]
fn only_package_identities_are_accepted() {
    assert_eq!(
        name("appx:Microsoft.WindowsCalculator_8wekyb3d8bbwe!App"),
        Some("WindowsCalculator")
    );
    for input in [
        "appx:foo!App",
        "appx:foo_x!",
        "appx:a_b!../x",
        "appx:a_b!app!other",
        "appx:a_b!app -arg",
    ] {
        assert_eq!(id(input), None);
    }
}
