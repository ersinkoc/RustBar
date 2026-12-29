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
