//! One user-selected local iCalendar file. No account access or network polling.
use crate::Bar;
use gpui::Context;
use ical::property::Property;
use jiff::{Timestamp, civil::DateTime, tz::TimeZone};
use std::{
    io::Read,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

#[derive(Clone, PartialEq, Eq)]
pub struct Slot {
    pub title: String,
    pub local: String,
    pub start: i64,
    pub end: i64,
    pub service: Option<&'static str>,
    link: Option<String>,
}
fn local(start: i64, zone: &TimeZone) -> String {
    Timestamp::from_second(start)
        .unwrap()
        .to_zoned_datetime(zone.clone())
        .strftime("%d %b   %H:%M")
        .to_string()
}
impl Slot {
    pub fn countdown(&self, now: i64) -> String {
        let seconds = (self.start - now).max(0);
        match seconds {
            86400.. => format!("{}d {:02}h", seconds / 86400, seconds / 3600 % 24),
            3600.. => format!(
                "{:02}:{:02}:{:02}",
                seconds / 3600,
                seconds / 60 % 60,
                seconds % 60
            ),
            _ => format!("{:02}:{:02}", seconds / 60, seconds % 60),
        }
    }
}

fn provider(raw: &str) -> Option<&'static str> {
    if !raw.starts_with("https://")
        || raw.len() > 4096
        || raw.contains(['\\', '@'])
        || raw.chars().any(|c| c.is_control() || c.is_whitespace())
    {
        return None;
    }
    let url = url::Url::parse(raw).ok()?;
    if url.scheme() != "https"
        || url.port().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return None;
    }
    let path = url.path();
    let route = |p: &str| {
        path.strip_prefix(p)
            .is_some_and(|tail| !tail.trim_matches('/').is_empty())
    };
    match url.host_str()? {
        "meet.google.com"
            if path
                .trim_matches('/')
                .split('-')
                .map(str::len)
                .eq([3, 4, 3])
                && path
                    .trim_matches('/')
                    .bytes()
                    .all(|c| c.is_ascii_lowercase() || c == b'-') =>
        {
            Some("Google Meet")
        }
        "teams.microsoft.com" | "teams.live.com" | "teams.cloud.microsoft"
            if route("/l/meetup-join/") || route("/meet/") =>
        {
            Some("Microsoft Teams")
        }
        h if (h == "zoom.us" || h.ends_with(".zoom.us"))
            && (route("/j/") || route("/my/") || route("/s/")) =>
        {
            Some("Zoom")
        }
        h if h.ends_with(".webex.com") && (route("/meet/") || route("/join/")) => Some("Webex"),
        _ => None,
    }
}

fn date(prop: &Property, local: &TimeZone) -> Option<i64> {
    let s = prop.value.as_deref()?;
    let zone = if s.ends_with('Z') {
        TimeZone::UTC
    } else if let Some((_, v)) = prop
        .params
        .iter()
        .flatten()
        .find(|(k, _)| k.eq_ignore_ascii_case("TZID"))
    {
        TimeZone::get(v.first()?).ok()?
    } else {
        local.clone()
    };
    let dt = DateTime::strptime("%Y%m%dT%H%M%S", s.strip_suffix('Z').unwrap_or(s)).ok()?;
    Some(
        zone.to_ambiguous_timestamp(dt)
            .unambiguous()
            .ok()?
            .as_second(),
    )
}

fn slot(fields: &[Property], zone: &TimeZone) -> Option<Slot> {
    let field = |k: &str| fields.iter().find(|p| p.name.eq_ignore_ascii_case(k));
    let value = |k: &str| field(k)?.value.as_deref();
    if value("STATUS").is_some_and(|s| s.eq_ignore_ascii_case("CANCELLED")) {
        return None;
    }
    let start = date(field("DTSTART")?, zone)?;
    let end = if let Some(p) = field("DTEND") {
        date(p, zone)?
    } else if let Some(d) = value("DURATION") {
        start.checked_add(d.parse::<jiff::SignedDuration>().ok()?.as_secs())?
    } else {
        start + 1800
    };
    if start >= end {
        return None;
    }
    let title = value("SUMMARY")
        .unwrap_or_default()
        .replace("\\,", ",")
        .replace("\\n", " ")
        .chars()
        .filter(|c| !c.is_control())
        .take(140)
        .collect();
    let link = [
        "CONFERENCE",
        "X-MICROSOFT-SKYPETEAMSMEETINGURL",
        "URL",
        "LOCATION",
        "DESCRIPTION",
    ]
    .into_iter()
    .filter_map(value)
    .find_map(|s| {
        s.replace("\\n", " ")
            .replace("\\N", " ")
            .split_whitespace()
            .map(|s| s.trim_matches(['<', '>', '(', ')', ',', ';']))
            .find(|s| provider(s).is_some())
            .map(str::to_owned)
    });
    Some(Slot {
        local: local(start, zone),
        title,
        start,
        end,
        service: link.as_deref().and_then(provider),
        link,
    })
}

