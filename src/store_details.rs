//! Only show shipped artwork and release notes for exact catalog digests.
use crate::{publisher, store};
use gpui::RenderImage;
use std::sync::Arc;

pub struct Details {
    pub image: Option<Arc<RenderImage>>,
    pub notes: Option<&'static str>,
    pub revision: Option<u64>,
    pub url: String,
    pub permissions: bool,
    pub signer: Option<String>,
    pub proof: bool,
}

const DATA: &[u8] = include_bytes!("../docs/screenshots/catalog-data.png");
const WASM: &[u8] = include_bytes!("../docs/screenshots/catalog-wasm.png");
const CARDS: [(&str, &str); 9] = [
    (
        "rustbar-cpu.json",
        "Shows processor load with a rolling history and a shortcut to Overview.",
    ),
    (
        "rustbar-memory.json",
        "Tracks memory use over time and opens Overview.",
    ),
    (
        "rustbar-windows.json",
        "Counts open windows and application groups.",
    ),
    (
        "rustbar-power.json",
        "Shows battery percentage and power status when available.",
    ),
    (
        "rustbar-agents.json",
        "Counts local agent sessions without reading their conversations.",
    ),
    (
        "rustbar-downloads.json",
        "Shows transfer progress and the current download state.",
    ),
    (
        "load-meter.wasm",
        "Combines CPU and memory use into a single load reading.",
    ),
    (
        "headroom.wasm",
        "Shows the percentage of memory still available.",
    ),
    (
        "peak-load.wasm",
        "Shows the higher of the current CPU and memory readings.",
    ),
];

fn shot(index: usize) -> Option<Arc<RenderImage>> {
    let source = if index < 6 { DATA } else { WASM };
    let frame = image::load_from_memory(source).ok()?;
    // Coordinates are in the English 1220 x 582 board capture. Keep all
    // nine crops aligned with the actual board renderer, including DPI.
    if frame.width() * 582 != frame.height() * 1220 {
        return None;
    }
    let scale = |v: u32| (v * frame.width() + 610) / 1220;
    let x = [193, 533, 874][index % 3];
    let y = if (3..6).contains(&index) { 312 } else { 64 };
    let mut tile = frame
        .crop_imm(scale(x), scale(y), scale(328), scale(237))
        .into_rgba8();
    for p in tile.pixels_mut() {
        p.0.swap(0, 2)
    }
    Some(Arc::new(RenderImage::new([image::Frame::new(tile)])))
}

pub fn describe(
    name: &str,
    review: &store::Review,
    index: Option<&publisher::Index>,
) -> Option<Details> {
    let repo = &review.source;
    let (owner, project) = repo.split_once('/')?;
    if !crate::plugins::valid_id(owner) || !crate::plugins::valid_id(project) {
        return None;
    }
    let (id, wasm) = store::split(name)?;
    if review.id != id || review.wasm != wasm {
        return None;
    }
    let known = if repo == publisher::OFFICIAL {
        let catalog = publisher::verify(include_bytes!("../examples/catalog.json"), 0).ok()?;
        catalog
            .check(name, &review.data)
            .ok()
            .and_then(|_| CARDS.iter().position(|(file, _)| *file == name))
    } else {
        None
    };
    let source = if wasm && known.is_some() {
        format!("examples/{id}.wat")
    } else {
        format!("examples/plugins/{name}")
    };
    let verified = index
        .filter(|catalog| repo == publisher::OFFICIAL && catalog.check(name, &review.data).is_ok());
    Some(Details {
        signer: verified.map(|i| i.signer.clone()),
        proof: false,
        image: known.and_then(shot),
        notes: known.map(|i| CARDS[i].1),
        revision: verified.map(|i| i.revision),
        url: format!("https://github.com/{repo}/blob/main/{source}"),
        permissions: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_shipped_previews_are_bound_to_matching_bytes() {
        let index = publisher::verify(include_bytes!("../examples/catalog.json"), 0).unwrap();
        for (name, _) in CARDS {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("examples/plugins")
                .join(name);
            let mut bytes = std::fs::read(path).unwrap();
            if name.ends_with(".json") {
                bytes = String::from_utf8(bytes)
                    .unwrap()
                    .replace("\r\n", "\n")
                    .into_bytes();
            }
            let mut r = store::inspect(name, bytes, publisher::OFFICIAL.into()).unwrap();
            let d = describe(name, &r, Some(&index)).unwrap();
            assert!(
                d.image.is_some()
                    && d.notes.is_some()
                    && d.signer.as_ref().is_some_and(|s| s.len() == 64)
                    && !d.permissions,
                "{name}"
            );
            assert!(d.url.ends_with(if r.wasm { ".wat" } else { ".json" }));
            r.data.push(0);
            let changed = describe(name, &r, Some(&index)).unwrap();
            assert!(
                changed.image.is_none()
                    && changed.notes.is_none()
                    && changed.signer.is_none()
                    && changed.revision.is_none()
            );
            r.source = "other/project".into();
            assert!(describe(name, &r, Some(&index)).unwrap().revision.is_none());
            r.source = "../bad".into();
            assert!(describe(name, &r, None).is_none());
        }
    }
}
