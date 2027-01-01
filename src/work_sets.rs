//! Explicit, local work sets. A launch is requested only by Restore.
use crate::{
    Bar,
    desktop::{self, Seat, Task},
    packaged,
};
use gpui::Context;
use std::{
    collections::HashSet,
    path::{Component, Path, Prefix},
    time::{Duration, Instant},
};

pub const LIMIT: usize = 12;
pub const WINDOWS: usize = 24;

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Set {
    pub name: String,
    pub seats: Vec<Seat>,
}
pub fn target(path: &str) -> bool {
    if packaged::id(path).is_some() {
        return true;
    }
    let p = Path::new(path);
    p.is_absolute()
        && matches!(p.components().next(),Some(Component::Prefix(v)) if matches!(v.kind(),Prefix::Disk(_)))
        && !p.components().any(|c| matches!(c, Component::ParentDir))
        && p.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe"))
        && !packaged::hosted(path)
        && !path[2..].contains([':', '"', '\0'])
}
pub fn label(path: &str) -> &str {
    packaged::name(path)
        .or_else(|| Path::new(path).file_stem()?.to_str())
        .unwrap_or("App")
}
pub fn normalize(sets: &mut Vec<Set>) {
    sets.retain_mut(|s| {
        s.name = s
            .name
            .trim()
            .chars()
            .filter(|c| !c.is_control())
            .take(36)
            .collect();
        s.seats.retain(|v| {
            target(&v.path)
                && v.rect.iter().all(|n| n.is_finite())
                && v.rect[2] > v.rect[0]
                && v.rect[3] > v.rect[1]
        });
        s.seats.truncate(WINDOWS);
        !s.seats.is_empty() && !s.name.is_empty()
    });
    sets.truncate(LIMIT);
}
impl Set {
    pub fn monitors(&self) -> Vec<usize> {
        let mut ids = self.seats.iter().map(|s| s.monitor).collect::<Vec<_>>();
        ids.sort_unstable();
        ids.dedup();
        ids
    }
    pub fn paths(&self) -> Vec<&str> {
        let mut seen = HashSet::new();
        self.seats
            .iter()
            .filter(|s| seen.insert(s.path.to_lowercase()))
            .map(|s| s.path.as_str())
            .collect()
    }
    pub fn missing<'a>(&'a self, tasks: &[Task]) -> Vec<&'a str> {
        self.paths()
            .into_iter()
            .filter(|p| !tasks.iter().any(|t| t.path.eq_ignore_ascii_case(p)))
            .collect()
    }
    fn launch(&self, tasks: &[Task], mut start: impl FnMut(&str) -> bool) -> Vec<String> {
        self.missing(tasks)
            .into_iter()
            .filter(|p| target(p) && start(p))
            .map(str::to_owned)
            .collect()
    }
}

