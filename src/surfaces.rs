//! Windows UI Automation identities are valid for the lifetime of a control.
//! Always resolve the control again on a fresh worker before invoking an action.
use crate::integrations::Apartment;
use windows::{
    Win32::{
        Foundation::*,
        System::{Com::*, Ole::*},
        UI::{Accessibility::*, WindowsAndMessaging::*},
    },
    core::{BSTR, Interface, Result, w},
};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Identity {
    pub source: isize,
    pub runtime: Vec<i32>,
}
#[derive(Clone)]
pub struct Item {
    pub native: bool,
    pub picture: Option<std::sync::Arc<gpui::RenderImage>>,
    pub key: Identity,
    pub name: String,
    pub crop: RECT,
    pub overflow: bool,
    pub wide: bool,
    pub code: &'static str,
}

fn automation() -> Result<IUIAutomation> {
    unsafe { CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER) }
}
fn id(element: &IUIAutomationElement, h: HWND) -> Option<Identity> {
    unsafe {
        let array = element.GetRuntimeId().ok()?;
        if array.is_null() {
            return None;
        }
        let read = || {
            let lo = SafeArrayGetLBound(array, 1).ok()?;
            let hi = SafeArrayGetUBound(array, 1).ok()?;
            if !(0..64).contains(&hi.checked_sub(lo)?) {
                return None;
            }
            let mut values = Vec::new();
            for index in lo..=hi {
                let mut value = 0i32;
                SafeArrayGetElement(array, &index, (&raw mut value).cast()).ok()?;
                values.push(value);
            }
            Some(Identity {
                source: h.0 as isize,
                runtime: values,
            })
        };
        let result = read();
        let _ = SafeArrayDestroy(array);
        result
    }
}
fn text(value: Result<BSTR>) -> String {
    value
        .map(|s| String::from_utf16_lossy(&s).trim().to_owned())
        .unwrap_or_default()
}
fn missing() -> windows::core::Error {
    E_FAIL.into()
}

pub fn tray(invoke: Option<(Identity, bool)>) -> Result<Vec<Item>> {
    let _apt = Apartment::enter()?;
    let api = automation()?;
    let mut list = Vec::new();
    unsafe {
        let taskbar = FindWindowW(w!("Shell_TrayWnd"), None)?;
        let roots = [
            Some(taskbar),
            FindWindowW(w!("TopLevelWindowForOverflowXamlIsland"), None).ok(),
            FindWindowW(w!("NotifyIconOverflowWindow"), None).ok(),
        ];
        for h in roots.into_iter().flatten() {
            if !IsWindowVisible(h).as_bool() {
                continue;
            }
            let mut host = RECT::default();
            if GetWindowRect(h, &mut host).is_err() {
                continue;
            }
            let Ok(root) = api.ElementFromHandle(h) else {
                continue;
            };
            let Ok(items) = root.FindAll(TreeScope_Descendants, &api.CreateTrueCondition()?) else {
                continue;
            };
            for i in 0..items.Length()? {
                let Ok(element) = items.GetElement(i) else {
                    continue;
                };
                let class = text(element.CurrentClassName());
                if h == taskbar && !class.starts_with("SystemTray.") {
                    continue;
                }
                let Ok(invoker) =
                    element.GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId)
                else {
                    continue;
                };
                let Some(key) = id(&element, h) else { continue };
                if let Some((wanted, context)) = &invoke {
                    if &key != wanted {
                        continue;
                    }
                    if *context {
                        element.cast::<IUIAutomationElement3>()?.ShowContextMenu()?
                    } else {
                        invoker.Invoke()?
                    }
                    return Ok(vec![]);
                }
                let name = text(element.CurrentName());
                let Ok(r) = element.CurrentBoundingRectangle() else {
                    continue;
                };
                if name.is_empty()
                    || r.right <= r.left
                    || r.bottom <= r.top
                    || r.left < host.left
                    || r.right > host.right
                    || r.top < host.top
                    || r.bottom > host.bottom
                {
                    continue;
                }
                let (x, y) = (
                    (r.left + r.right) / 2 - host.left,
                    (r.top + r.bottom) / 2 - host.top,
                );
                let radius = ((r.bottom - r.top).min(r.right - r.left) / 2)
                    .min(((host.bottom - host.top) as f32 * 0.23) as i32)
                    .clamp(1, 32);
                let crop = RECT {
                    left: x - radius,
                    top: y - radius,
                    right: x + radius,
                    bottom: y + radius,
                };
                let code = if class.contains("Omni") {
                    "\u{e713}"
                } else if class.contains("ShowDesktop") {
                    "\u{e7f4}"
                } else {
                    "\u{e74c}"
                };
                list.push(Item {
                    native: false,
                    picture: None,
                    key,
                    name,
                    crop,
                    overflow: h != taskbar,
                    wide: r.right - r.left > r.bottom - r.top,
                    code,
                });
            }
        }
    }
    if invoke.is_some() {
        return Err(missing());
    }
    Ok(list)
}

