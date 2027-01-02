use serde::{Deserialize, Serialize};
use std::{fs, io, path::PathBuf};

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Settings {
    #[serde(skip)]
    pub recovery: Option<&'static str>,
    pub top: bool,
    pub aurora: bool,
    #[serde(default)]
    pub coast: bool,
    #[serde(default)]
    pub metro: bool,
    #[serde(default)]
    pub beacon: bool,
    #[serde(default)]
    pub orbit: bool,
    pub standalone: bool,
    pub local_icons: bool,
    pub favorites: Vec<String>,
    pub hidden_from_dock: Vec<String>,
    pub wallpaper: Option<PathBuf>,
    pub project: Option<PathBuf>,
    pub shelf: Vec<PathBuf>,
    pub calendar_file: Option<PathBuf>,
    pub dynamic_shelf: bool,
    pub services: bool,
    pub accent: Option<u32>,
    pub density: usize,
    pub design: Option<usize>,
    pub form: usize,
    pub before_form: Option<crate::themes::Style>,
    pub before_design: Option<crate::designs::Backup>,
    pub boards: Vec<crate::boards::Board>,
    pub tasks: Vec<String>,
    pub zones: Vec<String>,
    pub watch: crate::markets::Watch,
    pub reminders: crate::reminders::Schedule,
    pub planner: crate::planner::Planner,
    pub work_sets: Vec<crate::work_sets::Set>,
    pub layout: Vec<crate::desktop::Seat>,
    pub spotlight: Option<String>,
    pub automatic_updates: bool,
    pub app_updates: bool,
    pub catalog_revision: u64,
    pub store_receipts: crate::publisher::Receipts,
    pub wasm_grants: crate::extensions::Grants,
    pub disabled_plugins: Vec<String>,
    pub priority_sources: std::collections::BTreeSet<String>,
    pub language: usize,
    pub screen: usize,
    pub(crate) display_ids: std::collections::BTreeMap<usize, [u8; 32]>,
    pub(crate) preferred_slot: Option<usize>,
    #[serde(skip)]
    pub(crate) slots: Vec<usize>,
    pub material: usize,
    pub rim: usize,
    pub dispersion: bool,
    pub glass: crate::glass::Options,
    pub theme: usize,
    pub pack: Option<crate::themes::Theme>,
    pub previous_style: Option<crate::themes::Style>,
    pub theme_revision: u64,
    pub favorite_themes: std::collections::BTreeSet<String>,
    pub held_widgets: std::collections::BTreeSet<String>,
    pub archive_dates: std::collections::BTreeMap<String, String>,
    pub versions: std::collections::BTreeMap<String, Vec<String>>,
    pub widgets: [bool; 4],
    pub group_orders: std::collections::BTreeMap<usize, Vec<String>>,
    pub strip_edges: std::collections::BTreeMap<usize, bool>,
    pub all_displays: bool,
    pub hide_mode: usize,
    pub radial_player: bool,
    pub horizon_player: bool,
    pub smart: crate::smart::Policy,
    pub motion: bool,
    pub hover_peek: bool,
    pub island_popups: bool,
    pub pins: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            recovery: None,
            wallpaper: None,
            project: None,
            shelf: vec![],
            calendar_file: None,
            dynamic_shelf: false,
            services: false,
            accent: None,
            density: 1,
            design: None,
            form: 0,
            before_form: None,
            before_design: None,
            priority_sources: Default::default(),
            language: 0,
            boards: crate::boards::defaults(),
            tasks: vec![],
            zones: crate::world::defaults(),
            watch: Default::default(),
            reminders: Default::default(),
            planner: Default::default(),
            work_sets: vec![],
            layout: vec![],
            spotlight: None,
            automatic_updates: false,
            app_updates: false,
            catalog_revision: 0,
            store_receipts: Default::default(),
            wasm_grants: Default::default(),
            disabled_plugins: vec![],
            top: false,
            aurora: false,
            coast: false,
            metro: false,
            beacon: false,
            orbit: true,
            standalone: false,
            local_icons: false,
            favorites: vec![],
            hidden_from_dock: vec![],
            screen: 0,
            display_ids: Default::default(),
            preferred_slot: None,
            slots: vec![],
            material: 0,
            rim: 1,
            dispersion: false,
            glass: Default::default(),
            theme: 5,
            pack: None,
            previous_style: None,
            theme_revision: 0,
            favorite_themes: Default::default(),
            held_widgets: Default::default(),
            archive_dates: Default::default(),
            versions: Default::default(),
            widgets: [true; 4],
            group_orders: Default::default(),
            strip_edges: Default::default(),
            all_displays: false,
            hide_mode: 0,
            radial_player: false,
            horizon_player: false,
            smart: Default::default(),
            motion: true,
            hover_peek: false,
            island_popups: false,
            pins: Vec::new(),
        }
    }
}
fn read_optional(path: &std::path::Path) -> io::Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}
fn unique(path: &std::path::Path, kind: &str) -> PathBuf {
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    path.with_extension(format!("{kind}-{}-{t}", std::process::id()))
}
fn write_new(path: &std::path::Path, bytes: &[u8]) -> io::Result<()> {
    use std::io::Write;
    let mut f = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)?;
    f.write_all(bytes)?;
    f.sync_all()
}
fn preserve(path: &std::path::Path, bytes: &[u8]) -> io::Result<()> {
    write_new(&unique(path, "damaged"), bytes)
}
pub(crate) fn atomic_write(path: &std::path::Path, bytes: &[u8]) -> io::Result<()> {
    let tmp = unique(path, "writing");
    write_new(&tmp, bytes)?;
    fs::rename(tmp, path)
}
fn file() -> io::Result<PathBuf> {
    let home = std::env::var_os("LOCALAPPDATA").ok_or(io::ErrorKind::NotFound)?;
    Ok(PathBuf::from(home).join("RustBar").join("settings.json"))
}
impl Settings {
    pub fn slot(&self, index: usize) -> usize {
        self.slots.get(index).copied().unwrap_or(index)
    }
    pub fn select_display(&mut self, index: usize) {
        self.screen = index;
        self.preferred_slot = Some(self.slot(index))
    }
    pub fn bind_displays(&mut self, screens: &[crate::desktop::Screen]) -> bool {
        let ids: Vec<_> = screens.iter().map(|s| s.identity).collect();
        self.bind_ids(&ids)
    }
    fn bind_ids(&mut self, ids: &[Option<[u8; 32]>]) -> bool {
        self.slots.clear();
        let mut changed = false;
        for (index, id) in ids.iter().enumerate() {
            let Some(id) = id.filter(|v| ids.iter().filter(|x| **x == Some(*v)).count() == 1)
            else {
                self.slots.push(if self.display_ids.contains_key(&index) {
                    usize::MAX - index
                } else {
                    index
                });
                continue;
            };
            let slot = if let Some((&slot, _)) = self.display_ids.iter().find(|(_, v)| **v == id) {
                slot
            } else {
                let slot = if !self.display_ids.contains_key(&index) {
                    index
                } else {
                    (ids.len()..)
                        .find(|n| {
                            !self.display_ids.contains_key(n)
                                && !self.group_orders.contains_key(n)
                                && !self.strip_edges.contains_key(n)
                                && Some(*n) != self.preferred_slot
                        })
                        .unwrap()
                };
                self.display_ids.insert(slot, id);
                changed = true;
                slot
            };
            self.slots.push(slot)
        }
        let preferred = *self.preferred_slot.get_or_insert(self.screen);
        self.screen = self.slots.iter().position(|n| *n == preferred).unwrap_or(0);
        changed
    }
    pub fn set_dock_hidden(&mut self, label: &str, hidden: bool) {
        self.hidden_from_dock.retain(|v| v != label);
        if hidden {
            self.favorites.retain(|v| v != label);
            self.hidden_from_dock.push(label.to_owned());
        }
    }
    pub fn prioritize(&mut self, label: &str) -> bool {
        if label.trim().is_empty()
            || (self.favorites.len() >= 12 && !self.favorites.iter().any(|p| p == label))
        {
            return false;
        }
        self.set_dock_hidden(label, false);
        self.favorites.retain(|p| p != label);
        self.favorites.insert(0, label.to_owned());
        true
    }
    pub fn scene(&self) -> usize {
        if self.orbit {
            5
        } else if self.beacon {
            4
        } else if self.metro {
            3
        } else if self.coast {
            2
        } else {
            usize::from(self.aurora)
        }
    }
    pub fn choose_scene(&mut self, n: usize) {
        self.orbit = n == 5;
        self.beacon = n == 4;
        self.metro = n == 3;
        self.coast = n == 2;
        self.aurora = n == 1;
        self.pack = None;
        self.theme = n % 6;
        self.accent = None;
        self.wallpaper = None
    }
    fn load_from(path: &std::path::Path) -> io::Result<Self> {
        let current = read_optional(path)?;
        if let Some(bytes) = &current
            && let Ok(s) = serde_json::from_slice(bytes)
        {
            return Ok(s);
        }
        let backup = path.with_extension("good.json");
        let pending = path.with_extension("pending");
        let good = read_optional(&backup)?.and_then(|b| serde_json::from_slice::<Self>(&b).ok());
        let staged = read_optional(&pending)?;
        if current.is_none() && good.is_none() && staged.is_none() {
            return Ok(Self::default());
        }
        let mut s = good
            .or_else(|| staged.as_ref().and_then(|b| serde_json::from_slice(b).ok()))
            .unwrap_or_default();
        if current.is_none()
            && let Some(data) = &staged
        {
            preserve(path, data)?;
        }
        s.save_to(path)?;
        s.recovery = Some(if current.is_some() || staged.is_some() {
            "Settings recovered. A diagnostic copy was saved."
        } else {
            "Settings restored from backup."
        });
        Ok(s)
    }
    fn save_to(&self, path: &std::path::Path) -> io::Result<()> {
        fs::create_dir_all(path.parent().unwrap())?;
        let data = serde_json::to_vec_pretty(self)?;
        let backup = path.with_extension("good.json");
        if let Some(previous) = read_optional(path)? {
            if serde_json::from_slice::<Self>(&previous).is_ok() {
                atomic_write(&backup, &previous)?;
            } else {
                preserve(path, &previous)?;
            }
        } else if !backup.try_exists()? {
            atomic_write(&backup, &data)?
        }
        let pending = path.with_extension("pending");
        atomic_write(&pending, &data)?;
        fs::rename(pending, path)
    }
    pub fn first_launch() -> bool {
        file().is_ok_and(|p| {
            [
                &p,
                &p.with_extension("good.json"),
                &p.with_extension("pending"),
            ]
            .into_iter()
            .all(|v| matches!(v.try_exists(), Ok(false)))
        })
    }
    pub fn load() -> Self {
        let mut s = file()
            .and_then(|path| Self::load_from(&path))
            .unwrap_or_else(|_| Self {
                recovery: Some("Settings could not be read. The original file was left intact."),
                ..Default::default()
            });
        if let Some(dir) = crate::boards::folder() {
            if crate::publisher::recover(&dir, &mut s) {
                let _ = s.save();
            } else {
                crate::publisher::acknowledge(&dir, &s.store_receipts)
            }
        }
        s.form %= crate::forms::NAMES.len();
        s.design = s.design.filter(|i| *i < crate::designs::NAMES.len());
        s.language %= 2;
        s.smart.normalize();
        s.hide_mode %= 3;
        s.theme %= 6;
        s.pack = s.pack.filter(crate::themes::Theme::valid);
        if s.boards.is_empty() {
            s.boards = crate::boards::defaults()
        }
        s.boards.truncate(12);
        for b in &mut s.boards {
            b.normalize()
        }
        s.material %= 7;
        s.rim = s.rim.min(2);
        s.glass.normalize();
        s.pins.retain(|p| {
            crate::packaged::id(p).is_some()
                || (std::path::Path::new(p).is_absolute()
                    && p.to_ascii_lowercase().ends_with(".exe")
                    && !crate::packaged::hosted(p))
        });
        crate::world::normalize(&mut s.zones);
        s.watch.normalize();
        s.reminders.normalize();
        s.planner.normalize(crate::planner::clock().0);
        s.pins.truncate(6);
        crate::work_sets::normalize(&mut s.work_sets);
        s
    }
    pub fn save(&self) -> io::Result<()> {
        let path = file()?;
        self.save_to(&path)?;
        if let Some(dir) = crate::boards::folder() {
            crate::publisher::acknowledge(&dir, &self.store_receipts)
        }
        Ok(())
    }
    pub fn appearance(&self) -> gpui::WindowBackgroundAppearance {
        use gpui::WindowBackgroundAppearance::*;
        match self.material {
            0 => MicaBackdrop,
            1 | 3..=6 => Blurred,
            _ => Opaque,
        }
    }
}
#[test]
fn recover_settings_after_truncation_and_interrupted_writes() {
    let root = std::env::temp_dir().join(format!("rb-prefs-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let path = root.join("settings.json");
    let pending = path.with_extension("pending");
    let mut settings = Settings {
        language: 0,
        density: 2,
        tasks: vec!["saved".into()],
        ..Default::default()
    };
    settings.save_to(&path).unwrap();
    settings.tasks.push("newer".into());
    settings.save_to(&path).unwrap();
    fs::write(&pending, b"{").unwrap();
    assert_eq!(Settings::load_from(&path).unwrap().tasks.len(), 2);
    let broken = br#"{"language":0,"tasks":["cut"#;
    fs::write(&path, broken).unwrap();
    let recovered = Settings::load_from(&path).unwrap();
    assert_eq!(recovered.language, 0);
    assert_eq!(recovered.density, 2);
    assert_eq!(recovered.tasks, ["saved"]);
    assert!(recovered.recovery.is_some());
    assert!(Settings::load_from(&path).unwrap().recovery.is_none());
    assert!(
        root.read_dir().unwrap().flatten().any(|e| e
            .file_name()
            .to_string_lossy()
            .contains("damaged")
            && fs::read(e.path()).unwrap() == broken)
    );
    fs::remove_file(&path).unwrap();
    fs::remove_file(path.with_extension("good.json")).unwrap();
    fs::write(&pending, serde_json::to_vec(&settings).unwrap()).unwrap();
    assert_eq!(Settings::load_from(&path).unwrap().tasks.len(), 2);
    fs::remove_dir_all(&root).unwrap()
}
#[test]
fn legacy_display_slots_survive_reordering_and_disconnect() {
    let mut s: Settings = serde_json::from_str(
        r#"{"screen":1,"strip_edges":{"1":true},"group_orders":{"0":["File"]}}"#,
    )
    .unwrap();
    let (a, b, c) = (Some([1; 32]), Some([2; 32]), Some([3; 32]));
    assert!(s.bind_ids(&[a, b]));
    let mut s: Settings = serde_json::from_slice(&serde_json::to_vec(&s).unwrap()).unwrap();
    s.bind_ids(&[b, a]);
    assert_eq!(s.screen, 0);
    assert!(s.strip_edges[&s.slot(0)]);
    assert_eq!(s.group_orders[&s.slot(1)], ["File"]);
    s.bind_ids(&[c]);
    assert_eq!(s.screen, 0);
    assert!(!s.strip_edges.contains_key(&s.slot(0)));
    s.bind_ids(&[None, None]);
    assert_eq!(s.display_ids.len(), 3);
    s.bind_ids(&[a, c, b]);
    assert_eq!(s.screen, 2);
    s.select_display(1);
    s.bind_ids(&[c, b, a]);
    assert_eq!(s.screen, 0);
}
#[test]
fn glass_settings_round_trip_and_keep_legacy_defaults() {
    use gpui::WindowBackgroundAppearance::*;
    for (material, expected) in [
        MicaBackdrop,
        Blurred,
        Opaque,
        Blurred,
        Blurred,
        Blurred,
        Blurred,
    ]
    .into_iter()
    .enumerate()
    {
        let old: Settings = serde_json::from_str(&format!(r#"{{"material":{material}}}"#)).unwrap();
        assert_eq!(old.rim, 1);
        assert!(!old.dispersion);
        let value = Settings {
            rim: 2,
            dispersion: true,
            ..old
        };
        let saved: Settings = serde_json::from_slice(&serde_json::to_vec(&value).unwrap()).unwrap();
        assert_eq!(
            (saved.material, saved.rim, saved.dispersion),
            (material, 2, true)
        );
        assert!(saved.appearance() == expected);
    }
}
#[test]
fn older_settings_keep_defaults() {
    let s: Settings = serde_json::from_str(r#"{"top":true}"#).unwrap();
    assert!(s.top && s.motion && s.widgets[0]);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hidden_dock_labels_are_local_and_reversible() {
        let mut prefs = Settings::default();
        prefs.favorites.push("Sync".into());
        prefs.set_dock_hidden("Sync", true);
        prefs.set_dock_hidden("Sync", true);
        assert!(prefs.favorites.is_empty());
        assert_eq!(prefs.hidden_from_dock, ["Sync"]);
        let mut saved: Settings =
            serde_json::from_str(&serde_json::to_string(&prefs).unwrap()).unwrap();
        saved.set_dock_hidden("Sync", false);
        assert!(saved.hidden_from_dock.is_empty());
    }
    #[test]
    fn priority_moves_without_evicting_unrelated_pins() {
        let mut s = Settings::default();
        for n in 0..12 {
            assert!(s.prioritize(&format!("Tool {n}")))
        }
        let previous = s.favorites.clone();
        assert!(!s.prioritize("Extra"));
        assert_eq!(s.favorites, previous);
        assert!(s.prioritize("Tool 1"));
        assert_eq!(s.favorites[0], "Tool 1");
        assert_eq!(s.favorites.len(), 12);
        s.set_dock_hidden("Tool 1", true);
        assert!(s.prioritize("Tool 1"));
        assert!(s.hidden_from_dock.is_empty());
    }
    #[test]
    fn scene_defaults_keep_existing_preferences() {
        assert_eq!(Settings::default().scene(), 5);
        let mut old: Settings = serde_json::from_str(r#"{"coast":true,"theme":2}"#).unwrap();
        assert_eq!(old.scene(), 2);
        for n in [5, 3, 4, 0, 1, 2] {
            old.choose_scene(n);
            let restored: Settings =
                serde_json::from_str(&serde_json::to_string(&old).unwrap()).unwrap();
            assert_eq!(restored.scene(), n);
            assert_eq!(restored.theme, n);
        }
    }
}
