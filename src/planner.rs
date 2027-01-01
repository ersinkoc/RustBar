//! Local planner records never travel with exported widget layouts.
use crate::{Bar, screen_time::shift};
use gpui::{Context, Keystroke};
use jiff::{Timestamp, ToSpan, civil::Date, tz::TimeZone};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub fn clock() -> (Date, u16) {
    let t = Timestamp::now().to_zoned_datetime(TimeZone::system());
    (t.date(), t.hour() as u16 * 60 + t.minute() as u16)
}
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Habit {
    pub name: String,
    pub days: BTreeSet<String>,
}
impl Habit {
    pub fn streak(&self, today: Date) -> usize {
        let mut d = if self.days.contains(&today.to_string()) {
            today
        } else {
            shift(today, -1)
        };
        let mut n = 0;
        while n < self.days.len() && self.days.contains(&d.to_string()) {
            n += 1;
            d = shift(d, -1)
        }
        n
    }
}
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Task {
    pub text: String,
    pub done: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Repeat {
    #[default]
    Once,
    Monthly,
    Yearly,
}
impl Repeat {
    pub fn title(self) -> &'static str {
        match self {
            Self::Once => "Once",
            Self::Monthly => "Monthly",
            Self::Yearly => "Yearly",
        }
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Bill {
    pub name: String,
    pub amount: String,
    pub due: String,
    pub repeat: Repeat,
    anchor: i8,
    pub paid: bool,
}
impl Bill {
    fn settle(&mut self) -> bool {
        if self.repeat == Repeat::Once {
            self.paid = !self.paid;
            return true;
        }
        let Ok(date) = self.due.parse::<Date>() else {
            return false;
        };
        let Ok(next) = date.checked_add(if self.repeat == Repeat::Monthly {
            1.months()
        } else {
            1.years()
        }) else {
            return false;
        };
        let Ok(next) = next
            .with()
            .day(self.anchor.min(next.days_in_month()))
            .build()
        else {
            return false;
        };
        self.due = next.to_string();
        true
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Planner {
    pub habits: Vec<Habit>,
    pub tasks: BTreeMap<String, [Task; 3]>,
    pub bills: Vec<Bill>,
    pub start: u16,
    pub end: u16,
    pub weekdays: [bool; 7],
}
impl Default for Planner {
    fn default() -> Self {
        Self {
            habits: vec![],
            tasks: Default::default(),
            bills: vec![],
            start: 540,
            end: 1020,
            weekdays: [true, true, true, true, true, false, false],
        }
    }
}
pub fn hm(t: u16) -> String {
    format!("{:02}:{:02}", t / 60, t % 60)
}
fn minutes(s: &str) -> Option<u16> {
    let (h, m) = s.split_once(':')?;
    if h.len() > 2 || m.len() != 2 || !h.bytes().chain(m.bytes()).all(|b| b.is_ascii_digit()) {
        return None;
    }
    let h = h.parse::<u16>().ok()?;
    let m = m.parse::<u16>().ok()?;
    (h < 24 && m < 60).then(|| h * 60 + m)
}
pub fn day_index(day: Date) -> usize {
    day.weekday().to_monday_zero_offset() as usize
}
impl Planner {
    pub fn normalize(&mut self, today: Date) {
        if self.start >= 1440 || self.end >= 1440 || self.start == self.end {
            self.start = 540;
            self.end = 1020
        }
        self.habits.truncate(12);
        self.bills.truncate(100);
        self.bills
            .retain(|b| b.due.parse::<Date>().is_ok() && (1..=31).contains(&b.anchor));
        let oldest = shift(today, -29).to_string();
        self.tasks
            .retain(|k, _| *k >= oldest && k.parse::<Date>().is_ok());
    }
    pub fn progress(&self, today: Date, now: u16) -> (&'static str, u16, u16) {
        let overnight = self.end < self.start;
        let duration = (self.end + 1440 - self.start) % 1440;
        let prev = overnight && now < self.end;
        let day = if prev { shift(today, -1) } else { today };
        if !self.weekdays[day_index(day)] {
            return ("Day off", 0, duration);
        }
        let minute = if prev { now + 1440 } else { now };
        if minute < self.start {
            return ("Starts later", 0, duration);
        }
        let elapsed = minute - self.start;
        if elapsed >= duration {
            return ("Workday complete", duration, duration);
        }
        ("In progress", elapsed, duration)
    }
    pub fn due(&self, today: Date, all: bool) -> Vec<(usize, &Bill)> {
        let cutoff = shift(today, 30).to_string();
        let mut rows = self
            .bills
            .iter()
            .enumerate()
            .filter(|(_, b)| all || (!b.paid && b.due <= cutoff))
            .collect::<Vec<_>>();
        rows.sort_by_key(|(_, b)| (b.paid, &b.due));
        rows
    }
}

#[derive(Clone, Copy)]
pub enum Item {
    Habit(Option<usize>),
    Task(Date, usize),
    Hours,
    Bill(Option<usize>),
}
pub struct Draft {
    pub item: Item,
    pub values: Vec<String>,
    pub cursor: usize,
    pub repeat: Repeat,
    pub weekdays: [bool; 7],
    pub remove: bool,
    pub error: Option<&'static str>,
}
impl Draft {
    pub fn labels(&self) -> &'static [&'static str] {
        match self.item {
            Item::Habit(_) => &["Habit name"],
            Item::Task(..) => &["Priority"],
            Item::Hours => &["Start · HH:MM", "End · HH:MM"],
            Item::Bill(_) => &["Name", "Due · YYYY-MM-DD", "Amount (optional)"],
        }
    }
    pub fn title(&self) -> &'static str {
        match self.item {
            Item::Habit(_) => "Habits",
            Item::Task(..) => "Daily three",
            Item::Hours => "Workday",
            Item::Bill(_) => "Bills & renewals",
        }
    }
    pub fn existing(&self) -> bool {
        matches!(
            self.item,
            Item::Habit(Some(_)) | Item::Bill(Some(_)) | Item::Task(..)
        )
    }
    fn apply(&self, data: &mut Planner) -> Result<(), &'static str> {
        let text = self.values[0].trim();
        if text.is_empty() && !self.remove {
            return Err("Enter a value");
        }
        match self.item {
            Item::Habit(idx) => {
                if self.remove {
                    if let Some(i) = idx {
                        data.habits.remove(i);
                    }
                } else if let Some(i) = idx {
                    data.habits[i].name = text.into()
                } else if data.habits.len() < 12 {
                    data.habits.push(Habit {
                        name: text.into(),
                        ..Default::default()
                    })
                } else {
                    return Err("Habit limit reached");
                }
            }
            Item::Task(day, i) => {
                let task = &mut data.tasks.entry(day.to_string()).or_default()[i];
                if self.remove {
                    *task = Task::default()
                } else if text != task.text {
                    *task = Task {
                        text: text.into(),
                        done: false,
                    }
                }
            }
            Item::Hours => {
                let start = minutes(text).ok_or("Use 24-hour time")?;
                let end = minutes(self.values[1].trim()).ok_or("Use 24-hour time")?;
                if start == end || !self.weekdays.contains(&true) {
                    return Err("Choose a shift and at least one day");
                }
                data.start = start;
                data.end = end;
                data.weekdays = self.weekdays
            }
            Item::Bill(idx) => {
                if self.remove {
                    if let Some(i) = idx {
                        data.bills.remove(i);
                    }
                    return Ok(());
                }
                let due = self.values[1].trim();
                let date = due.parse::<Date>().map_err(|_| "Use YYYY-MM-DD")?;
                if date.to_string() != due || date.year() < 1 {
                    return Err("Use YYYY-MM-DD");
                }
                let mut bill = Bill {
                    name: text.into(),
                    amount: self.values[2].trim().into(),
                    due: due.into(),
                    repeat: self.repeat,
                    anchor: date.day(),
                    paid: false,
                };
                if let Some(i) = idx {
                    let old = &data.bills[i];
                    if old.due == due && old.repeat == self.repeat {
                        bill.anchor = old.anchor;
                        bill.paid = old.paid
                    }
                    data.bills[i] = bill
                } else if data.bills.len() < 100 {
                    data.bills.push(bill)
                } else {
                    return Err("Bill limit reached");
                }
            }
        }
        Ok(())
    }
}

#[derive(Default)]
pub struct Session {
    pub draft: Option<Draft>,
    pub all: bool,
    pub offset: i32,
    pub undo: Option<Planner>,
    pub demo: Option<(Date, u16)>,
}
impl Session {
    pub fn time(&self) -> (Date, u16) {
        self.demo.unwrap_or_else(clock)
    }
}
impl Bar {
    pub fn planner_edit(&mut self, item: Item, cx: &mut Context<Self>) {
        let data = &self.prefs.planner;
        let mut repeat = Repeat::Once;
        let values = match item {
            Item::Habit(i) => vec![i.map(|i| data.habits[i].name.clone()).unwrap_or_default()],
            Item::Task(d, i) => vec![
                data.tasks
                    .get(&d.to_string())
                    .map(|r| r[i].text.clone())
                    .unwrap_or_default(),
            ],
            Item::Hours => vec![hm(data.start), hm(data.end)],
            Item::Bill(Some(i)) => {
                let b = &data.bills[i];
                repeat = b.repeat;
                vec![b.name.clone(), b.due.clone(), b.amount.clone()]
            }
            Item::Bill(None) => vec![
                String::new(),
                self.tools.planner.time().0.to_string(),
                String::new(),
            ],
        };
        self.tools.pulse.reset();
        self.workspace.edit = None;
        self.tools.planner.draft = Some(Draft {
            item,
            values,
            cursor: 0,
            weekdays: data.weekdays,
            repeat,
            remove: false,
            error: None,
        });
        cx.notify()
    }
    pub fn planner_key(&mut self, key: &Keystroke) {
        let Some(d) = &mut self.tools.planner.draft else {
            return;
        };
        d.error = None;
        match key.key.as_str() {
            "escape" => self.tools.planner.draft = None,
            "enter" => {
                d.remove = false;
                self.commit_planner()
            }
            "tab" => {
                d.remove = false;
                d.cursor = (d.cursor
                    + if key.modifiers.shift {
                        d.values.len() - 1
                    } else {
                        1
                    })
                    % d.values.len()
            }
            "backspace" => {
                d.remove = false;
                d.values[d.cursor].pop();
            }
            _ => {
                d.remove = false;
                let c = if key.key == "space" {
                    " "
                } else {
                    key.key_char.as_deref().unwrap_or(&key.key)
                };
                let s = &mut d.values[d.cursor];
                if c.chars().count() == 1
                    && !c.chars().any(char::is_control)
                    && s.chars().count() < 64
                {
                    s.push_str(c)
                }
            }
        }
    }
    pub fn commit_planner(&mut self) {
        let Some(d) = &mut self.tools.planner.draft else {
            return;
        };
        let mut next = self.prefs.planner.clone();
        if let Err(e) = d.apply(&mut next) {
            d.error = Some(e);
            return;
        }
        if self.store_planner(next) {
            self.tools.planner.draft = None;
        }
    }
    fn store_planner(&mut self, mut next: Planner) -> bool {
        if self.tools.planner.demo.is_some() {
            return false;
        }
        next.normalize(clock().0);
        let old = std::mem::replace(&mut self.prefs.planner, next);
        if self.prefs.save().is_err() {
            self.prefs.planner = old;
            self.note(self.tr("Could not save preferences").into());
            return false;
        }
        self.tools.planner.undo = Some(old);
        true
    }
    pub fn change_planner(&mut self, edit: impl FnOnce(&mut Planner), cx: &mut Context<Self>) {
        let mut next = self.prefs.planner.clone();
        edit(&mut next);
        self.store_planner(next);
        cx.notify()
    }
    pub fn settle_bill(&mut self, index: usize, cx: &mut Context<Self>) {
        let mut next = self.prefs.planner.clone();
        if next.bills[index].settle() {
            self.store_planner(next);
        } else {
            self.note(self.tr("Date out of range").into())
        }
        cx.notify()
    }
    pub fn undo_planner(&mut self, cx: &mut Context<Self>) {
        if let Some(old) = self.tools.planner.undo.clone()
            && self.store_planner(old)
        {
            self.tools.planner.undo = None
        }
        cx.notify()
    }
}

#[cfg(feature = "visual-tests")]
pub fn sample() -> (Planner, Session) {
    let date = "2027-01-15".parse::<Date>().unwrap();
    let mut p = Planner::default();
    for (name, streak, today) in [
        ("Morning run", 14, true),
        ("Read 20 pages", 8, false),
        ("Sketchbook", 4, true),
    ] {
        let mut days = BTreeSet::new();
        for i in 0..streak {
            days.insert(shift(date, -i - i32::from(!today)).to_string());
        }
        if streak == 4 {
            days.insert(shift(date, -6).to_string());
        }
        p.habits.push(Habit {
            name: name.into(),
            days,
        })
    }
    p.tasks.insert(
        date.to_string(),
        [
            "Review the prototype",
            "Publish release notes",
            "Plan the next sprint",
        ]
        .map(|s| Task {
            text: s.into(),
            done: s.starts_with("Review"),
        }),
    );
    for (name, amount, offset, repeat) in [
        ("Studio rent", "$850", 0, Repeat::Monthly),
        ("Cloud storage", "$12", 3, Repeat::Monthly),
        ("Domain renewal", "$24", 11, Repeat::Yearly),
    ] {
        let d = shift(date, offset);
        p.bills.push(Bill {
            name: name.into(),
            amount: amount.into(),
            due: d.to_string(),
            repeat,
            anchor: d.day(),
            paid: false,
        })
    }
    (
        p,
        Session {
            demo: Some((date, 14 * 60 + 24)),
            ..Default::default()
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    fn date(s: &str) -> Date {
        s.parse().unwrap()
    }
    fn draft(item: Item, values: &[&str]) -> Draft {
        Draft {
            item,
            values: values.iter().map(|s| s.to_string()).collect(),
            cursor: 0,
            weekdays: [true; 7],
            repeat: Repeat::Once,
            error: None,
            remove: false,
        }
    }
    #[test]
    fn checkins_recover_and_break_across_new_year() {
        let mut p = Planner::default();
        draft(Item::Habit(None), &["Walk"]).apply(&mut p).unwrap();
        let h = &mut p.habits[0];
        let day = date("2027-01-02");
        for i in [1, 2, 3, 5] {
            h.days.insert(shift(day, -i).to_string());
        }
        assert_eq!(h.streak(day), 3);
        h.days.insert(day.to_string());
        assert_eq!(h.streak(day), 4);
        h.days.remove("2026-12-31");
        assert_eq!(h.streak(day), 2);
        assert_eq!(h.streak(shift(day, 2)), 0);
    }
    #[test]
    fn dated_priorities_round_trip_and_expire() {
        let mut p = Planner::default();
        let day = date("2027-01-01");
        for i in 0..3 {
            draft(Item::Task(day, i), &["Review"])
                .apply(&mut p)
                .unwrap()
        }
        p.tasks.get_mut("2027-01-01").unwrap()[0].done = true;
        let mut p: Planner = serde_json::from_slice(&serde_json::to_vec(&p).unwrap()).unwrap();
        assert!(p.tasks["2027-01-01"][0].done);
        assert!(!p.tasks.contains_key("2027-01-02"));
        draft(Item::Task(day, 0), &["Changed"])
            .apply(&mut p)
            .unwrap();
        assert!(!p.tasks["2027-01-01"][0].done);
        p.normalize(shift(day, 29));
        assert_eq!(p.tasks.len(), 1);
        p.normalize(shift(day, 30));
        assert!(p.tasks.is_empty())
    }
    #[test]
    fn overnight_shift_belongs_to_start_day() {
        let mut p = Planner::default();
        let fri = date("2027-01-01");
        assert_eq!(p.progress(fri, 780), ("In progress", 240, 480));
        assert_eq!(p.progress(fri, 1020).0, "Workday complete");
        assert_eq!(p.progress(shift(fri, 1), 700).0, "Day off");
        let mut d = draft(Item::Hours, &["22:00", "06:00"]);
        d.weekdays = p.weekdays;
        d.apply(&mut p).unwrap();
        assert_eq!(p.progress(shift(fri, 1), 120), ("In progress", 240, 480));
        assert_eq!(p.progress(shift(fri, 1), 360).0, "Day off");
        for times in [
            ["24:00", "06:00"],
            ["12:00", "12:00"],
            ["-1:00", "12:00"],
            ["08:60", "10:00"],
        ] {
            assert!(draft(Item::Hours, &times).apply(&mut p).is_err())
        }
    }
    #[test]
    fn renewals_keep_the_anchor_across_short_months() {
        let mut p = Planner::default();
        let mut d = draft(Item::Bill(None), &["Storage", "2028-01-31", "12 EUR"]);
        d.repeat = Repeat::Monthly;
        d.apply(&mut p).unwrap();
        assert!(p.bills[0].settle());
        assert_eq!(p.bills[0].due, "2028-02-29");
        d.item = Item::Bill(Some(0));
        d.values[1] = "2028-02-29".into();
        d.values[2] = "13 EUR".into();
        d.apply(&mut p).unwrap();
        assert!(p.bills[0].settle());
        assert_eq!(p.bills[0].due, "2028-03-31");
        d.repeat = Repeat::Yearly;
        d.values[1] = "2024-02-29".into();
        d.apply(&mut p).unwrap();
        for _ in 0..4 {
            assert!(p.bills[0].settle())
        }
        assert_eq!(p.bills[0].due, "2028-02-29");
        d.values[1] = "2027-02-29".into();
        assert!(d.apply(&mut p).is_err())
    }
    #[test]
    fn due_window_includes_overdue_and_day_thirty() {
        let mut p = Planner::default();
        let day = date("2027-01-01");
        for n in [31, 30, -1, 0] {
            draft(
                Item::Bill(None),
                &["Invoice", &shift(day, n).to_string(), ""],
            )
            .apply(&mut p)
            .unwrap()
        }
        assert_eq!(
            p.due(day, false).iter().map(|r| r.0).collect::<Vec<_>>(),
            [2, 3, 1]
        );
        assert!(p.bills[2].settle());
        assert_eq!(p.due(day, false).len(), 2);
        assert_eq!(p.due(day, true).len(), 4);
        assert!(p.bills[2].settle());
        assert_eq!(p.due(day, false).len(), 3)
    }
}