#[derive(Clone, PartialEq, Eq)]
pub struct Target {
    pub card: Option<Card>,
    pub field: Identity,
    button: Identity,
    pub lines: Vec<String>,
}

pub fn app_matches(header: &str, app: &str) -> bool {
    let name = header.trim();
    name.eq_ignore_ascii_case(app)
        || matches!(
            (app, name),
            ("WhatsApp", "WhatsApp Beta" | "WhatsApp Desktop")
                | ("Telegram", "Telegram Desktop" | "Telegram Beta")
        )
}
impl Target {
    pub fn matches_app(&self, app: &str) -> bool {
        self.card
            .as_ref()
            .is_some_and(|c| app_matches(&c.header, app))
    }
}
fn shell_windows() -> Vec<HWND> {
    // EnumWindows skips some WinRT surfaces, including notification popups.
    let mut result = Vec::new();
    unsafe {
        for class in [
            w!("Windows.UI.Core.CoreWindow"),
            w!("Xaml_WindowedPopupClass"),
            w!("XamlExplorerHostIslandWindow"),
            w!("Windows.UI.Composition.DesktopWindowContentBridge"),
            w!("ControlCenterWindow"),
            w!("NotificationCenterWindow"),
        ] {
            let mut last = None;
            for _ in 0..128 {
                let Ok(h) = FindWindowExW(None, last, class, None) else {
                    break;
                };
                last = Some(h);
                if !IsWindowVisible(h).as_bool() {
                    continue;
                }
                let mut pid = 0;
                GetWindowThreadProcessId(h, Some(&mut pid));
                if crate::desktop::shell_host(pid) {
                    result.push(h)
                }
            }
        }
    }
    result
}
fn send_label(label: &str) -> bool {
    matches!(
        label.trim().to_lowercase().as_str(),
        "send" | "send reply" | "send message" | "gönder" | "yanıt gönder" | "mesaj gönder"
    )
}
fn visible(e: &IUIAutomationElement) -> bool {
    unsafe { e.CurrentIsOffscreen().is_ok_and(|v| !v.as_bool()) }
}
struct Control {
    target: Target,
    input: IUIAutomationValuePattern,
    submit: IUIAutomationElement,
}
fn controls(api: &IUIAutomation, h: HWND) -> Result<Vec<Control>> {
    let mut out = vec![];
    unsafe {
        let root = api.ElementFromHandle(h)?;
        let walker = api.ControlViewWalker()?;
        let all = api.CreateTrueCondition()?;
        let fields = root.FindAll(TreeScope_Descendants, &all)?;
        for i in 0..fields.Length()?.min(1600) {
            let Ok(e) = fields.GetElement(i) else {
                continue;
            };
            if e.CurrentControlType().ok() != Some(UIA_EditControlTypeId)
                || !visible(&e)
                || !e.CurrentIsPassword().is_ok_and(|p| !p.as_bool())
            {
                continue;
            }
            let Ok(input) = e.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
            else {
                continue;
            };
            if input.CurrentIsReadOnly()?.as_bool() {
                continue;
            }
            let Some(field) = id(&e, h) else { continue };
            let mut parent = e;
            for _ in 0..9 {
                let Ok(next) = walker.GetParentElement(&parent) else {
                    break;
                };
                parent = next;
                if parent.CurrentProcessId()? != root.CurrentProcessId()? {
                    break;
                }
                let siblings = parent.FindAll(TreeScope_Descendants, &all)?;
                let len = siblings.Length()?;
                if len > 100 {
                    break;
                }
                let mut buttons = vec![];
                let mut lines = vec![];
                let mut edits = 0;
                for j in 0..len {
                    let item = siblings.GetElement(j)?;
                    if !visible(&item) {
                        continue;
                    }
                    let name = text(item.CurrentName());
                    match item.CurrentControlType()? {
                        kind if kind == UIA_EditControlTypeId => edits += 1,
                        kind if kind == UIA_ButtonControlTypeId && send_label(&name) => {
                            buttons.push(item)
                        }
                        kind if kind == UIA_TextControlTypeId
                            && !name.is_empty()
                            && !lines.contains(&name) =>
                        {
                            lines.push(name)
                        }
                        _ => {}
                    }
                }
                if edits > 1 || buttons.len() > 1 {
                    break;
                }
                if edits == 1 && buttons.len() == 1 && !lines.is_empty() {
                    let submit = buttons.pop().unwrap();
                    let Some(button) = id(&submit, h) else { break };
                    out.push(Control {
                        target: Target {
                            card: None,
                            field,
                            button,
                            lines,
                        },
                        input,
                        submit,
                    });
                    break;
                }
                if api.CompareElements(&root, &parent)?.as_bool() {
                    break;
                }
            }
        }
    }
    Ok(out)
}

