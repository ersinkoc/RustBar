//! Explicit local snippet saves. No evaluation, upload or clipboard listener.
use crate::Bar;
use gpui::{Context, Keystroke};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
const MAX: usize = 2 * 1024 * 1024;
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Snippet {
    pub title: String,
    pub language: String,
    pub body: String,
}
impl Snippet {
    fn valid(&self) -> bool {
        !self.title.trim().is_empty()
            && !self.body.trim().is_empty()
            && self.title.len() <= 96
            && self.language.len() <= 32
            && self.body.len() <= 32768
            && !self.body.contains('\0')
            && !self
                .title
                .chars()
                .chain(self.language.chars())
                .any(char::is_control)
    }
}
fn file() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("RustBar/snippets.json"))
}
fn read(path: &std::path::Path) -> Option<Vec<Snippet>> {
    use std::io::Read;
    let f = match std::fs::File::open(path) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Some(vec![]),
        _ => return None,
    };
    let mut data = vec![];
    f.take((MAX + 1) as u64).read_to_end(&mut data).ok()?;
    if data.len() > MAX {
        return None;
    }
    let rows: Vec<Snippet> = serde_json::from_slice(&data).ok()?;
    (rows.len() <= 256 && rows.iter().all(Snippet::valid)).then_some(rows)
}
fn write(path: &std::path::Path, original: &[Snippet], rows: &[Snippet]) -> Option<()> {
    if rows.len() > 256 || !rows.iter().all(Snippet::valid) {
        return None;
    }
    let bytes = serde_json::to_vec(rows).ok()?;
    if bytes.len() > MAX {
        return None;
    }
    std::fs::create_dir_all(path.parent()?).ok()?;
    let lock = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path.with_extension("lock"))
        .ok()?;
    lock.try_lock().ok()?;
    if read(path)?.as_slice() != original {
        return None;
    }
    crate::settings::atomic_write(path, &bytes).ok()
}
#[derive(Default)]
pub struct Library {
    pub open: bool,
    pub rows: Vec<Snippet>,
    pub query: String,
    pub selected: Option<usize>,
    pub draft: Option<Snippet>,
    pub deleting: bool,
    pub field: usize,
    pub color: String,
    pub replace: bool,
    pub cursor: usize,
    pub error: Option<&'static str>,
}
impl Library {
    pub fn start(&mut self, color: bool) {
        let rows = file().and_then(|path| read(&path));
        *self = Self {
            open: true,
            selected: rows.as_ref().and_then(|v| (!v.is_empty()).then_some(0)),
            error: rows.is_none().then_some("Cannot read snippet library"),
            rows: rows.unwrap_or_default(),
            color: "#71E5C1".into(),
            ..Default::default()
        };
        self.focus(if color { 4 } else { 0 })
    }
    pub fn hits(&self) -> Vec<usize> {
        let words = self.query.to_lowercase();
        self.rows
            .iter()
            .enumerate()
            .filter(|(_, r)| {
                if words.trim().is_empty() {
                    return true;
                }
                let hay = format!("{} {} {}", r.title, r.language, r.body).to_lowercase();
                words.split_whitespace().all(|w| hay.contains(w))
            })
            .map(|(i, _)| i)
            .collect()
    }
    pub fn focus(&mut self, i: usize) {
        self.field = i;
        self.cursor = self.text().len();
        self.replace = i == 4;
        self.deleting = false
    }
    pub fn text(&self) -> &str {
        match (self.field, &self.draft) {
            (1, Some(s)) => &s.title,
            (2, Some(s)) => &s.language,
            (3, Some(s)) => &s.body,
            (4, _) => &self.color,
            _ => &self.query,
        }
    }
    pub fn edit(&mut self, new: bool) {
        self.draft = Some(if new {
            self.selected = None;
            Snippet::default()
        } else {
            self.selected
                .and_then(|i| self.rows.get(i))
                .cloned()
                .unwrap_or_default()
        });
        self.focus(1)
    }
    pub fn save(&mut self) {
        let mut next = self.rows.clone();
        if let Some(item) = &self.draft {
            if !item.valid() {
                self.error = Some("Enter a title and code");
                return;
            }
            if let Some(i) = self.selected {
                next[i] = item.clone()
            } else {
                next.insert(0, item.clone())
            }
        } else if self.deleting
            && let Some(i) = self.selected
        {
            next.remove(i);
        } else {
            return;
        }
        if file().and_then(|p| write(&p, &self.rows, &next)).is_none() {
            self.error = Some("Save failed. Check file or limits.");
            return;
        }
        self.rows = next;
        self.query.clear();
        self.draft = None;
        self.error = None;
        self.selected = (!self.rows.is_empty())
            .then(|| self.selected.unwrap_or_default().min(self.rows.len() - 1));
        self.focus(0)
    }
    fn insert(&mut self, raw: &str, back: bool, delete: bool) {
        let limit = [128, 96, 32, 32768, 96][self.field];
        let input = if self.field == 3 {
            raw.replace("\r\n", "\n")
        } else {
            raw.replace(['\r', '\n', '\t'], " ")
        };
        let mut v = self.text().to_owned();
        let mut cursor = self.cursor.min(v.len());
        if self.replace {
            v.clear();
            cursor = 0
        } else if back && cursor > 0 {
            let prev = v[..cursor].char_indices().next_back().unwrap().0;
            v.drain(prev..cursor);
            cursor = prev;
        } else if delete && cursor < v.len() {
            v.remove(cursor);
        }
        if v.len() + input.len() > limit || input.contains('\0') {
            self.error = Some("Input exceeds the limit");
            return;
        }
        v.insert_str(cursor, &input);
        self.cursor = cursor + input.len();
        self.replace = false;
        self.deleting = false;
        match (self.field, &mut self.draft) {
            (1, Some(s)) => s.title = v,
            (2, Some(s)) => s.language = v,
            (3, Some(s)) => s.body = v,
            (4, _) => self.color = v,
            _ => {
                self.query = v;
                self.selected = self.hits().first().copied()
            }
        }
    }
}
impl Bar {
    pub fn library_key(&mut self, k: &Keystroke, cx: &mut Context<Self>) {
        let b = &mut self.tools.library;
        let key = k.key.as_str();
        if k.modifiers.control && !k.modifiers.alt {
            match key {
                "a" => b.replace = true,
                "s" if b.draft.is_some() => b.save(),
                "v" => {
                    if let Some(v) = cx.read_from_clipboard().and_then(|c| c.text()) {
                        b.insert(&v, false, false)
                    }
                }
                "c" => cx.write_to_clipboard(gpui::ClipboardItem::new_string(b.text().to_owned())),
                "n" if b.draft.is_none() => b.edit(true),
                _ => return,
            }
        } else {
            match key {
                "escape" if b.deleting => b.deleting = false,
                "escape" if b.draft.is_some() => {
                    b.draft = None;
                    b.selected = b.hits().first().copied();
                    b.focus(0)
                }
                "escape" if b.field == 4 => b.focus(0),
                "escape" if !b.query.is_empty() => {
                    b.replace = true;
                    b.insert("", false, false)
                }
                "escape" => *b = Default::default(),
                "tab" if b.draft.is_some() => b.focus(if b.field >= 3 { 1 } else { b.field + 1 }),
                "tab" => b.focus(if b.field == 4 { 0 } else { 4 }),
                "enter" if b.field == 3 => b.insert("\n", false, false),
                "enter" if b.field == 1 || b.field == 2 => b.focus(b.field + 1),
                "enter" if b.field == 0 => {
                    if let Some(i) = b.selected {
                        cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                            b.rows[i].body.clone(),
                        ))
                    }
                }
                "left" | "right" | "home" | "end" => {
                    let text = b.text();
                    let pos = b.cursor;
                    b.cursor = match key {
                        "left" => text[..pos].char_indices().next_back().map_or(0, |(i, _)| i),
                        "right" => pos + text[pos..].chars().next().map_or(0, char::len_utf8),
                        "home" => 0,
                        _ => text.len(),
                    };
                    b.replace = false;
                }
                "up" | "down" if b.field == 0 => {
                    let hits = b.hits();
                    let p = hits
                        .iter()
                        .position(|v| Some(*v) == b.selected)
                        .unwrap_or_default();
                    if !hits.is_empty() {
                        b.selected = Some(
                            hits[if key == "up" {
                                p.saturating_sub(1)
                            } else {
                                (p + 1).min(hits.len() - 1)
                            }],
                        );
                        b.deleting = false
                    }
                }
                "backspace" | "delete" => b.insert("", key == "backspace", key == "delete"),
                _ => {
                    let ch = if key == "space" {
                        " "
                    } else {
                        k.key_char.as_deref().unwrap_or(key)
                    };
                    if ch.chars().count() == 1 {
                        b.insert(ch, false, false)
                    }
                }
            }
        }
        cx.notify()
    }
}
#[cfg(any(test, feature = "visual-tests"))]
pub fn sample() -> Library {
    let rows=[
 ("Retry with backoff","Rust","fn retry(n: u32) -> u64 {\n    // Cap the wait at 64s\n    let step = n.min(6);\n    2_u64.pow(step)\n}"),
 ("Soft shadow","CSS","box-shadow: 0 12px 32px #07122a40;"),
 ("Group by day","SQL","SELECT day, COUNT(*) FROM events GROUP BY day;"),
 ("Inspect a branch","Git","git log --oneline -12"),
 ("Normalize a vector","Python","def unit(v):\n    return v / norm(v)"),
 ].into_iter().map(|(a,b,c)|Snippet{title:a.into(),language:b.into(),body:c.into()}).collect();
    Library {
        open: true,
        rows,
        color: "#71E5C1".into(),
        selected: Some(0),
        ..Default::default()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn indexed_fields_and_unicode_edits() {
        let mut b = sample();
        b.insert("RUST step", false, false);
        assert_eq!(b.hits(), [0]);
        b.edit(false);
        b.focus(3);
        b.replace = true;
        b.insert("λ⭐", false, false);
        b.insert("", true, false);
        assert_eq!(b.text(), "λ");
        b.insert(&"x".repeat(32768), false, false);
        assert_eq!(b.text(), "λ");
    }
    #[test]
    fn prevent_overwriting_concurrent_or_damaged_library() {
        let dir = std::env::temp_dir().join(format!(
            "RustBar-Snippets-{}-{}",
            std::process::id(),
            crate::quota::now()
        ));
        std::fs::create_dir(&dir).unwrap();
        let p = dir.join("snippets.json");
        let b = sample();
        write(&p, &[], &b.rows).unwrap();
        assert_eq!(read(&p).unwrap(), b.rows);
        assert!(write(&p, &[], &[]).is_none());
        write(&p, &b.rows, &b.rows[1..]).unwrap();
        assert_eq!(read(&p).unwrap(), b.rows[1..]);
        std::fs::write(&p, "{").unwrap();
        assert!(write(&p, &[], &[]).is_none());
        assert_eq!(std::fs::read(&p).unwrap(), b"{");
        std::fs::remove_file(p.with_extension("lock")).unwrap();
        std::fs::remove_file(p).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
}
