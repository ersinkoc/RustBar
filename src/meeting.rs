//! Resolve reported call controls on demand. No shortcuts or system-wide mute.
use crate::{
    Bar,
    desktop::Task,
    surfaces::{self, Identity},
};
use gpui::Context;
use std::time::{Duration, Instant};
use windows::Win32::{
    Foundation::HWND,
    UI::{Accessibility::*, WindowsAndMessaging::*},
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Mute,
    Unmute,
    VideoOff,
    VideoOn,
    Share,
    Stop,
    Leave,
    EndMenu,
}
impl Action {
    pub fn slot(self) -> usize {
        match self {
            Self::Mute | Self::Unmute => 0,
            Self::VideoOn | Self::VideoOff => 1,
            Self::Share | Self::Stop => 2,
            Self::Leave | Self::EndMenu => 3,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Mute => "Mute microphone",
            Self::Unmute => "Unmute microphone",
            Self::VideoOn => "Start video",
            Self::VideoOff => "Stop video",
            Self::Share => "Share screen",
            Self::Stop => "Stop sharing",
            Self::Leave => "Leave call",
            Self::EndMenu => "End options",
        }
    }
    pub fn confirm(self) -> bool {
        matches!(
            self,
            Self::VideoOn | Self::Unmute | Self::Share | Self::Leave | Self::EndMenu
        )
    }
}
fn toolbar_action(name: &str, zoom: bool) -> Option<Action> {
    if zoom && let Some((action, keys)) = name.split_once(',') {
        let keys = keys.trim().to_ascii_lowercase();
        if keys.starts_with("alt+")
            || keys.starts_with("ctrl+")
            || (matches!(action.to_lowercase().as_str(), "mute" | "unmute")
                && keys.contains("alt+a"))
        {
            if action.trim().eq_ignore_ascii_case("end") && keys == "alt+q" {
                return Some(Action::EndMenu);
            }
            return classify(action);
        }
    }
    classify(name)
}
fn zoom_window(host: &Host, root: &IUIAutomationElement) -> bool {
    host.name == "Zoom"
        && matches!(
            unsafe { surfaces::text(root.CurrentClassName()) }.as_str(),
            "ConfMultiTabContentWndClass" | "ZPContentViewWndClass"
        )
}
fn classify(name: &str) -> Option<Action> {
    use Action::*;
    let lower = name.trim().to_lowercase().replace("i\u{307}", "i");
    let label = lower
        .split_once(" (")
        .filter(|(_, key)| {
            key.ends_with(')')
                && ["ctrl+", "alt+", "shift+"]
                    .iter()
                    .any(|prefix| key.starts_with(prefix))
        })
        .map_or(lower.as_str(), |(s, _)| s);
    Some(match label {
        "mute"
        | "mute mic"
        | "mute microphone"
        | "mute my audio"
        | "mikrofonun sesini kapat"
        | "mikrofonu kapat"
        | "sessize al"
        | "mikrofonu sessize al" => Mute,
        "unmute"
        | "unmute mic"
        | "unmute microphone"
        | "unmute my audio"
        | "mikrofonun sesini aç"
        | "mikrofonu aç"
        | "sesi aç"
        | "sessizden çıkar" => Unmute,
        "start video" | "turn on camera" | "turn camera on" | "start my video" | "kamerayı aç"
        | "videoyu başlat" => VideoOn,
        "stop video" | "turn off camera" | "turn camera off" | "stop my video"
        | "kamerayı kapat" | "videoyu durdur" => VideoOff,
        "share" | "share screen" | "share content" | "share your screen" | "screen share"
        | "ekran paylaş" | "ekranı paylaş" | "ekranını paylaş" | "içerik paylaş" | "paylaş" => {
            Share
        }
        "stop screen sharing"
        | "stop sharing"
        | "stop share"
        | "stop streaming"
        | "paylaşımı durdur"
        | "ekran paylaşımını durdur" => Stop,
        "leave"
        | "leave meeting"
        | "leave call"
        | "hang up"
        | "disconnect"
        | "toplantıdan ayrıl"
        | "ayrıl"
        | "aramadan ayrıl"
        | "bağlantıyı kes" => Leave,
        _ => return None,
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Host {
    pub id: isize,
    pub pid: u32,
    pub name: &'static str,
}
fn provider(path: &str) -> Option<&'static str> {
    match std::path::Path::new(path)
        .file_name()?
        .to_str()?
        .to_ascii_lowercase()
        .as_str()
    {
        "ms-teams.exe" | "teams.exe" => Some("Teams"),
        "zoom.exe" => Some("Zoom"),
        "webex.exe" | "webexmta.exe" | "ciscocollabhost.exe" => Some("Webex"),
        "discord.exe" => Some("Discord"),
        _ => None,
    }
}
impl Host {
    pub fn from_task(t: &Task) -> Option<Self> {
        Some(Self {
            id: t.id,
            pid: t.pid,
            name: provider(&t.path)?,
        })
    }
    fn current(&self) -> bool {
        let h = HWND(self.id as _);
        let mut pid = 0;
        unsafe {
            GetWindowThreadProcessId(h, Some(&mut pid));
        }
        if pid != self.pid || pid == 0 || !unsafe { IsWindowVisible(h) }.as_bool() {
            return false;
        }
        #[cfg(test)]
        if self.name == "Fixture" {
            let mut title = [0u16; 96];
            let n = unsafe { GetWindowTextW(h, &mut title) };
            let title = String::from_utf16_lossy(&title[..n.max(0) as usize]);
            return std::env::var("RUSTBAR_MEETING_PID").ok() == Some(pid.to_string())
                && [
                    format!("RustBar.MeetingFixture-{pid}"),
                    format!("RustBar.MeetingFixture-{pid}-second"),
                ]
                .contains(&title);
        }
        crate::desktop::executable(pid)
            .as_deref()
            .and_then(provider)
            == Some(self.name)
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Control {
    toggle: bool,
    pub action: Action,
    key: Identity,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    pub host: Host,
    pub buttons: [Option<Control>; 4],
}
type Native = (Control, IUIAutomationElement);
fn unique(items: &[Control]) -> [Option<Control>; 4] {
    std::array::from_fn(|i| {
        let mut group = items.iter().filter(|v| v.action.slot() == i);
        let first = group.next()?;
        group.next().is_none().then(|| first.clone())
    })
}
fn inspect(host: &Host) -> Option<(Call, Vec<Native>)> {
    let found = toolbar(host)?;
    let buttons = unique(&found.iter().map(|(c, _)| c.clone()).collect::<Vec<_>>());
    if buttons[3].is_none() || buttons[..3].iter().all(Option::is_none) {
        return None;
    }
    Some((
        Call {
            host: host.clone(),
            buttons,
        },
        found,
    ))
}
// Some Zoom MSAA buttons have no UIA runtime ID. Bind to the exact meeting
// window, legacy child, button label and bounds. Never click coordinates.
fn button_key(host: &Host, e: &IUIAutomationElement, zoom: bool) -> Option<Identity> {
    if let Some(id) = surfaces::id(e, HWND(host.id as _)) {
        return Some(id);
    }
    if !zoom {
        return None;
    }
    unsafe {
        let rect = e.CurrentBoundingRectangle().ok()?;
        if rect.left >= rect.right || rect.top >= rect.bottom {
            return None;
        }
        let legacy = e
            .GetCurrentPatternAs::<IUIAutomationLegacyIAccessiblePattern>(
                UIA_LegacyIAccessiblePatternId,
            )
            .ok()?;
        let mut runtime = vec![
            i32::MIN,
            legacy.CurrentChildId().ok()?,
            rect.left,
            rect.top,
            rect.right,
            rect.bottom,
        ];
        let label = surfaces::text(e.CurrentName());
        if label.len() > 256 {
            return None;
        }
        runtime.extend(label.encode_utf16().map(i32::from));
        Some(Identity {
            source: host.id,
            runtime,
        })
    }
}
fn resolve_action(host: &Host, e: &IUIAutomationElement, zoom: bool) -> Option<(Action, bool)> {
    unsafe {
        let name = surfaces::text(e.CurrentName());
        let toggle = e
            .GetCurrentPatternAs::<IUIAutomationTogglePattern>(UIA_TogglePatternId)
            .ok();
        let action = if host.name == "Discord"
            && matches!(name.to_lowercase().as_str(), "sustur" | "mute")
        {
            match toggle.as_ref()?.CurrentToggleState().ok()? {
                state if state == ToggleState_On => Action::Unmute,
                state if state == ToggleState_Off => Action::Mute,
                _ => return None,
            }
        } else {
            toolbar_action(&name, zoom)?
        };
        if e.GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId)
            .is_ok()
        {
            Some((action, false))
        } else if toggle.is_some() && action.slot() < 2 && matches!(host.name, "Teams" | "Discord")
        {
            Some((action, true))
        } else {
            None
        }
    }
}
fn toolbar(host: &Host) -> Option<Vec<Native>> {
    if !host.current() {
        return None;
    }
    let api = surfaces::automation().ok()?;
    let h = HWND(host.id as _);
    let mut found = Vec::new();
    unsafe {
        let root = api.ElementFromHandle(h).ok()?;
        let zoom = zoom_window(host, &root);
        let condition = api.CreateTrueCondition().ok()?;
        let all = root.FindAll(TreeScope_Descendants, &condition).ok()?;
        let count = all.Length().ok()?;
        if count > 1800 {
            return None;
        }
        for i in 0..count {
            let e = all.GetElement(i).ok()?;
            if e.CurrentControlType().ok() != Some(UIA_ButtonControlTypeId) {
                continue;
            }
            if !surfaces::visible(&e) || !e.CurrentIsEnabled().ok()?.as_bool() {
                continue;
            }
            let Some((action, toggle)) = resolve_action(host, &e, zoom) else {
                continue;
            };
            let Some(key) = button_key(host, &e, zoom) else {
                continue;
            };
            found.push((
                Control {
                    action,
                    key,
                    toggle,
                },
                e,
            ));
        }
    }
    Some(found)
}
fn invoke(expected: &Call, target: &Control) -> bool {
    let Some((latest, items)) = inspect(&expected.host) else {
        return false;
    };
    if latest != *expected || latest.buttons[target.action.slot()].as_ref() != Some(target) {
        return false;
    }
    let Some((_, el)) = items.iter().find(|(control, _)| control == target) else {
        return false;
    };
    unsafe {
        let zoom = expected.host.name == "Zoom";
        if !expected.host.current()
            || !surfaces::visible(el)
            || !el.CurrentIsEnabled().is_ok_and(|v| v.as_bool())
            || resolve_action(&expected.host, el, zoom) != Some((target.action, target.toggle))
            || button_key(&expected.host, el, zoom).as_ref() != Some(&target.key)
        {
            return false;
        }
        if target.toggle {
            el.GetCurrentPatternAs::<IUIAutomationTogglePattern>(UIA_TogglePatternId)
                .is_ok_and(|p| p.Toggle().is_ok())
        } else {
            el.GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId)
                .is_ok_and(|p| p.Invoke().is_ok())
        }
    }
}
#[derive(Default)]
pub struct Meeting {
    pub calls: Vec<Call>,
    pub selected: usize,
    pub pending: Option<(Control, Instant)>,
    pub busy: bool,
    pub sending: bool,
    pub status: Option<&'static str>,
    pub next: Option<Instant>,
    pub epoch: u64,
}
impl Meeting {
    pub fn close(&mut self) {
        let epoch = self.epoch.wrapping_add(1);
        *self = Self {
            epoch,
            ..Default::default()
        }
    }
    fn authorize(&mut self, button: &Control, now: Instant) -> bool {
        let accepted = !button.action.confirm()
            || self
                .pending
                .as_ref()
                .is_some_and(|(b, t)| b == button && *t > now);
        self.pending = (!accepted).then(|| (button.clone(), now + Duration::from_secs(5)));
        accepted
    }
    pub fn select_next(&mut self) {
        if self.sending {
            return;
        }
        self.selected = (self.selected + 1) % self.calls.len().max(1);
        self.pending = None;
        self.status = None;
    }
    pub fn active(&self) -> Option<&Call> {
        self.calls.get(self.selected)
    }
}
impl Bar {
    pub fn poll_meeting(&mut self, cx: &mut Context<Self>) {
        #[cfg(feature = "visual-tests")]
        if std::env::args().any(|s| s == "--visual-test") {
            return;
        }
        let m = &mut self.tools.meeting;
        if !self.tools.island.wide || self.tools.island.pane != 3 {
            if m.busy || m.next.is_some() || !m.calls.is_empty() {
                m.close()
            }
            return;
        }
        if m.pending
            .as_ref()
            .is_some_and(|(_, until)| Instant::now() >= *until)
        {
            m.pending = None;
            cx.notify()
        }
        if m.busy || m.sending || m.next.is_some_and(|t| t > Instant::now()) {
            return;
        }
        let hosts: Vec<_> = self
            .state
            .tasks
            .iter()
            .filter_map(Host::from_task)
            .take(12)
            .collect();
        let epoch = m.epoch;

        m.busy = true;
        cx.spawn(async move |this, cx| {
            let calls = cx
                .background_executor()
                .spawn(async move {
                    let Ok(_apt) = crate::integrations::Apartment::enter() else {
                        return vec![];
                    };
                    hosts
                        .iter()
                        .filter_map(|h| inspect(h).map(|p| p.0))
                        .collect::<Vec<_>>()
                })
                .await;
            let _ = this.update(cx, |bar, cx| {
                let m = &mut bar.tools.meeting;
                if epoch != m.epoch {
                    return;
                }
                m.next = Some(Instant::now() + Duration::from_secs(2));
                let prev = m.active().cloned();
                m.busy = false;
                m.selected = calls
                    .iter()
                    .position(|c| prev.as_ref().is_some_and(|p| c.host == p.host))
                    .unwrap_or(0);
                m.calls = calls;
                if m.active() != prev.as_ref() {
                    m.pending = None;
                    m.status = None
                }
                cx.notify()
            });
        })
        .detach()
    }
    pub fn press_meeting(&mut self, expected: &Call, button: &Control, cx: &mut Context<Self>) {
        let m = &mut self.tools.meeting;
        if m.sending
            || m.active() != Some(expected)
            || !self.tools.island.wide
            || self.tools.island.pane != 3
        {
            return;
        }
        self.tools.island.transient = None;
        if !m.authorize(button, Instant::now()) {
            cx.notify();
            return;
        }
        // Ignore an older read completing after a new command.
        m.epoch = m.epoch.wrapping_add(1);
        m.busy = false;
        m.sending = true;
        let epoch = m.epoch;
        let (call, control) = (expected.clone(), button.clone());
        cx.notify();
        cx.spawn(async move |this, cx| {
            let sent = cx
                .background_executor()
                .spawn(async move {
                    crate::integrations::Apartment::enter()
                        .is_ok_and(|_apt| invoke(&call, &control))
                })
                .await;
            let _ = this.update(cx, |bar, cx| {
                let m = &mut bar.tools.meeting;
                if m.epoch == epoch {
                    m.sending = false;
                    m.status = Some(if sent { "Requested" } else { "Control changed" });
                    m.next = None;
                    bar.poll_meeting(cx);
                    cx.notify()
                }
            });
        })
        .detach()
    }
}
#[cfg(feature = "visual-tests")]
pub fn sample(sharing: bool) -> Call {
    Call {
        host: Host {
            id: 0,
            pid: 0,
            name: "Studio",
        },
        buttons: [
            Action::Unmute,
            Action::VideoOn,
            if sharing { Action::Stop } else { Action::Share },
            Action::Leave,
        ]
        .map(|action| {
            Some(Control {
                toggle: false,
                action,
                key: Identity {
                    source: 0,
                    runtime: vec![],
                },
            })
        }),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn confirmations_expire_and_follow_the_control() {
        let mut m = Meeting::default();
        let now = Instant::now();
        let key = Identity {
            source: 1,
            runtime: vec![1],
        };
        let share = Control {
            toggle: false,
            action: Action::Share,
            key: key.clone(),
        };
        let video = Control {
            toggle: false,
            action: Action::VideoOn,
            key,
        };
        assert!(!m.authorize(&share, now));
        assert!(!m.authorize(&video, now));
        assert!(!m.authorize(&video, now + Duration::from_secs(6)));
        assert!(m.authorize(&video, now + Duration::from_secs(7)));
        assert!(!m.authorize(&share, now + Duration::from_secs(8)));
        m.close();
        assert!(m.pending.is_none());
    }
    #[test]
    fn exact_labels_and_ambiguity() {
        assert_eq!(classify("Unmute (Ctrl+Shift+M)"), Some(Action::Unmute));
        assert_eq!(classify("Paylaşımı durdur"), Some(Action::Stop));
        assert_eq!(classify("Mikrofonun sesini aç"), Some(Action::Unmute));
        assert_eq!(classify("Bağlantıyı Kes"), Some(Action::Leave));
        assert_eq!(classify("Şimdi katıl"), None);
        assert_eq!(toolbar_action("End, Alt+Q", true), Some(Action::EndMenu));
        assert_eq!(toolbar_action("End, Alt+Q", false), None);
        assert!(Action::EndMenu.confirm());
        assert_eq!(
            toolbar_action("Stop My Video, Alt+V", true),
            Some(Action::VideoOff)
        );
        assert_eq!(toolbar_action("Share, Alt+S", true), Some(Action::Share));
        assert_eq!(classify("Mute all participants"), None);
        assert_eq!(classify("Share a file"), None);
        assert_eq!(classify("Leave team"), None);
        let c = Control {
            toggle: false,
            action: Action::Mute,
            key: Identity {
                source: 1,
                runtime: vec![1],
            },
        };
        assert_eq!(unique(&[c.clone(), c])[0], None)
    }
    #[test]
    #[ignore = "Requires the two local forms from packaging/test-meeting.ps1 -Pair"]
    fn concurrent_controls() {
        use windows::{
            Win32::Foundation::{LPARAM, WPARAM},
            core::HSTRING,
        };
        let _apt = crate::integrations::Apartment::enter().unwrap();
        let pid = std::env::var("RUSTBAR_MEETING_PID")
            .unwrap()
            .parse::<u32>()
            .unwrap();
        let calls = ["", "-second"].map(|suffix| {
            let title = HSTRING::from(format!("RustBar.MeetingFixture-{pid}{suffix}"));
            let id = unsafe { FindWindowW(None, &title) }.unwrap().0 as isize;
            inspect(&Host {
                id,
                pid,
                name: "Fixture",
            })
            .expect("Expected a visible local toolbar")
            .0
        });
        let mut m = Meeting {
            calls: calls.to_vec(),
            ..Default::default()
        };
        let now = Instant::now();
        let share = Action::Share.slot();
        assert!(!m.authorize(calls[0].buttons[share].as_ref().unwrap(), now));
        m.select_next();
        assert_eq!(m.active(), Some(&calls[1]));
        assert!(m.pending.is_none());
        let target = calls[1].buttons[share].as_ref().unwrap();
        assert!(!m.authorize(target, now));
        assert!(m.authorize(target, now + Duration::from_millis(100)));
        assert!(calls[1].host.current());
        unsafe {
            PostMessageW(
                Some(HWND(calls[1].host.id as _)),
                WM_CLOSE,
                WPARAM(0),
                LPARAM(0),
            )
            .unwrap();
        }
        for _ in 0..100 {
            if !calls[1].host.current() {
                break;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        assert!(!calls[1].host.current());
        assert!(!invoke(&calls[1], target));
        assert_eq!(inspect(&calls[0].host).unwrap().0, calls[0]);
    }
    #[test]
    #[ignore = "Uses only the local test form created by packaging/test-meeting.ps1"]
    fn native_controls() {
        use windows::core::HSTRING;
        let _apt = crate::integrations::Apartment::enter().unwrap();
        let pid = std::env::var("RUSTBAR_MEETING_PID")
            .unwrap()
            .parse()
            .unwrap();
        let id = unsafe {
            FindWindowW(
                None,
                &HSTRING::from(format!("RustBar.MeetingFixture-{pid}")),
            )
        }
        .unwrap()
        .0 as isize;
        let host = Host {
            id,
            pid,
            name: "Fixture",
        };
        for action in [
            Action::Mute,
            Action::Unmute,
            Action::VideoOn,
            Action::VideoOff,
            Action::Share,
            Action::Stop,
            Action::Leave,
        ] {
            let (call, _) = inspect(&host).expect("Expected local toolbar");
            let button = call.buttons[action.slot()].as_ref().unwrap();
            assert_eq!(button.action, action);
            assert!(invoke(&call, button));
            std::thread::sleep(Duration::from_millis(350));
            assert!(
                !invoke(&call, button),
                "Changed controls must not be invoked again"
            );
            eprintln!("{action:?} invoked on local form; stale command rejected");
        }
    }
}

#[test]
#[ignore = "Read-only checks of running desktop meeting clients. Never invokes a button."]
fn real_clients() {
    let _apt = crate::integrations::Apartment::enter().unwrap();
    let mut monitor = crate::desktop::Monitor::default();
    let mut seen = std::collections::BTreeSet::new();
    let mut live = std::collections::BTreeSet::new();
    for _ in 0..4 {
        for host in monitor.read().tasks.iter().filter_map(Host::from_task) {
            let Some(items) = toolbar(&host) else {
                eprintln!("{}: inaccessible", host.name);
                continue;
            };
            seen.insert(host.name);
            let result = inspect(&host);
            eprintln!(
                "{}: matched buttons={}, toolbar={}",
                host.name,
                items.len(),
                result.is_some()
            );
            if let Some((call, _)) = result {
                let fresh = inspect(&host).is_some_and(|(again, _)| again == call);
                eprintln!("{}: stable toolbar identities={fresh}", host.name);
                if fresh {
                    live.insert(host.name);
                }
                for control in call.buttons.iter().flatten() {
                    eprintln!("  {:?}", control.action)
                }
            }
        }
        std::thread::sleep(Duration::from_secs(2))
    }
    eprintln!("Inspected: {seen:?}, live: {live:?}");
    assert!(!seen.is_empty(), "No real clients inspected");
    if let Ok(requested) = std::env::var("RUSTBAR_REQUIRED_CLIENTS") {
        for name in requested.split(',').map(str::trim) {
            assert!(live.contains(name), "No stable live toolbar for {name}");
        }
    }
    if std::env::var_os("RUSTBAR_REQUIRE_CALL").is_some() {
        assert!(!live.is_empty(), "No supported live toolbar")
    }
}
