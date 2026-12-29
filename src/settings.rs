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
    pub language: usize,
    pub screen: usize,
    pub material: usize,
    pub theme: usize,
    pub widgets: [bool; 4],
    pub motion: bool,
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
            language: 0,
            boards: crate::boards::defaults(),
            tasks: vec![],
            layout: vec![],
            spotlight: None,
            top: false,
            aurora: false,
            coast: false,
            metro: false,
            beacon: false,
            orbit: true,
            standalone: false,
            local_icons: false,
            favorites: vec![],
            screen: 0,
            material: 0,
            theme: 5,
            widgets: [true; 4],
            motion: true,
            pins: Vec::new(),
        }
    }
}
fn file() -> io::Result<PathBuf> {
    let home = std::env::var_os("LOCALAPPDATA").ok_or(io::ErrorKind::NotFound)?;
    Ok(PathBuf::from(home).join("RustBar").join("settings.json"))
}
impl Settings {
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
        s.theme %= 6;
        if s.boards.is_empty() {
            s.boards = crate::boards::defaults()
        }
        s.boards.truncate(12);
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
