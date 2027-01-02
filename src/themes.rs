//! Signed data-only scene presets. No remote image paths or executable content.
use crate::{Bar, publisher, settings::Settings};
use gpui::{Context, RenderImage, Window};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, path::PathBuf, sync::Arc};
const BAD: &str = "Publisher verification failed";
pub const BUNDLED: &[u8] = include_bytes!("../examples/themes.json");

#[derive(Deserialize, Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Theme {
    pub id: String,
    pub title: String,
    pub colors: [u32; 3],
    pub scene: usize,
    pub density: usize,
    pub material: usize,
}
impl Theme {
    pub fn valid(&self) -> bool {
        crate::plugins::valid_id(&self.id)
            && !self.title.trim().is_empty()
            && self.title.len() <= 54
            && !self.title.chars().any(char::is_control)
            && self.scene < 6
            && self.density < 3
            && self.material < 3
            && self.colors.iter().all(|c| *c <= 0xffffff)
    }
}
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Catalog {
    pub revision: u64,
    publisher: String,
    kind: String,
    pub themes: Vec<Theme>,
}
pub fn parse(bytes: &[u8], floor: u64) -> Result<Catalog, &'static str> {
    let data: Catalog = serde_json::from_str(&publisher::authenticated(bytes)?).map_err(|_| BAD)?;
    let mut ids = BTreeSet::new();
    if data.publisher != publisher::OFFICIAL
        || data.kind != "themes"
        || data.revision < floor.max(1)
        || data.themes.is_empty()
        || data.themes.len() > 48
        || !data
            .themes
            .iter()
            .all(|t| t.valid() && ids.insert(t.id.clone()))
    {
        return Err(BAD);
    }
    Ok(data)
}
fn fetch(floor: u64) -> Result<Catalog, &'static str> {
    let raw = crate::store::get(&format!(
        "https://raw.githubusercontent.com/{}/main/examples/themes.json",
        publisher::OFFICIAL
    ))?;
    parse(&raw, floor)
}
#[derive(Default)]
pub struct Library {
    pub catalog: Option<Catalog>,
    pub art: Vec<Arc<RenderImage>>,
    pub loading: bool,
    pub selected: usize,
    pub favorites_only: bool,
    pub syncing: bool,
    pub status: Option<&'static str>,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Style {
    #[serde(default)]
    form: usize,
    scene: usize,
    palette: usize,
    material: usize,
    density: usize,
    accent: Option<u32>,
    wallpaper: Option<PathBuf>,
    pack: Option<Theme>,
}
impl Style {
    pub(crate) fn capture(p: &Settings) -> Self {
        Self {
            form: p.form,
            scene: p.scene(),
            palette: p.theme,
            material: p.material,
            density: p.density,
            accent: p.accent,
            wallpaper: p.wallpaper.clone(),
            pack: p.pack.clone(),
        }
    }
    pub(crate) fn restore(self, p: &mut Settings) {
        p.form = self.form % crate::forms::NAMES.len();
        p.choose_scene(self.scene % 6);
        p.theme = self.palette % 6;
        p.material = self.material % 7;
        p.density = self.density % 3;
        p.accent = self.accent;
        p.wallpaper = self.wallpaper;
        p.pack = self.pack.filter(Theme::valid)
    }
}
fn apply(p: &mut Settings, t: &Theme) {
    p.previous_style = Some(Style::capture(p));
    p.choose_scene(t.scene);
    p.accent = Some(t.colors[0]);
    p.material = t.material;
    p.density = t.density;
    p.pack = Some(t.clone());
}
impl Bar {
    pub fn load_themes(&mut self, cx: &mut Context<Self>) {
        let library = &mut self.workspace.themes;
        if library.loading || library.catalog.is_some() {
            return;
        }
        library.loading = true;
        cx.spawn(async move |this, cx| {
            let (catalog, art) = cx
                .background_executor()
                .spawn(async {
                    let catalog = parse(BUNDLED, 1);
                    let art = [
                        include_bytes!("../assets/twilight.png").as_slice(),
                        include_bytes!("../assets/aurora.png"),
                        include_bytes!("../assets/coast.png"),
                        include_bytes!("../assets/metro.png"),
                        include_bytes!("../assets/beacon.png"),
                        include_bytes!("../assets/orbit.png"),
                    ]
                    .into_iter()
                    .map(|bytes| {
                        let mut pixels = image::load_from_memory(bytes)
                            .expect("bundled scene")
                            .thumbnail(1260, 480)
                            .into_rgba8();
                        for p in pixels.pixels_mut() {
                            p.0.swap(0, 2)
                        }
                        Arc::new(RenderImage::new([image::Frame::new(pixels)]))
                    })
                    .collect();
                    (catalog, art)
                })
                .await;
            let _ = this.update(cx, |bar, cx| {
                let library = &mut bar.workspace.themes;
                library.loading = false;
                library.art = art;
                match catalog {
                    Ok(c) => {
                        library.selected = bar
                            .prefs
                            .pack
                            .as_ref()
                            .and_then(|p| c.themes.iter().position(|v| v.id == p.id))
                            .unwrap_or_default();
                        library.catalog = Some(c)
                    }
                    Err(e) => library.status = Some(e),
                }
                cx.notify()
            });
        })
        .detach()
    }
    pub fn sync_themes(&mut self, cx: &mut Context<Self>) {
        let library = &mut self.workspace.themes;
        if library.syncing || library.loading {
            return;
        }
        let floor = self
            .prefs
            .theme_revision
            .max(library.catalog.as_ref().map_or(0, |c| c.revision));
        library.syncing = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { fetch(floor) })
                .await;
            let _ = this.update(cx, |bar, cx| {
                let library = &mut bar.workspace.themes;
                library.syncing = false;
                match result {
                    Ok(c) => {
                        bar.prefs.theme_revision = c.revision;
                        library.catalog = Some(c);
                        library.status = Some("Catalog verified");
                        library.selected = 0;
                        bar.save()
                    }
                    Err(e) => library.status = Some(e),
                }
                cx.notify()
            });
        })
        .detach()
    }
    pub fn apply_style(&mut self, t: Option<&Theme>, _w: &mut Window, cx: &mut Context<Self>) {
        if let Some(t) = t {
            if !self
                .workspace
                .themes
                .catalog
                .as_ref()
                .is_some_and(|c| c.themes.contains(t))
            {
                return;
            }
            apply(&mut self.prefs, t)
        } else if let Some(previous) = self.prefs.previous_style.take() {
            previous.restore(&mut self.prefs)
        } else {
            return;
        }
        self.workspace.themes.status = Some(if t.is_some() {
            "Theme applied"
        } else {
            "Previous appearance restored"
        });
        self.save();
        self.refresh_hero(cx)
    }
    pub(crate) fn refresh_hero(&mut self, cx: &mut Context<Self>) {
        let wallpaper = self.prefs.wallpaper.clone();
        let scene = self.prefs.scene();
        cx.spawn(async move |this, cx| {
            let path = wallpaper.clone();
            let picture = cx
                .background_executor()
                .spawn(async move { crate::workbench::landscape(path.as_deref(), scene) })
                .await;
            let _ = this.update(cx, |bar, cx| {
                if bar.prefs.wallpaper == wallpaper && bar.prefs.scene() == scene {
                    if let Some(old) = bar.tools.hero.take() {
                        cx.drop_image(old, None)
                    }
                    bar.tools.hero = picture;
                    cx.notify()
                }
            });
        })
        .detach();
        cx.notify()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn signature_bounds_and_style_restore() {
        let c = parse(BUNDLED, 0).unwrap();
        assert_eq!(c.themes.len(), 8);
        assert!(parse(BUNDLED, c.revision + 1).is_err());
        assert!(parse(include_bytes!("../examples/catalog.json"), 0).is_err());
        let altered = String::from_utf8_lossy(BUNDLED).replace("Tidal", "Other");
        assert!(parse(altered.as_bytes(), 0).is_err());
        let mut settings = Settings {
            wallpaper: Some("scene.png".into()),
            accent: Some(0x123456),
            ..Default::default()
        };
        apply(&mut settings, &c.themes[0]);
        assert!(settings.wallpaper.is_none());
        let mut settings: Settings =
            serde_json::from_str(&serde_json::to_string(&settings).unwrap()).unwrap();
        settings
            .previous_style
            .take()
            .unwrap()
            .restore(&mut settings);
        assert_eq!(settings.wallpaper, Some("scene.png".into()));
        assert_eq!(settings.accent, Some(0x123456));
        assert!(settings.pack.is_none())
    }
    #[test]
    #[ignore = "Contacts the official public catalog"]
    fn online_themes() {
        let index = fetch(1).unwrap();
        eprintln!(
            "Verified {} themes at revision {}",
            index.themes.len(),
            index.revision
        );
    }
}
