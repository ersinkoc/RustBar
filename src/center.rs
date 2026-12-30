//! Session-only notification preferences. Never retain message text here.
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
    pub fn leave(&mut self) {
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
        self.later == self.hidden(n)
            && self.source.as_ref().is_none_or(|s| *s == n.source())
            && (query.is_empty()
                || crate::model::normalize(&format!("{} {}", n.app, n.message)).contains(query))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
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
