//! Offline IANA clocks and intersections on the local calendar day.
use crate::{
    Bar,
    planner::{Planner, hm},
    screen_time::shift,
};
use gpui::Context;
use jiff::{Timestamp, civil::Date, tz::TimeZone};
use std::sync::LazyLock;
pub const LIMIT: usize = 5;
pub fn defaults() -> Vec<String> {
    ["Europe/London", "America/New_York", "Asia/Tokyo"]
        .map(String::from)
        .to_vec()
}
pub fn normalize(ids: &mut Vec<String>) {
    let mut seen = std::collections::BTreeSet::new();
    ids.retain(|s| s.len() <= 96 && seen.insert(s.to_lowercase()) && TimeZone::get(s).is_ok());
    ids.truncate(LIMIT);
}
pub static ZONES: LazyLock<Vec<String>> = LazyLock::new(|| {
    let mut ids = jiff::tz::db()
        .available()
        .map(|n| n.to_string())
        .filter(|s| s.contains('/') || s == "UTC")
        .collect::<Vec<_>>();
    ids.sort();
    ids
});
pub fn city(id: &str) -> String {
    id.rsplit('/').next().unwrap_or(id).replace('_', " ")
}
pub fn stamp(t: Timestamp, z: &TimeZone) -> (Date, u16) {
    let at = t.to_zoned_datetime(z.clone());
    (at.date(), at.hour() as u16 * 60 + at.minute() as u16)
}
fn midnight(d: Date, z: &TimeZone) -> Option<i64> {
    Some(
        d.at(0, 0, 0, 0)
            .to_zoned_datetime(z.clone())
            .ok()?
            .timestamp()
            .as_second(),
    )
}
pub fn year(t: Timestamp, z: &TimeZone) -> (Date, f32) {
    let local = t.to_zoned_datetime(z.clone());
    let d = local.date();
    let start = Date::new(d.year(), 1, 1).unwrap();
    let end = Date::new(d.year() + 1, 1, 1).ok();
    let f = midnight(start, z)
        .zip(end.and_then(|d| midnight(d, z)))
        .map(|(a, b)| (t.as_second() - a) as f32 / (b - a) as f32)
        .unwrap_or_default();
    (d, f.clamp(0., 1.))
}
#[derive(Clone)]
pub struct Place {
    pub name: String,
    pub zone: TimeZone,
}
pub struct Timeline {
    pub date: Date,
    pub start: i64,
    pub end: i64,
    pub rows: Vec<Vec<(i64, i64)>>,
    pub common: Vec<(i64, i64)>,
}
fn extend(row: &mut Vec<(i64, i64)>, at: i64) {
    if let Some(last) = row.last_mut()
        && last.1 == at
    {
        last.1 += 60
    } else {
        row.push((at, at + 60))
    }
}
impl Timeline {
    pub fn calculate(date: Date, places: &[Place], p: &Planner) -> Option<Self> {
        let home = &places.first()?.zone;
        let start = midnight(date, home)?;
        let end = midnight(shift(date, 1), home)?;
        if end <= start || end - start > 26 * 3600 {
            return None;
        }
        let mut rows = vec![vec![]; places.len()];
        let mut common = vec![];
        // Walk real minutes so repeated wall hours are preserved and gaps never appear.
        for at in (start..end).step_by(60) {
            let t = Timestamp::from_second(at).ok()?;
            let mut all = true;
            for (place, row) in places.iter().zip(&mut rows) {
                let (day, minute) = stamp(t, &place.zone);
                let (status, _, _) = p.progress(day, minute);
                if status == "In progress" {
                    extend(row, at)
                } else {
                    all = false
                }
            }
            if all {
                extend(&mut common, at)
            }
        }
        Some(Self {
            date,
            start,
            end,
            rows,
            common,
        })
    }
    pub fn range(&self, window: (i64, i64), zone: &TimeZone) -> String {
        let (a, b) = window;
        let (day, from) = stamp(Timestamp::from_second(a).unwrap(), zone);
        let (other, to) = stamp(Timestamp::from_second(b).unwrap(), zone);
        let suffix = |date: Date| match date.cmp(&self.date) {
            std::cmp::Ordering::Less => " −1",
            std::cmp::Ordering::Equal => "",
            std::cmp::Ordering::Greater => " +1",
        };
        format!(
            "{}{}–{}{}",
            hm(from),
            if day == other { "" } else { suffix(day) },
            hm(to),
            suffix(other)
        )
    }
}

