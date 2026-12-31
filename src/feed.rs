//! Session-only dock metadata. The rendering model has no field for message text.
use crate::{
    center::{Center, NoticeKey},
    integrations::Notice,
};
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
struct Entry {
    key: NoticeKey,
    source: String,
    label: String,
}

#[derive(Default)]
pub struct Feed {
    pub enabled: bool,
    pub busy: bool,
    pub generation: u64,
    pub next: Option<Instant>,
    initialized: bool,
    rows: Vec<Entry>,
    pulse: Option<(NoticeKey, Instant)>,
}
pub struct Count {
    pub source: String,
    pub label: String,
    pub total: usize,
}
pub struct Summary {
    pub counts: Vec<Count>,
    pub remaining: Option<f32>,
}
impl Feed {
    pub fn reset(&mut self, enabled: bool) {
        *self = Self {
            enabled,
            generation: self.generation.wrapping_add(1),
            ..Default::default()
        }
    }
    pub fn animating(&self, now: Instant) -> bool {
        self.pulse.as_ref().is_some_and(|(_, end)| *end > now)
    }
    pub fn silence(&mut self) {
        self.pulse = None
    }
    pub fn update(&mut self, items: &[Notice], center: &Center, focus: bool, now: Instant) {
        if !self.enabled {
            return;
        }
        self.busy = false;
        self.generation = self.generation.wrapping_add(1);
        self.next = Some(now + Duration::from_secs(3));
        let mut rows = Vec::new();
        for n in items.iter().take(50) {
            let key = n.identity();
            if !rows.iter().any(|e: &Entry| e.key == key) {
                rows.push(Entry {
                    key,
                    source: n.source(),
                    label: n.app.chars().filter(|c| !c.is_control()).take(64).collect(),
                });
            }
        }
        let visible = |r: &Entry| {
            !center.read.contains(&r.key)
                && !center.muted.contains(&r.source)
                && !center.snoozed.contains_key(&r.key)
        };
        if focus || center.quiet() {
            self.silence()
        } else if self.initialized
            && let Some(n) = rows
                .iter()
                .find(|r| visible(r) && !self.rows.iter().any(|old| old.key == r.key))
        {
            self.pulse = Some((n.key.clone(), now + Duration::from_secs(5)));
        } else if self.pulse.as_ref().is_some_and(|(key, end)| {
            now >= *end || !rows.iter().any(|r| r.key == *key && visible(r))
        }) {
            self.silence()
        }
        self.initialized = true;
        self.rows = rows;
    }
    pub fn summary(&self, center: &Center, focus: bool, now: Instant) -> Option<Summary> {
        if !self.enabled || focus || center.quiet() {
            return None;
        }
        let mut counts = Vec::<Count>::new();
        let mut remaining = None;
        for r in &self.rows {
            if center.read.contains(&r.key)
                || center.muted.contains(&r.source)
                || center.snoozed.contains_key(&r.key)
            {
                continue;
            }
            if let Some(c) = counts.iter_mut().find(|c| c.source == r.source) {
                c.total += 1
            } else {
                counts.push(Count {
                    source: r.source.clone(),
                    label: r.label.clone(),
                    total: 1,
                })
            }
            if let Some((key, end)) = &self.pulse
                && *key == r.key
                && *end > now
            {
                remaining = Some((*end - now).as_secs_f32() / 5.);
                let i = counts.iter().position(|c| c.source == r.source).unwrap();
                counts.swap(0, i);
            }
        }
        (!counts.is_empty()).then_some(Summary { counts, remaining })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn n(id: u32, app: &str) -> Notice {
        Notice {
            created: id as i64,
            id,
            app: app.into(),
            app_id: app.into(),
            message: "Private body".into(),
        }
    }
    #[test]
    fn baseline_replacement_and_deadline() {
        let mut f = Feed::default();
        let c = Center::default();
        let t = Instant::now();
        f.update(&[n(1, "A")], &c, false, t);
        assert!(f.rows.is_empty());
        f.reset(true);
        f.update(&[n(1, "A")], &c, false, t);
        assert!(f.summary(&c, false, t).unwrap().remaining.is_none());
        let rows = [n(2, "A"), n(1, "A"), n(1, "A"), n(3, "B")];
        f.update(&rows, &c, false, t);
        f.update(&rows, &c, false, t + Duration::from_secs(3));
        let s = f
            .summary(&c, false, t + Duration::from_millis(4999))
            .unwrap();
        assert_eq!(s.counts[0].total, 2);
        assert_eq!(s.counts.len(), 2);
        assert!(s.remaining.is_some());
        assert!(
            f.summary(&c, false, t + Duration::from_secs(5))
                .unwrap()
                .remaining
                .is_none()
        );
        f.update(&[], &c, false, t);
        assert!(f.summary(&c, false, t).is_none());
    }
    #[test]
    fn quiet_focus_read_mute_and_snooze() {
        let mut f = Feed::default();
        let mut c = Center::default();
        let t = Instant::now();
        f.reset(true);
        f.update(&[], &c, false, t);
        let rows = [n(1, "A"), n(2, "B"), n(3, "C")];
        f.update(&rows, &c, true, t);
        assert!(f.summary(&c, true, t).is_none());
        assert!(f.summary(&c, false, t).unwrap().remaining.is_none());
        c.quiet_until = Some(t + Duration::from_secs(20));
        assert!(f.summary(&c, false, t).is_none());
        c.quiet_until = None;
        c.read.insert(rows[0].identity());
        c.muted.insert("B".into());
        c.defer(rows[2].identity(), t);
        assert!(f.summary(&c, false, t).is_none());
        let old = f.generation;
        f.reset(false);
        assert_ne!(old, f.generation);
        assert!(f.rows.is_empty());
    }
    #[test]
    fn dismissal_clears_pulse_and_reused_id_is_new() {
        let mut feed = Feed::default();
        let center = Center::default();
        let t = Instant::now();
        feed.reset(true);
        feed.update(&[n(8, "Mail")], &center, false, t);
        let mut replacement = n(8, "Mail");
        replacement.created += 1;
        feed.update(&[replacement, n(3, "Studio")], &center, false, t);
        assert!(feed.animating(t));
        feed.update(&[n(3, "Studio")], &center, false, t);
        let summary = feed.summary(&center, false, t).unwrap();
        assert_eq!(summary.counts.len(), 1);
        assert_eq!(summary.counts[0].label, "Studio");
        assert!(!feed.animating(t));
        feed.reset(false);
        assert!(feed.summary(&center, false, t).is_none());
    }
}
