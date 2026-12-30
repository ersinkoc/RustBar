//! In-memory history is opt-in. The only persisted notification preference is source priority.
use crate::integrations::Notice;
use std::{
    collections::{HashMap, HashSet},
    time::{Duration, Instant},
};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct NoticeKey {
    pub id: u32,
    pub source: String,
    pub created: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Issue {
    Denied,
    Disabled,
    Missing,
    Unsupported,
}
impl Issue {
    pub fn copy(self) -> (&'static str, &'static str) {
        match self {
            Self::Denied => (
                "Notification access denied",
                "Allow notification access for RustBar in Windows privacy settings.",
            ),
            Self::Disabled => (
                "Windows notifications are off",
                "Turn on notifications in Windows System settings, then refresh.",
            ),
            Self::Missing => (
                "Card no longer available",
                "Refresh to find a current, unique notification.",
            ),
            Self::Unsupported => (
                "Inline reply unavailable",
                "This card has no usable reply field. Open the app to respond.",
            ),
        }
    }
    pub fn disabled() -> bool {
        use windows::UI::Notifications::ToastNotificationManager;
        use windows_sys::{Win32::System::Registry::*, core::w};
        let setting = ToastNotificationManager::CreateToastNotifierWithId(
            &windows::core::HSTRING::from("RustBar"),
        )
        .and_then(|notifier| notifier.Setting())
        .ok();
        if Self::system_disabled(setting) {
            return true;
        }
        crate::signals::Key::open(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\PushNotifications"),
        )
        .and_then(|k| k.value(w!("ToastEnabled"), RRF_RT_REG_DWORD, 4))
        .is_some_and(|v| v == [0; 4])
    }
    fn system_disabled(setting: Option<windows::UI::Notifications::NotificationSetting>) -> bool {
        use windows::UI::Notifications::NotificationSetting as Setting;
        matches!(
            setting,
            Some(Setting::DisabledForUser | Setting::DisabledByGroupPolicy)
        )
    }
    pub fn listener(denied: bool, disabled: bool) -> Option<Self> {
        if disabled {
            Some(Self::Disabled)
        } else if denied {
            Some(Self::Denied)
        } else {
            None
        }
    }
}
impl From<windows::core::Error> for Issue {
    fn from(e: windows::core::Error) -> Self {
        if e.code() == windows::Win32::Foundation::E_ACCESSDENIED {
            Self::Denied
        } else {
            Self::Missing
        }
    }
}
#[test]
fn distinct_notification_diagnostics() {
    use Issue::*;
    use windows::UI::Notifications::NotificationSetting as Setting;
    assert!(Issue::system_disabled(Some(Setting::DisabledForUser)));
    assert!(Issue::system_disabled(Some(Setting::DisabledByGroupPolicy)));
    assert!(!Issue::system_disabled(Some(
        Setting::DisabledForApplication
    )));
    assert!(!Issue::system_disabled(None));
    assert_eq!(Issue::listener(true, false), Some(Denied));
    assert_eq!(Issue::listener(false, true), Some(Disabled));
    assert_eq!(Issue::listener(false, false), None);
    assert_eq!(
        Issue::from(windows::core::Error::from(
            windows::Win32::Foundation::E_FAIL
        )),
        Missing
    );
    assert_eq!(
        [Denied, Disabled, Missing, Unsupported]
            .map(|i| i.copy().1)
            .into_iter()
            .collect::<HashSet<_>>()
            .len(),
        4
    );
}
impl Notice {
    pub fn identity(&self) -> NoticeKey {
        NoticeKey {
            id: self.id,
            source: self.app_id.clone(),
            created: self.created,
        }
    }
    pub fn source(&self) -> String {
        if self.app_id.is_empty() {
            format!("label/{}", self.app)
        } else {
            self.app_id.clone()
        }
    }
}
#[derive(Default)]
pub struct Center {
    pub issue: Option<Issue>,
    pub history: Vec<Notice>,
    pub remember: bool,
    pub timeline: bool,
    pub unread_only: bool,
    pub read: HashSet<NoticeKey>,
    pub quiet_until: Option<Instant>,
    pub epoch: u64,
    pub live: bool,
    pub refreshing: bool,
    pub next: Option<Instant>,
    pub open: Option<NoticeKey>,
    pub collapsed: HashSet<String>,
    pub source: Option<String>,
    pub later: bool,
    pub muted: HashSet<String>,
    pub snoozed: HashMap<NoticeKey, Instant>,
}
impl Center {
    pub fn absorb(&mut self, items: &[Notice]) {
        if self.remember {
            for n in items {
                self.history.retain(|prev| prev.identity() != n.identity());
                self.history.push(n.clone());
            }
            self.history.sort_by_key(|n| std::cmp::Reverse(n.created));
            self.history.truncate(100);
        }
        let visible: HashSet<_> = items
            .iter()
            .chain(&self.history)
            .map(Notice::identity)
            .collect();
        self.read.retain(|k| visible.contains(k));
        if self.open.as_ref().is_some_and(|k| !visible.contains(k)) {
            self.open = None
        }
    }
    pub fn toggle_history(&mut self, items: &[Notice]) {
        self.remember = !self.remember;
        self.history.clear();
        self.absorb(items)
    }
    pub fn quiet(&self) -> bool {
        self.quiet_until.is_some_and(|t| t > Instant::now())
    }
    pub fn leave(&mut self) {
        self.issue = None;
        self.timeline = false;
        self.unread_only = false;
        self.live = false;
        self.refreshing = false;
        self.next = None;
        self.source = None;
        self.open = None;
        self.collapsed.clear();
        self.later = false;
        self.epoch = self.epoch.wrapping_add(1)
    }
    pub fn due(&self, now: Instant) -> bool {
        self.live && !self.refreshing && self.next.is_none_or(|t| t <= now)
    }
    pub fn expire(&mut self, now: Instant) {
        self.snoozed.retain(|_, until| *until > now)
    }
    pub fn defer(&mut self, key: NoticeKey, now: Instant) {
        self.snoozed.insert(key, now + Duration::from_secs(900));
    }
    pub fn hidden(&self, n: &Notice) -> bool {
        self.muted.contains(&n.source()) || self.snoozed.contains_key(&n.identity())
    }
    pub fn accepts(&self, n: &Notice, query: &str) -> bool {
        (self.timeline || self.later == self.hidden(n))
            && (!self.unread_only || !self.read.contains(&n.identity()))
            && self.source.as_ref().is_none_or(|s| *s == n.source())
            && (query.is_empty()
                || crate::model::normalize(&format!("{} {}", n.app, n.message)).contains(query))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn history_is_bounded_opt_in_and_session_only() {
        let mut c = Center::default();
        let mut items: Vec<_> = (0..110)
            .map(|id| Notice {
                id,
                created: id.into(),
                app_id: "a".into(),
                app: "A".into(),
                message: "v1".into(),
            })
            .collect();
        c.absorb(&items);
        assert!(c.history.is_empty());
        c.toggle_history(&items);
        items[109].message = "v2".into();
        c.absorb(&items[109..]);
        assert_eq!(c.history.len(), 100);
        assert_eq!(c.history[0].message, "v2");
        c.read.insert(items[109].identity());
        c.unread_only = true;
        assert!(!c.accepts(&items[109], ""));
        c.leave();
        assert_eq!(c.history.len(), 100);
        c.toggle_history(&[]);
        assert!(c.history.is_empty() && c.read.is_empty());
        c.quiet_until = Some(Instant::now() + Duration::from_secs(60));
        assert!(c.quiet());
        c.quiet_until = Some(Instant::now());
        assert!(!c.quiet());
    }
    #[test]
    fn temporary_filters_are_local_and_expire() {
        let mut center = Center::default();
        let now = Instant::now();
        let mut n = Notice {
            id: 1,
            app_id: "one".into(),
            created: 10,
            app: "Studio".into(),
            message: "Finished".into(),
        };
        assert!(center.accepts(&n, "finished"));
        assert!(!center.accepts(&n, "other"));
        center.defer(n.identity(), now);
        assert!(!center.accepts(&n, ""));
        center.later = true;
        assert!(center.accepts(&n, ""));
        n.created = 11;
        assert!(!center.accepts(&n, ""));
        center.expire(now + Duration::from_secs(900));
        assert!(center.snoozed.is_empty());
        center.muted.insert(n.source());
        center.live = true;
        assert!(center.due(now));
        center.refreshing = true;
        assert!(!center.due(now));
        center.leave();
        assert!(!center.due(now));
        assert!(!center.accepts(&n, ""));
        n.app_id = "two".into();
        assert!(center.accepts(&n, ""));
    }
}
