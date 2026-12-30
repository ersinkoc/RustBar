//! A single ordered tray with two independent event routes.
use crate::surfaces::{Identity, Item};
use std::collections::{HashMap, HashSet};

#[derive(Debug, PartialEq, Eq)]
pub enum Mode {
    Automatic,
    Local,
    Direct,
}
impl Mode {
    pub fn resolve(standalone: bool, local: bool, args: impl IntoIterator<Item = String>) -> Self {
        let saved = if local {
            Self::Local
        } else if standalone {
            Self::Direct
        } else {
            Self::Automatic
        };
        args.into_iter()
            .fold(saved, |mode, arg| match arg.as_str() {
                "--standalone" => Self::Direct,
                "--local-tray" => Self::Local,
                "--auto" | "--bridge" | "--verify-tray" => Self::Automatic,
                _ => mode,
            })
    }
}
#[derive(Default)]
pub struct Catalog {
    pub explorer: Vec<Item>,
    pub snapshots: Vec<Item>,
    pub watch: Option<crate::overflow::Watch>,
    pub watch_after: Option<std::time::Instant>,
    pub probes: Vec<crate::overflow::LiveKey>,
    pub next_scan: Option<std::time::Instant>,
    pub generation: u64,
    pub scanning: bool,
    pub failed: bool,
}
impl Catalog {
    pub fn invalidate(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        self.explorer.clear();
        self.snapshots.clear();
        self.probes.clear();
        self.watch = None;
        self.watch_after = None;
        self.next_scan = None;
        self.scanning = false;
        self.failed = false;
    }
    pub fn metadata_changed(&mut self, now: std::time::Instant) -> bool {
        if self.scanning || self.watch_after.is_some_and(|t| t > now) {
            return false;
        }
        if self.watch.is_none() {
            self.watch = crate::overflow::Watch::open();
        }
        match self.watch.as_ref().and_then(|w| w.changed()) {
            Some(true) => {
                self.watch_after = Some(now + std::time::Duration::from_secs(2));
                self.next_scan = None;
                true
            }
            Some(false) => false,
            None => {
                self.watch = None;
                self.watch_after = Some(now + std::time::Duration::from_secs(30));
                false
            }
        }
    }
    pub fn finish(&mut self, generation: u64, items: Option<Vec<Item>>) -> bool {
        if generation != self.generation {
            return false;
        }
        self.scanning = false;
        self.failed = items.is_none();
        self.explorer = items.unwrap_or_default();
        true
    }
    pub fn merge(&self, mut direct: Vec<Item>, pins: &[String]) -> Vec<Item> {
        let mut seen: HashSet<Identity> = HashSet::new();
        // Runtime IDs, not user-facing labels, identify Explorer controls.
        // Prefer a direct client only for an exact, nonempty duplicate tooltip.
        let mut counts = HashMap::new();
        let unique = self
            .explorer
            .iter()
            .filter(|v| seen.insert(v.key.clone()))
            .collect::<Vec<_>>();
        for v in direct.iter().chain(unique.iter().copied()) {
            let entry = counts
                .entry(v.name.trim().to_lowercase())
                .or_insert((0usize, 0usize));
            if v.native { entry.0 += 1 } else { entry.1 += 1 }
        }
        direct.extend(
            unique
                .into_iter()
                .filter(|v| {
                    let name = v.name.trim().to_lowercase();
                    name.is_empty() || counts.get(&name) != Some(&(1, 1))
                })
                .cloned(),
        );
        for saved in &self.snapshots {
            let label = saved.name.to_lowercase();
            if let Some(live) = direct
                .iter_mut()
                .find(|i| i.label().to_lowercase() == label)
            {
                if live.overflow && live.crop.right == 0 && live.picture.is_none() {
                    live.picture = saved.picture.clone()
                }
            } else {
                direct.push(saved.clone())
            }
        }
        direct.sort_by_key(|v| {
            (
                pins.iter()
                    .position(|p| *p == v.label())
                    .unwrap_or(usize::MAX),
                v.snapshot.is_some(),
                v.native && v.name == "RustBar",
                v.wide,
                v.overflow,
            )
        });
        direct
    }
}

