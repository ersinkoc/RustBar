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
pub fn process_id(pid: u32) -> Option<String> {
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
fn child_pids(hwnd: isize, host: u32) -> Vec<u32> {
    let mut pids = Vec::<u32>::new();
    unsafe {
        let _ = EnumChildWindows(
            Some(HWND(hwnd as _)),
            Some(children),
            LPARAM((&raw mut pids) as isize),
        );
    }
    pids.retain(|pid| *pid != host);
    pids
}
pub fn resolve(hwnd: isize, host: u32) -> Option<String> {
    let mut ids = child_pids(hwnd, host).into_iter().filter_map(process_id);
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
fn activate(target: &str) -> Option<u32> {
    let value = id(target)?;
    let _apt = crate::integrations::Apartment::enter().ok();
    unsafe {
        let manager: IApplicationActivationManager =
            CoCreateInstance(&ApplicationActivationManager, None, CLSCTX_LOCAL_SERVER).ok()?;
        manager
            .ActivateApplication(&HSTRING::from(value), PCWSTR::null(), AO_NONE)
            .ok()
    }
}
pub fn launch(target: &str) -> bool {
    if id(target).is_some() {
        return activate(target).is_some();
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

/// Manual integration test. Only use with Calculator and Clock closed.
#[cfg(test)]
mod tests {
    use super::*;
    const TARGETS: [&str; 2] = [
        "appx:Microsoft.WindowsCalculator_8wekyb3d8bbwe!App",
        "appx:Microsoft.WindowsAlarms_8wekyb3d8bbwe!App",
    ];
    #[test]
    #[ignore = "Checks installed Windows package icons without starting apps"]
    fn installed_icons() {
        let _apt = crate::integrations::Apartment::enter().unwrap();
        for target in TARGETS {
            assert!(
                crate::desktop::pin_icon(target).is_some(),
                "No icon for {target}"
            );
        }
    }

    #[test]
    #[ignore = "Opens Calculator and Clock twice and closes only new test windows"]
    fn relaunch() {
        use std::{thread::sleep, time::Duration};
        use windows::Win32::Foundation::{LPARAM, WPARAM};
        fn scan() -> Vec<(isize, u32, String)> {
            unsafe extern "system" fn collect(h: HWND, p: LPARAM) -> BOOL {
                unsafe {
                    let mut pid = 0;
                    GetWindowThreadProcessId(h, Some(&mut pid));
                    if pid != 0 && IsWindowVisible(h).as_bool() && GetWindowTextLengthW(h) > 0 {
                        let items = &mut *(p.0 as *mut Vec<(isize, u32)>);
                        items.push((h.0 as isize, pid));
                    }
                }
                BOOL(1)
            }
            let mut list = Vec::<(isize, u32)>::new();
            unsafe {
                EnumWindows(Some(collect), LPARAM((&raw mut list) as isize)).unwrap();
            }
            list.into_iter()
                .filter_map(|(id, pid)| {
                    let target = if crate::desktop::executable(pid).is_some_and(|p| hosted(&p)) {
                        resolve(id, pid)
                    } else {
                        process_id(pid)
                    }?;
                    TARGETS
                        .contains(&target.as_str())
                        .then_some((id, pid, target))
                })
                .collect()
        }
        let _apt = crate::integrations::Apartment::enter().unwrap();
        let mut monitor = crate::desktop::Monitor::default();
        let mut pins = Vec::<String>::new();
        for pass in 0..2 {
            assert!(scan().is_empty(), "Existing windows must be left alone");
            let mut opened = Vec::new();
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                for (i, key) in TARGETS.into_iter().enumerate() {
                    let requested = if pass == 0 { key } else { &pins[i] };
                    assert!(!scan().iter().any(|w| w.2 == key));
                    let pid = activate(requested).expect("Activation unavailable");
                    for _ in 0..50 {
                        sleep(Duration::from_millis(200));
                        if let Some(window) = scan().into_iter().find(|w| {
                            w.2 == key && (w.1 == pid || child_pids(w.0, w.1).contains(&pid))
                        }) {
                            opened.push(window);
                            break;
                        }
                    }
                    assert_eq!(opened.len(), i + 1, "Window did not match activation PID");
                }
                sleep(Duration::from_millis(900));
                let snap = monitor.read();
                for (id, pid, target) in &opened {
                    let task = snap
                        .tasks
                        .iter()
                        .find(|t| t.id == *id && t.pid == *pid)
                        .expect("Missing preview");
                    assert_eq!(task.path, *target);
                    assert!(task.icon.is_some());
                    if pass == 0 {
                        pins.push(task.path.clone());
                    }
                }
                assert_ne!(pins[0], pins[1]);
                let mut groups = crate::groups::Groups::default();
                groups.refresh(&snap.tasks);
                for (i, pin) in pins.iter().enumerate() {
                    let members = &groups.members[&crate::groups::Key::path(pin)];
                    assert!(members.iter().any(|&idx| snap.tasks[idx].id == opened[i].0));
                    assert!(members.iter().all(|&idx| snap.tasks[idx].path == *pin));
                }
                eprintln!(
                    "Verified pass {} with {} host windows",
                    pass + 1,
                    opened
                        .iter()
                        .filter(|w| crate::desktop::executable(w.1).is_some_and(|p| hosted(&p)))
                        .count()
                );
            }));
            for w in opened {
                if scan().contains(&w) {
                    unsafe {
                        let _ = PostMessageW(Some(HWND(w.0 as _)), WM_CLOSE, WPARAM(0), LPARAM(0));
                    }
                }
            }
            for _ in 0..25 {
                sleep(Duration::from_millis(200));
                if scan().is_empty() {
                    break;
                }
            }
            if let Err(e) = result {
                std::panic::resume_unwind(e);
            }
            assert!(scan().is_empty(), "Test window remained open");
        }
    }
}
