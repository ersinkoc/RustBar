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
