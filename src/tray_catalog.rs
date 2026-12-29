//! A single ordered tray with two independent event routes.
use crate::surfaces::{Identity, Item};
use std::collections::{HashMap, HashSet};

#[derive(Default)]
pub struct Catalog {
    pub explorer: Vec<Item>,
    pub generation: u64,
    pub scanning: bool,
    pub failed: bool,
}
impl Catalog {
    pub fn invalidate(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        self.explorer.clear();
        self.scanning = false;
        self.failed = false;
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
        direct.sort_by_key(|v| {
            (
                pins.iter()
                    .position(|p| *p == v.label())
                    .unwrap_or(usize::MAX),
                v.native && v.name == "RustBar",
                v.wide,
                v.overflow,
            )
        });
        direct
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn item(name: &str, id: i32, native: bool) -> Item {
        Item {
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
        assert!(!host.standard);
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
