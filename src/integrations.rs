use std::path::Path;
use windows::{
    ApplicationModel::DataTransfer::Clipboard,
    UI::Notifications::{
        Management::{
            UserNotificationListener as Listener, UserNotificationListenerAccessStatus as Access,
        },
        NotificationKinds,
    },
    Win32::{
        System::{Com::*, WinRT::*},
        UI::WindowsAndMessaging::*,
    },
    core::{HSTRING, Result},
};

pub struct Apartment;
impl Apartment {
    pub fn enter() -> Result<Self> {
        unsafe { RoInitialize(RO_INIT_MULTITHREADED)? };
        Ok(Self)
    }
}
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { RoUninitialize() }
    }
}

pub fn history() -> Result<Vec<String>> {
    let _apt = Apartment::enter()?;
    let mut list = Vec::new();
    if Clipboard::IsHistoryEnabled()? {
        for item in Clipboard::GetHistoryItemsAsync()?
            .join()?
            .Items()?
            .into_iter()
            .take(25)
        {
            if let Ok(text) = item
                .Content()
                .and_then(|c| c.GetTextAsync())
                .and_then(|op| op.join())
                && !text.is_empty()
                && text.len() <= 65536
            {
                list.push(text.to_string_lossy());
            }
        }
    }
    Ok(list)
}

#[derive(Clone)]
pub struct Notice {
    pub created: i64,
    pub app_id: String,
    pub id: u32,
    pub app: String,
    pub message: String,
}
/// Compare visible controls with Windows history without reading message bodies
/// or requesting a new permission. Missing access must not look like zero cards.
pub type MessengerIds = [Vec<u32>; 2];
pub fn messenger_ids() -> Option<MessengerIds> {
    let _apt = Apartment::enter().ok()?;
    let listener = Listener::Current().ok()?;
    if listener.GetAccessStatus().ok()? != Access::Allowed {
        return None;
    }
    let mut ids = MessengerIds::default();
    let entries = listener
        .GetNotificationsAsync(NotificationKinds::Toast)
        .ok()?
        .join()
        .ok()?;
    for entry in entries {
        let Ok(label) = entry
            .AppInfo()
            .and_then(|a| a.DisplayInfo())
            .and_then(|d| d.DisplayName())
        else {
            continue;
        };
        let name = label.to_string_lossy();
        for (i, app) in crate::surfaces::MESSENGERS.into_iter().enumerate() {
            if crate::surfaces::app_matches(&name, app) {
                ids[i].push(entry.Id().ok()?)
            }
        }
    }
    Some(ids)
}

pub fn has_new_card(before: &MessengerIds, after: &MessengerIds) -> bool {
    before
        .iter()
        .zip(after)
        .any(|(old, new)| new.iter().any(|id| !old.contains(id)))
}
#[test]
fn notification_watch_detects_replacement_but_ignores_removal() {
    let old = [vec![1, 2], vec![3]];
    assert!(!has_new_card(&old, &[vec![2, 1], vec![]]));
    assert!(has_new_card(&old, &[vec![1, 2], vec![4]]));
    assert!(has_new_card(&old, &[vec![1, 3], vec![3]]));
}

fn newest_first<T>(rows: &mut Vec<(i64, T)>) {
    rows.sort_by_key(|(created, _)| std::cmp::Reverse(*created));
    rows.truncate(50);
}
#[test]
fn rank_before_limiting_notification_history() {
    for mut rows in [
        (1..=90).map(|i| (i, i)).collect::<Vec<_>>(),
        (1..=90).rev().map(|i| (i, i)).collect::<Vec<_>>(),
    ] {
        newest_first(&mut rows);
        assert_eq!(rows.len(), 50);
        assert_eq!(rows[0], (90, 90));
        assert_eq!(rows[49], (41, 41));
    }
}

pub fn notices(dismiss: Option<crate::center::NoticeKey>) -> Result<Vec<Notice>> {
    let _apt = Apartment::enter()?;
    let listener = Listener::Current()?;
    if listener.GetAccessStatus()? != Access::Allowed {
        return Err(windows::core::Error::from(
            windows::Win32::Foundation::E_ACCESSDENIED,
        ));
    }
    if let Some(key) = dismiss {
        let current = listener.GetNotification(key.id)?;
        if key.source.is_empty()
            || current.AppInfo()?.AppUserModelId()?.to_string_lossy() != key.source
            || current.CreationTime()?.universal_time != key.created
        {
            return Err(windows::core::Error::from(
                windows::Win32::Foundation::E_FAIL,
            ));
        }
        listener.RemoveNotification(key.id)?
    }
    let mut items = vec![];
    // Windows can return the oldest entries first. Rank inexpensive timestamps
    // before fetching bindings and app metadata for the visible snapshot.
    let mut ranked: Vec<_> = listener
        .GetNotificationsAsync(NotificationKinds::Toast)?
        .join()?
        .into_iter()
        .map(|n| {
            let created = n
                .CreationTime()
                .map(|t| t.universal_time)
                .unwrap_or_default();
            (created, n)
        })
        .collect();
    newest_first(&mut ranked);
    for (created, n) in ranked {
        let Some(binding) = n
            .Notification()
            .and_then(|v| v.Visual())
            .and_then(|v| v.GetBinding(&HSTRING::from("ToastGeneric")))
            .ok()
        else {
            continue;
        };
        let Ok(elements) = binding.GetTextElements() else {
            continue;
        };
        let app = n
            .AppInfo()
            .and_then(|a| a.DisplayInfo())
            .and_then(|d| d.DisplayName())
            .map(|n| n.to_string_lossy())
            .unwrap_or_default();
        let message = elements
            .into_iter()
            .filter_map(|t| t.Text().ok().map(|t| t.to_string_lossy()))
            .collect::<Vec<_>>()
            .join("  ·  ");
        if let Ok(id) = n.Id() {
            items.push(Notice {
                created,
                id,
                app,
                message,
                app_id: n
                    .AppInfo()
                    .and_then(|v| v.AppUserModelId())
                    .map(|v| v.to_string_lossy())
                    .unwrap_or_default(),
            })
        }
    }
    Ok(items)
}
pub fn open(path: &Path) -> bool {
    use windows::Win32::UI::Shell::ShellExecuteW;
    unsafe {
        ShellExecuteW(
            None,
            None,
            &HSTRING::from(path.as_os_str()),
            None,
            None,
            SW_SHOWNORMAL,
        )
        .0 as usize
            > 32
    }
}

