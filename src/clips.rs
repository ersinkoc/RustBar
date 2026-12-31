//! Explicit Windows clipboard reads. Clips never enter the settings file.
use gpui::{ClipboardItem, RenderImage};
use std::sync::Arc;
use windows::ApplicationModel::DataTransfer::Clipboard;
use windows_sys::Win32::System::DataExchange::GetClipboardSequenceNumber;

const MAX_BYTES: usize = 4 * 1024 * 1024;
const HISTORY: usize = 25;
const PINS: usize = 6;

pub struct Clip {
    pub text: String,
    pub color: Option<u32>,
    pub link: bool,
    pub picture: Option<Arc<RenderImage>>,
    png: Vec<u8>,
    pub pinned: bool,
}
impl Clip {
    pub fn from_text(text: String) -> Option<Self> {
        if text.trim().is_empty() || text.len() > 65536 || text.contains('\0') {
            return None;
        }
        let value = text.trim();
        let lower = value.to_ascii_lowercase();
        let link = lower
            .strip_prefix("https://")
            .or_else(|| lower.strip_prefix("http://"))
            .is_some_and(|tail| !tail.is_empty() && !tail.chars().any(char::is_whitespace));
        let color = value
            .strip_prefix('#')
            .filter(|v| v.bytes().all(|c| c.is_ascii_hexdigit()))
            .and_then(|hex| match hex.len() {
                3 => u32::from_str_radix(&hex.chars().flat_map(|c| [c, c]).collect::<String>(), 16)
                    .ok(),
                6 => u32::from_str_radix(hex, 16).ok(),
                _ => None,
            });
        Some(Self {
            text,
            color,
            link,
            picture: None,
            png: Vec::new(),
            pinned: false,
        })
    }
    fn image(bytes: Vec<u8>) -> Option<Self> {
        if bytes.len() > MAX_BYTES {
            return None;
        }
        let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes))
            .with_guessed_format()
            .ok()?;
        let mut limits = image::Limits::default();
        limits.max_image_width = Some(4096);
        limits.max_image_height = Some(4096);
        limits.max_alloc = Some(64 * 1024 * 1024);
        reader.limits(limits);
        let source = reader.decode().ok()?;
        let text = format!("{} × {} px", source.width(), source.height());
        let mut png = Vec::new();
        source
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .ok()?;
        if png.len() > MAX_BYTES {
            return None;
        }
        let mut thumb = source.thumbnail(560, 320).to_rgba8();
        for p in thumb.pixels_mut() {
            p.0.swap(0, 2)
        }
        let picture = Some(Arc::new(RenderImage::new([image::Frame::new(thumb)])));
        Some(Self {
            text,
            picture,
            png,
            color: None,
            link: false,
            pinned: false,
        })
    }
    fn from_bitmap(stream: windows::Storage::Streams::RandomAccessStreamReference) -> Option<Self> {
        let stream = stream.OpenReadAsync().ok()?.join().ok()?;
        let size = stream.Size().ok()?;
        if !(1..=MAX_BYTES as u64).contains(&size) {
            return None;
        }
        let reader = windows::Storage::Streams::DataReader::CreateDataReader(
            &stream.GetInputStreamAt(0).ok()?,
        )
        .ok()?;
        if reader.LoadAsync(size as u32).ok()?.join().ok()? != size as u32 {
            return None;
        }
        let mut data = vec![0; size as usize];
        reader.ReadBytes(&mut data).ok()?;
        Self::image(data)
    }
    pub fn copy(&self) -> ClipboardItem {
        if self.picture.is_some() {
            ClipboardItem::new_image(&gpui::Image::from_bytes(
                gpui::ImageFormat::Png,
                self.png.clone(),
            ))
        } else {
            ClipboardItem::new_string(self.text.clone())
        }
    }
    pub fn kind(&self) -> &'static str {
        if self.picture.is_some() {
            "Image"
        } else if self.color.is_some() {
            "Color"
        } else if self.link {
            "Link"
        } else {
            "Text"
        }
    }
}
#[derive(Default)]
pub struct History {
    pub rows: Vec<Clip>,
    pub selected: usize,
    pub reading: bool,
    pub loaded: bool,
    pub query: String,
    pub confirmation: Option<u32>,
}
impl History {
    pub fn clear(&mut self) {
        *self = Self::default()
    }
    pub fn replace(&mut self, fresh: Vec<Clip>) {
        self.rows.retain(|v| v.pinned);
        for clip in fresh {
            if self.rows.len() >= HISTORY {
                break;
            }
            if !self
                .rows
                .iter()
                .any(|v| v.text == clip.text && v.png == clip.png)
            {
                self.rows.push(clip)
            }
        }
        self.selected = 0;
        self.reading = false;
        self.loaded = true;
        self.confirmation = None;
    }
    pub fn pin(&mut self, i: usize) -> bool {
        if i >= self.rows.len()
            || (!self.rows[i].pinned && self.rows.iter().filter(|v| v.pinned).count() >= PINS)
        {
            return false;
        }
        let mut row = self.rows.remove(i);
        row.pinned = !row.pinned;
        let pos = if row.pinned {
            0
        } else {
            self.rows.iter().take_while(|r| r.pinned).count()
        };
        self.rows.insert(pos, row);
        self.selected = pos;
        true
    }
    pub fn matches(&self) -> Vec<usize> {
        let q = self.query.trim().to_lowercase();
        self.rows
            .iter()
            .enumerate()
            .filter(|(_, r)| {
                r.text.to_lowercase().contains(&q) || r.kind().to_lowercase().contains(&q)
            })
            .map(|(i, _)| i)
            .collect()
    }
    pub fn select_first(&mut self) {
        self.selected = self.matches().first().copied().unwrap_or_default()
    }
    pub fn remove(&mut self, i: usize) {
        if i < self.rows.len() {
            self.rows.remove(i);
            self.select_first()
        }
    }
}
pub fn read() -> windows::core::Result<Vec<Clip>> {
    let _apt = crate::integrations::Apartment::enter()?;
    let mut list = Vec::new();
    if !Clipboard::IsHistoryEnabled()? {
        return Ok(list);
    }
    let mut image_budget = 16 * 1024 * 1024;
    for item in Clipboard::GetHistoryItemsAsync()?
        .join()?
        .Items()?
        .into_iter()
        .take(HISTORY)
    {
        let Ok(content) = item.Content() else {
            continue;
        };
        if let Ok(v) = content.GetTextAsync().and_then(|op| op.join())
            && v.len() <= 65536
            && let Some(c) = Clip::from_text(v.to_string_lossy())
        {
            list.push(c);
            continue;
        }
        if let Ok(uri) = content
            .GetWebLinkAsync()
            .and_then(|op| op.join())
            .and_then(|v| v.AbsoluteUri())
            && let Some(c) = Clip::from_text(uri.to_string_lossy())
        {
            list.push(c);
            continue;
        }
        if image_budget > 0
            && let Ok(bitmap) = content.GetBitmapAsync().and_then(|op| op.join())
            && let Some(c) = Clip::from_bitmap(bitmap)
            && c.png.len() <= image_budget
        {
            image_budget -= c.png.len();
            list.push(c)
        }
    }
    Ok(list)
}
pub fn sequence() -> u32 {
    unsafe { GetClipboardSequenceNumber() }
}
fn confirmed(expected: u32, current: u32) -> bool {
    expected != 0 && current == expected
}
pub fn clear_current(expected: u32) -> bool {
    use windows_sys::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard};
    // Hold exclusive access from the final sequence check through the clear.
    unsafe {
        if expected == 0 || OpenClipboard(std::ptr::null_mut()) == 0 {
            return false;
        }
        let cleared = confirmed(expected, sequence()) && EmptyClipboard() != 0;
        CloseClipboard();
        cleared
    }
}
#[test]
fn reject_stale_clear_without_touching_windows() {
    assert!(!confirmed(0, 0));
    assert!(!confirmed(41, 42));
    assert!(confirmed(42, 42));
}
#[cfg(any(test, feature = "visual-tests"))]
pub fn sample() -> History {
    let mut h = History::default();
    let mut rows: Vec<_> = [
        "#72E3C6",
        "https://github.com/ersinkoc/RustBar",
        "Design review · Friday at 10:30",
        "cargo test --locked --release",
        "#FF9C86",
    ]
    .into_iter()
    .filter_map(|s| Clip::from_text(s.into()))
    .collect();
    rows.insert(
        1,
        Clip::image(include_bytes!("../docs/screenshots/island-focus.png").to_vec()).unwrap(),
    );
    h.replace(rows);
    h.pin(0);
    h
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn classify_and_bound_inputs() {
        for (s, color) in [
            ("#abc", Some(0xaabbcc)),
            ("#fffFFF", Some(0xffffff)),
            ("#zzzzzz", None),
            ("#１２３", None),
            ("abc", None),
        ] {
            assert_eq!(Clip::from_text(s.into()).unwrap().color, color)
        }
        assert!(Clip::from_text("HTTPS://example.org".into()).unwrap().link);
        assert!(Clip::from_text("x".repeat(65537)).is_none());
        assert!(Clip::image(vec![1, 2, 3]).is_none());
    }
    #[test]
    fn private_snapshot_pins_and_search() {
        let mut h = sample();
        assert_eq!(h.rows[1].kind(), "Image");
        assert!(image::load_from_memory(&h.rows[1].png).is_ok());
        h.query = "GitHub".into();
        h.select_first();
        assert_eq!(h.matches(), [2]);
        assert_eq!(h.selected, 2);
        h.remove(2);
        assert!(h.matches().is_empty());
        h.replace(vec![Clip::from_text("#72E3C6".into()).unwrap()]);
        assert_eq!(h.rows.len(), 1);
        assert!(h.rows[0].pinned);
        h.clear();
        assert!(h.rows.is_empty() && h.query.is_empty() && !h.loaded);
    }
    #[test]
    fn cap_pins_and_forget_unpinned() {
        let mut h = History::default();
        h.replace(
            (0..40)
                .map(|i| Clip::from_text(i.to_string()).unwrap())
                .collect(),
        );
        assert_eq!(h.rows.len(), 25);
        for i in 0..6 {
            assert!(h.pin(i))
        }
        assert!(!h.pin(6));
        assert!(h.pin(0));
        h.replace(Vec::new());
        assert_eq!(h.rows.len(), 5);
    }
}
