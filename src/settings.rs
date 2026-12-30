use serde::{Deserialize, Serialize};
use std::{fs, io, path::PathBuf};

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Settings {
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
    pub services: bool,
    pub accent: Option<u32>,
    pub density: usize,
    pub boards: Vec<crate::boards::Board>,
    pub tasks: Vec<String>,
    pub layout: Vec<crate::desktop::Seat>,
    pub spotlight: Option<String>,
    pub automatic_updates: bool,
    pub catalog_revision: u64,
    pub store_receipts: crate::publisher::Receipts,
    pub wasm_grants: crate::extensions::Grants,
    pub disabled_plugins: Vec<String>,
    pub priority_sources: std::collections::BTreeSet<String>,
    pub language: usize,
    pub screen: usize,
    pub material: usize,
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
    pub motion: bool,
    pub hover_peek: bool,
    pub island_popups: bool,
    pub pins: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            wallpaper: None,
            project: None,
            shelf: vec![],
            services: false,
            accent: None,
            density: 1,
            priority_sources: Default::default(),
            language: 0,
            boards: crate::boards::defaults(),
            tasks: vec![],
            layout: vec![],
            spotlight: None,
            automatic_updates: false,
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
            material: 0,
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
            motion: true,
            hover_peek: false,
            island_popups: false,
            pins: Vec::new(),
        }
    }
}
fn file() -> io::Result<PathBuf> {
    let home = std::env::var_os("LOCALAPPDATA").ok_or(io::ErrorKind::NotFound)?;
    Ok(PathBuf::from(home).join("RustBar").join("settings.json"))
}
impl Settings {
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
    pub fn load() -> Self {
        let mut s: Self = file()
            .ok()
            .and_then(|path| fs::read(path).ok())
            .and_then(|data| serde_json::from_slice(&data).ok())
            .unwrap_or_default();
        s.language %= 2;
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
        s.material %= 3;
        s.pins.retain(|p| {
            std::path::Path::new(p).is_absolute() && p.to_ascii_lowercase().ends_with(".exe")
        });
        s.pins.truncate(6);
        s
    }
    pub fn save(&self) -> io::Result<()> {
        let path = file()?;
        fs::create_dir_all(path.parent().unwrap())?;
        let temp = path.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&temp, serde_json::to_vec_pretty(self)?)?;
        fs::rename(temp, path)
    }
    pub fn appearance(&self) -> gpui::WindowBackgroundAppearance {
        use gpui::WindowBackgroundAppearance::*;
        match self.material {
            0 => MicaBackdrop,
            1 => Blurred,
            _ => Opaque,
        }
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
