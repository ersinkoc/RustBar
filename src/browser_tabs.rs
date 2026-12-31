use crate::{desktop, integrations::Apartment, surfaces};
use windows::Win32::{Foundation::HWND, UI::Accessibility::*};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Host {
    pub id: isize,
    pub pid: u32,
    pub name: &'static str,
}

fn browser(path: &str) -> Option<&'static str> {
    match std::path::Path::new(path)
        .file_name()?
        .to_str()?
        .to_ascii_lowercase()
        .as_str()
    {
        "chrome.exe" => Some("Chrome"),
        "msedge.exe" => Some("Edge"),
        "firefox.exe" => Some("Firefox"),
        _ => None,
    }
}

impl Host {
    pub fn from_task(t: &desktop::Task) -> Option<Self> {
        Some(Self {
            id: t.id,
            pid: t.pid,
            name: browser(&t.path)?,
        })
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Tab {
    pub host: Host,
    pub title: String,
    key: surfaces::Identity,
}

#[derive(Default)]
pub struct Search {
    pub generation: u64,
    pub loading: bool,
    pub rows: Vec<Tab>,
    started: bool,
}

impl Search {
    pub fn clear(&mut self) {
        *self = Self {
            generation: self.generation.wrapping_add(1),
            ..Self::default()
        };
    }
    pub fn start(&mut self) -> Option<u64> {
        if self.started {
            return None;
        }
        self.started = true;
        self.loading = true;
        Some(self.generation)
    }
    pub fn finish(&mut self, generation: u64, rows: Vec<Tab>) {
        if self.generation == generation && self.loading {
            self.rows = rows;
            self.loading = false;
        }
    }
    pub fn matches(&self, query: &str) -> impl Iterator<Item = usize> + '_ {
        let q = query.trim().to_lowercase();
        self.rows.iter().enumerate().filter_map(move |(i, t)| {
            (t.title.to_lowercase().contains(&q) || t.host.name.to_lowercase().contains(&q))
                .then_some(i)
        })
    }
}

// Traverse browser chrome only. A web page can expose its own ARIA tabs.
fn visit(
    api: &IUIAutomation,
    host: Host,
    mut found: impl FnMut(Tab, IUIAutomationSelectionItemPattern) -> bool,
) -> Option<()> {
    let hwnd = HWND(host.id as _);
    if host.pid == 0 || desktop::owner(hwnd) != host.pid {
        return None;
    }
    unsafe {
        let root = api.ElementFromHandle(hwnd).ok()?;
        let condition = api.CreateTrueCondition().ok()?;
        let mut queue = std::collections::VecDeque::from([root]);
        let mut budget = 1600;
        while let Some(parent) = queue.pop_front() {
            let Ok(children) = parent.FindAll(TreeScope_Children, &condition) else {
                continue;
            };
            for i in 0..children.Length().ok()? {
                if budget == 0 {
                    return None;
                }
                budget -= 1;
                let Ok(e) = children.GetElement(i) else {
                    continue;
                };
                let Ok(kind) = e.CurrentControlType() else {
                    continue;
                };
                if kind == UIA_DocumentControlTypeId {
                    continue;
                }
                if kind != UIA_TabItemControlTypeId {
                    if kind != UIA_ButtonControlTypeId
                        && kind != UIA_TextControlTypeId
                        && kind != UIA_EditControlTypeId
                    {
                        queue.push_back(e);
                    }
                    continue;
                }
                let Some(key) = surfaces::id(&e, hwnd) else {
                    continue;
                };
                let Ok(pattern) = e.GetCurrentPatternAs::<IUIAutomationSelectionItemPattern>(
                    UIA_SelectionItemPatternId,
                ) else {
                    continue;
                };
                let title = surfaces::text(e.CurrentName())
                    .chars()
                    .take(512)
                    .collect::<String>();
                if !title.is_empty() && found(Tab { host, title, key }, pattern) {
                    return Some(());
                }
            }
        }
    }
    None
}

pub fn scan(hosts: Vec<Host>) -> Vec<Tab> {
    let mut rows = Vec::new();
    let Ok(_apt) = Apartment::enter() else {
        return rows;
    };
    let Ok(api) = surfaces::automation() else {
        return rows;
    };
    for host in hosts {
        visit(&api, host, |tab, _| {
            rows.push(tab);
            false
        });
    }
    rows
}

pub fn activate(target: &Tab) -> bool {
    let Ok(_apt) = Apartment::enter() else {
        return false;
    };
    let Ok(api) = surfaces::automation() else {
        return false;
    };
    visit(&api, target.host, |tab, pattern| {
        tab == *target
            && desktop::owner(HWND(tab.host.id as _)) == tab.host.pid
            && unsafe { pattern.Select().is_ok() }
    })
    .is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Requires an isolated browser with two local RustBar fixture pages"]
    fn fixture_switch() {
        let pid: u32 = std::env::var("RUSTBAR_TAB_FIXTURE_PID")
            .unwrap()
            .parse()
            .unwrap();
        let mut monitor = desktop::Monitor::default();
        let snapshot = monitor.read();
        let task = snapshot
            .tasks
            .iter()
            .find(|t| t.pid == pid && t.title.starts_with("RustBarTabFixture"))
            .expect("isolated fixture window");
        let host = Host::from_task(task).unwrap();
        let rows = scan(vec![host]);
        let other = if task.title.starts_with("RustBarTabFixtureA") {
            "RustBarTabFixtureB"
        } else {
            "RustBarTabFixtureA"
        };
        let target = rows
            .iter()
            .find(|row| row.title.contains(other))
            .expect("second fixture tab");
        assert!(activate(target));
        for _ in 0..30 {
            std::thread::sleep(std::time::Duration::from_millis(100));
            if monitor
                .read()
                .tasks
                .iter()
                .any(|t| t.id == host.id && t.pid == pid && t.title.starts_with(other))
            {
                return;
            }
        }
        panic!("fixture did not switch");
    }
    #[test]
    fn supported_processes() {
        assert_eq!(browser(r"C:\Apps\Chrome.EXE"), Some("Chrome"));
        assert_eq!(browser("msedge.exe"), Some("Edge"));
        assert_eq!(browser("firefox.exe"), Some("Firefox"));
        assert_eq!(browser("msedgewebview2.exe"), None);
    }
    #[test]
    fn scoped_results_and_identity() {
        let tab = Tab {
            host: Host {
                id: 1,
                pid: 2,
                name: "Edge",
            },
            title: "RustBar".into(),
            key: surfaces::Identity {
                source: 1,
                runtime: vec![3],
            },
        };
        let mut other = tab.clone();
        other.key.runtime[0] = 4;
        assert_ne!(tab, other);
        let mut state = Search::default();
        let old = state.start().unwrap();
        assert!(state.start().is_none());
        state.clear();
        let new = state.start().unwrap();
        state.finish(old, vec![tab.clone()]);
        assert!(state.loading && state.rows.is_empty());
        state.finish(new, vec![tab, other]);
        assert_eq!(state.matches(" RUST ").collect::<Vec<_>>(), [0, 1]);
        assert_eq!(state.matches("edge").count(), 2);
        assert_eq!(state.matches("missing").count(), 0);
        state.clear();
        assert!(state.rows.is_empty());
    }
}