#[derive(Default)]
pub struct Library {
    pub selected: usize,
    pub editing: Option<String>,
    pub omit: HashSet<(isize, u32)>,
    pub removing: bool,
    pub restoring: bool,
    pub result: Option<(usize, usize, usize)>,
    epoch: u64,
    pub demo: bool,
}
impl Library {
    pub fn leave(&mut self) {
        self.editing = None;
        self.removing = false;
        self.omit.clear();
    }
    pub fn choose(&mut self, i: usize) {
        self.leave();
        self.selected = i;
        self.result = None;
    }
    pub fn cancel(&mut self) {
        self.epoch = self.epoch.wrapping_add(1);
        self.restoring = false;
    }
}
pub fn eligible(t: &Task) -> bool {
    !t.minimized && target(&t.path)
}
impl Bar {
    pub fn edit_set(&mut self, create: bool, cx: &mut Context<Self>) {
        let lib = &mut self.tools.sets;
        if lib.restoring || lib.demo {
            return;
        }
        let sets = &self.prefs.work_sets;
        if create && sets.len() >= LIMIT {
            return;
        }
        lib.leave();
        lib.result = None;
        lib.selected = if create { sets.len() } else { lib.selected };
        lib.editing = Some(
            sets.get(lib.selected)
                .map(|s| s.name.clone())
                .unwrap_or_default(),
        );
        cx.notify()
    }
    pub fn save_set(&mut self, capture: bool, cx: &mut Context<Self>) {
        let lib = &self.tools.sets;
        if lib.restoring || lib.demo {
            return;
        }
        let Some(name) = lib.editing.as_ref().map(|n| n.trim().to_owned()) else {
            return;
        };
        let index = lib.selected;
        if name.is_empty()
            || self
                .prefs
                .work_sets
                .iter()
                .enumerate()
                .any(|(i, s)| i != index && s.name.to_lowercase() == name.to_lowercase())
        {
            self.note(self.tr("Enter a unique name").to_string());
            cx.notify();
            return;
        }
        let seats = if capture {
            let tasks = self
                .state
                .tasks
                .iter()
                .filter(|t| eligible(t) && !lib.omit.contains(&(t.id, t.pid)))
                .cloned()
                .collect::<Vec<_>>();
            if tasks.is_empty() || tasks.len() > WINDOWS {
                self.note(self.tr("Select 1–24 visible windows").to_string());
                cx.notify();
                return;
            }
            let seats = desktop::capture(&tasks, &self.screens);
            if seats.len() != tasks.len() {
                self.note(self.tr("Windows changed. Try again.").into());
                cx.notify();
                return;
            }
            seats
        } else if let Some(old) = self.prefs.work_sets.get(index) {
            old.seats.clone()
        } else {
            return;
        };
        let mut next = self.prefs.clone();
        let set = Set { name, seats };
        if index < next.work_sets.len() {
            next.work_sets[index] = set
        } else if index == next.work_sets.len() && index < LIMIT {
            next.work_sets.push(set)
        } else {
            return;
        }
        self.store_sets(next, index, cx)
    }
    fn store_sets(
        &mut self,
        next: crate::settings::Settings,
        index: usize,
        cx: &mut Context<Self>,
    ) {
        if next.save().is_ok() {
            self.prefs = next;
            self.tools.sets.choose(index);
        } else {
            self.note(self.tr("Could not save preferences").into())
        }
        cx.notify()
    }
    pub fn remove_set(&mut self, cx: &mut Context<Self>) {
        let lib = &mut self.tools.sets;
        if lib.demo || lib.restoring || lib.selected >= self.prefs.work_sets.len() {
            return;
        }
        if !lib.removing {
            lib.removing = true;
            cx.notify();
            return;
        }
        let mut next = self.prefs.clone();
        next.work_sets.remove(lib.selected);
        let index = lib.selected.min(next.work_sets.len().saturating_sub(1));
        self.store_sets(next, index, cx)
    }
    pub fn set_key(&mut self, key: &gpui::Keystroke, cx: &mut Context<Self>) {
        let lib = &mut self.tools.sets;
        if let Some(name) = lib.editing.as_mut() {
            match key.key.as_str() {
                "escape" => {
                    lib.leave();
                    lib.selected = lib
                        .selected
                        .min(self.prefs.work_sets.len().saturating_sub(1));
                }
                "enter" => {
                    let new = lib.selected >= self.prefs.work_sets.len();
                    self.save_set(new, cx)
                }
                "backspace" => {
                    name.pop();
                }
                _ => {
                    let text = if key.key == "space" {
                        " "
                    } else {
                        key.key_char.as_deref().unwrap_or(&key.key)
                    };
                    if text.chars().count() == 1
                        && !text.chars().any(char::is_control)
                        && name.chars().count() < 36
                    {
                        name.push_str(text)
                    }
                }
            }
        } else if key.key == "escape" {
            if lib.removing {
                lib.removing = false
            } else if lib.restoring {
                lib.cancel()
            } else {
                self.toggle()
            }
        }
        cx.notify()
    }

