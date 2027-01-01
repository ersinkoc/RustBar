use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, io::Read, path::PathBuf};
pub const BUILTINS: [&str; 30] = [
    "Time",
    "Focus",
    "System",
    "Windows",
    "Media",
    "Memory",
    "Tasks",
    "Calendar",
    "Layout",
    "Uptime",
    "CPU cores",
    "Top memory",
    "Latency",
    "Public IP",
    "Habits",
    "Daily three",
    "Workday",
    "Bills & renewals",
    "World clocks",
    "Shared hours",
    "Year progress",
    "Unit converter",
    "Word counter",
    "Keep Awake",
    "Water",
    "Breaks",
    "Quiet hours",
    "Exchange rates",
    "Crypto watchlist",
    "Market hours",
];

#[derive(Clone, Serialize, Deserialize)]
pub struct Board {
    pub name: String,
    pub cells: Vec<String>,
    #[serde(default)]
    pub widths: Vec<usize>,
    #[serde(default = "three")]
    pub columns: usize,
}
pub const MAX_WIDGETS: usize = 18;
fn three() -> usize {
    3
}

impl Board {
    pub fn normalize(&mut self) {
        self.columns = self.columns.clamp(2, 3);
        self.cells.truncate(MAX_WIDGETS);
        self.widths.resize(self.cells.len(), 1);
        for n in &mut self.widths {
            *n = (*n).clamp(1, 3)
        }
    }
    pub fn put(&mut self, i: usize, key: String) -> bool {
        if i < self.cells.len() {
            self.cells[i] = key;
        } else if i == self.cells.len() && i < MAX_WIDGETS {
            self.cells.push(key);
            self.widths.push(1);
        } else {
            return false;
        }
        true
    }
    pub fn swap(&mut self, a: usize, b: usize) {
        if a < self.cells.len() && b < self.cells.len() {
            self.cells.swap(a, b);
            self.widths.swap(a, b);
        }
    }
    pub fn rows(&self, columns: usize) -> Vec<Vec<(usize, usize)>> {
        let mut rows = Vec::new();
        let mut row = Vec::new();
        let mut used = 0;
        for i in 0..self.cells.len() {
            let width = self.widths.get(i).copied().unwrap_or(1).clamp(1, columns);
            if used + width > columns {
                rows.push(std::mem::take(&mut row));
                used = 0;
            }
            row.push((i, width));
            used += width;
        }
        if !row.is_empty() {
            rows.push(row)
        }
        rows
    }
    pub fn new(name: &str, cells: [&str; 6]) -> Self {
        Self {
            name: name.into(),
            cells: cells.map(String::from).to_vec(),
            widths: vec![1; 6],
            columns: 3,
        }
    }
}
pub fn markets_board() -> Board {
    Board {
        name: "Markets".into(),
        cells: ["Exchange rates", "Crypto watchlist", "Market hours"]
            .map(String::from)
            .to_vec(),
        widths: vec![1, 1, 2],
        columns: 2,
    }
}
pub fn reminder_board() -> Board {
    Board {
        name: "Reminders".into(),
        cells: ["Water", "Breaks", "Quiet hours"]
            .map(String::from)
            .to_vec(),
        widths: vec![1, 1, 2],
        columns: 2,
    }
}
pub fn tools_board() -> Board {
    Board {
        name: "Utilities".into(),
        cells: ["Unit converter", "Word counter", "Keep Awake"]
            .map(String::from)
            .to_vec(),
        widths: vec![1, 1, 2],
        columns: 2,
    }
}
pub fn world_board() -> Board {
    Board {
        name: "World Time".into(),
        cells: ["World clocks", "Year progress", "Shared hours"]
            .map(String::from)
            .to_vec(),
        widths: vec![1, 1, 2],
        columns: 2,
    }
}
pub fn planner_board() -> Board {
    Board {
        name: "Daily Planner".into(),
        cells: ["Habits", "Daily three", "Workday", "Bills & renewals"]
            .map(String::from)
            .to_vec(),
        widths: vec![1; 4],
        columns: 2,
    }
}
pub fn system_board() -> Board {
    Board {
        name: "System Pulse".into(),
        cells: ["CPU cores", "Top memory", "Latency", "Public IP"]
            .map(String::from)
            .to_vec(),
        widths: vec![1; 4],
        columns: 2,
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
    #[serde(default)]
    pub source: Option<Source>,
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
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    Cpu,
    Memory,
    Power,
    Downloads,
    Agents,
    Windows,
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
pub fn parse(bytes: &[u8]) -> Option<Plugin> {
    if bytes.len() > 16384 {
        return None;
    }
    let p: Plugin =
        serde_json::from_slice(bytes.strip_prefix(&[239, 187, 191]).unwrap_or(bytes)).ok()?;
    (matches!((p.version, p.source), (1, None) | (2, Some(_)))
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
    pub import: Option<Board>,
    pub import_epoch: u64,
    pub themes: crate::themes::Library,
    pub index: usize,
    pub undo: Option<(usize, Board)>,
    pub store: crate::store::Store,
    pub hashes: crate::extensions::Grants,
    pub gallery_filter: usize,
    pub gallery_status: Option<&'static str>,
    pub insert: Option<usize>,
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
    fn old_layout_resizes_and_reflows() {
        let mut board: Board =
            serde_json::from_str(r#"{"name":"Old","cells":["A","B","C","D","E","F"]}"#).unwrap();
        board.normalize();
        assert_eq!(board.rows(3).len(), 2);
        board.widths[0] = 2;
        board.swap(0, 2);
        assert_eq!(board.widths[2], 2);
        assert_eq!(board.cells[2], "A");
        for cols in 1..=3 {
            let rows = board.rows(cols);
            assert!(
                rows.iter()
                    .all(|row| row.iter().map(|(_, n)| n).sum::<usize>() <= cols)
            );
            assert_eq!(
                rows.concat().iter().map(|v| v.0).collect::<Vec<_>>(),
                (0..6).collect::<Vec<_>>()
            );
        }
        for i in 6..MAX_WIDGETS {
            assert!(board.put(i, "Time".into()))
        }
        assert!(!board.put(MAX_WIDGETS, "Time".into()));
        assert!(board.put(0, "Focus".into()));
        assert_eq!(board.cells.len(), board.widths.len());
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