fn parse(data: &[u8]) -> Option<Vec<Slot>> {
    let zone = TimeZone::system();
    let mut rows = Vec::new();
    let mut valid = false;
    for cal in ical::IcalParser::new(data) {
        let cal = cal.ok()?;
        valid = true;
        if cal
            .properties
            .iter()
            .any(|p| p.name == "METHOD" && p.value.as_deref() == Some("CANCEL"))
        {
            continue;
        }
        rows.extend(cal.events.iter().filter_map(|e| slot(&e.properties, &zone)));
    }
    rows.sort_by_key(|s| s.start);
    rows.dedup();
    valid.then_some(rows)
}

fn load(path: &Path) -> Option<Vec<Slot>> {
    const LIMIT: u64 = 2 * 1024 * 1024;
    if !matches!(path.components().next(),Some(std::path::Component::Prefix(p)) if matches!(p.kind(),std::path::Prefix::Disk(_)))
        || !path.is_absolute()
        || !path.extension()?.eq_ignore_ascii_case("ics")
    {
        return None;
    }
    let f = std::fs::File::open(path).ok()?;
    if !f.metadata().ok()?.is_file() {
        return None;
    }
    let mut data = Vec::new();
    f.take(LIMIT + 1).read_to_end(&mut data).ok()?;
    if data.len() as u64 > LIMIT {
        return None;
    }
    parse(data.strip_prefix(&[239, 187, 191]).unwrap_or(&data))
}

#[derive(Default)]
pub struct Schedule {
    pub rows: Vec<Slot>,
    pub failed: bool,
    pub busy: bool,
    next: Option<Instant>,
    epoch: u64,
    pub selected: Option<Slot>,
    pub sample: bool,
}
fn now() -> i64 {
    Timestamp::now().as_second()
}
impl Schedule {
    pub fn current(&self, at: i64) -> impl Iterator<Item = &Slot> {
        self.rows.iter().filter(move |s| s.end > at)
    }
    pub fn focus(&self, at: i64) -> Option<&Slot> {
        self.current(at)
            .find(|s| Some(*s) == self.selected.as_ref())
            .or_else(|| self.current(at).next())
    }
    fn invalidate(&mut self) {
        *self = Self {
            epoch: self.epoch.wrapping_add(1),
            ..Default::default()
        };
    }
    pub fn time(&self) -> i64 {
        if self.sample {
            self.rows[0].start - 462
        } else {
            now()
        }
    }
}

impl Bar {
    pub fn set_calendar(&mut self, path: Option<PathBuf>, cx: &mut Context<Self>) {
        self.tools.schedule.invalidate();
        self.prefs.calendar_file = path;
        self.save();
        self.poll_calendar(cx);
        cx.notify();
    }
    pub fn poll_calendar(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.prefs.calendar_file.as_ref() else {
            return;
        };
        let state = &mut self.tools.schedule;
        if state.sample || state.busy || state.next.is_some_and(|t| t > Instant::now()) {
            return;
        }
        let path = path.clone();
        let epoch = state.epoch;
        state.busy = true;
        cx.spawn(async move |this, cx| {
            let rows = cx
                .background_executor()
                .spawn(async move { load(&path) })
                .await;
            let _ = this.update(cx, |bar, cx| {
                let s = &mut bar.tools.schedule;
                if epoch != s.epoch {
                    return;
                }
                s.failed = rows.is_none();
                s.rows = rows.unwrap_or_default();
                let at = now();
                s.rows.retain(|v| v.end > at);
                if s.selected.as_ref().is_some_and(|v| !s.rows.contains(v)) {
                    s.selected = None;
                }
                s.next = Some(Instant::now() + Duration::from_secs(30));
                s.busy = false;
                cx.notify()
            });
        })
        .detach();
    }

    pub fn join_calendar(&mut self, expected: Slot, cx: &mut Context<Self>) {
        let Some(path) = self.prefs.calendar_file.clone() else {
            return;
        };
        let s = &mut self.tools.schedule;
        if s.sample || s.busy || expected.link.is_none() {
            return;
        }
        let epoch = s.epoch;
        s.busy = true;
        cx.spawn(async move |this, cx| {
            let rows = cx
                .background_executor()
                .spawn(async move { load(&path) })
                .await;
            let _ = this.update(cx, |bar, cx| {
                let s = &mut bar.tools.schedule;
                if epoch != s.epoch {
                    return;
                }
                s.busy = false;
                s.failed = rows.is_none();
                s.rows = rows.unwrap_or_default();
                let at = now();
                s.rows.retain(|v| v.end > at);
                if s.selected.as_ref().is_some_and(|v| !s.rows.contains(v)) {
                    s.selected = None;
                }
                if bar.tools.island.page == Some(crate::dynamics::Activity::Live)
                    && !bar.expanded
                    && bar.tools.island.pane == 6
                    && bar.tools.island.wide
                    && s.focus(now()) == Some(&expected)
                    && let Some(link) = expected.link.filter(|v| provider(v).is_some())
                {
                    cx.open_url(&link)
                } else {
                    bar.note(bar.tr("Meeting changed").to_owned())
                }
                cx.notify()
            });
        })
        .detach();
    }
}

