//! Explicit, bounded reads for the Developer dashboard. Nothing is written to settings.
use crate::{
    Bar,
    actions::{github, origin},
};
use gpui::Context;
use serde::Deserialize;
use std::time::Instant;
use time::Date;

pub const SERVICES: [(&str, &str); 3] = [
    ("GitHub", "https://www.githubstatus.com"),
    ("npm", "https://status.npmjs.org"),
    ("Cloudflare", "https://www.cloudflarestatus.com"),
];
#[derive(Deserialize)]
pub struct Repo {
    pub stargazers_count: u64,
    pub forks_count: u64,
    pub open_issues_count: u64,
    pub subscribers_count: u64,
}
#[derive(Deserialize)]
pub struct Item {
    pub title: String,
    pub html_url: String,
}
impl Item {
    pub fn target(&self, kind: usize) -> Option<(&str, &str)> {
        let (prefix, n) = self.html_url.rsplit_once('/')?;
        let (url, route) = prefix.rsplit_once('/')?;
        if route != if kind == 2 { "issues" } else { "pull" }
            || n.parse::<u64>().ok()? == 0
            || !n.bytes().all(|c| c.is_ascii_digit())
        {
            return None;
        }
        let path = url.strip_prefix("https://github.com/")?;
        if origin(url)? != path {
            return None;
        }
        Some((path, n))
    }
}
#[derive(Deserialize)]
pub struct Queue {
    pub total_count: u64,
    pub items: Vec<Item>,
    pub incomplete_results: bool,
}
fn queue(kind: usize) -> Option<Queue> {
    let q = [
        "is:pr+review-requested:@me",
        "is:pr+assignee:@me",
        "is:issue+assignee:@me",
    ]
    .get(kind)?;
    let path = format!("search/issues?q=is:open+{q}&sort=updated&order=desc&per_page=20");
    let mut list: Queue = github([
        "api",
        &path,
        "--jq",
        "{total_count,incomplete_results,items:[.items[] | {title,html_url}]}",
    ])
    .ok()?;
    if list.items.len() > 20 || list.items.iter().any(|r| r.target(kind).is_none()) {
        return None;
    }
    for r in &mut list.items {
        r.title = r
            .title
            .chars()
            .filter(|c| !c.is_control())
            .take(200)
            .collect()
    }
    Some(list)
}
fn repo(name: &str) -> Option<Repo> {
    let url = format!("https://github.com/{name}");
    if origin(&url)? != name {
        return None;
    }
    github(["api", &format!("repos/{name}")]).ok()
}
pub fn package(s: &str) -> bool {
    let valid = |p: &str| {
        !p.is_empty()
            && !p.starts_with(['.', '_', '-'])
            && p.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"-_.".contains(&b))
    };
    s.len() <= 214
        && if let Some(scoped) = s.strip_prefix('@') {
            scoped
                .split_once('/')
                .is_some_and(|(a, b)| valid(a) && valid(b))
        } else {
            valid(s)
        }
}
#[derive(Deserialize)]
pub struct Day {
    pub day: String,
    pub downloads: u64,
}
#[derive(Deserialize)]
pub struct Trend {
    pub package: String,
    pub downloads: Vec<Day>,
}
fn date(s: &str) -> Option<Date> {
    let (y, m) = s.split_once('-')?;
    let (m, d) = m.split_once('-')?;
    let date = Date::from_calendar_date(
        y.parse().ok()?,
        time::Month::try_from(m.parse::<u8>().ok()?).ok()?,
        d.parse().ok()?,
    )
    .ok()?;
    (date.to_string() == s).then_some(date)
}
impl Trend {
    fn checked(mut self, name: &str) -> Option<Self> {
        if self.package != name || !(28..=32).contains(&self.downloads.len()) {
            return None;
        }
        self.downloads.drain(..self.downloads.len() - 28);
        let mut prev: Option<Date> = None;
        for row in &self.downloads {
            let day = date(&row.day)?;
            if row.downloads > 1_000_000_000_000 || prev.is_some_and(|v| v.next_day() != Some(day))
            {
                return None;
            }
            prev = Some(day)
        }
        Some(self)
    }
    pub fn total(&self) -> u64 {
        self.downloads.iter().map(|d| d.downloads).sum()
    }
    pub fn change(&self) -> Option<f64> {
        let sum = |n: usize| {
            self.downloads[n..n + 7]
                .iter()
                .map(|d| d.downloads)
                .sum::<u64>() as f64
        };
        (sum(14) > 0.).then(|| (sum(21) / sum(14) - 1.) * 100.)
    }
}
fn npm(name: &str) -> Option<Trend> {
    if !package(name) {
        return None;
    }
    let url = format!(
        "https://api.npmjs.org/downloads/range/last-month/{}",
        name.replace('/', "%2F")
    );
    serde_json::from_slice::<Trend>(&crate::store::get(&url).ok()?)
        .ok()?
        .checked(name)
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Health {
    Up,
    Minor,
    Major,
    Critical,
    Maintenance,
}
fn health(host: &str) -> Option<Health> {
    let bytes = crate::store::get(&format!("{host}/api/v2/status.json")).ok()?;
    let v: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
    match v["status"]["indicator"].as_str()? {
        "none" => Some(Health::Up),
        "minor" => Some(Health::Minor),
        "major" => Some(Health::Major),
        "critical" => Some(Health::Critical),
        "maintenance" => Some(Health::Maintenance),
        _ => None,
    }
}
enum Payload {
    Project(Repo),
    Tasks(Queue),
    Graph(Trend),
    Service(Health),
}
fn load(i: usize, name: &str) -> Option<Payload> {
    match i {
        0 => repo(name).map(Payload::Project),
        1..=3 => queue(i - 1).map(Payload::Tasks),
        4 => npm(name).map(Payload::Graph),
        5..=7 => health(SERVICES[i - 5].1).map(Payload::Service),
        _ => None,
    }
}

#[derive(Default, Clone, Copy)]
pub struct State {
    pub busy: bool,
    pub failed: bool,
    pub checked: Option<Instant>,
    last: Option<Instant>,
}
impl State {
    pub fn wait(&self, i: usize) -> u64 {
        let cooldown: u64 = if i < 4 {
            60
        } else if i == 4 {
            30
        } else {
            120
        };
        self.last
            .map_or(0, |t| cooldown.saturating_sub(t.elapsed().as_secs()))
    }
    fn begin(&mut self, i: usize) -> bool {
        if self.busy || self.wait(i) > 0 {
            return false;
        }
        self.busy = true;
        self.last = Some(Instant::now());
        true
    }
    pub fn age(&self) -> Option<u64> {
        self.checked.map(|t| t.elapsed().as_secs() / 60)
    }
}
#[derive(Default)]
pub struct Board {
    pub open: bool,
    pub repo: Option<Repo>,
    pub queues: [Option<Queue>; 3],
    pub trend: Option<Trend>,
    pub status: [Option<Health>; 3],
    pub states: [State; 8],
    pub kind: usize,
    pub input: String,
    pub editing: bool,
    pub point: Option<usize>,
    pub hover: Option<usize>,
    pub epoch: u64,
}
impl Board {
    pub fn leave(&mut self) {
        let cooldown = self.states.map(|s| State {
            last: s.last,
            ..Default::default()
        });
        *self = Self {
            states: cooldown,
            epoch: self.epoch.wrapping_add(1),
            ..Default::default()
        }
    }
    pub fn enter(&mut self) {
        self.open = true;
        self.input = "typescript".into()
    }
    fn finish(&mut self, epoch: u64, i: usize, data: Option<Payload>) {
        if !self.open || self.epoch != epoch {
            return;
        }
        let state = &mut self.states[i];
        state.busy = false;
        state.failed = data.is_none();
        if let Some(data) = data {
            state.checked = Some(Instant::now());
            match data {
                Payload::Project(r) => self.repo = Some(r),
                Payload::Tasks(q) => self.queues[i - 1] = Some(q),
                Payload::Graph(t) => {
                    self.point = None;
                    self.hover = None;
                    self.trend = Some(t)
                }
                Payload::Service(s) => self.status[i - 5] = Some(s),
            }
        }
    }
}
impl Bar {
    pub fn read_insights(&mut self, indices: &[usize], cx: &mut Context<Self>) {
        for &i in indices {
            let board = &mut self.tools.insights;
            if !board.open || i >= 8 {
                continue;
            }
            let name = match i {
                0 => {
                    let Some(repo) = self.tools.actions.repo.clone() else {
                        continue;
                    };
                    repo
                }
                4 => {
                    if !package(&board.input) {
                        continue;
                    }
                    board.editing = false;
                    board.input.clone()
                }
                _ => String::new(),
            };
            if !board.states[i].begin(i) {
                continue;
            }
            let epoch = board.epoch;
            cx.spawn(async move |this, cx| {
                let result = cx
                    .background_executor()
                    .spawn(async move { load(i, &name) })
                    .await;
                let _ = this.update(cx, |bar, cx| {
                    bar.tools.insights.finish(epoch, i, result);
                    cx.notify()
                });
            })
            .detach();
        }
        cx.notify()
    }
}

#[cfg(any(test, feature = "visual-tests"))]
pub fn sample() -> Board {
    let mut b = Board::default();
    b.enter();
    b.repo = Some(Repo {
        stargazers_count: 12847,
        forks_count: 964,
        open_issues_count: 52,
        subscribers_count: 318,
    });
    let samples = [
        [
            "Improve keyboard navigation in the dock",
            "Reduce idle work during playback",
            "Add a high contrast theme",
            "Restore window layout on reconnect",
        ],
        [
            "Update tray indicator spacing",
            "Refactor workspace filters",
            "Polish empty states",
            "Add task grouping",
        ],
        [
            "Keep audio controls visible on small screens",
            "Fix calendar alignment at 150%",
            "Clamp large values in the chart",
            "Enable compact media controls",
        ],
    ];
    for (kind, titles) in samples.into_iter().enumerate() {
        let items = titles
            .into_iter()
            .enumerate()
            .map(|(i, title)| Item {
                title: title.into(),
                html_url: format!(
                    "https://github.com/orbit-labs/{}/{}/{}",
                    ["northstar", "studio", "prism", "atlas"][i],
                    if kind == 2 { "issues" } else { "pull" },
                    862 - i * 23 - kind * 100
                ),
            })
            .collect();
        b.queues[kind] = Some(Queue {
            items,
            total_count: 4,
            incomplete_results: false,
        });
    }
    let downloads = [
        410, 485, 532, 500, 451, 196, 131, 488, 542, 591, 632, 518, 208, 169, 510, 640, 684, 580,
        600, 272, 200, 645, 715, 846, 811, 706, 301, 254,
    ]
    .into_iter()
    .enumerate()
    .map(|(i, n)| Day {
        day: format!("2026-12-{:02}", i + 1),
        downloads: n * 10_000,
    })
    .collect();
    b.trend = Some(Trend {
        package: b.input.clone(),
        downloads,
    });
    b.status = [Some(Health::Up), Some(Health::Up), Some(Health::Minor)];
    for state in &mut b.states {
        state.checked = Some(Instant::now())
    }
    b
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn known_destinations_only() {
        for bad in [
            "../name",
            "@a/../b",
            "x?flag",
            "a%2fb",
            "@a/b/c",
            "https://example.org",
            "-o",
            "foo#1",
            "",
        ] {
            assert!(!package(bad))
        }
        assert!(package("@types/node") && package("react-dom"));
        let mut i = Item {
            title: String::new(),
            html_url: "https://github.com/a/b/issues/5".into(),
        };
        assert!(i.target(0).is_none());
        assert_eq!(i.target(2), Some(("a/b", "5")));
        for url in [
            "https://github.com/a/b/issues/5?next=x",
            "https://github.com/a/b/../issues/5",
            "https://github.com.evil/a/b/issues/5",
        ] {
            i.html_url = url.into();
            assert!(i.target(2).is_none())
        }
    }
    #[test]
    fn contiguous_history_only() {
        let mut t = sample().trend.unwrap().checked("typescript").unwrap();
        assert!(t.change().unwrap() > 0.);
        for d in &mut t.downloads {
            d.downloads = 0
        }
        assert_eq!(t.change(), None);
        t.downloads[10].day = "2026-12-01".into();
        assert!(t.checked("typescript").is_none())
    }
    #[test]
    fn cooldown_stale_and_late_results() {
        let mut b = sample();
        assert!(b.states[4].begin(4));
        assert!(!b.states[4].begin(4));
        b.finish(0, 4, None);
        assert!(b.states[4].failed && b.trend.is_some() && !b.states[4].begin(4));
        b.leave();
        b.enter();
        b.finish(0, 5, Some(Payload::Service(Health::Up)));
        assert!(b.queues.iter().all(Option::is_none) && b.status[0].is_none());
        assert!(!b.states[4].begin(4));
    }
    #[test]
    #[ignore = "Public status and npm endpoints"]
    fn live_public() {
        for host in SERVICES {
            assert!(health(host.1).is_some(), "{}", host.0)
        }
        for name in ["typescript", "@types/node"] {
            let trend = npm(name).unwrap();
            assert_eq!(trend.downloads.len(), 28);
            assert!(trend.total() > 0)
        }
    }
    #[test]
    #[ignore = "Explicit consent for signed-in GitHub reads"]
    fn live_github() {
        assert!(repo("ersinkoc/RustBar").is_some());
        for kind in 0..3 {
            let list = queue(kind).expect("GitHub query failed");
            println!("Filter {kind} verified {} links", list.items.len())
        }
    }
}
