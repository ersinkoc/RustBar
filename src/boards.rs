use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, io::Read, path::PathBuf};
pub const BUILTINS: [&str; 10] = [
    "Time", "Focus", "System", "Windows", "Media", "Memory", "Tasks", "Calendar", "Layout",
    "Uptime",
];

#[derive(Clone, Serialize, Deserialize)]
pub struct Board {
    pub name: String,
    pub cells: [String; 6],
}
impl Board {
    pub fn new(name: &str, cells: [&str; 6]) -> Self {
        Self {
            name: name.into(),
            cells: cells.map(String::from),
        }
    }
}
pub fn defaults() -> Vec<Board> {
    vec![
        Board::new(
            "Studio",
            ["Time", "Focus", "System", "Tasks", "Media", "Layout"],
        ),
        Board::new(
            "Monitor",
            ["Windows", "Memory", "Uptime", "System", "Calendar", "Time"],
        ),
    ]
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plugin {
    pub version: u8,
    pub title: String,
    pub value: String,
    #[serde(default)]
    pub detail: String,
    #[serde(default)]
    pub progress: Option<u8>,
    #[serde(default)]
    pub series: Vec<u8>,
    #[serde(default)]
    pub action: Option<Action>,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    Launcher,
    Focus,
    Activity,
    Overview,
}
pub type Catalog = BTreeMap<String, Plugin>;
pub fn folder() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("RustBar/plugins"))
}
fn parse(bytes: &[u8]) -> Option<Plugin> {
    let p: Plugin =
        serde_json::from_slice(bytes.strip_prefix(&[239, 187, 191]).unwrap_or(bytes)).ok()?;
    (p.version == 1
        && !p.title.trim().is_empty()
        && p.title.len() <= 96
        && p.value.len() <= 128
        && p.detail.len() <= 320
        && p.series.len() <= 60
        && p.series.iter().all(|n| *n <= 100)
        && p.progress.unwrap_or(0) <= 100)
        .then_some(p)
}
pub fn scan() -> (Catalog, usize) {
    let mut result = Catalog::new();
    let mut invalid = 0;
    if let Some(dir) = folder()
        && let Ok(files) = dir.read_dir()
    {
        for file in files.flatten().take(128) {
            let path = file.path();
            if !path.extension().is_some_and(|s| s == "json")
                || !file.file_type().is_ok_and(|t| t.is_file())
            {
                continue;
            }
            let Some(name) = path.file_stem().and_then(|n| n.to_str()) else {
                continue;
            };
            let load = || {
                let mut bytes = Vec::new();
                std::fs::File::open(&path)
                    .ok()?
                    .take(16385)
                    .read_to_end(&mut bytes)
                    .ok()?;
                if bytes.len() > 16384 {
                    return None;
                }
                parse(&bytes)
            };
            if let Some(plugin) = load() {
                result.insert(format!("plugin/{name}"), plugin);
            } else {
                invalid += 1
            }
        }
    }
    (result, invalid)
}

#[derive(Default)]
pub struct Workspace {
    pub index: usize,
    pub picker: Option<usize>,
    pub catalog: Catalog,
    pub invalid: usize,
    pub edit: Option<Edit>,
    pub confirm: bool,
}
#[derive(Clone, Copy)]
pub enum Edit {
    Title,
    Task,
}
pub fn days_in_month(year: u16, month: u16) -> u16 {
    match month {
        2 if year.is_multiple_of(400) || year.is_multiple_of(4) && !year.is_multiple_of(100) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_unknown_commands_and_overflow() {
        assert!(parse(br#"{"version":1,"title":"CI","value":"42","action":"exec"}"#).is_none());
        assert!(parse(br#"{"version":1,"title":"CI","value":"42","progress":101}"#).is_none());
        assert!(
            parse(
                br#"{"version":1,"title":"CI","value":"42","series":[1,20,50],"action":"focus"}"#
            )
            .is_some()
        );
    }
    #[test]
    fn leap_year() {
        assert_eq!(days_in_month(2000, 2), 29);
        assert_eq!(days_in_month(2100, 2), 28)
    }
    #[test]
    fn persists_board_order() {
        let mut b = defaults();
        b[0].cells.swap(0, 4);
        let bytes = serde_json::to_vec(&b).unwrap();
        let restored: Vec<Board> = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(restored[0].cells[0], "Media");
    }
}