    pub fn restore_set(&mut self, cx: &mut Context<Self>) {
        let lib = &mut self.tools.sets;
        if lib.restoring || lib.demo || lib.editing.is_some() {
            return;
        }
        let Some(set) = self.prefs.work_sets.get(lib.selected).cloned() else {
            return;
        };
        lib.removing = false;
        lib.result = None;
        lib.restoring = true;
        let epoch = lib.epoch;
        cx.notify();
        cx.spawn(async move |this, cx| {
            // Take a fresh inventory rather than trusting a potentially old dock snapshot.
            let mut monitor = desktop::Monitor::default();
            let mut waiting: Option<Vec<String>> = None;
            let mut deadline = Instant::now();
            loop {
                let (next, tasks) = cx
                    .background_executor()
                    .spawn(async move {
                        let tasks = monitor.read().tasks;
                        (monitor, tasks)
                    })
                    .await;
                monitor = next;
                if this
                    .read_with(cx, |bar, _| bar.tools.sets.epoch != epoch)
                    .unwrap_or(true)
                {
                    break;
                }
                if waiting.is_none() {
                    let request = set.clone();
                    let (snapshot, started) = cx
                        .background_executor()
                        .spawn(async move {
                            let launched = request.launch(&tasks, |path| {
                                (packaged::id(path).is_some() || Path::new(path).is_file())
                                    && packaged::launch(path)
                            });
                            (tasks, launched)
                        })
                        .await;
                    deadline = Instant::now() + Duration::from_secs(12);
                    waiting = Some(started);
                    if waiting.as_ref().is_some_and(Vec::is_empty) {
                        let _ = this
                            .update(cx, |bar, cx| bar.finish_set(epoch, &set, &snapshot, 0, cx));
                        break;
                    }
                } else if let Some(paths) = &waiting
                    && (Instant::now() >= deadline
                        || paths
                            .iter()
                            .all(|p| tasks.iter().any(|t| t.path.eq_ignore_ascii_case(p))))
                {
                    let _ = this.update(cx, |bar, cx| {
                        bar.finish_set(epoch, &set, &tasks, paths.len(), cx)
                    });
                    break;
                }
                cx.background_executor()
                    .timer(Duration::from_millis(450))
                    .await;
            }
        })
        .detach()
    }
    fn finish_set(
        &mut self,
        epoch: u64,
        set: &Set,
        tasks: &[Task],
        started: usize,
        cx: &mut Context<Self>,
    ) {
        let lib = &mut self.tools.sets;
        if epoch != lib.epoch {
            return;
        }
        let placed = desktop::restore_layout(&set.seats, tasks, &self.screens);
        lib.result = Some((placed, started, set.seats.len().saturating_sub(placed)));
        lib.restoring = false;
        cx.notify()
    }
}

