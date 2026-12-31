//! Shared logical dock geometry. All coordinates include the 1 px root border.
use crate::{
    Bar,
    desktop::{GAP, LEFT, RIGHT},
    settings::Settings,
    themes::Style,
};
use gpui::Context;
use std::cell::Cell;

pub const NAMES: [&str; 5] = ["Capsules", "Blocks", "Ribbon", "Duet", "Stage"];
pub const SCENES: [&str; 6] = ["Twilight", "Aurora", "Coast", "Metro", "Beacon", "Orbit"];
pub const PALETTE: [(u32, u32, u32); 6] = [
    (0xc4b3ff, 0x68ebcd, 0x39305e),
    (0x76ebdd, 0xa7ceff, 0x123e4b),
    (0xffbd92, 0xff8caf, 0x54283e),
    (0x9bdcff, 0xff9f90, 0x243b62),
    (0xffbc79, 0x68e4d7, 0x523526),
    (0xffb594, 0xd3b3ff, 0x563044),
];
thread_local! {pub static CURRENT:Cell<usize>=const{Cell::new(0)}}
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub left: f32,
    pub right: f32,
    pub height: f32,
    pub radius: f32,
}
impl Piece {
    pub fn top(self) -> f32 {
        (68. - self.height) / 2.
    }
}
/// The middle surface reserves room for icon lift. Its silhouette stays still
/// during magnification so hovering never moves a pointer boundary.
pub fn pieces(form: usize, width: f32) -> impl Iterator<Item = Piece> {
    let right = width - RIGHT;
    let part = |left, right, height, radius| {
        Some(Piece {
            left,
            right,
            height,
            radius,
        })
    };
    match form {
        1 => [
            part(1., LEFT, 56., 7.),
            part(LEFT + GAP, right - GAP, 60., 7.),
            part(right, width - 1., 56., 7.),
        ],
        2 => [part(1., width - 1., 60., 20.), None, None],
        3 => [
            part(1., right - GAP, 60., 30.),
            part(right, width - 1., 50., 25.),
            None,
        ],
        4 => [
            part(1., LEFT, 46., 12.),
            part(LEFT + GAP, right - GAP, 66., 21.),
            part(right, width - 1., 46., 12.),
        ],
        _ => [
            part(1., LEFT, 50., 25.),
            part(LEFT + GAP, right - GAP, 60., 30.),
            part(right, width - 1., 50., 25.),
        ],
    }
    .into_iter()
    .flatten()
}

#[derive(Clone, Copy, Default)]
pub struct Draft {
    pub form: usize,
    pub theme: Option<usize>,
    pub scene: Option<usize>,
}
impl Draft {
    fn apply(self, p: &mut Settings) {
        p.before_form = Some(Style::capture(p));
        p.form = self.form;
        if let Some(i) = self.scene {
            let old = (p.theme, p.accent, p.pack.clone());
            p.choose_scene(i);
            (p.theme, p.accent, p.pack) = old;
        }
        if let Some(i) = self.theme {
            p.theme = i;
            p.accent = None;
            p.pack = None
        }
    }
}
impl Bar {
    pub fn clear_form_art(&mut self) {
        self.tools.form_epoch = self.tools.form_epoch.wrapping_add(1);
        self.tools.form_loading = false;
        self.tools.form_art = None;
    }
    pub fn preview_wallpaper(&mut self, path: std::path::PathBuf, cx: &mut Context<Self>) {
        use std::io::Read;
        self.tools.form_epoch = self.tools.form_epoch.wrapping_add(1);
        let epoch = self.tools.form_epoch;
        self.tools.form_loading = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let source = path.clone();
            let picture = cx
                .background_executor()
                .spawn(async move {
                    let file = std::fs::File::open(source).ok()?;
                    if !file.metadata().ok()?.is_file() {
                        return None;
                    }
                    let mut bytes = Vec::new();
                    file.take(12 * 1024 * 1024 + 1)
                        .read_to_end(&mut bytes)
                        .ok()?;
                    if !matches!(
                        image::guess_format(&bytes),
                        Ok(image::ImageFormat::Png | image::ImageFormat::Jpeg)
                    ) {
                        return None;
                    }
                    crate::workbench::picture(&bytes)
                })
                .await;
            let _ = this.update(cx, |bar, cx| {
                if bar.tools.form_epoch != epoch {
                    return;
                }
                bar.tools.form_loading = false;
                if let Some(pic) = picture
                    && let Some(d) = &mut bar.tools.form
                {
                    d.scene = None;
                    bar.tools.form_art = Some((path, pic));
                } else {
                    bar.note(bar.tr("Choose a PNG or JPEG").into())
                }
                cx.notify()
            });
        })
        .detach()
    }
    pub fn open_forms(&mut self, cx: &mut Context<Self>) {
        self.clear_form_art();
        self.tools.design_choice = None;
        self.tools.form = Some(Draft {
            form: self.prefs.form,
            ..Default::default()
        });
        self.load_themes(cx);
        cx.notify()
    }
    pub fn save_form(&mut self, undo: bool, cx: &mut Context<Self>) {
        let mut next = self.prefs.clone();
        if undo {
            let Some(before) = next.before_form.take() else {
                return;
            };
            before.restore(&mut next);
        } else if let Some(draft) = self.tools.form {
            if self.tools.form_loading {
                return;
            }
            if draft.form == next.form
                && draft.theme.is_none()
                && draft.scene.is_none()
                && self.tools.form_art.is_none()
            {
                return;
            }
            draft.apply(&mut next);
            if let Some((path, _)) = &self.tools.form_art {
                next.wallpaper = Some(path.clone())
            }
        } else {
            return;
        }
        if next.save().is_err() {
            self.note(self.tr("Could not save preferences").into());
            cx.notify();
            return;
        }
        self.clear_form_art();
        self.prefs = next;
        self.tools.form = Some(Draft {
            form: self.prefs.form,
            ..Default::default()
        });
        self.place();
        self.refresh_hero(cx);
        cx.notify()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounds_are_disjoint_at_all_scales() {
        for (i, count) in [3, 3, 1, 2, 3].into_iter().enumerate() {
            for w in [850., 971., 1080.] {
                let v: Vec<_> = pieces(i, w).collect();
                assert_eq!(v.len(), count);
                assert!(v.windows(2).all(|p| p[0].right < p[1].left));
                for p in v {
                    assert!(
                        p.left >= 1.
                            && p.right <= w - 1.
                            && p.right - p.left >= 200.
                            && p.radius * 2. <= p.height
                            && p.top() >= 1.
                    )
                }
            }
        }
    }
    #[test]
    fn undo_after_restart_and_shape_only_edits() {
        let mut p = Settings {
            accent: Some(0x102030),
            wallpaper: Some("custom.png".into()),
            ..Default::default()
        };
        let original = serde_json::to_value(&p).unwrap();
        Draft {
            form: 3,
            ..Default::default()
        }
        .apply(&mut p);
        assert_eq!(p.accent, Some(0x102030));
        assert!(p.wallpaper.is_some());
        let mut p: Settings = serde_json::from_slice(&serde_json::to_vec(&p).unwrap()).unwrap();
        p.before_form.take().unwrap().restore(&mut p);
        assert_eq!(serde_json::to_value(&p).unwrap(), original);
        Draft {
            form: 4,
            theme: Some(1),
            scene: Some(3),
        }
        .apply(&mut p);
        assert_eq!((p.form, p.theme, p.scene()), (4, 1, 3));
        assert!(p.wallpaper.is_none());
    }
}
