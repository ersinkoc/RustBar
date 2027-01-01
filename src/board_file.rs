//! Versioned layout exchange. Files carry widget identifiers, never widget code or grants.
use crate::boards::{BUILTINS, Board, MAX_WIDGETS};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
};

const LIMIT: u64 = 64 * 1024;
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Layout {
    version: u8,
    name: String,
    columns: usize,
    cells: Vec<String>,
    widths: Vec<usize>,
}
fn text(s: &str, max: usize) -> bool {
    !s.trim().is_empty() && s.chars().count() <= max && !s.chars().any(char::is_control)
}
fn widget(s: &str) -> bool {
    BUILTINS.contains(&s)
        || ["plugin/", "service/"].iter().any(|prefix| {
            s.strip_prefix(prefix).is_some_and(|id| {
                text(id, 255) && !id.contains(['/', '\\']) && !matches!(id, "." | "..")
            })
        })
}
pub fn decode(bytes: &[u8]) -> Option<Board> {
    if bytes.len() > LIMIT as usize {
        return None;
    }
    let v: Layout = serde_json::from_slice(bytes).ok()?;
    if v.version != 1
        || !text(&v.name, 24)
        || !(2..=3).contains(&v.columns)
        || v.cells.len() > MAX_WIDGETS
        || v.cells.len() != v.widths.len()
        || !v.widths.iter().all(|n| (1..=3).contains(n))
        || !v.cells.iter().all(|s| widget(s))
    {
        return None;
    }
    Some(Board {
        name: v.name.trim().to_owned(),
        columns: v.columns,
        cells: v.cells,
        widths: v.widths,
    })
}
pub fn load(path: &Path) -> Option<Board> {
    let mut bytes = Vec::new();
    if !path.is_file() {
        return None;
    }
    fs::File::open(path)
        .ok()?
        .take(LIMIT + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    decode(&bytes)
}
fn encode(b: Board) -> Option<Vec<u8>> {
    let bytes = serde_json::to_vec_pretty(&Layout {
        version: 1,
        name: b.name,
        columns: b.columns,
        cells: b.cells,
        widths: b.widths,
    })
    .ok()?;
    decode(&bytes)?;
    Some(bytes)
}
pub fn export(board: Board) -> Option<PathBuf> {
    let dir = crate::boards::folder()?.parent()?.join("Boards");
    let bytes = encode(board)?;
    fs::create_dir_all(&dir).ok()?;
    let time = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_nanos();
    let path = dir.join(format!("Board-{time}.rustbar-board"));
    let mut file = fs::File::create_new(&path).ok()?;
    if file
        .write_all(&bytes)
        .and_then(|_| file.sync_all())
        .is_err()
    {
        drop(file);
        let _ = fs::remove_file(path);
        return None;
    }
    Some(dir)
}
pub fn destination(name: &str, existing: &[Board]) -> String {
    let mut candidate = name.to_owned();
    for i in 2.. {
        if !existing
            .iter()
            .any(|b| b.name.trim().to_lowercase() == candidate.to_lowercase())
        {
            break;
        }
        let suffix = format!(" ({i})");
        candidate = name.chars().take(24 - suffix.len()).collect::<String>() + &suffix;
    }
    candidate
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn utility_layout_omits_text_and_power_state() {
        let board = crate::boards::tools_board();
        let bytes = encode(board.clone()).unwrap();
        let copy = decode(&bytes).unwrap();
        assert_eq!(copy.cells, board.cells);
        assert_eq!(copy.rows(2), vec![vec![(0, 1), (1, 1)], vec![(2, 2)]]);
        let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        for key in ["text", "input", "minutes", "end", "screen"] {
            assert!(value.get(key).is_none())
        }
    }
    #[test]
    fn world_layout_keeps_location_preferences_local() {
        let board = crate::boards::world_board();
        let bytes = encode(board.clone()).unwrap();
        let copy = decode(&bytes).unwrap();
        assert_eq!(copy.cells, board.cells);
        assert_eq!(copy.rows(2), vec![vec![(0, 1), (1, 1)], vec![(2, 2)]]);
        assert!(!String::from_utf8(bytes).unwrap().contains("zones"));
    }
    #[test]
    fn planner_layout_excludes_personal_records() {
        let template = crate::boards::planner_board();
        let data = encode(template.clone()).unwrap();
        let board = decode(&data).unwrap();
        assert_eq!(board.cells, template.cells);
        let object: serde_json::Value = serde_json::from_slice(&data).unwrap();
        assert_eq!(object.as_object().unwrap().len(), 5);
        for key in ["habits", "tasks", "bills", "planner"] {
            assert!(object.get(key).is_none())
        }
    }
    #[test]
    fn system_board_has_only_layout_data() {
        let board = crate::boards::system_board();
        let data = encode(board.clone()).unwrap();
        let copy = decode(&data).unwrap();
        assert_eq!(copy.cells, board.cells);
        assert_eq!(copy.rows(2).len(), 2);
        assert!(!String::from_utf8(data).unwrap().contains("https://"));
    }
    #[test]
    fn layout_round_trip_and_collision() {
        let mut b = Board::new(
            "Studio",
            [
                "Time",
                "plugin/wasm:sample",
                "System",
                "Tasks",
                "Calendar",
                "service/weather.json",
            ],
        );
        b.widths[0] = 3;
        let copy = decode(&encode(b.clone()).unwrap()).unwrap();
        assert_eq!(b.cells, copy.cells);
        assert_eq!(b.widths, copy.widths);
        assert_eq!(destination("studio", &[b]), "studio (2)");
    }
    #[test]
    fn invalid_layouts_are_rejected_before_review() {
        let valid = r#"{"version":1,"name":"Studio","columns":3,"cells":["Time"],"widths":[1]}"#;
        for bad in [
            valid.replace("Time", "plugin/../data"),
            valid.replace("Time", ""),
            valid.replace("[1]", "[]"),
            valid.replace("[1]", "[0]"),
            valid.replace(":3", ":8"),
            valid.replace(":1", ":2"),
            valid.replace("}", ",\"command\":\"run\"}"),
        ] {
            assert!(decode(bad.as_bytes()).is_none());
        }
        assert!(decode(&vec![0; 65537]).is_none());
    }
}