pub fn activate(app: &str) -> bool {
    use windows::Win32::UI::Shell::{
        AO_NONE, ApplicationActivationManager, IApplicationActivationManager,
    };
    unsafe {
        let Ok(manager): Result<IApplicationActivationManager> =
            CoCreateInstance(&ApplicationActivationManager, None, CLSCTX_LOCAL_SERVER)
        else {
            return false;
        };
        manager
            .ActivateApplication(&HSTRING::from(app), None, AO_NONE)
            .is_ok()
    }
}

#[cfg(any(test, feature = "visual-tests"))]
pub fn center_fixture() -> Result<Vec<Notice>> {
    use windows::{
        Data::Xml::Dom::XmlDocument,
        UI::Notifications::{ToastNotification, ToastNotificationManager as Manager},
    };
    let _apt = Apartment::enter()?;
    let id = std::env::var("RUSTBAR_TOAST_FIXTURE").expect("Use packaging/test-center.ps1");
    assert!(
        id.strip_prefix("RustBar.LocalTest.")
            .is_some_and(|s| s.len() == 32 && s.bytes().all(|b| b.is_ascii_hexdigit()))
    );
    let application = HSTRING::from(&id);
    let group = HSTRING::from("rustbar-center");
    let sender = Manager::CreateToastNotifierWithId(&application)?;
    let history = Manager::History()?;
    let check = || -> Result<Vec<Notice>> {
        for (i, text) in [
            "Notification delivery confirmed",
            "Workspace synchronized",
            "Plugin validation complete",
            "Review the new board layout",
        ]
        .iter()
        .enumerate()
        {
            let xml = XmlDocument::new()?;
            xml.LoadXml(&HSTRING::from(format!(r#"<toast><visual><binding template="ToastGeneric"><text>RustBar</text><text>{text}</text></binding></visual><audio silent="true"/></toast>"#)))?;
            let toast = ToastNotification::CreateToastNotification(&xml)?;
            toast.SetSuppressPopup(true)?;
            toast.SetGroup(&group)?;
            toast.SetTag(&HSTRING::from(format!("test{i}")))?;
            sender.Show(&toast)?;
        }
        let read = || -> Result<Vec<Notice>> {
            Ok(notices(None)?
                .into_iter()
                .filter(|n| n.app_id == id)
                .collect())
        };
        let mut rows = vec![];
        for _ in 0..15 {
            std::thread::sleep(std::time::Duration::from_millis(250));
            rows = read()?;
            if rows.len() == 4 {
                break;
            }
        }
        if rows.len() != 4 {
            return Err(windows::core::Error::from(
                windows::Win32::Foundation::E_FAIL,
            ));
        }
        let key = rows[0].identity();
        let mut stale = key.clone();
        stale.created += 1;
        if notices(Some(stale)).is_ok() || read()?.len() != 4 {
            return Err(windows::core::Error::from(
                windows::Win32::Foundation::E_FAIL,
            ));
        }
        let _ = notices(Some(key.clone()))?;
        for _ in 0..12 {
            let rows = read()?;
            if rows.len() == 3
                && rows
                    .iter()
                    .all(|n| n.identity() != key && n.message.contains("RustBar"))
            {
                eprintln!(
                    "Windows toast check passed: 4 received, stale dismissal refused, 1 dismissed, 3 retained"
                );
                return Ok(rows);
            }
            std::thread::sleep(std::time::Duration::from_millis(150))
        }
        Err(windows::core::Error::from(
            windows::Win32::Foundation::E_FAIL,
        ))
    };
    let result = check();
    history.RemoveGroupWithId(&group, &application)?;
    result
}
#[test]
#[ignore = "Uses a disposable Windows notification registration"]
fn real_notification_center() {
    let rows = center_fixture().unwrap();
    let mut center = crate::center::Center::default();
    assert!(center.accepts(&rows[0], "rustbar"));
    center.defer(rows[0].identity(), std::time::Instant::now());
    assert!(!center.accepts(&rows[0], ""));
    center.later = true;
    assert!(center.accepts(&rows[0], ""));
}