#[cfg(any(test, feature = "visual-tests"))]
pub fn samples() -> Vec<Set> {
    [
        (
            "Design studio",
            vec!["Studio", "Atlas", "Gallery", "Studio"],
        ),
        ("Deep work", vec!["Terminal", "Studio"]),
        ("Weekly review", vec!["Atlas", "Calendar", "Notes"]),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, (name, apps))| Set {
        name: name.into(),
        seats: apps
            .into_iter()
            .enumerate()
            .map(|(j, app)| Seat {
                path: format!(r"C:\Apps\{app}.exe"),
                monitor: usize::from(j >= 2),
                display: None,
                live: None,
                rect: match j {
                    0 => [0., 0., 0.62, 1.],
                    1 => [0.62, 0., 1., 1.],
                    2 if i == 0 => [0., 0., 1., 0.55],
                    3 => [0., 0.55, 1., 1.],
                    _ => [0., 0., 1., 1.],
                },
                maximized: false,
            })
            .collect(),
    })
    .collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn target_validation_and_limits() {
        for bad in [
            "cmd.exe",
            r"C:\a.cmd",
            r"C:\app.exe --flag",
            r"C:\..\app.exe",
            r"\\server\share\a.exe",
            r"C:\ApplicationFrameHost.exe",
            "appx:a!b",
        ] {
            assert!(!target(bad))
        }
        assert!(target("appx:Family_abc!Mail"));
        let mut items = vec![samples()[0].clone(); 20];
        normalize(&mut items);
        assert_eq!(items.len(), LIMIT);
    }
    #[test]
    fn one_launch_per_missing_identity() {
        let set = samples().remove(0);
        let tasks = [Task {
            id: 42,
            pid: 44,
            title: "Private".into(),
            name: "Atlas".into(),
            path: r"c:\apps\ATLAS.exe".into(),
            icon: None,
            active: false,
            minimized: true,
            monitor: None,
        }];
        let mut calls = vec![];
        let started = set.launch(&tasks, |p| {
            calls.push(label(p).to_owned());
            label(p) != "Gallery"
        });
        assert_eq!(calls, ["Studio", "Gallery"]);
        assert_eq!(started.len(), 1);
        let json = serde_json::to_string(&set).unwrap();
        let copy: Set = serde_json::from_str(&json).unwrap();
        assert_eq!(copy.seats.len(), 4);
        assert_eq!(copy.monitors(), [0, 1]);
        assert_eq!(copy.missing(&tasks).len(), 2);
    }
}

#[test]
#[ignore = "Run on an isolated desktop with scripts/measure-isolated.py --mode work-sets"]
fn native_round_trip() {
    use windows::Win32::{
        Foundation::{HWND, RECT},
        UI::WindowsAndMessaging::*,
    };
    assert_eq!(std::env::var("RUSTBAR_PRIVATE_BENCH").as_deref(), Ok("1"));
    let path = std::env::current_dir()
        .unwrap()
        .join(r"target\release\examples\work_set_fixture.exe");
    let path = path.to_str().unwrap();
    let mut monitor = desktop::Monitor::default();
    let mut find = || {
        monitor
            .read()
            .tasks
            .into_iter()
            .find(|t| t.path.eq_ignore_ascii_case(path))
    };
    assert!(find().is_none());
    let mut set = samples().remove(0);
    set.seats.truncate(1);
    set.seats[0].path = path.into();
    assert_eq!(set.launch(&[], packaged::launch).len(), 1);
    let task = (0..100)
        .find_map(|_| {
            std::thread::sleep(Duration::from_millis(60));
            find()
        })
        .expect("fixture window");
    let hwnd = HWND(task.id as _);
    let tasks = [task];
    assert!(
        set.launch(&tasks, |_| panic!("duplicate launch"))
            .is_empty()
    );
    let screens = desktop::screens();
    set.seats = desktop::capture(&tasks, &screens);
    assert_eq!(set.seats.len(), 1);
    let json = serde_json::to_string(&set).unwrap();
    assert!(!json.contains("disposable workspace"));
    let loaded: Set = serde_json::from_str(&json).unwrap();
    let bounds = || unsafe {
        let mut rect = RECT::default();
        GetWindowRect(hwnd, &mut rect).unwrap();
        rect
    };
    let before = bounds();
    unsafe {
        SetWindowPos(
            hwnd,
            None,
            320,
            280,
            560,
            400,
            SWP_NOACTIVATE | SWP_NOZORDER,
        )
        .unwrap();
    }
    assert_ne!(before, bounds());
    assert_eq!(desktop::restore_layout(&loaded.seats, &tasks, &screens), 1);
    let restored = (0..100).any(|_| {
        std::thread::sleep(Duration::from_millis(20));
        bounds() == before
    });
    unsafe {
        PostMessageW(Some(hwnd), WM_CLOSE, Default::default(), Default::default()).unwrap();
    }
    assert!(restored);
    println!("Started one fixture, skipped duplicate and verified restored window bounds.");
}
