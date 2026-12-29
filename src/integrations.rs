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

pub struct Notice {
    pub app_id: String,
    pub id: u32,
    pub app: String,
    pub message: String,
}
pub fn notices(dismiss: Option<u32>) -> Result<Vec<Notice>> {
    let _apt = Apartment::enter()?;
    let listener = Listener::Current()?;
    if listener.GetAccessStatus()? != Access::Allowed {
        return Err(windows::core::Error::from(
            windows::Win32::Foundation::E_ACCESSDENIED,
        ));
    }
    if let Some(id) = dismiss {
        listener.RemoveNotification(id)?
    }
    let mut items = vec![];
    for n in listener
        .GetNotificationsAsync(NotificationKinds::Toast)?
        .join()?
        .into_iter()
        .take(50)
    {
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