#[derive(Clone, PartialEq, Eq)]
pub struct Card {
    header: String,
    text: Vec<String>,
    stamp: String,
}
struct Selection {
    card: Card,
    host: HWND,
    list_item: IUIAutomationElement,
    expand: Option<IUIAutomationElement>,
}

fn cards(api: &IUIAutomation) -> Result<Vec<Selection>> {
    let mut list = Vec::new();
    unsafe {
        let all = api.CreateTrueCondition()?;
        for h in shell_windows() {
            let Ok(root) = api.ElementFromHandle(h) else {
                continue;
            };
            let Ok(nodes) = root.FindAll(TreeScope_Descendants, &all) else {
                continue;
            };
            let mut header = String::new();
            for index in 0..nodes.Length()?.min(1600) {
                let Ok(e) = nodes.GetElement(index) else {
                    continue;
                };
                let class = text(e.CurrentClassName());
                if class == "ListViewHeaderItem" {
                    header.clear();
                    let labels = e.FindAll(TreeScope_Descendants, &all)?;
                    for n in 0..labels.Length()? {
                        let label = labels.GetElement(n)?;
                        if label.CurrentControlType()? == UIA_TextControlTypeId {
                            header = text(label.CurrentName());
                            break;
                        }
                    }
                    continue;
                }
                if class != "ListViewItem" || !visible(&e) {
                    continue;
                }
                let children = e.FindAll(TreeScope_Descendants, &all)?;
                let mut lines = Vec::new();
                let mut stamp = String::new();
                let mut expand = None;
                let mut has_reply = false;
                for n in 0..children.Length()? {
                    let el = children.GetElement(n)?;
                    let name = text(el.CurrentName());
                    let kind = el.CurrentControlType()?;
                    if kind == UIA_TextControlTypeId && !name.is_empty() {
                        lines.push(name)
                    } else if kind == UIA_EditControlTypeId {
                        has_reply = true
                    } else if kind == UIA_ButtonControlTypeId
                        && text(el.CurrentAutomationId()) == "ExpandButton"
                    {
                        stamp = name.split(". ").next().unwrap_or("").to_string();
                        expand = Some(el)
                    }
                }
                if !lines.is_empty() && (expand.is_some() || has_reply) {
                    list.push(Selection {
                        card: Card {
                            header: header.clone(),
                            text: lines,
                            stamp,
                        },
                        host: h,
                        list_item: e,
                        expand: if has_reply { None } else { expand },
                    });
                }
            }
        }
    }
    Ok(list)
}

