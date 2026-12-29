use crate::model::normalize;
use std::{
    os::windows::fs::MetadataExt,
    path::{Path, PathBuf},
};
use windows::{
    Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
    core::HSTRING,
};

pub struct Entry {
    pub name: String,
    pub path: PathBuf,
    key: String,
}

fn visit(folder: &Path, entries: &mut Vec<Entry>, depth: u8) {
    if depth == 0 {
        return;
    }
    let Ok(items) = folder.read_dir() else { return };
    for file in items.flatten() {
        let Ok(meta) = file.metadata() else { continue };
        if meta.file_attributes() & 0x400 != 0 {
            continue;
        }
        let path = file.path();
        if meta.is_dir() {
            visit(&path, entries, depth - 1);
            continue;
        }
        if !path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("lnk"))
        {
            continue;
        }
        let name = path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        entries.push(Entry {
            key: normalize(&name),
            name,
            path,
        });
    }
}
pub fn scan() -> Vec<Entry> {
    let mut entries = vec![];
    for root in ["APPDATA", "ProgramData"]
        .into_iter()
        .filter_map(std::env::var_os)
    {
        visit(
            &PathBuf::from(root).join("Microsoft/Windows/Start Menu/Programs"),
            &mut entries,
            8,
        );
    }
    entries.sort_by(|a, b| a.key.cmp(&b.key));
    entries
}
pub fn matches(entries: &[Entry], query: &str) -> Vec<usize> {
    if query.starts_with(['=', '/', '@', '#']) {
        return vec![];
    }
    let q = normalize(query);
    let mut results: Vec<_> = entries
        .iter()
        .enumerate()
        .filter(|(_, e)| q.split_whitespace().all(|word| e.key.contains(word)))
        .map(|(i, _)| i)
        .collect();
    results.sort_by_key(|&i| !entries[i].key.starts_with(&q));
    results
}
pub fn filter_files(paths: &[PathBuf], query: &str) -> Vec<usize> {
    let needle = normalize(query.trim_start_matches('#'));
    paths
        .iter()
        .enumerate()
        .filter(|(_, path)| normalize(&path.to_string_lossy()).contains(&needle))
        .map(|(i, _)| i)
        .collect()
}
pub fn launch(entry: &Entry) -> bool {
    let path = HSTRING::from(entry.path.as_os_str());
    unsafe { ShellExecuteW(None, None, &path, None, None, SW_SHOWNORMAL).0 as usize > 32 }
}
#[test]
fn start_menu_ranking() {
    let entries = ["New Editor", "Editor Pro", "Viewer"].map(|s| Entry {
        name: s.into(),
        key: normalize(s),
        path: PathBuf::new(),
    });
    assert_eq!(matches(&entries, "edit"), vec![1, 0]);
    assert_eq!(matches(&entries, "pro edit"), vec![1]);
}

pub const COMMANDS: [(&str, usize); 8] = [
    ("/home", 5),
    ("/windows", 0),
    ("/git", 7),
    ("/terminal", 8),
    ("/shelf", 6),
    ("/boards", 4),
    ("/tray", 9),
    ("/studio", 10),
];
pub fn calculate(input: &str) -> Option<String> {
    struct Parser<'a>(&'a [u8]);
    impl Parser<'_> {
        fn eat(&mut self, c: u8) -> bool {
            if self.0.first() == Some(&c) {
                self.0 = &self.0[1..];
                true
            } else {
                false
            }
        }
        fn expression(&mut self) -> Option<f64> {
            let mut n = self.product()?;
            loop {
                if self.eat(b'+') {
                    n += self.product()?
                } else if self.eat(b'-') {
                    n -= self.product()?
                } else {
                    return Some(n);
                }
            }
        }
        fn product(&mut self) -> Option<f64> {
            let mut n = self.atom()?;
            loop {
                if self.eat(b'*') {
                    n *= self.atom()?
                } else if self.eat(b'/') {
                    n /= self.atom()?
                } else {
                    return Some(n);
                }
            }
        }
        fn atom(&mut self) -> Option<f64> {
            if self.eat(b'-') {
                return Some(-self.atom()?);
            }
            if self.eat(b'(') {
                let n = self.expression()?;
                return self.eat(b')').then_some(n);
            }
            let len = self
                .0
                .iter()
                .take_while(|c| c.is_ascii_digit() || **c == b'.')
                .count();
            let n = std::str::from_utf8(&self.0[..len]).ok()?.parse().ok()?;
            self.0 = &self.0[len..];
            Some(n)
        }
    }
    let input = input.strip_prefix('=')?.replace(' ', "").replace(',', ".");
    if input.len() > 120 {
        return None;
    }
    let mut parser = Parser(input.as_bytes());
    let result = parser.expression()?;
    (parser.0.is_empty() && result.is_finite()).then(|| result.to_string())
}
#[test]
fn arithmetic() {
    assert_eq!(calculate("=(3+2)*-1,5").as_deref(), Some("-7.5"));
    assert_eq!(calculate("=1/0"), None);
    assert_eq!(calculate("=10xyz"), None)
}
