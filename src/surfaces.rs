//! Windows UI Automation identities are valid for the lifetime of a control.
//! Always resolve the control again on a fresh worker before invoking an action.
use crate::integrations::Apartment;
use windows::core::Interface;
use windows::{
    Win32::{
        Foundation::*,
        System::{Com::*, Ole::*},
        UI::{Accessibility::*, WindowsAndMessaging::*},
    },
    core::{BSTR, Result, w},
};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Identity {
    pub source: isize,
    pub runtime: Vec<i32>,
}
#[derive(Clone)]
pub struct Item {
    pub confirmed: bool,
    pub snapshot: Option<String>,
    pub native: bool,
    pub picture: Option<std::sync::Arc<gpui::RenderImage>>,
    pub key: Identity,
    pub name: String,
    pub crop: RECT,
    pub overflow: bool,
    pub wide: bool,
    pub code: &'static str,
}

/// Shell progress windows can be hosted by Explorer or by another IFileOperation client.
fn title_progress(title: &str) -> Option<u32> {
    let s = title.trim();
    let digits = if let Some(rest) = s.strip_prefix('%') {
        rest.split_whitespace().next()?
    } else {
        s.split_once('%')?.0.trim()
    };
    if digits.is_empty() || digits.len() > 3 || !digits.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok().filter(|n: &u32| *n <= 100)
}
#[test]
fn shell_percentages() {
    for (s, p) in [
        ("42% complete", Some(42)),
        ("%58 tamamlandı", Some(58)),
        ("101% complete", None),
        ("Copying", None),
        ("photo 42%.jpg", None),
    ] {
        assert_eq!(title_progress(s), p)
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Operation {
    pub key: Identity,
    pub pid: u32,
    pub progress: u32,
    pub foreground: bool,
}

#[cfg(test)]
pub fn file_progress() -> Option<u32> {
    let pid = std::env::var("RUSTBAR_COPY_PID")
        .ok()
        .and_then(|v| v.parse::<u32>().ok());
    let list = file_operations();
    list.iter()
        .find(|op| Some(op.pid) == pid)
        .or(list.first())
        .map(|op| op.progress)
}

// A grouped Explorer dialog can contain several independent range controls.
// Other Shell clients only expose their window title. Never retain the title.
pub fn file_operations() -> Vec<Operation> {
    let _apt = Apartment::enter().ok();
    let mut list = Vec::new();
    let mut last = None;
    let explorer =
        std::env::var_os("SystemRoot").map(|p| std::path::PathBuf::from(p).join("explorer.exe"));
    unsafe {
        let front = GetForegroundWindow();
        for _ in 0..12 {
            let Ok(h) = FindWindowExW(None, last, w!("OperationStatusWindow"), None) else {
                break;
            };
            last = Some(h);
            if !IsWindowVisible(h).as_bool() {
                continue;
            }
            let mut pid = 0;
            GetWindowThreadProcessId(h, Some(&mut pid));
            if pid == 0 {
                continue;
            }
            let start = list.len();
            if explorer.as_ref().is_some_and(|path| {
                crate::desktop::executable(pid)
                    .is_some_and(|v| v.eq_ignore_ascii_case(&path.to_string_lossy()))
            }) {
                let _ = read_ranges(h, pid, h == front, &mut list);
            }
            if list.len() == start {
                let mut buf = [0u16; 96];
                let len = GetWindowTextW(h, &mut buf).max(0) as usize;
                if let Some(progress) = title_progress(&String::from_utf16_lossy(&buf[..len])) {
                    list.push(Operation {
                        key: Identity {
                            source: h.0 as isize,
                            runtime: Vec::new(),
                        },
                        pid,
                        progress,
                        foreground: h == front,
                    });
                }
            }
        }
    }
    list
}
fn read_ranges(h: HWND, pid: u32, foreground: bool, list: &mut Vec<Operation>) -> Result<()> {
    unsafe {
        let api = automation()?;
        let root = api.ElementFromHandle(h)?;
        let items = root.FindAll(TreeScope_Descendants, &api.CreateTrueCondition()?)?;
        for i in 0..items.Length()?.min(160) {
            let Ok(el) = items.GetElement(i) else {
                continue;
            };
            if el.CurrentControlType().ok() != Some(UIA_ProgressBarControlTypeId) {
                continue;
            }
            let Ok(range) =
                el.GetCurrentPatternAs::<IUIAutomationRangeValuePattern>(UIA_RangeValuePatternId)
            else {
                continue;
            };
            let (Ok(min), Ok(max), Ok(v)) = (
                range.CurrentMinimum(),
                range.CurrentMaximum(),
                range.CurrentValue(),
            ) else {
                continue;
            };
            if max > min
                && (min..=max).contains(&v)
                && let Some(key) = id(&el, h)
                && !list.iter().any(|op| op.pid == pid && op.key == key)
            {
                list.push(Operation {
                    key,
                    pid,
                    foreground,
                    progress: ((v - min) * 100. / (max - min)).round() as u32,
                });
            }
        }
    }
    Ok(())
}

pub(crate) fn automation() -> Result<IUIAutomation> {
    unsafe { CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER) }
}
pub(crate) fn id(element: &IUIAutomationElement, h: HWND) -> Option<Identity> {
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
pub(crate) fn text(value: Result<BSTR>) -> String {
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
            let hidden = !IsWindowVisible(h).as_bool();
            if hidden && h == taskbar {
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
                if hidden && !name.is_empty() {
                    list.push(Item {
                        confirmed: false,
                        snapshot: None,
                        native: false,
                        overflow: true,
                        wide: false,
                        name,
                        key,
                        crop: RECT::default(),
                        picture: None,
                        code: "\u{e74c}",
                    });
                    continue;
                }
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
                    confirmed: false,
                    snapshot: None,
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
pub(crate) fn visible(e: &IUIAutomationElement) -> bool {
    unsafe { e.CurrentIsOffscreen().is_ok_and(|v| !v.as_bool()) }
}
// Text nested in an input or button is control chrome. It may appear only
// after expansion. A message whose actual text is "Send" must still count.
fn message_text(walker: &IUIAutomationTreeWalker, element: &IUIAutomationElement) -> bool {
    let Ok(parent) = (unsafe { walker.GetParentElement(element) }) else {
        return true;
    };
    !matches!(
        unsafe { parent.CurrentControlType() },
        Ok(kind) if kind==UIA_ButtonControlTypeId || kind==UIA_EditControlTypeId
    )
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
                            && !lines.contains(&name)
                            && message_text(&walker, &item) =>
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

#[derive(Default)]
struct CardText {
    timestamp: String,
    lines: Vec<String>,
}
impl CardText {
    fn push(&mut self, automation_id: &str, value: String) {
        if automation_id == "TimeStamp" && self.timestamp.is_empty() {
            self.timestamp = value;
        } else {
            self.lines.push(value);
        }
    }
}

fn cards(api: &IUIAutomation) -> Result<Vec<Selection>> {
    let mut list = Vec::new();
    unsafe {
        let all = api.CreateTrueCondition()?;
        let walker = api.ControlViewWalker()?;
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
                let mut fields = CardText::default();
                let mut stamp = String::new();
                let mut expand = None;
                let mut has_reply = false;
                for n in 0..children.Length()? {
                    let el = children.GetElement(n)?;
                    let name = text(el.CurrentName());
                    let kind = el.CurrentControlType()?;
                    if kind == UIA_TextControlTypeId && !name.is_empty() {
                        if message_text(&walker, &el) {
                            fields.push(&text(el.CurrentAutomationId()), name)
                        }
                    } else if kind == UIA_EditControlTypeId && visible(&el) {
                        has_reply = true
                    } else if kind == UIA_ButtonControlTypeId
                        && text(el.CurrentAutomationId()) == "ExpandButton"
                    {
                        stamp = name.split(". ").next().unwrap_or("").to_string();
                        expand = Some(el)
                    }
                }
                if !fields.lines.is_empty() && (expand.is_some() || has_reply) {
                    list.push(Selection {
                        card: Card {
                            header: header.clone(),
                            text: fields.lines,
                            stamp: format!("{}\0{}", fields.timestamp, stamp),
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

pub const MESSENGERS: [&str; 2] = ["WhatsApp", "Telegram"];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Match {
    #[default]
    Unavailable,
    NoCard,
    NoMarker,
    Ambiguous,
    OtherChat,
    Candidate,
}

#[derive(Clone, Copy, Default)]
pub struct ChatCheck {
    pub cards: usize,
    pub markers: usize,
    pub state: Match,
}

/// Only a single matching self-chat marker may advance to manual review.
/// Counts never retain message text from rejected candidates.
pub fn inspect_chats(targets: &[Target]) -> ([ChatCheck; 2], Vec<Target>) {
    let mut found = Vec::new();
    let reports = MESSENGERS.map(|app| {
        let mut report = ChatCheck::default();
        let mut candidate = None;
        for t in targets.iter().filter(|t| t.matches_app(app)) {
            report.cards += 1;
            if let Some(card) = &t.card
                && card.text.iter().any(|line| line.trim() == "RustBar test")
            {
                report.markers += 1;
                if self_test(card, app) {
                    candidate = Some(t)
                }
            }
        }
        report.state = match (report.cards, report.markers, candidate) {
            (0, _, _) => Match::NoCard,
            (_, 0, _) => Match::NoMarker,
            (_, 1, Some(t)) => {
                found.push(t.clone());
                Match::Candidate
            }
            (_, 1, None) => Match::OtherChat,
            _ => Match::Ambiguous,
        };
        report
    });
    (reports, found)
}
fn unique_card(api: &IUIAutomation, card: &Card) -> Result<Option<Selection>> {
    let mut matches = cards(api)?.into_iter().filter(|v| v.card == *card);
    let first = matches.next();
    if matches.next().is_some() {
        return Err(missing());
    }
    Ok(first)
}
fn select(api: &IUIAutomation, card: &Card) -> Result<Selection> {
    for attempt in 0..8 {
        if attempt > 0 {
            std::thread::sleep(std::time::Duration::from_millis(170))
        }
        if let Some(item) = unique_card(api, card)? {
            return Ok(item);
        }
    }
    #[cfg(test)]
    {
        eprintln!("No unique card after waiting for Notification Center");
        for candidate in cards(api)? {
            let other = candidate.card;
            if card.text.first() == other.text.first() {
                eprintln!(
                    "Header match={}, body match={}, timestamp match={}",
                    card.header == other.header,
                    card.text == other.text,
                    card.stamp == other.stamp
                );
            }
        }
    }
    Err(missing())
}
fn resolve(api: &IUIAutomation, card: &Card) -> Result<Target> {
    resolve_issue(api, card).map_err(|_| missing())
}
fn resolve_issue(
    api: &IUIAutomation,
    card: &Card,
) -> std::result::Result<Target, crate::center::Issue> {
    use crate::center::Issue;
    let mut selection = select(api, card)?;
    if let Some(toggle) = &selection.expand {
        unsafe {
            toggle
                .GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId)?
                .Invoke()?;
        }
        std::thread::sleep(std::time::Duration::from_millis(300))
    }
    // A card can rebuild its UIA subtree on expansion. Reacquire only when the
    // full card identity still matches. Never repeat the expansion or submit.
    for attempt in 0..7 {
        if attempt > 0 {
            std::thread::sleep(std::time::Duration::from_millis(160));
            let Some(current) = unique_card(api, card)? else {
                continue;
            };
            if current.host != selection.host {
                return Err(Issue::Missing);
            }
            selection = current;
        }
        if let Ok(target) = reply_control(api, &selection, card) {
            return Ok(target);
        }
    }
    #[cfg(test)]
    eprintln!("The matched card has no usable reply control");
    let present = unique_card(api, card)?.is_some_and(|entry| entry.host == selection.host);
    Err(no_field(present))
}
fn no_field(present: bool) -> crate::center::Issue {
    if present {
        crate::center::Issue::Unsupported
    } else {
        crate::center::Issue::Missing
    }
}
#[test]
fn recheck_card_before_reporting_unsupported() {
    assert_eq!(no_field(false), crate::center::Issue::Missing);
    assert_eq!(no_field(true), crate::center::Issue::Unsupported);
}
fn reply_control(api: &IUIAutomation, selection: &Selection, card: &Card) -> Result<Target> {
    unsafe {
        let children = selection
            .list_item
            .FindAll(TreeScope_Descendants, &api.CreateTrueCondition()?)?;
        let mut keys = vec![];
        for n in 0..children.Length()? {
            let el = children.GetElement(n)?;
            if el.CurrentControlType()? == UIA_EditControlTypeId
                && visible(&el)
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

pub fn replies(marker: Option<&str>) -> Result<Vec<Target>> {
    let _apt = Apartment::enter()?;
    let api = automation()?;
    let _center = Center::show(&api)?;
    // Notification Center may expose its calendar before the list is populated.
    // Retry only discovery, never expansion, text entry or submission.
    let mut choices = cards(&api)?;
    let max_wait = if marker.is_some() { 12 } else { 4 };
    for _ in 0..max_wait {
        let ready = choices.iter().any(|entry| {
            marker.is_none_or(|text| entry.card.text.iter().any(|line| line.trim() == text))
        });
        if ready {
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

fn validate_snapshot(
    notice: &crate::integrations::Notice,
    items: &[crate::integrations::Notice],
) -> bool {
    let mut same = items
        .iter()
        .filter(|n| n.app == notice.app && n.message == notice.message);
    same.next()
        .is_some_and(|n| n.identity() == notice.identity())
        && same.next().is_none()
}
fn matches_card(notice: &crate::integrations::Notice, card: &Card) -> bool {
    app_matches(&card.header, &notice.app) && card.text.join("  ·  ") == notice.message
}

#[test]
fn direct_reply_rejects_replaced_or_ambiguous_alerts() {
    let n = crate::integrations::Notice {
        id: 1,
        created: 31,
        app: "App".into(),
        app_id: "vendor.app".into(),
        message: "Person  ·  Hello".into(),
    };
    assert!(validate_snapshot(&n, std::slice::from_ref(&n)));
    assert!(!validate_snapshot(&n, &[]));
    let mut replaced = n.clone();
    replaced.created += 1;
    assert!(!validate_snapshot(&n, std::slice::from_ref(&replaced)));
    assert!(!validate_snapshot(&n, &[n.clone(), replaced]));
    let mut other = n.clone();
    other.app_id = "another.app".into();
    assert!(!validate_snapshot(&n, &[other]));
    let mut card = Card {
        header: "App".into(),
        text: vec!["Person".into(), "Hello".into()],
        stamp: "12".into(),
    };
    assert!(matches_card(&n, &card));
    card.header = "Another app".into();
    assert!(!matches_card(&n, &card));
    card.header = "App".into();
    card.text[0] = "Other recipient".into();
    assert!(!matches_card(&n, &card));
}

/// Retain the same native panel from discovery through validation. Only
/// discovery may retry. A duplicate never advances to the reply editor.
pub fn prepare_notice(
    notice: &crate::integrations::Notice,
) -> std::result::Result<(Target, Target), crate::center::Issue> {
    use crate::center::Issue;
    if Issue::disabled() {
        return Err(Issue::Disabled);
    }
    if notice.app.trim().is_empty() || notice.message.trim().is_empty() || notice.app_id.is_empty()
    {
        return Err(Issue::Missing);
    }
    let snapshot = crate::integrations::notices(None)?;
    if !validate_snapshot(notice, &snapshot) {
        return Err(Issue::Missing);
    }
    let _apt = Apartment::enter()?;
    let api = automation()?;
    let _center = Center::show(&api)?;
    for pass in 0..10 {
        if pass != 0 {
            std::thread::sleep(std::time::Duration::from_millis(175))
        }
        let mut matches = cards(&api)?
            .into_iter()
            .filter(|entry| matches_card(notice, &entry.card));
        let Some(entry) = matches.next() else {
            continue;
        };
        if matches.next().is_some() {
            return Err(Issue::Missing);
        }
        let field = id(&entry.list_item, entry.host).ok_or_else(missing)?;
        let mut lines = vec![entry.card.header.clone()];
        lines.extend(entry.card.text.iter().cloned());
        let target = resolve_issue(&api, &entry.card)?;
        let candidate = Target {
            card: Some(entry.card),
            field: field.clone(),
            button: field,
            lines,
        };
        return Ok((candidate, target));
    }
    Err(Issue::Missing)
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
            let Ok(c) = lookup() else { continue };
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
        // Avoid toggling away an already open panel when its calendar is collapsed.
        if check().is_some() || !cards(api)?.is_empty() {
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
        toast_round_trip(false)
    }

    #[test]
    #[ignore = "Checks a local toast while Notification Center stays open"]
    fn open_center_reply() -> Result<()> {
        toast_round_trip(true)
    }

    fn toast_round_trip(keep_open: bool) -> Result<()> {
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
        // Exercise Notification Center without a competing transient banner.
        toast.SetSuppressPopup(true)?;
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
        // A newly registered fixture may have no per-app entry until its first
        // delivery. Windows still decides whether to accept the silent toast.
        match sender.Setting() {
            Ok(windows::UI::Notifications::NotificationSetting::Enabled) => {}
            Err(e) if e.code().0 as u32 == 0x8007_0490 => {
                eprintln!("No per-app setting for this fresh test identity");
            }
            Ok(setting) => {
                eprintln!(
                    "Native notification fixture unavailable: Windows notification setting {setting:?}"
                );
                let _ = toast.RemoveActivated(token);
                return Err(missing());
            }
            Err(e) => return Err(e),
        }
        sender.Show(&toast)?;
        std::thread::sleep(std::time::Duration::from_millis(900));
        let count = ToastNotificationManager::History()?
            .GetHistoryWithId(&application)?
            .Size()?;
        eprintln!("Fixture toast count: {count}");
        let result = || -> Result<()> {
            let _center = if keep_open {
                Some(Center::show(&automation()?)?)
            } else {
                None
            };
            let snapshot = crate::integrations::notices(None)?;
            eprintln!(
                "Snapshot count={}, fixture ID matches={}, marker matches={}",
                snapshot.len(),
                snapshot.iter().filter(|n| n.app_id == name).count(),
                snapshot
                    .iter()
                    .filter(|n| n.message.contains(&marker))
                    .count()
            );
            let exact = snapshot
                .iter()
                .find(|n| n.app_id == name && n.message.contains(&marker))
                .ok_or_else(missing)?;
            let (_, confirmed) = prepare_notice(exact).map_err(|why| {
                eprintln!("Preparation failed: {}", why.copy().0);
                missing()
            })?;
            eprintln!("Matched test notification and Windows snapshot");
            eprintln!("Confirmed reply field");
            std::thread::sleep(std::time::Duration::from_millis(800));
            send(&confirmed, "RustBar reply test")
        };
        let outcome = result();
        if let Err(e) = &outcome {
            eprintln!("Reply check error {e:?}");
        }
        let invoked = outcome.is_ok();
        let received = rx.recv_timeout(std::time::Duration::from_secs(3)).ok();
        let _ = sender.Hide(&toast);
        let _ = toast.RemoveActivated(token);
        let _ = ToastNotificationManager::History()?.RemoveGroupWithId(&group, &application);
        eprintln!(
            "Windows reply invoked: {invoked}; local callback verified: {}",
            received.as_deref() == Some("RustBar reply test")
        );
        assert_eq!(received.as_deref(), Some("RustBar reply test"));
        Ok(())
    }
    #[test]
    fn ambiguous_markers_never_offer_a_test_reply() {
        let make = |title: &str| {
            let field = Identity {
                source: 1,
                runtime: vec![1],
            };
            let text = vec![title.to_owned(), "RustBar test".into()];
            Target {
                card: Some(Card {
                    header: "Telegram".into(),
                    text: text.clone(),
                    stamp: String::new(),
                }),
                lines: text,
                field: field.clone(),
                button: field,
            }
        };
        let (reports, targets) = inspect_chats(&[make("Saved Messages")]);
        assert_eq!(reports[0].state, Match::NoCard);
        assert_eq!(reports[1].state, Match::Candidate);
        assert_eq!(targets.len(), 1);
        let (reports, targets) = inspect_chats(&[make("Saved Messages"), make("Someone")]);
        assert_eq!(reports[1].state, Match::Ambiguous);
        assert!(targets.is_empty());
        assert_eq!(
            inspect_chats(&[make("Someone")]).0[1].state,
            Match::OtherChat
        );
        let mut wrong = make("Saved Messages");
        wrong.card.as_mut().unwrap().text[1].push('!');
        assert_eq!(inspect_chats(&[wrong]).0[1].state, Match::NoMarker);
        let mut personal = make("Test (You)");
        personal.card.as_mut().unwrap().header = "WhatsApp".into();
        let (reports, targets) = inspect_chats(&[personal, make("Saved Messages")]);
        assert_eq!(targets.len(), 2);
        assert!(
            reports
                .iter()
                .all(|v| v.state == Match::Candidate && v.cards == 1 && v.markers == 1)
        );
    }
    #[test]
    fn timestamp_is_not_a_chat_title() {
        let mut fields = CardText::default();
        for (id, value) in [
            ("TimeStamp", "01:42"),
            ("Title", "Saved Messages"),
            ("Content", "RustBar test"),
        ] {
            fields.push(id, value.to_owned());
        }
        let card = Card {
            header: "Telegram".into(),
            stamp: fields.timestamp,
            text: fields.lines,
        };
        assert_eq!(card.stamp, "01:42");
        assert!(self_test(&card, "Telegram"));
        let mut fields = CardText::default();
        fields.push("Title", "01:42".into());
        fields.push("Content", "Saved Messages".into());
        fields.push("Content", "RustBar test".into());
        assert!(!self_test(
            &Card {
                text: fields.lines,
                ..card
            },
            "Telegram"
        ));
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
        probe_messaging().map(|_| ())
    }

    #[test]
    #[ignore = "Requires visible personal WhatsApp and Telegram test notifications"]
    fn require_both_reply_controls() -> Result<()> {
        let ready = probe_messaging()?;
        assert_eq!(
            ready,
            [true, true],
            "Both live reply fields must be verified. No message was sent."
        );
        Ok(())
    }

    #[test]
    #[ignore = "Waits up to 60 seconds for live Windows messenger notifications without sending"]
    fn wait_for_both_messengers() -> Result<()> {
        use crate::integrations::{has_new_card, messenger_ids};
        let mut ids = messenger_ids().ok_or_else(missing)?;
        let start = std::time::Instant::now();
        let mut observed = [false; 2];
        eprintln!("Initial counts {:?}", ids.each_ref().map(Vec::len));
        while start.elapsed().as_secs() < 60 {
            std::thread::sleep(std::time::Duration::from_secs(2));
            let next = messenger_ids().ok_or_else(missing)?;
            if has_new_card(&ids, &next) {
                for (i, present) in probe_messaging()?.into_iter().enumerate() {
                    observed[i] |= present;
                }
                if observed == [true, true] {
                    return Ok(());
                }
            }
            ids = next;
        }
        for (i, present) in probe_messaging()?.into_iter().enumerate() {
            observed[i] |= present;
        }
        assert_eq!(
            observed,
            [true, true],
            "No verified pair of live reply fields during the observation window"
        );
        Ok(())
    }

    fn probe_messaging() -> Result<[bool; 2]> {
        eprintln!(
            "Windows notification history counts (WhatsApp, Telegram) = {:?}",
            crate::integrations::messenger_ids().map(|ids| ids.each_ref().map(Vec::len))
        );
        let targets = replies(Some("RustBar test"))?;
        let mut ready = [false; 2];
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
                let Ok(target) = prepare(matches[0]) else {
                    eprintln!("{app}: reply control unavailable");
                    continue;
                };
                assert!(target.lines.iter().any(|l| l.trim() == "RustBar test"));
                match app {
                    "WhatsApp" => ready[0] = true,
                    "Telegram" => ready[1] = true,
                    _ => {}
                }
                eprintln!("{app}: native reply control verified; no message sent")
            } else if matches!(app, "WhatsApp" | "Telegram") {
                eprintln!("{app}: SKIPPED, no unique self-chat marker");
            }
        }
        Ok(ready)
    }
}

// Resolve the overflow button by its shell class, never by position.
fn chevron(api: &IUIAutomation) -> Result<IUIAutomationInvokePattern> {
    unsafe {
        let root = api.ElementFromHandle(FindWindowW(w!("Shell_TrayWnd"), None)?)?;
        let nodes = root.FindAll(TreeScope_Descendants, &api.CreateTrueCondition()?)?;
        let mut candidate = None;
        for i in 0..nodes.Length()? {
            let el = nodes.GetElement(i)?;
            let class = text(el.CurrentClassName());
            let aid = text(el.CurrentAutomationId());
            let title = crate::model::normalize(&text(el.CurrentName()));
            let label = matches!(
                title.as_str(),
                "show hidden icons"
                    | "hide hidden icons"
                    | "gizli simgeleri goster"
                    | "gizli simgeleri gizle"
                    | "hidden icons"
                    | "gizli simgeler"
            );
            if !matches!(
                class.as_str(),
                "SystemTray.ChevronIcon" | "SystemTray.ChevronIconView"
            ) && !(class == "SystemTray.NormalButton"
                && (label || aid.to_lowercase().contains("chevron")))
            {
                continue;
            }
            if candidate.is_some() {
                return Err(missing());
            }
            candidate =
                Some(el.GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId)?);
        }
        candidate.ok_or_else(missing)
    }
}
fn overflow_visible() -> bool {
    [
        w!("TopLevelWindowForOverflowXamlIsland"),
        w!("NotifyIconOverflowWindow"),
    ]
    .iter()
    .any(|name| unsafe { FindWindowW(*name, None).is_ok_and(|h| IsWindowVisible(h).as_bool()) })
}
/// Open only the overflow surface and leave application controls untouched.
pub fn inspect_overflow<T>(inspect: impl FnOnce(&[Item]) -> T) -> Result<T> {
    let _apt = Apartment::enter()?;
    let api = automation()?;
    let opened = !overflow_visible();
    if opened {
        unsafe { chevron(&api)?.Invoke()? }
    }
    let result = (|| {
        let mut previous = Vec::new();
        for _ in 0..10 {
            std::thread::sleep(std::time::Duration::from_millis(140));
            if !overflow_visible() {
                continue;
            }
            let items = tray(None)?;
            let visible: Vec<_> = items
                .iter()
                .filter(|v| v.overflow && v.crop.right > 0)
                .map(|v| v.key.clone())
                .collect();
            if !visible.is_empty() && visible == previous {
                return Ok(inspect(&items));
            }
            previous = visible;
        }
        Err(missing())
    })();
    if opened
        && overflow_visible()
        && let Ok(button) = chevron(&api)
    {
        unsafe {
            let _ = button.Invoke();
        }
    }
    result
}
fn matching_icon(items: &[Item], names: &[String]) -> Result<Option<Identity>> {
    let mut hits = items.iter().filter(|v| {
        v.overflow
            && v.crop.right > 0
            && names
                .iter()
                .any(|n| !n.is_empty() && v.name.trim().eq_ignore_ascii_case(n.trim()))
    });
    let hit = hits.next().map(|v| v.key.clone());
    if hits.next().is_some() {
        Err(missing())
    } else {
        Ok(hit)
    }
}
/// Windows owns this registration. Resolve a current control by its position
/// inside the overflow surface, never by its position in the cached list.
fn match_location(items: &[Item], origin: RECT, bounds: RECT) -> Result<Option<Identity>> {
    if bounds.right <= bounds.left
        || bounds.bottom <= bounds.top
        || bounds.left < origin.left
        || bounds.right > origin.right
        || bounds.top < origin.top
        || bounds.bottom > origin.bottom
    {
        return Ok(None);
    }
    let x = bounds.left + (bounds.right - bounds.left) / 2 - origin.left;
    let y = bounds.top + (bounds.bottom - bounds.top) / 2 - origin.top;
    let mut hits = items.iter().filter(|v| {
        v.overflow
            && !v.native
            && v.snapshot.is_none()
            && v.crop.left <= x
            && x < v.crop.right
            && v.crop.top <= y
            && y < v.crop.bottom
    });
    let hit = hits.next().map(|v| v.key.clone());
    if hits.next().is_some() {
        return Err(missing());
    }
    Ok(hit)
}
pub(crate) fn located_icon(
    items: &[Item],
    identifier: &windows::Win32::UI::Shell::NOTIFYICONIDENTIFIER,
) -> Result<Option<Identity>> {
    unsafe {
        let Ok(bounds) = windows::Win32::UI::Shell::Shell_NotifyIconGetRect(identifier) else {
            return Ok(None);
        };
        let mut sources = std::collections::HashSet::new();
        let mut hit = None;
        for v in items.iter().filter(|v| v.overflow) {
            if !sources.insert(v.key.source) {
                continue;
            }
            let h = HWND(v.key.source as _);
            let mut origin = RECT::default();
            if !IsWindowVisible(h).as_bool() || GetWindowRect(h, &mut origin).is_err() {
                continue;
            }
            if let Some(key) = match_location(items, origin, bounds)?
                && key.source == v.key.source
            {
                if hit.is_some() {
                    return Err(missing());
                }
                hit = Some(key);
            }
        }
        Ok(hit)
    }
}
pub fn overflow_action(
    names: &[String],
    ids: &[windows::Win32::UI::Shell::NOTIFYICONIDENTIFIER],
    context: bool,
) -> Result<()> {
    let _apt = Apartment::enter()?;
    let api = automation()?;
    let opened = !overflow_visible();
    if opened {
        unsafe { chevron(&api)?.Invoke()? }
    }
    let resolve = || -> Result<Option<Identity>> {
        let items = tray(None)?;
        let mut hit = None;
        for identifier in ids {
            if let Some(key) = located_icon(&items, identifier)? {
                if hit.is_some() {
                    return Err(missing());
                }
                hit = Some(key)
            }
        }
        if hit.is_none() && context && ids.is_empty() {
            return matching_icon(&items, names);
        }
        Ok(hit)
    };
    let result = (|| {
        for _ in 0..8 {
            std::thread::sleep(std::time::Duration::from_millis(95));
            if !overflow_visible() {
                continue;
            }
            if let Some(key) = resolve()? {
                if resolve()?.as_ref() != Some(&key) {
                    return Err(missing());
                }
                return tray(Some((key, context))).map(|_| ());
            }
        }
        Err(missing())
    })();
    if opened
        && result.is_err()
        && overflow_visible()
        && let Ok(button) = chevron(&api)
    {
        unsafe {
            let _ = button.Invoke();
        }
    }
    result
}
#[cfg(test)]
mod menu_tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    static RECEIVED: AtomicBool = AtomicBool::new(false);
    static ACTIVATED: AtomicBool = AtomicBool::new(false);
    unsafe extern "system" fn observe(
        h: HWND,
        msg: u32,
        w: WPARAM,
        l: LPARAM,
        _: usize,
        _: usize,
    ) -> LRESULT {
        if msg == WM_APP + 66 {
            eprintln!("Fixture event {}", l.0 & 65535);
            if w.0 == 62 && l.0 as u32 == WM_LBUTTONUP {
                ACTIVATED.store(true, Ordering::Relaxed);
            }
            if w.0 == 62 && matches!(l.0 as u32, WM_RBUTTONUP | WM_CONTEXTMENU) {
                RECEIVED.store(true, Ordering::Relaxed);
            }
        }
        unsafe { windows::Win32::UI::Shell::DefSubclassProc(h, msg, w, l) }
    }
    #[test]
    fn location_is_scoped_to_visible_unique_controls() {
        let origin = RECT {
            left: -420,
            right: -140,
            top: 50,
            bottom: 400,
        };
        let rect = RECT {
            left: -400,
            right: -380,
            top: 90,
            bottom: 110,
        };
        let item = Item {
            confirmed: false,
            snapshot: None,
            native: false,
            picture: None,
            name: "Changing tooltip".into(),
            key: Identity {
                source: 1,
                runtime: vec![1],
            },
            crop: RECT {
                left: 18,
                right: 42,
                top: 38,
                bottom: 62,
            },
            overflow: true,
            wide: false,
            code: "",
        };
        assert_eq!(
            match_location(std::slice::from_ref(&item), origin, rect).unwrap(),
            Some(item.key.clone())
        );
        assert!(match_location(&[item.clone(), item], origin, rect).is_err());
        assert_eq!(match_location(&[], origin, RECT::default()).unwrap(), None);
    }
    #[test]
    fn exact_unique_visible_overflow_only() {
        let mut icon = Item {
            confirmed: false,
            snapshot: None,
            native: false,
            picture: None,
            name: "Build".into(),
            key: Identity {
                source: 1,
                runtime: vec![4],
            },
            crop: RECT {
                right: 5,
                ..Default::default()
            },
            overflow: true,
            wide: false,
            code: "",
        };
        let names = ["Build".into()];
        assert!(matching_icon(&[icon.clone()], &names).unwrap().is_some());
        assert!(matching_icon(&[icon.clone(), icon.clone()], &names).is_err());
        icon.name.push('x');
        assert!(matching_icon(&[icon.clone()], &names).unwrap().is_none());
        icon.name = "Build".into();
        icon.overflow = false;
        assert!(matching_icon(&[icon], &names).unwrap().is_none());
    }
    #[test]
    #[ignore = "Registers one disposable icon and requests its own context menu"]
    fn explorer_menu_fixture() {
        use windows::Win32::UI::Shell::*;
        unsafe {
            let h = CreateWindowExW(
                WS_EX_TOOLWINDOW,
                w!("STATIC"),
                w!("RustBar menu fixture"),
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
            assert!(SetWindowSubclass(h, Some(observe), 1, 0).as_bool());
            let marker = format!("RustBar fixture {}", std::process::id());
            let mut n = NOTIFYICONDATAW {
                cbSize: size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: h,
                uID: 62,
                uFlags: NIF_ICON | NIF_TIP | NIF_MESSAGE,
                uCallbackMessage: WM_APP + 66,
                hIcon: LoadIconW(None, IDI_INFORMATION).unwrap(),
                ..Default::default()
            };
            for (dst, ch) in n.szTip.iter_mut().zip(marker.encode_utf16()) {
                *dst = ch
            }
            assert!(Shell_NotifyIconW(NIM_ADD, &n).as_bool());
            let rustbar = crate::native_tray::Host::start().expect("Private tray endpoint");
            assert!(rustbar.has_external());
            assert!(Shell_NotifyIconW(NIM_MODIFY, &n).as_bool());
            assert!(rustbar.items().is_empty());
            let owner_window = h.0 as isize;
            std::thread::sleep(std::time::Duration::from_millis(950));
            let result = std::thread::spawn(move || {
                let before = overflow_visible();
                let ident = NOTIFYICONIDENTIFIER {
                    cbSize: size_of::<NOTIFYICONIDENTIFIER>() as u32,
                    hWnd: HWND(owner_window as _),
                    uID: 62,
                    ..Default::default()
                };
                eprintln!(
                    "Windows still resolves registration before opening overflow: {}",
                    Shell_NotifyIconGetRect(&ident).is_ok()
                );
                let result = overflow_action(&[], &[ident], false).and_then(|_| {
                    for _ in 0..24 {
                        if ACTIVATED.load(Ordering::Relaxed) {
                            break;
                        }
                        std::thread::sleep(std::time::Duration::from_millis(40))
                    }
                    eprintln!(
                        "Verified original activation callback: {}",
                        ACTIVATED.load(Ordering::Relaxed)
                    );
                    if !ACTIVATED.load(Ordering::Relaxed) {
                        return Err(missing());
                    }
                    overflow_action(&[], &[ident], true)
                });
                eprintln!("Exact location route: {}", result.is_ok());

                std::thread::sleep(std::time::Duration::from_millis(220));
                if !before
                    && overflow_visible()
                    && let Ok(_apt) = Apartment::enter()
                    && let Ok(api) = automation()
                    && let Ok(btn) = chevron(&api)
                {
                    let _ = btn.Invoke();
                }
                result
            });
            let start = std::time::Instant::now();
            let mut callback = false;
            while start.elapsed().as_secs() < 6 {
                let mut m = MSG::default();
                while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                    if m.hwnd == h
                        && m.message == WM_APP + 66
                        && m.wParam.0 == 62
                        && m.lParam.0 == WM_RBUTTONUP as isize
                    {
                        callback = true;
                    }
                    DispatchMessageW(&m);
                }
                callback |= RECEIVED.load(Ordering::Relaxed);
                if callback && result.is_finished() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(25));
            }
            assert!(rustbar.items().is_empty());
            let _ = Shell_NotifyIconW(NIM_DELETE, &n);
            let _ = DestroyWindow(h);
            let outcome = result.join().unwrap();
            eprintln!("Menu request={outcome:?}, callback={callback}");
            assert!(outcome.is_ok() && callback);
        }
    }
}
