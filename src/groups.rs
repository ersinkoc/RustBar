//! Per-display application ordering. Never persist window titles or process IDs.
use crate::desktop::Task;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    Path(std::sync::Arc<str>),
    Process(u32),
    Window(isize),
}
impl Key {
    pub fn path(path: &str) -> Self {
        Self::Path(path.to_lowercase().into())
    }
    pub fn of(t: &Task) -> Self {
        if !t.path.is_empty() {
            Self::path(&t.path)
        } else if t.name.eq_ignore_ascii_case("ApplicationFrameHost") {
            Self::Window(t.id)
        } else if t.pid != 0 {
            Self::Process(t.pid)
        } else {
            Self::Window(t.id)
        }
    }
}

/// Keep launch spelling separate from the case-folded group identity.
/// Refresh is allocation-free while the pin order and spelling are unchanged.
#[derive(Default)]
pub struct Pins {
    pub paths: Vec<std::sync::Arc<str>>,
    pub keys: Vec<Key>,
}
impl Pins {
    pub fn sync(&mut self, paths: &[String]) {
        if paths.len() == self.paths.len()
            && paths
                .iter()
                .zip(&self.paths)
                .all(|(path, saved)| path.as_str() == saved.as_ref())
        {
            return;
        }
        self.paths.clear();
        self.keys.clear();
        for path in paths {
            self.paths.push(path.as_str().into());
            self.keys.push(Key::path(path));
        }
    }
}

#[derive(Default)]
pub struct Groups {
    count: usize,
    pub order: Vec<Key>,
    pub members: std::collections::HashMap<Key, Vec<usize>>,
    pub selected: Option<Key>,
    pub cursor: usize,
}
impl Groups {
    pub fn preview_count(&self, group: Option<&Key>) -> usize {
        group.map_or(self.count, |key| self.members.get(key).map_or(0, Vec::len))
    }
    // Preserve user ordering without building the full window list every frame.
    pub fn previews<'a>(&'a self, group: Option<&'a Key>) -> impl Iterator<Item = usize> + 'a {
        self.order
            .iter()
            .filter(move |key| group.is_none_or(|k| k == *key))
            .flat_map(|key| self.members[key].iter().copied())
    }
    pub fn refresh(&mut self, tasks: &[Task]) {
        let mut current = Vec::new();
        self.count = tasks.len();
        self.members.clear();
        for (index, t) in tasks.iter().enumerate() {
            let k = Key::of(t);
            let entries = self.members.entry(k.clone()).or_default();
            if entries.is_empty() {
                current.push(k)
            }
            entries.push(index);
        }
        self.order.retain(|key| current.contains(key));
        for key in current {
            if !self.order.contains(&key) {
                self.order.push(key);
            }
        }
        if self
            .selected
            .as_ref()
            .is_some_and(|k| !self.order.contains(k))
        {
            self.selected = None;
            self.cursor = 0;
        }
    }
    pub fn restore(&mut self, paths: &[String]) {
        self.order.sort_by_key(|k| match k {
            Key::Path(path) => paths
                .iter()
                .position(|v| v == path.as_ref())
                .unwrap_or(usize::MAX),
            _ => usize::MAX,
        });
    }
    pub fn remember(&self, previous: &[String]) -> Vec<String> {
        let mut paths: Vec<_> = self
            .order
            .iter()
            .filter_map(|k| {
                if let Key::Path(p) = k {
                    Some(p.to_string())
                } else {
                    None
                }
            })
            .collect();
        for path in previous {
            if !paths.contains(path) {
                paths.push(path.clone())
            }
        }
        paths.truncate(128);
        paths
    }
    pub fn move_to(&mut self, source: &Key, target: &Key) {
        if let (Some(a), Some(b)) = (
            self.order.iter().position(|v| v == source),
            self.order.iter().position(|v| v == target),
        ) && a != b
        {
            let item = self.order.remove(a);
            self.order.insert(b, item);
        }
    }
    pub fn step(&mut self, delta: isize, count: usize) {
        if count == 0 {
            self.cursor = 0;
            return;
        }
        self.cursor =
            (self.cursor.min(count - 1) as isize + delta).rem_euclid(count as isize) as usize;
    }
}

