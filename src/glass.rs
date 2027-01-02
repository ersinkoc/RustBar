//! Scene-space glass. The source is the selected RustBar landscape, never a screen capture.
use crate::Bar;
use gpui::{Context, RenderImage};
use image::{Rgba, RgbaImage};
use serde::{Deserialize, Serialize};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Options {
    pub bend: usize,
    pub blur: usize,
    pub adaptive: bool,
    pub shade: usize,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            bend: 1,
            blur: 1,
            adaptive: true,
            shade: 1,
        }
    }
}
impl Options {
    pub fn normalize(&mut self) {
        self.bend = self.bend.min(2);
        self.blur = self.blur.min(2);
        self.shade = self.shade.min(2);
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
struct Key {
    image: usize,
    material: usize,
    options: Options,
    split: bool,
    rim: usize,
}
struct Layers {
    images: [Arc<RenderImage>; 3],
    accent: u32,
}
#[derive(Default)]
pub struct Cache {
    pub enabled: bool,
    checked: Option<Instant>,
    key: Option<Key>,
    pending: bool,
    layers: Option<Layers>,
}
impl Cache {
    pub fn dock(&self) -> Option<Arc<RenderImage>> {
        self.layers.as_ref().map(|l| l.images[0].clone())
    }
    pub fn panel(&self) -> Option<Arc<RenderImage>> {
        self.layers.as_ref().map(|l| l.images[1].clone())
    }
    pub fn sample(&self) -> Option<Arc<RenderImage>> {
        self.layers.as_ref().map(|l| l.images[2].clone())
    }
    pub fn accent(&self, fallback: u32) -> u32 {
        self.layers.as_ref().map_or(fallback, |l| l.accent)
    }
    fn clear(&mut self, cx: &mut Context<Bar>) {
        if let Some(old) = self.layers.take() {
            for image in old.images {
                cx.drop_image(image, None);
            }
        }
    }
}
fn transparency() -> bool {
    use windows::{Win32::System::Registry::*, core::w};
    let mut value = 0u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"),
            w!("EnableTransparency"),
            RRF_RT_REG_DWORD,
            None,
            Some(std::ptr::from_mut(&mut value).cast()),
            Some(&mut 4u32),
        )
    };
    status.is_ok() && value != 0
}
impl Bar {
    pub fn update_glass(&mut self, cx: &mut Context<Self>) {
        let state = &mut self.tools.glass;
        if self.prefs.material < 3 {
            if state.key.take().is_some() {
                state.clear(cx)
            }
            return;
        }
        if state
            .checked
            .is_none_or(|t| t.elapsed() >= Duration::from_secs(2))
        {
            state.enabled = transparency();
            #[cfg(feature = "visual-tests")]
            if std::env::args().any(|a| a == "--visual-test")
                && std::env::args().any(|a| a == "--glass-enabled")
            {
                state.enabled = true;
            }
            state.checked = Some(Instant::now());
        }
        let Some(source) =
            self.tools.hero.as_ref().filter(|_| {
                state.enabled || (self.expanded && self.tab == 2 && self.tools.materials)
            })
        else {
            state.key = None;
            state.clear(cx);
            return;
        };
        let key = Key {
            image: source.id.0,
            options: self.prefs.glass,
            material: self.prefs.material,
            rim: self.prefs.rim,
            split: self.prefs.dispersion,
        };
        if state.key != Some(key) {
            state.key = Some(key);
            state.clear(cx);
        }
        if state.pending || state.layers.is_some() {
            return;
        }
        state.pending = true;
        let source = source.clone();
        cx.spawn(async move |this, cx| {
            let layers = cx
                .background_executor()
                .spawn(async move { render(source, key) })
                .await;
            let _ = this.update(cx, |bar, cx| {
                let state = &mut bar.tools.glass;
                state.pending = false;
                if state.key == Some(key) {
                    state.layers = Some(layers);
                }
                cx.notify();
            });
        })
        .detach();
    }
}