fn select(api: &IUIAutomation, card: &Card) -> Result<Selection> {
    let mut matches = cards(api)?.into_iter().filter(|v| v.card == *card);
    let item = matches.next().ok_or_else(missing)?;
    if matches.next().is_some() {
        return Err(missing());
    }
    Ok(item)
}
fn resolve(api: &IUIAutomation, card: &Card) -> Result<Target> {
    let selection = select(api, card)?;
    unsafe {
        if let Some(toggle) = selection.expand {
            toggle
                .GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId)?
                .Invoke()?;
            std::thread::sleep(std::time::Duration::from_millis(450))
        }
        let children = selection
            .list_item
            .FindAll(TreeScope_Descendants, &api.CreateTrueCondition()?)?;
        let mut keys = vec![];
        for n in 0..children.Length()? {
            let el = children.GetElement(n)?;
            if el.CurrentControlType()? == UIA_EditControlTypeId
                && let Some(key) = id(&el, selection.host)
            {
                keys.push(key)
            }
        }
        if keys.len() != 1 {
            return Err(missing());
        }
        let mut control = controls(api, selection.host)?
            .into_iter()
            .find(|c| c.target.field == keys[0])
            .ok_or_else(missing)?;
        if !card
            .text
            .iter()
            .all(|line| control.target.lines.contains(line))
        {
            return Err(missing());
        }
        control.target.card = Some(card.clone());
        Ok(control.target)
    }
}

pub fn replies() -> Result<Vec<Target>> {
    let _apt = Apartment::enter()?;
    let api = automation()?;
    let _center = Center::show(&api)?;
    // Notification Center may expose its calendar before the list is populated.
    // Retry only discovery, never expansion, text entry or submission.
    let mut choices = cards(&api)?;
    for _ in 0..4 {
        if !choices.is_empty() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(180));
        choices = cards(&api)?;
    }
    let mut targets = Vec::new();
    for choice in choices {
        let Some(key) = id(&choice.list_item, choice.host) else {
            continue;
        };
        let mut lines = choice.card.text.clone();
        if !choice.card.header.is_empty() {
            lines.insert(0, choice.card.header.clone())
        }
        targets.push(Target {
            field: key.clone(),
            button: key,
            lines,
            card: Some(choice.card),
        });
    }
    Ok(targets)
}

pub fn prepare(candidate: &Target) -> Result<Target> {
    let _apt = Apartment::enter()?;
    let api = automation()?;
    let _center = Center::show(&api)?;
    resolve(&api, candidate.card.as_ref().ok_or_else(missing)?)
}
pub fn send(target: &Target, message: &str) -> Result<()> {
    let _apt = Apartment::enter()?;
    let api = automation()?;
    let _center = Center::show(&api)?;
    let mut verified = resolve(&api, target.card.as_ref().ok_or_else(missing)?)?;
    if verified.lines != target.lines {
        return Err(missing());
    }
    verified.card = None;
    deliver(&api, HWND(verified.field.source as _), &verified, message)
}