#[cfg(feature = "visual-tests")]
pub fn samples() -> Vec<Task> {
    [
        ("Studio", "City lights"),
        ("Atlas", "Coastal route"),
        ("Studio", "Orbital station"),
        ("Atlas", "North beacon"),
        ("Gallery", "Twilight"),
        ("Gallery", "Polar sky"),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, (app, title))| Task {
        id: -(i as isize + 1),
        pid: 0,
        path: app.into(),
        title: title.into(),
        name: app.into(),
        icon: None,
        active: i == 0,
        minimized: false,
        monitor: None,
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn task(id: isize, pid: u32, path: &str) -> Task {
        Task {
            id,
            pid,
            path: path.into(),
            title: String::new(),
            name: String::new(),
            icon: None,
            active: false,
            minimized: false,
            monitor: None,
        }
    }
    #[test]
    fn groups_across_processes_without_merging_unrelated_apps() {
        let mut g = Groups::default();
        let tasks = [
            task(1, 1, "C:/A/One.exe"),
            task(2, 2, "c:/a/one.exe"),
            task(3, 3, "C:/B/One.exe"),
            task(4, 4, ""),
            task(5, 5, ""),
        ];
        g.refresh(&tasks);
        assert_eq!(g.order.len(), 4);
        assert_eq!(g.members[&Key::of(&tasks[0])], [0, 1]);
        let source = Key::of(&tasks[4]);
        g.move_to(&source, &Key::of(&tasks[0]));
        g.refresh(&tasks);
        assert_eq!(g.order[0], source);
        g.selected = Some(source.clone());
        g.refresh(&tasks[..4]);
        assert!(g.selected.is_none());
        let before = g.order.clone();
        g.move_to(&source, &Key::of(&tasks[2]));
        assert_eq!(g.order, before);
    }
    #[test]
    fn preview_pages_track_reordering_filter_and_close() {
        let mut g = Groups::default();
        let tasks = [
            task(1, 1, "A"),
            task(2, 2, "B"),
            task(3, 3, "A"),
            task(4, 4, "C"),
        ];
        g.refresh(&tasks);
        let a = Key::of(&tasks[0]);
        g.restore(&["b".into(), "a".into()]);
        assert_eq!(g.preview_count(None), 4);
        assert_eq!(g.previews(None).take(3).collect::<Vec<_>>(), [1, 0, 2]);
        assert_eq!(g.previews(None).nth(3), Some(3));
        assert_eq!(g.preview_count(Some(&a)), 2);
        assert_eq!(g.previews(Some(&a)).collect::<Vec<_>>(), [0, 2]);
        g.refresh(&tasks[3..]);
        assert_eq!(g.preview_count(Some(&a)), 0);
        assert_eq!(g.preview_count(None), 1);
    }
    #[test]
    fn pin_cache_preserves_launch_paths_and_reuses_stable_keys() {
        let mut pins = Pins::default();
        let mut paths = vec!["C:/Tools/Alpha.exe".to_string(), "B".to_string()];
        pins.sync(&paths);
        let first = pins.paths[0].clone();
        pins.sync(&paths);
        assert!(std::sync::Arc::ptr_eq(&first, &pins.paths[0]));
        paths.swap(0, 1);
        pins.sync(&paths);
        assert_eq!(pins.keys[1], Key::path("c:/tools/alpha.exe"));
        assert_eq!(pins.paths[1].as_ref(), paths[1]);
        paths[1].make_ascii_uppercase();
        pins.sync(&paths);
        assert_eq!(pins.paths[1].as_ref(), paths[1]);
        pins.sync(&[]);
        assert!(pins.keys.is_empty() && pins.paths.is_empty());
    }
    #[test]
    fn saved_order_omits_transient_handles() {
        let mut g = Groups::default();
        g.refresh(&[task(1, 1, "A"), task(2, 2, "B"), task(3, 3, "")]);
        g.restore(&["b".into(), "a".into()]);
        assert_eq!(g.remember(&["c".into()]), ["b", "a", "c"]);
    }
    #[test]
    fn independent_packaged_apps_share_a_host() {
        let mut g = Groups::default();
        let mut tasks = [
            task(1, 42, "appx:Suite_abc!Mail"),
            task(2, 42, "appx:Suite_abc!Calendar"),
            task(3, 42, "appx:Suite_abc!Mail"),
            task(4, 42, ""),
            task(5, 42, ""),
        ];
        for t in &mut tasks {
            t.name = "ApplicationFrameHost".into();
        }
        g.refresh(&tasks);
        assert_eq!(g.order.len(), 4);
        assert_eq!(g.members[&Key::of(&tasks[0])], [0, 2]);
        assert_eq!(g.members[&Key::of(&tasks[1])], [1]);
        assert_eq!(g.remember(&[]).len(), 2);
    }
    #[test]
    fn cursor_wraps_after_windows_close() {
        let mut g = Groups::default();
        g.step(-1, 7);
        assert_eq!(g.cursor, 6);
        g.step(1, 2);
        assert_eq!(g.cursor, 0);
        g.step(-3, 0);
        assert_eq!(g.cursor, 0);
    }
}
