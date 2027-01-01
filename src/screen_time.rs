//! Opt-in foreground time. No paths, titles, input contents or session timeline.
use crate::desktop::{self, Task};
use jiff::{Timestamp, ToSpan, civil::Date, tz::TimeZone};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Read,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};
use windows::Win32::{
    System::SystemInformation::GetTickCount64,
    UI::{
        Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO},
        WindowsAndMessaging::GetForegroundWindow,
    },
};

type Apps = BTreeMap<String, [u32; 24]>;
const MAX_BYTES: usize = 8 * 1024 * 1024;
pub const RETENTION: [u8; 3] = [7, 30, 90];

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Data {
    pub enabled: bool,
    pub keep: u8,
    pub excluded: BTreeSet<String>,
    days: BTreeMap<String, Apps>,
}
impl Default for Data {
    fn default() -> Self {
        Self {
            enabled: false,
            keep: 30,
            excluded: BTreeSet::new(),
            days: BTreeMap::new(),
        }
    }
}
fn valid(name: &str) -> bool {
    !name.trim().is_empty()
        && name.len() <= 256
        && !name.contains(['\\', '/', ':'])
        && !name.chars().any(char::is_control)
}
fn local() -> (Date, usize) {
    let t = Timestamp::now().to_zoned_datetime(TimeZone::system());
    (t.date(), t.hour() as usize)
}
pub fn shift(date: Date, days: i32) -> Date {
    date.checked_add(days.days()).unwrap_or(date)
}
fn monday(d: Date) -> Date {
    shift(d, -i32::from(d.weekday().to_monday_zero_offset()))
}
impl Data {
    fn prune(&mut self, day: Date) -> bool {
        let oldest = shift(day, 1 - i32::from(self.keep)).to_string();
        let latest = day.to_string();
        let before = self.days.len();
        self.days.retain(|d, _| *d >= oldest && *d <= latest);
        before != self.days.len()
    }
    fn valid(&self) -> bool {
        RETENTION.contains(&self.keep)
            && self.excluded.iter().all(|n| valid(n))
            && self.days.iter().all(|(key, apps)| {
                key.parse::<Date>().is_ok_and(|d| d.to_string() == *key)
                    && apps
                        .keys()
                        .all(|name| valid(name) && !self.excluded.contains(name))
            })
    }
    fn exclude(&mut self, name: &str) {
        if !self.excluded.remove(name) {
            self.excluded.insert(name.to_owned());
            for apps in self.days.values_mut() {
                apps.remove(name);
            }
            self.days.retain(|_, a| !a.is_empty());
        }
    }
}