#[derive(PartialEq, Eq)]
struct Key {
    day: Date,
    ids: Vec<String>,
    start: u16,
    end: u16,
    weekdays: [bool; 7],
    home: TimeZone,
}
#[derive(Default)]
pub struct World {
    pub picker: bool,
    pub search: String,
    pub offset: i32,
    pub slot: usize,
    pub places: Vec<Place>,
    pub chart: Option<Timeline>,
    pub sample: Option<Timestamp>,
    key: Option<Key>,
    generation: u64,
    pub loading: bool,
}
impl World {
    pub fn now(&self) -> Timestamp {
        self.sample.unwrap_or_else(Timestamp::now)
    }
    pub fn home(&self) -> TimeZone {
        if self.sample.is_some() {
            TimeZone::get("Europe/Istanbul").unwrap()
        } else {
            TimeZone::system()
        }
    }
    pub fn close(&mut self) {
        self.picker = false;
        self.search.clear();
        self.offset = 0;
        self.slot = 0;
    }
    pub fn keyboard(&mut self, k: &gpui::Keystroke) {
        match k.key.as_str() {
            "escape" => self.close(),
            "backspace" => {
                self.search.pop();
            }
            _ => {
                let text = if k.key == "space" {
                    " "
                } else {
                    k.key_char.as_deref().unwrap_or(&k.key)
                };
                if text.chars().count() == 1
                    && self.search.len() < 96
                    && !text.chars().any(char::is_control)
                {
                    self.search.push_str(text)
                }
            }
        }
    }
}
impl Bar {
    pub fn world_tick(&mut self, cx: &mut Context<Self>) {
        if !self.expanded
            || self.tab != 4
            || !self
                .prefs
                .boards
                .get(self.workspace.index)
                .is_some_and(|b| {
                    b.cells.iter().any(|k| {
                        matches!(
                            k.as_str(),
                            "World clocks" | "Shared hours" | "Year progress"
                        )
                    })
                })
        {
            return;
        }
        let world = &mut self.tools.world;
        let home = world.home();
        let day = shift(stamp(world.now(), &home).0, world.offset);
        let p = &self.prefs.planner;
        let key = Key {
            day,
            ids: self.prefs.zones.clone(),
            start: p.start,
            end: p.end,
            weekdays: p.weekdays,
            home: home.clone(),
        };
        if world.key.as_ref() == Some(&key) {
            return;
        }
        world.key = Some(key);
        world.generation = world.generation.wrapping_add(1);
        let generation = world.generation;
        let mut places = vec![Place {
            name: home
                .iana_name()
                .map(city)
                .unwrap_or_else(|| self.tr("Local").into()),
            zone: home.clone(),
        }];
        for name in &self.prefs.zones {
            if let Ok(zone) = TimeZone::get(name)
                && zone != home
            {
                places.push(Place {
                    name: city(name),
                    zone,
                });
            }
        }
        let world = &mut self.tools.world;
        world.places = places.clone();
        world.chart = None;
        world.slot = 0;
        world.loading = true;
        let hours = Planner {
            start: p.start,
            end: p.end,
            weekdays: p.weekdays,
            ..Default::default()
        };
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { Timeline::calculate(day, &places, &hours) })
                .await;
            let _ = this.update(cx, |bar, cx| {
                let w = &mut bar.tools.world;
                if w.generation == generation {
                    w.chart = result;
                    w.loading = false;
                    cx.notify()
                }
            });
        })
        .detach()
    }
    pub fn zone_choice(&mut self, id: &str, cx: &mut Context<Self>) {
        let mut next = self.prefs.zones.clone();
        if let Some(i) = next.iter().position(|v| v == id) {
            next.remove(i);
        } else if next.len() < LIMIT && TimeZone::get(id).is_ok() {
            next.push(id.to_owned())
        } else {
            self.note(self.tr("City limit reached").into());
            cx.notify();
            return;
        }
        let old = std::mem::replace(&mut self.prefs.zones, next);
        if self.prefs.save().is_err() {
            self.prefs.zones = old;
            self.note(self.tr("Could not save preferences").into())
        }
        self.world_tick(cx);
        cx.notify()
    }
    pub fn show_zones(&mut self, cx: &mut Context<Self>) {
        self.tools.pulse.reset();
        self.tools.world.picker = true;
        self.tools.world.search.clear();
        self.workspace.edit = None;
        cx.notify()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn place(id: &str) -> Place {
        Place {
            name: city(id),
            zone: TimeZone::get(id).unwrap(),
        }
    }
    fn timeline(day: &str, ids: &[&str], schedule: Planner) -> Timeline {
        let places = ids.iter().map(|id| place(id)).collect::<Vec<_>>();
        Timeline::calculate(day.parse().unwrap(), &places, &schedule).unwrap()
    }
    #[test]
    fn changing_dst_gap_between_london_and_new_york() {
        let places = ["Europe/London", "America/New_York"];
        let zone = TimeZone::get(places[0]).unwrap();
        for (day, range) in [
            ("2026-03-02", "14:00–17:00"),
            ("2026-03-16", "13:00–17:00"),
            ("2026-04-06", "14:00–17:00"),
        ] {
            let data = timeline(day, &places, Planner::default());
            assert_eq!(data.common.len(), 1);
            assert_eq!(data.range(data.common[0], &zone), range)
        }
    }
    #[test]
    fn spring_gap_and_repeated_hour_follow_real_minutes() {
        for (day, hours, working) in [("2026-03-08", 23, 3), ("2026-11-01", 25, 5)] {
            let p = Planner {
                start: 0,
                end: 240,
                weekdays: [true; 7],
                ..Default::default()
            };
            let t = timeline(day, &["America/New_York"], p);
            assert_eq!(t.end - t.start, hours * 3600);
            assert_eq!(t.common[0].1 - t.common[0].0, working * 3600)
        }
    }
    #[test]
    fn no_overlap_weekend_and_split_overnight() {
        assert!(
            timeline(
                "2026-06-08",
                &["Asia/Tokyo", "America/New_York"],
                Planner::default()
            )
            .common
            .is_empty()
        );
        assert!(
            timeline("2026-06-07", &["UTC"], Planner::default())
                .common
                .is_empty()
        );
        let p = Planner {
            start: 22 * 60,
            end: 6 * 60,
            ..Default::default()
        };
        let t = timeline("2026-06-09", &["UTC", "Europe/London"], p);
        assert_eq!(t.common.len(), 2);
        assert_eq!(t.range(t.common[0], &TimeZone::UTC), "00:00–05:00");
        assert_eq!(t.range(t.common[1], &TimeZone::UTC), "22:00–00:00 +1");
    }
    #[test]
    fn leap_year_and_local_midnight() {
        let z = TimeZone::get("Asia/Kathmandu").unwrap();
        let (d, p) = year("2023-12-31T18:15:00Z".parse().unwrap(), &z);
        assert_eq!((d.year(), d.days_in_year(), p), (2024, 366, 0.));
        let (d, p) = year("2024-07-02T00:00:00Z".parse().unwrap(), &TimeZone::UTC);
        assert_eq!(p, 0.5);
        assert_eq!(d.day_of_year(), 184);
        assert_eq!(stamp("2027-01-01T00:00:00Z".parse().unwrap(), &z).1, 345)
    }
    #[test]
    fn date_line_uses_each_city_calendar_day() {
        let ids = ["Pacific/Auckland", "Pacific/Honolulu"];
        let t = timeline("2026-06-09", &ids, Planner::default());
        let overlap = t.common[0];
        assert_eq!(t.range(overlap, &place(ids[0]).zone), "09:00–15:00");
        assert_eq!(t.range(overlap, &place(ids[1]).zone), "11:00–17:00 −1");
        assert!(
            timeline("2026-06-08", &ids, Planner::default())
                .common
                .is_empty()
        );
    }
    #[test]
    fn picker_and_saved_ids_are_validated() {
        let mut ids = vec![
            "Europe/Istanbul".to_string(),
            "Europe/Istanbul".into(),
            "No/Such".into(),
            "Asia/Kathmandu".into(),
        ];
        normalize(&mut ids);
        assert_eq!(ids, ["Europe/Istanbul", "Asia/Kathmandu"]);
        assert!(ZONES.iter().any(|id| id == "America/New_York"));
        assert_eq!(city("America/New_York"), "New York");
    }
}