#[cfg(feature = "visual-tests")]
pub fn preview() -> Vec<Item> {
    [
        ("Studio", "\u{e790}"),
        ("Sync", "\u{e895}"),
        ("Headset", "\u{e7f6}"),
        ("Chat", "\u{e8bd}"),
        ("Capture", "\u{e722}"),
        ("Cloud", "\u{e753}"),
        ("Terminal", "\u{e756}"),
        ("Messages", "\u{e715}"),
        ("Network", "\u{e774}"),
        ("Focus", "\u{e916}"),
        ("Power", "\u{e945}"),
        ("Audio", "\u{e767}"),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, (name, code))| Item {
        native: i < 4,
        confirmed: i == 8 || i == 9,
        snapshot: (i >= 8).then(String::new),
        overflow: i >= 4,
        wide: false,
        name: name.into(),
        picture: None,
        key: Identity {
            source: 0,
            runtime: vec![i as i32],
        },
        crop: Default::default(),
        code,
    })
    .collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_package_defaults_to_automatic_and_respects_overrides() {
        assert_eq!(Mode::resolve(false, false, []), Mode::Automatic);
        assert_eq!(Mode::resolve(true, false, []), Mode::Direct);
        assert_eq!(
            Mode::resolve(true, true, ["--auto".into()]),
            Mode::Automatic
        );
        assert_eq!(
            Mode::resolve(false, false, ["--standalone".into(), "--local-tray".into()]),
            Mode::Local
        );
    }
    fn item(name: &str, id: i32, native: bool) -> Item {
        Item {
            confirmed: false,
            snapshot: None,
            key: Identity {
                source: 1,
                runtime: vec![id],
            },
            name: name.into(),
            native,
            picture: None,
            overflow: false,
            wide: false,
            crop: Default::default(),
            code: "",
        }
    }
    #[test]
    fn stable_actions_and_native_precedence() {
        let mut cat = Catalog::default();
        cat.finish(
            0,
            Some(vec![
                item("Mirror", 1, false),
                item("Work", 2, false),
                item("Work", 3, false),
                item("Work", 2, false),
            ]),
        );
        let list = cat.merge(vec![item("mirror", 4, true)], &["Work".into()]);
        assert_eq!(list.len(), 3);
        assert!(list[2].native);
        assert_ne!(list[0].key, list[1].key);
        assert_eq!(cat.merge(vec![], &[]).len(), 3);
        assert_eq!(cat.merge(vec![item("Work", 5, true)], &[]).len(), 4);
    }
    #[test]
    fn snapshots_yield_to_live_controls_and_survive_bridge_failure() {
        let mut cat = Catalog::default();
        let mut cached = item("Music", 7, false);
        cached.snapshot = Some("music.exe".into());
        cached.overflow = true;
        cached.key.source = 0;
        cat.snapshots.push(cached);
        cat.finish(0, Some(vec![item("Music", 1, false)]));
        let list = cat.merge(vec![], &[]);
        assert_eq!(list.len(), 1);
        assert!(list[0].snapshot.is_none());
        cat.finish(0, None);
        assert!(cat.merge(vec![], &[])[0].snapshot.is_some());
        assert_eq!(cat.merge(vec![item("Music", 2, true)], &[]).len(), 1);
        cat.invalidate();
        assert!(cat.merge(vec![], &[]).is_empty());
    }
    #[test]
    fn obsolete_results_do_not_restore_icons() {
        let mut cat = Catalog::default();
        cat.invalidate();
        cat.scanning = true;
        assert!(!cat.finish(0, Some(vec![item("old", 1, false)])));
        assert!(cat.scanning && cat.explorer.is_empty());
        assert!(cat.finish(1, None));
        assert!(cat.failed);
        assert!(cat.finish(1, Some(vec![item("new", 2, false)])));
        assert!(!cat.failed);
    }
    #[test]
    #[ignore = "Requires a running Explorer desktop"]
    fn real_explorer_merge() {
        let host = crate::native_tray::Host::start().unwrap();
        assert!(host.has_external());
        use windows::Win32::UI::WindowsAndMessaging::{
            CreateWindowExW, DestroyWindow, WS_EX_TOOLWINDOW, WS_POPUP,
        };
        use windows::core::w;
        let h = unsafe {
            CreateWindowExW(
                WS_EX_TOOLWINDOW,
                w!("STATIC"),
                w!("RustBar merge fixture"),
                WS_POPUP,
                0,
                0,
                0,
                0,
                None,
                None,
                None,
                None,
            )
        }
        .unwrap();
        let icon = unsafe {
            windows::Win32::UI::WindowsAndMessaging::LoadIconW(
                None,
                windows::Win32::UI::WindowsAndMessaging::IDI_INFORMATION,
            )
            .unwrap()
        };
        assert!(host.local(h, icon, 0x8100));
        let mut cat = Catalog::default();
        cat.finish(0, Some(crate::surfaces::tray(None).unwrap()));
        let list = cat.merge(host.items(), &[]);
        let n = list.iter().filter(|v| !v.native).count();
        eprintln!("Merged controls: native={}, Explorer={n}", list.len() - n);
        assert!(n > 0 && list.iter().any(|v| v.native));
        unsafe { DestroyWindow(h).unwrap() };
    }
}