// One writer per profile. Serializing snapshots in order prevents an older
// checkpoint from recreating cleared history. File I/O stays off the draw path.
struct Writer {
    tx: Option<mpsc::Sender<Data>>,
    failed: Arc<AtomicBool>,
    worker: Option<std::thread::JoinHandle<()>>,
}
impl Writer {
    fn open(file: PathBuf) -> Option<(Self, Data)> {
        fs::create_dir_all(file.parent()?).ok()?;
        let lock = fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(file.with_extension("lock"))
            .ok()?;
        lock.try_lock().ok()?;
        let data = match fs::File::open(&file) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Data::default(),
            Err(_) => return None,
            Ok(f) => {
                let mut bytes = Vec::new();
                f.take(MAX_BYTES as u64 + 1).read_to_end(&mut bytes).ok()?;
                if bytes.len() > MAX_BYTES {
                    return None;
                }
                let data: Data = serde_json::from_slice(&bytes).ok()?;
                if !data.valid() {
                    return None;
                }
                data
            }
        };
        let (tx, rx) = mpsc::channel::<Data>();
        let failed = Arc::new(AtomicBool::new(false));
        let error = failed.clone();
        let worker = std::thread::Builder::new()
            .name("Screen time storage".into())
            .spawn(move || {
                let _lock = lock;
                for snapshot in rx {
                    let Ok(bytes) = serde_json::to_vec(&snapshot) else {
                        error.store(true, Ordering::Release);
                        break;
                    };
                    if bytes.len() > MAX_BYTES
                        || crate::settings::atomic_write(&file, &bytes).is_err()
                    {
                        error.store(true, Ordering::Release);
                        break;
                    }
                }
            })
            .ok()?;
        Some((
            Self {
                tx: Some(tx),
                failed,
                worker: Some(worker),
            },
            data,
        ))
    }
}
impl Drop for Writer {
    fn drop(&mut self) {
        self.tx.take();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

pub struct Report {
    pub start: Date,
    pub bins: Vec<u64>,
    pub apps: Vec<(String, u64)>,
    pub total: u64,
}
pub struct Tracker {
    pub data: Data,
    pub today: Date,
    pub date: Date,
    pub week: bool,
    pub hour: Option<usize>,
    pub privacy: bool,
    pub confirm: bool,
    pub demo: bool,
    pub selected: Option<String>,
    last: Option<(Instant, String, Date, usize)>,
    writer: Option<Writer>,
    dirty: bool,
    saved: Instant,
}
impl Default for Tracker {
    fn default() -> Self {
        let day = local().0;
        Self {
            data: Data::default(),
            today: day,
            date: day,
            week: false,
            hour: None,
            privacy: false,
            confirm: false,
            demo: false,
            selected: None,
            last: None,
            writer: None,
            dirty: false,
            saved: Instant::now(),
        }
    }
}

pub fn app(t: &Task) -> Option<String> {
    if t.path.is_empty() || t.minimized {
        return None;
    }
    let name = crate::work_sets::label(&t.path).to_lowercase();
    (valid(&name)
        && !matches!(
            name.as_str(),
            "lockapp" | "logonui" | "screensaver" | "rustbar"
        ))
    .then_some(name)
}
fn active_input(now: u32, last: u32) -> bool {
    now.wrapping_sub(last) < 60_000
}
fn foreground(tasks: &[Task]) -> Option<String> {
    unsafe {
        let mut info = LASTINPUTINFO {
            cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
            ..Default::default()
        };
        if !GetLastInputInfo(&mut info).as_bool()
            || !active_input(GetTickCount64() as u32, info.dwTime)
        {
            return None;
        }
        let hwnd = GetForegroundWindow();
        let pid = desktop::owner(hwnd);
        if pid == 0 || pid == std::process::id() {
            return None;
        }
        app(tasks
            .iter()
            .find(|t| t.id == hwnd.0 as isize && t.pid == pid)?)
    }
}

impl Tracker {
    pub fn open() -> Self {
        let mut t = Self::default();
        let path = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
        if let Some((writer, data)) =
            path.and_then(|p| Writer::open(p.join("RustBar/screen-time.json")))
        {
            t.writer = Some(writer);
            t.data = data;
            if t.data.prune(t.today) {
                t.flush()
            }
        }
        t
    }
    pub fn available(&self) -> bool {
        self.demo
            || self
                .writer
                .as_ref()
                .is_some_and(|w| !w.failed.load(Ordering::Acquire))
    }
    fn flush(&mut self) {
        if let Some(w) = &self.writer
            && let Some(tx) = &w.tx
            && tx.send(self.data.clone()).is_err()
        {
            w.failed.store(true, Ordering::Release)
        }
        self.dirty = false;
        self.saved = Instant::now()
    }
    pub fn oldest(&self) -> Date {
        shift(self.today, 1 - i32::from(self.data.keep))
    }
    pub fn toggle(&mut self) {
        if !self.available() {
            return;
        }
        self.last = None;
        self.confirm = false;
        self.data.enabled = !self.data.enabled;
        self.flush()
    }
    pub fn retain(&mut self, days: u8) {
        if !RETENTION.contains(&days) || !self.available() {
            return;
        }
        self.confirm = false;
        self.data.keep = days;
        self.date = self.date.max(self.oldest());
        self.data.prune(self.today);
        self.flush()
    }
    pub fn exclude(&mut self, name: &str) {
        if !valid(name) || !self.available() {
            return;
        }
        self.last = None;
        self.confirm = false;
        self.data.exclude(name);
        if self.selected.as_deref() == Some(name) {
            self.selected = None
        }
        self.flush()
    }
    pub fn clear(&mut self) {
        if !self.available() {
            return;
        }
        if !self.confirm {
            self.confirm = true;
            return;
        }
        self.confirm = false;
        self.last = None;
        self.data.days.clear();
        self.hour = None;
        self.selected = None;
        self.data.enabled = false;
        self.flush()
    }
    pub fn names(&self, tasks: &[Task]) -> BTreeSet<String> {
        let mut names = self.data.excluded.clone();
        for apps in self.data.days.values() {
            names.extend(apps.keys().cloned())
        }
        if !self.demo {
            names.extend(tasks.iter().filter_map(app));
        }
        names
    }
    pub fn tick(&mut self, tasks: &[Task]) {
        if self.demo {
            return;
        }
        let (day, hour) = local();
        if day != self.today {
            if self.today == self.date {
                self.date = day
            }
            self.today = day;
            self.date = self.date.clamp(self.oldest(), day);
            if self.data.prune(day) {
                self.flush()
            }
        }
        if !self.data.enabled || !self.available() {
            self.last = None;
            return;
        }
        self.record(day, hour, Instant::now(), foreground(tasks));
        if self.dirty && self.saved.elapsed() >= Duration::from_secs(30) {
            self.flush()
        }
    }
    fn record(&mut self, day: Date, hour: usize, now: Instant, name: Option<String>) {
        let Some(name) = name.filter(|n| !self.data.excluded.contains(n)) else {
            self.last = None;
            return;
        };
        let Some((then, old, prior, slot)) = self.last.replace((now, name.clone(), day, hour))
        else {
            return;
        };
        let elapsed = now.saturating_duration_since(then);
        // Discard ambiguous intervals across app switches, suspend and long stalls.
        if old != name || elapsed > Duration::from_secs(4) {
            return;
        }
        let cell = &mut self
            .data
            .days
            .entry(prior.to_string())
            .or_default()
            .entry(name)
            .or_default()[slot];
        *cell = cell.saturating_add(elapsed.as_millis() as u32);
        self.dirty = true
    }
    pub fn report(&self) -> Report {
        let start = if self.week {
            monday(self.date)
        } else {
            self.date
        };
        let mut bins = vec![0u64; if self.week { 7 } else { 24 }];
        let mut sums = BTreeMap::<String, u64>::new();
        for i in 0..if self.week { 7 } else { 1 } {
            if let Some(apps) = self.data.days.get(&shift(start, i).to_string()) {
                for (name, hours) in apps {
                    for (hour, &v) in hours.iter().enumerate() {
                        if v == 0 {
                            continue;
                        }
                        *sums.entry(name.clone()).or_default() += u64::from(v);
                        if self.selected.as_ref().is_none_or(|s| s == name) {
                            bins[if self.week { i as usize } else { hour }] += u64::from(v);
                        }
                    }
                }
            }
        }
        let mut apps = sums.into_iter().collect::<Vec<_>>();
        apps.sort_by_key(|(_, v)| std::cmp::Reverse(*v));
        Report {
            start,
            total: bins.iter().sum(),
            bins,
            apps,
        }
    }
    pub fn move_by(&mut self, direction: i32) {
        self.date = shift(self.date, direction * if self.week { 7 } else { 1 })
            .clamp(self.oldest(), self.today);
        self.selected = None
    }
}
impl Drop for Tracker {
    fn drop(&mut self) {
        if self.dirty {
            self.flush()
        }
    }
}

#[cfg(feature = "visual-tests")]
pub fn sample(week: bool, privacy: bool) -> Tracker {
    let mut t = Tracker::default();
    t.demo = true;
    t.data.enabled = true;
    t.week = week;
    t.privacy = privacy;
    t.today = "2027-01-17".parse().unwrap();
    t.date = t.today;
    for d in 0..7 {
        let mut apps = Apps::new();
        for (i, name) in ["studio", "atlas", "terminal", "gallery", "notes"]
            .into_iter()
            .enumerate()
        {
            let mut hours = [0; 24];
            for (h, m) in [
                0u32, 0, 0, 0, 0, 0, 2, 12, 23, 48, 54, 38, 10, 26, 45, 51, 32, 14, 25, 11, 6, 0,
                0, 0,
            ]
            .into_iter()
            .enumerate()
            {
                hours[h] = m * [65, 92, 55, 78, 98, 43, 82][d] * [38, 26, 19, 11, 6][i] * 6;
            }
            apps.insert(name.into(), hours);
        }
        t.data
            .days
            .insert(shift(t.today, d as i32 - 6).to_string(), apps);
    }
    t.data.excluded.insert("private browser".into());
    t
}

#[cfg(test)]
mod tests {
    use super::*;
    fn demo() -> Tracker {
        let d = "2027-01-03".parse().unwrap();
        let mut t = Tracker::default();
        t.demo = true;
        t.date = d;
        t.today = d;
        t
    }
    #[test]
    fn idle_switch_sleep_and_hour_boundary() {
        assert!(active_input(10, u32::MAX - 1000));
        assert!(active_input(60_000, 1));
        assert!(!active_input(60_000, 0));
        assert!(!active_input(100, 110));
        let mut t = demo();
        let start = Instant::now();
        for (sec, hour, name) in [
            (0, 9, "a"),
            (1, 10, "a"),
            (2, 10, "b"),
            (4, 10, "b"),
            (5, 10, ""),
            (6, 10, "b"),
            (66, 10, "b"),
            (67, 10, "b"),
        ] {
            t.record(
                t.today,
                hour,
                start + Duration::from_secs(sec),
                (!name.is_empty()).then(|| name.into()),
            );
        }
        let r = t.report();
        assert_eq!(r.total, 4000);
        assert_eq!(r.bins[9], 1000);
        assert_eq!(r.bins[10], 3000);
        assert_eq!(r.apps[0], ("b".into(), 3000));
        t.selected = Some("a".into());
        assert_eq!(t.report().total, 1000);
        t.exclude("a");
        assert_eq!(t.report().total, 3000);
        t.record(
            t.today,
            10,
            start + Duration::from_secs(68),
            Some("a".into()),
        );
        assert!(t.last.is_none());
    }
    #[test]
    fn week_crosses_year_and_retention_includes_today() {
        let mut t = demo();
        for day in -12..=0 {
            t.data
                .days
                .entry(shift(t.today, day).to_string())
                .or_default()
                .entry("studio".into())
                .or_default()[10] = 60_000
        }
        t.week = true;
        assert_eq!(t.report().start.to_string(), "2026-12-28");
        assert_eq!(t.report().bins, vec![60000; 7]);
        t.move_by(-1);
        assert_eq!(t.report().total, 6 * 60000);
        t.retain(7);
        assert_eq!(t.data.days.len(), 7);
        assert_eq!(t.date, t.oldest());
        t.move_by(1);
        assert_eq!(t.date, t.today);
    }
    #[test]
    fn consent_pause_exclusions_and_ordered_clear_survive_reopen() {
        let root = std::env::temp_dir().join(format!(
            "RustBar-time-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let path = root.join("screen-time.json");
        let mut t = Tracker::default();
        let (writer, data) = Writer::open(path.clone()).unwrap();
        assert!(Writer::open(path.clone()).is_none());
        assert!(!data.enabled && !path.exists());
        t.writer = Some(writer);
        t.toggle();
        let now = Instant::now();
        for i in 0..2 {
            t.record(
                t.today,
                10,
                now + Duration::from_secs(i),
                Some("atlas".into()),
            )
        }
        t.toggle();
        assert!(!t.data.enabled && t.last.is_none());
        drop(t);
        let (writer, data) = Writer::open(path.clone()).unwrap();
        assert!(!data.enabled);
        assert_eq!(data.days.values().next().unwrap()["atlas"][10], 1000);
        let mut t = Tracker::default();
        t.writer = Some(writer);
        t.data = data;
        t.exclude("atlas");
        t.toggle();
        t.data
            .days
            .entry(t.today.to_string())
            .or_default()
            .insert("studio".into(), [1000; 24]);
        t.flush();
        t.clear();
        assert!(t.confirm && !t.data.days.is_empty());
        t.clear();
        drop(t);
        let (writer, data) = Writer::open(path.clone()).unwrap();
        assert!(data.days.is_empty() && !data.enabled && data.excluded.contains("atlas"));
        drop(writer);
        fs::write(&path, b"broken").unwrap();
        assert!(Writer::open(path.clone()).is_none());
        assert_eq!(fs::read(&path).unwrap(), b"broken");
        fs::remove_dir_all(root).unwrap()
    }
    #[test]
    fn private_content_is_never_an_app_identity() {
        let mut task = Task {
            id: 0,
            pid: 1,
            title: "Private document".into(),
            name: "Private".into(),
            path: r"C:\Private\Runner.exe".into(),
            icon: None,
            active: true,
            minimized: false,
            monitor: None,
        };
        assert_eq!(app(&task).as_deref(), Some("runner"));
        task.path = "appx:Microsoft.WindowsCalculator_8wekyb3d8bbwe!App".into();
        assert_eq!(app(&task).as_deref(), Some("windowscalculator"));
        task.minimized = true;
        assert_eq!(app(&task), None);
        assert!(!valid(r"C:\Private\Runner.exe"));
    }
}