// Signed distance to a rounded rectangle and outward surface normal.
// A circular bevel tilts the normal toward the rim. Snell's law maps
// this angle into a sampling offset for a glass slab over the scene.
fn lens(x: f32, y: f32, half: [f32; 2], radius: f32, bend: usize) -> Option<[f32; 2]> {
    let q = [x.abs() - half[0] + radius, y.abs() - half[1] + radius];
    let u = q[0].max(0.);
    let v = q[1].max(0.);
    let len = (u * u + v * v).sqrt();
    let depth = radius - len - q[0].max(q[1]).min(0.);
    if depth < 0. {
        return None;
    }
    if bend == 0 || depth >= radius || len < 0.001 {
        return Some([0., 0.]);
    }
    let sin = (1. - depth / radius).clamp(0., 0.995);
    let ratio = 1. / 1.5;
    let cos = (1. - sin * sin).sqrt();
    let transmitted = sin * ratio;
    let tcos = (1. - transmitted * transmitted).sqrt();
    let slope = (sin * tcos - cos * transmitted) / (cos * tcos + sin * transmitted);
    let shift = slope * radius * [0., 0.64, 1.22][bend] / len;
    Some([x.signum() * u * shift, y.signum() * v * shift])
}
fn color(source: &RgbaImage, key: Key) -> [u8; 3] {
    // GPUI stores BGRA. Weight chromatic pixels without letting a single bright pixel dominate.
    let mut sum = [0u64; 3];
    let mut weights = 0;
    for p in source.pixels().step_by(97) {
        let [b, g, r, a] = p.0;
        let weight = u64::from(a) * (16 + u64::from(r.max(g).max(b) - r.min(g).min(b)));
        weights += weight;
        for (s, c) in sum.iter_mut().zip([b, g, r]) {
            *s += weight * u64::from(c);
        }
    }
    let base = [[172, 123, 89], [152, 187, 51], [179, 80, 150], [75, 61, 72]][key.material - 3];
    if key.options.adaptive && weights > 0 {
        std::array::from_fn(|i| ((sum[i] / weights * 3 + u64::from(base[i])) / 4) as u8)
    } else {
        base
    }
}
fn sample(img: &RgbaImage, x: f32, y: f32, c: usize) -> f32 {
    let x = x.clamp(0., (img.width() - 1) as f32);
    let y = y.clamp(0., (img.height() - 1) as f32);
    let (a, b) = (x as u32, y as u32);
    let (u, v) = ((a + 1).min(img.width() - 1), (b + 1).min(img.height() - 1));
    let mix = |j| {
        let l = img[(a, j)][c] as f32;
        l + (img[(u, j)][c] as f32 - l) * x.fract()
    };
    mix(b) + (mix(v) - mix(b)) * y.fract()
}
fn surface(
    scene: &RgbaImage,
    key: Key,
    tint: [u8; 3],
    w: u32,
    h: u32,
    preview: bool,
) -> Arc<RenderImage> {
    let scale = (w as f32 / scene.width() as f32).max(h as f32 / scene.height() as f32);
    let sw = (w as f32 / scale).round().max(1.) as u32;
    let sh = (h as f32 / scale).round().max(1.) as u32;
    let crop = image::imageops::crop_imm(
        scene,
        (scene.width() - sw) / 2,
        (scene.height() - sh) / 2,
        sw,
        sh,
    );
    let original = image::imageops::resize(&*crop, w, h, image::imageops::FilterType::Triangle);
    let blur = match key.options.blur {
        0 => None,
        1 => Some(3.),
        _ => Some(10.),
    }
    .map(|sigma| image::imageops::fast_blur(&original, sigma));
    let input = blur.as_ref().unwrap_or(&original);
    let half = if preview {
        [w as f32 * 0.37, h as f32 * 0.28]
    } else {
        [w as f32 * 0.5, h as f32 * 0.5]
    };
    let radius = if preview {
        30.
    } else if h < 100 {
        16.
    } else {
        21.
    };
    let shade = [0.35, 0.54, 0.73][key.options.shade];
    let strength = [0.19, 0.10, 0.16, 0.3][key.material - 3];
    let output = RgbaImage::from_fn(w, h, |x, y| {
        let dx = x as f32 + 0.5 - w as f32 * 0.5;
        let dy = y as f32 + 0.5 - h as f32 * 0.5;
        let Some([ox, oy]) = lens(dx, dy, half, radius, key.options.bend) else {
            return if preview {
                original[(x, y)]
            } else {
                Rgba([0; 4])
            };
        };
        let mut pixel = [255; 4];
        let mut channels = [0.; 3];
        let edge = ((ox * ox + oy * oy).sqrt() / radius).min(1.);
        let split = if key.split { 0.066 } else { 0. };
        for c in 0..3 {
            let dispersion = 1. + (c as f32 - 1.) * split;
            let base = sample(
                input,
                x as f32 - ox * dispersion,
                y as f32 - oy * dispersion,
                c,
            );
            channels[c] = base * (1. - shade - strength * 0.5) + tint[c] as f32 * strength;
        }
        // Compress all channels together so bright skies retain their hue.
        let peak = channels.into_iter().fold(0., f32::max);
        let limit = if preview {
            86.
        } else {
            [56., 68., 78.][key.options.shade]
        };
        let gain = limit / peak.max(limit);
        let shine = edge * (25. + key.rim as f32 * 12.);
        for c in 0..3 {
            pixel[c] = (channels[c] * gain + shine) as u8;
        }
        if !preview {
            pixel[3] = [206, 229, 248][key.options.shade];
        }
        Rgba(pixel)
    });
    Arc::new(RenderImage::new([image::Frame::new(output)]))
}
fn render(source: Arc<RenderImage>, key: Key) -> Layers {
    let size = source.size(0);
    let scene = RgbaImage::from_raw(
        size.width.0 as u32,
        size.height.0 as u32,
        source.as_bytes(0).unwrap().to_vec(),
    )
    .unwrap();
    let tint = color(&scene, key);
    let lo = tint.into_iter().min().unwrap();
    let range = (tint.into_iter().max().unwrap() - lo).max(28);
    let [b, g, r] = tint.map(|c| 148 + (107 * u16::from(c - lo) / u16::from(range)) as u8);
    let accent = u32::from_be_bytes([0, r, g, b]);
    Layers {
        accent,
        images: [
            surface(&scene, key, tint, 1220, 66, false),
            surface(&scene, key, tint, 1220, 580, false),
            surface(&scene, key, tint, 720, 280, true),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn key() -> Key {
        Key {
            image: 0,
            material: 4,
            options: Options::default(),
            rim: 1,
            split: true,
        }
    }
    #[test]
    fn refracted_normals_follow_the_bevel_and_keep_the_center_still() {
        let offset = |x, y, d| lens(x, y, [80., 50.], 20., d);
        assert_eq!(offset(0., 0., 2), Some([0., 0.]));
        assert_eq!(offset(79., 0., 0), Some([0., 0.]));
        assert!(offset(79., 49., 1).is_none());
        let [x, y] = offset(73., 43., 1).unwrap();
        assert!(x > 0. && (x - y).abs() < 0.001);
        assert_eq!(offset(-73., -43., 1), Some([-x, -y]));
        assert!(offset(73., 43., 2).unwrap()[0] > x);
    }
    #[test]
    fn tint_uses_scene_pixels_and_can_be_fixed() {
        let warm = RgbaImage::from_pixel(32, 32, Rgba([8, 12, 240, 255]));
        let cool = RgbaImage::from_pixel(32, 32, Rgba([240, 12, 8, 255]));
        let mut k = key();
        assert!(color(&warm, k)[2] > color(&cool, k)[2]);
        k.options.adaptive = false;
        assert_eq!(color(&warm, k), color(&cool, k));
    }
    #[test]
    fn blur_keeps_the_tint_alpha_and_outside_scene_intact() {
        let scene = RgbaImage::from_fn(200, 140, |x, _| {
            Rgba([if x % 4 < 2 { 110 } else { 0 }, 20, 10, 255])
        });
        let mut k = key();
        k.options.blur = 0;
        let a = surface(&scene, k, color(&scene, k), 200, 140, true);
        k.options.blur = 2;
        let b = surface(&scene, k, color(&scene, k), 200, 140, true);
        let at =
            |img: &RenderImage, x: usize, y: usize| img.as_bytes(0).unwrap()[(y * 200 + x) * 4];
        assert_eq!(at(&a, 8, 4), at(&b, 8, 4));
        assert!(at(&a, 100, 70).abs_diff(at(&a, 102, 70)) > 30);
        assert!(at(&b, 100, 70).abs_diff(at(&b, 102, 70)) < 4);
        let raw = surface(&scene, k, color(&scene, k), 200, 140, false);
        let pixels = raw.as_bytes(0).unwrap();
        assert_eq!(pixels[3], 0);
        assert_eq!(pixels[(70 * 200 + 100) * 4 + 3], 229);
    }
    #[test]
    fn bright_scenes_keep_color_and_readable_light_labels() {
        let scene = RgbaImage::from_pixel(210, 144, Rgba([201, 237, 255, 255]));
        for shade in 0..3 {
            let mut k = key();
            k.options.shade = shade;
            let image = surface(&scene, k, [48, 75, 220], 210, 144, false);
            let center = &image.as_bytes(0).unwrap()[4 * (72 * 210 + 105)..][..4];
            assert!(center[0] < center[2]);
            // Composite over a white backing. Bound the maximum channel
            // under the central label, away from the specular edge.
            for channel in &center[..3] {
                assert!((*channel as u32 * center[3] as u32) / 255 + 255 - center[3] as u32 <= 95);
            }
        }
    }

    #[test]
    fn refraction_changes_only_the_bevel_on_a_patterned_scene() {
        let scene = RgbaImage::from_fn(210, 144, |x, y| {
            Rgba([(x % 40) as u8 * 4, (y % 30) as u8 * 4, 12, 255])
        });
        let mut k = key();
        k.options.blur = 0;
        k.options.bend = 0;
        let a = surface(&scene, k, color(&scene, k), 210, 144, true);
        k.options.bend = 2;
        let b = surface(&scene, k, color(&scene, k), 210, 144, true);
        let a = a.as_bytes(0).unwrap();
        let b = b.as_bytes(0).unwrap();
        for x in [5, 105] {
            let p = 4 * (72 * 210 + x);
            assert_eq!(a[p..p + 4], b[p..p + 4]);
        }
        let edge = 4 * (72 * 210 + 29);
        assert_ne!(a[edge..edge + 4], b[edge..edge + 4]);
    }

    #[test]
    fn glass_preferences_recover_old_settings_and_bound_invalid_inputs() {
        let mut opts: Options =
            serde_json::from_str(r#"{"bend":83,"blur":99,"shade":20}"#).unwrap();
        opts.normalize();
        assert_eq!((opts.bend, opts.blur, opts.shade), (2, 2, 2));
        assert_eq!(
            serde_json::from_str::<Options>("{}").unwrap(),
            Options::default()
        );
    }
}