fn deliver(api: &IUIAutomation, h: HWND, target: &Target, message: &str) -> Result<()> {
    if message.trim().is_empty() || message.chars().count() > 1000 {
        return Err(missing());
    }
    let lookup = || {
        controls(api, h)?
            .into_iter()
            .find(|c| &c.target == target)
            .ok_or_else(missing)
    };
    let c = lookup()?;
    unsafe {
        let current = String::from_utf16_lossy(&c.input.CurrentValue()?);
        if !current.is_empty() && current != message {
            return Err(missing());
        }
        c.input.SetValue(&BSTR::from(message))?;
        for _ in 0..10 {
            std::thread::sleep(std::time::Duration::from_millis(45));
            let c = lookup()?;
            if c.submit.CurrentIsEnabled()?.as_bool()
                && String::from_utf16_lossy(&c.input.CurrentValue()?) == message
            {
                return c
                    .submit
                    .GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId)?
                    .Invoke();
            }
        }
    }
    Err(missing())
}
impl Item {
    pub fn label(&self) -> String {
        self.name
            .lines()
            .next()
            .unwrap_or_default()
            .split(" - ")
            .next()
            .unwrap_or_default()
            .chars()
            .take(50)
            .collect()
    }
}
fn toggle_center() -> Result<()> {
    use windows::Win32::UI::Input::KeyboardAndMouse::*;
    let key = |v, flags| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: v,
                dwFlags: flags,
                ..Default::default()
            },
        },
    };
    let keys = [
        key(VK_LWIN, KEYBD_EVENT_FLAGS(0)),
        key(VK_N, KEYBD_EVENT_FLAGS(0)),
        key(VK_N, KEYEVENTF_KEYUP),
        key(VK_LWIN, KEYEVENTF_KEYUP),
    ];
    unsafe {
        if [VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN]
            .into_iter()
            .any(|k| GetAsyncKeyState(k.0 as i32) < 0)
        {
            return Err(missing());
        }
        if SendInput(&keys, size_of::<INPUT>() as i32) == 4 {
            Ok(())
        } else {
            Err(missing())
        }
    }
}
struct Center(Option<isize>);
impl Center {
    fn show(api: &IUIAutomation) -> Result<Self> {
        let check = || {
            shell_windows().into_iter().find(|&h| unsafe {
                api.ElementFromHandle(h)
                    .and_then(|r| r.FindAll(TreeScope_Descendants, &api.CreateTrueCondition()?))
                    .is_ok_and(|items| {
                        items.Length().unwrap_or_default() > 20
                            && (0..items.Length().unwrap_or_default()).any(|i| {
                                items
                                    .GetElement(i)
                                    .is_ok_and(|e| text(e.CurrentClassName()) == "CalendarView")
                            })
                    })
            })
        };
        if check().is_some() {
            return Ok(Self(None));
        }
        toggle_center()?;
        std::thread::sleep(std::time::Duration::from_millis(750));
        let fg = unsafe { GetForegroundWindow() };
        let mut pid = 0;
        unsafe { GetWindowThreadProcessId(fg, Some(&mut pid)) };
        Ok(Self(
            crate::desktop::shell_host(pid).then_some(fg.0 as isize),
        ))
    }
}
impl Drop for Center {
    fn drop(&mut self) {
        if self.0 == Some(unsafe { GetForegroundWindow() }.0 as isize) {
            let _ = toggle_center();
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn send_is_explicit() {
        assert!(send_label("Gönder"));
        assert!(send_label("Send reply"));
        assert!(!send_label("Send to everyone"));
        assert!(!send_label("Dismiss"))
    }
    #[test]
    #[ignore = "Requires interactive Explorer"]
    fn tray_inventory() {
        let items = tray(None).unwrap();
        println!("Live controls: {}", items.len());
        assert!(!items.is_empty());
        assert!(
            items
                .iter()
                .all(|i| i.crop.right > i.crop.left && i.crop.bottom > i.crop.top)
        );
    }
    #[test]
    #[ignore = "Uses only the local test form created by packaging/test-reply.ps1"]
    fn local_reply() {
        let _apt = Apartment::enter().unwrap();
        let api = automation().unwrap();
        let hwnd = unsafe {
            FindWindowW(
                None,
                &windows::core::HSTRING::from(format!(
                    "RustBar.LocalReplyFixture-{}",
                    std::env::var("RUSTBAR_FIXTURE_PID").unwrap()
                )),
            )
            .unwrap()
        };
        let mut pid = 0;
        unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
        assert_eq!(
            pid.to_string(),
            std::env::var("RUSTBAR_FIXTURE_PID").unwrap()
        );
        let targets = controls(&api, hwnd).unwrap();
        assert_eq!(targets.len(), 1);
        let target = &targets[0].target;
        assert!(target.lines.iter().any(|t| t == "Local test message"));
        let mut stale = target.clone();
        stale.lines.push("changed".into());
        assert!(deliver(&api, hwnd, &stale, "invalid").is_err());
        assert!(deliver(&api, hwnd, target, "   ").is_err());
        deliver(&api, hwnd, target, "Hello from RustBar").unwrap();
    }
    #[test]
    #[ignore = "Uses a local test-only Windows toast registered by packaging/test-toast.ps1"]
    fn native_toast() -> Result<()> {
        use windows::{
            Data::Xml::Dom::XmlDocument,
            Foundation::{IPropertyValue, TypedEventHandler},
            UI::Notifications::{
                ToastActivatedEventArgs, ToastNotification, ToastNotificationManager,
            },
            core::{HSTRING, IInspectable},
        };
        let _apt = Apartment::enter()?;
        let name = std::env::var("RUSTBAR_TOAST_FIXTURE").unwrap();
        assert!(name.starts_with("RustBar.LocalTest."));
        let marker = format!("Local RustBar check {}", name.rsplit('.').next().unwrap());
        let application = HSTRING::from(&name);
        let document = XmlDocument::new()?;
        document.LoadXml(&HSTRING::from(format!(r#"<toast duration="long"><visual><binding template="ToastGeneric"><text>{marker}</text><text>Reply test on this PC only</text></binding></visual><actions><input id="reply" type="text" placeHolderContent="Reply"/><action content="Send" arguments="local" hint-inputId="reply"/></actions><audio silent="true"/></toast>"#)))?;
        let toast = ToastNotification::CreateToastNotification(&document)?;
        let group = HSTRING::from("rustbar-test");
        toast.SetGroup(&group)?;
        toast.SetTag(&HSTRING::from("fixture"))?;
        let sender = ToastNotificationManager::CreateToastNotifierWithId(&application)?;
        let (tx, rx) = std::sync::mpsc::channel();
        let event = TypedEventHandler::<ToastNotification, IInspectable>::new(move |_, args| {
            let value = args
                .ok()?
                .cast::<ToastActivatedEventArgs>()?
                .UserInput()?
                .Lookup(&HSTRING::from("reply"))?
                .cast::<IPropertyValue>()?
                .GetString()?;
            let _ = tx.send(value.to_string_lossy());
            Ok(())
        });
        let token = toast.Activated(&event)?;
        use windows::UI::Notifications::ToastFailedEventArgs;
        let failure =
            TypedEventHandler::<ToastNotification, ToastFailedEventArgs>::new(move |_, args| {
                eprintln!("Toast error {:?}", args.ok()?.ErrorCode()?);
                Ok(())
            });
        let _failure_token = toast.Failed(&failure)?;
        sender.Show(&toast)?;

        eprintln!("setting {:?}", sender.Setting()?);
        std::thread::sleep(std::time::Duration::from_millis(900));
        let count = ToastNotificationManager::History()?
            .GetHistoryWithId(&application)?
            .Size()?;
        eprintln!("Fixture toast count: {count}");
        let result = || -> Result<()> {
            let target = replies()?
                .into_iter()
                .find(|t| t.lines.iter().any(|line| line == &marker))
                .ok_or_else(missing)?;
            eprintln!("Matched test notification");
            std::thread::sleep(std::time::Duration::from_millis(800));
            let confirmed = prepare(&target)?;
            eprintln!("Confirmed reply field");
            std::thread::sleep(std::time::Duration::from_millis(800));
            send(&confirmed, "RUSTBAR-LOCAL-OK")
        };
        let invoked = result().is_ok();
        let received = rx.recv_timeout(std::time::Duration::from_secs(3)).ok();
        let _ = sender.Hide(&toast);
        let _ = toast.RemoveActivated(token);
        let _ = ToastNotificationManager::History()?.RemoveGroupWithId(&group, &application);
        eprintln!(
            "Windows reply invoked: {invoked}; local callback verified: {}",
            received.as_deref() == Some("RUSTBAR-LOCAL-OK")
        );
        assert_eq!(received.as_deref(), Some("RUSTBAR-LOCAL-OK"));
        Ok(())
    }
    fn self_test(card: &Card, app: &str) -> bool {
        if !app_matches(&card.header, app)
            || !card.text.iter().any(|line| line.trim() == "RustBar test")
        {
            return false;
        }
        let Some(title) = card.text.first().map(|line| line.trim()) else {
            return false;
        };
        match app {
            "WhatsApp" => {
                matches!(
                    title,
                    "Message yourself" | "Kendine mesaj gönder" | "Kendinize mesaj gönderin"
                ) || [" (You)", " (Siz)", " (Sen)"]
                    .iter()
                    .any(|end| title.ends_with(end))
            }
            "Telegram" => matches!(
                title,
                "Saved Messages" | "Kayıtlı Mesajlar" | "Kayıtlı mesajlar"
            ),
            _ => matches!(
                title,
                "My Notes" | "Notlarım" | "Message yourself" | "Kendine mesaj gönder"
            ),
        }
    }

    #[test]
    fn self_test_requires_source_title_and_exact_marker() {
        let mut card = Card {
            header: "Telegram Desktop".into(),
            text: vec!["Kayıtlı Mesajlar".into(), "RustBar test".into()],
            stamp: String::new(),
        };
        assert!(self_test(&card, "Telegram"));
        assert!(!self_test(&card, "WhatsApp"));
        card.header = "Other Telegram".into();
        assert!(!self_test(&card, "Telegram"));
        card.header = "WhatsApp".into();
        card.text.insert(0, "Private (Siz)".into());
        assert!(self_test(&card, "WhatsApp"));
        card.text[0] = "Other".into();
        assert!(!self_test(&card, "WhatsApp"));
        card.text[0] = "Private (You)".into();
        card.text[2].push('!');
        assert!(!self_test(&card, "WhatsApp"));
    }

    #[test]
    #[ignore = "Checks visible self-chat test notifications without sending messages"]
    fn messaging_preflight() -> Result<()> {
        let targets = replies()?;
        for app in [
            "WhatsApp",
            "Telegram",
            "Viber",
            "Microsoft Teams",
            "Signal",
            "Discord",
        ] {
            let cards = targets
                .iter()
                .filter(|t| t.matches_app(app))
                .collect::<Vec<_>>();
            let markers = cards
                .iter()
                .filter(|t| t.lines.iter().any(|l| l.trim() == "RustBar test"))
                .count();
            let matches = cards
                .iter()
                .filter(|t| t.card.as_ref().is_some_and(|c| self_test(c, app)))
                .collect::<Vec<_>>();
            eprintln!(
                "{app}: cards={}, markers={markers}, matching self-test cards={}",
                cards.len(),
                matches.len()
            );
            if matches.len() == 1 && markers == 1 {
                let target = prepare(matches[0])?;
                assert!(target.lines.iter().any(|l| l.trim() == "RustBar test"));
                eprintln!("{app}: native reply control verified; no message sent")
            } else if matches!(app, "WhatsApp" | "Telegram") {
                eprintln!("{app}: SKIPPED, no unique self-chat marker");
            }
        }
        Ok(())
    }
}