#[cfg(feature = "visual-tests")]
pub fn sample() -> Schedule {
    let base = DateTime::strptime("%Y%m%dT%H%M%S", "20270714T103000")
        .unwrap()
        .to_zoned_datetime(TimeZone::system())
        .unwrap()
        .timestamp()
        .as_second();
    Schedule {
        sample: true,
        rows: [
            ("Product design review", "Google Meet", 0, 45),
            ("Platform sync", "Microsoft Teams", 60, 30),
            ("Launch rehearsal", "Zoom", 180, 45),
            ("Studio hours", "Webex", 270, 60),
        ]
        .into_iter()
        .map(|(title, service, m, len)| Slot {
            title: title.into(),
            local: local(base + m * 60, &TimeZone::system()),
            service: Some(service),
            start: base + m * 60,
            end: base + (m + len) * 60,
            link: None,
        })
        .collect(),
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn events(text: &str) -> Vec<Slot> {
        parse(format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\n{text}\r\nEND:VCALENDAR\r\n").as_bytes())
            .unwrap()
    }
    #[test]
    fn countdown_and_local_calendar_file() {
        let dir = std::env::temp_dir().join(format!("RustBar schedule {}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("Design review.ics");
        let data = "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nDTSTART:20270501T100000Z\r\nDURATION:PT45M\r\nSUMMARY:Design\\, review\r\nDESCRIPTION:Video\\nhttps://meet.google.com/abc-\r\n defg-hij\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
        std::fs::write(&path, data).unwrap();
        let mut schedule = Schedule {
            rows: load(&path).unwrap(),
            ..Default::default()
        };
        let t = Timestamp::from_second(1809165600).unwrap().as_second();
        let item = schedule.focus(t).unwrap().clone();
        assert_eq!(item.start, t);
        assert_eq!(item.end, t + 2700);
        assert_eq!(item.title, "Design, review");
        assert_eq!(item.service, Some("Google Meet"));
        assert_eq!(item.countdown(t - 462), "07:42");
        assert_eq!(item.countdown(t - 3700), "01:01:40");
        assert_eq!(item.countdown(t - 86400), "1d 00h");
        assert!(schedule.focus(t + 2699).is_some());
        assert!(schedule.focus(t + 2700).is_none());
        std::fs::write(&path, data.replace("abc-", "xyz-")).unwrap();
        schedule.rows = load(&path).unwrap();
        assert!(schedule.focus(t) != Some(&item));
        schedule.invalidate();
        assert!(schedule.focus(t).is_none());
        std::fs::remove_file(&path).unwrap();
        assert!(load(&path).is_none());
        std::fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn calendar_order_and_dst() {
        let rows = events(
            "BEGIN:VEVENT\nDTSTART;TZID=Europe/Istanbul:20270501T130000\nEND:VEVENT\nBEGIN:VEVENT\nDTSTART:20270501T095900Z\nEND:VEVENT\nBEGIN:VEVENT\nDTSTART:20270501T100000Z\nSTATUS:CANCELLED\nEND:VEVENT\nBEGIN:VEVENT\nDTSTART;VALUE=DATE:20270501\nEND:VEVENT\nBEGIN:VEVENT\nDTSTART;TZID=America/New_York:20270314T023000\nEND:VEVENT\nBEGIN:VEVENT\nDTSTART;TZID=Unknown/Unknown:20270501T100000\nEND:VEVENT\nBEGIN:VEVENT\nDTSTART:20270501T100000Z\nDTEND:20270501T095900Z\nEND:VEVENT",
        );
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[1].start - rows[0].start, 60);
    }
    #[test]
    fn only_supported_meeting_routes() {
        for (s, p) in [
            (
                "https://teams.microsoft.com/l/meetup-join/19%3ameeting_01/0?context=%7B%7D",
                "Microsoft Teams",
            ),
            ("https://teams.live.com/meet/123", "Microsoft Teams"),
            ("https://us02web.zoom.us/j/1234?pwd=example", "Zoom"),
            ("https://example.webex.com/meet/room", "Webex"),
            ("https://meet.google.com/foo-abcd-xyz", "Google Meet"),
        ] {
            assert_eq!(provider(s), Some(p));
        }
        for s in [
            "https://meet.google.com/",
            "https://zoom.us.example.org/j/123",
            "https://zoom.us@host.example/j/123",
            "https://test@zoom.us/j/123",
            "https://teams.microsoft.com:999/meet/123",
            "http://zoom.us/j/123",
            "file:///local",
            "https://zoom.us/redirect",
            "https://zoom.us/j/",
            "zoommtg://zoom.us/join",
            "https://zoom.us/j/..",
        ] {
            assert!(provider(s).is_none(), "{s}")
        }
    }
}
