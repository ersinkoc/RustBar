//! Only the reviewed file and explicitly selected, verified snapshots are removable.
use crate::{Bar, boards, extensions, publisher, settings::Settings, store};
use std::path::Path;
const CHANGED: &str = "Local changes preserved";
#[derive(Clone, PartialEq)]
pub struct Removal {
    pub key: String,
    pub name: String,
    hash: String,
    pub boards: Vec<String>,
    pub pinned: bool,
    pub approved: bool,
    pub backups: Vec<String>,
    pub keep: bool,
}
impl Removal {
    pub fn review(dir: &Path, s: &Settings, key: &str) -> Result<Self, &'static str> {
        let id = key.strip_prefix("plugin/").ok_or(CHANGED)?;
        let name = id
            .strip_prefix("wasm:")
            .map_or_else(|| format!("{id}.json"), |id| format!("{id}.wasm"));
        store::split(&name).ok_or(CHANGED)?;
        let path = dir.join(&name);
        if !dir
            .symlink_metadata()
            .is_ok_and(|m| m.is_dir() && !m.is_symlink())
            || !path
                .symlink_metadata()
                .is_ok_and(|m| m.is_file() && m.len() <= extensions::LIMIT as u64)
        {
            return Err(CHANGED);
        }
        let hash = extensions::digest(&std::fs::read(path).map_err(|_| CHANGED)?);
        if s.store_receipts.get(&name).is_some_and(|v| v != &hash) {
            return Err(CHANGED);
        }
        let backups = s.versions.get(&name).cloned().unwrap_or_default();
        Ok(Self {
            key: key.into(),
            name,
            hash,
            boards: s
                .boards
                .iter()
                .filter(|b| b.cells.iter().any(|c| c == key))
                .map(|b| b.name.clone())
                .collect(),
            pinned: s.spotlight.as_deref() == Some(key),
            approved: s.wasm_grants.contains_key(key),
            backups,
            keep: true,
        })
    }
    fn apply(
        &self,
        dir: &Path,
        s: &mut Settings,
        save: impl FnOnce(&Settings) -> std::io::Result<()>,
    ) -> Result<(), &'static str> {
        let mut current = Self::review(dir, s, &self.key)?;
        current.keep = self.keep;
        if current != *self {
            return Err(CHANGED);
        }
        let mut next = s.clone();
        for board in &mut next.boards {
            for i in (0..board.cells.len()).rev() {
                if board.cells[i] == self.key {
                    board.cells.remove(i);
                    if i < board.widths.len() {
                        board.widths.remove(i);
                    }
                }
            }
        }
        if self.pinned {
            next.spotlight = None
        }
        next.disabled_plugins.retain(|v| v != &self.key);
        next.wasm_grants.remove(&self.key);
        next.store_receipts.remove(&self.name);
        next.held_widgets.remove(&self.name);
        if !self.keep {
            next.versions.remove(&self.name);
            for h in &self.backups {
                next.archive_dates.remove(&format!("{}/{h}", self.name));
            }
        }
        let path = dir.join(&self.name);
        let staged = path.with_extension(format!("{}.removing", std::process::id()));
        if !matches!(staged.try_exists(), Ok(false)) {
            return Err(CHANGED);
        }
        std::fs::rename(&path, &staged).map_err(|_| CHANGED)?;
        if !publisher::matches_file(&staged, &self.hash) || save(&next).is_err() {
            if !path.exists() {
                let _ = std::fs::rename(staged, path);
            }
            return Err("Could not save preferences");
        }
        *s = next;
        if !self.keep {
            for hash in &self.backups {
                publisher::discard(dir, &self.name, hash)
            }
        }
        std::fs::remove_file(staged).map_err(|_| CHANGED)
    }
}
impl Bar {
    pub fn review_removal(&mut self, key: &str) {
        if self.workspace.store.busy {
            return;
        }
        self.workspace.gallery_status = None;
        match boards::folder()
            .ok_or(CHANGED)
            .and_then(|d| Removal::review(&d, &self.prefs, key))
        {
            Ok(review) => self.workspace.store.removal = Some(review),
            Err(msg) => self.workspace.gallery_status = Some(msg),
        }
    }
    pub fn remove_reviewed(&mut self) {
        if self.workspace.store.busy {
            return;
        }
        let Some(review) = self.workspace.store.removal.take() else {
            return;
        };
        let result = boards::folder()
            .ok_or(CHANGED)
            .and_then(|dir| review.apply(&dir, &mut self.prefs, Settings::save));
        match result {
            Ok(()) => {
                self.workspace.catalog.remove(&review.key);
                self.workspace.hashes.remove(&review.key);
                self.workspace.undo = None;
                self.workspace.picker = None;
                self.workspace.insert = None;
                self.workspace.store.confirm_restore = None;
                self.workspace.gallery_status = Some("Widget removed")
            }
            Err(msg) => self.workspace.gallery_status = Some(msg),
        }
    }
}
#[test]
fn removal_checks_impact_and_preserves_neighbors() {
    for keep in [true, false] {
        let dir = std::env::temp_dir().join(format!("rb-remove-{}-{keep}", std::process::id()));
        let archive = dir.join(".versions/a.wasm");
        std::fs::create_dir_all(&archive).unwrap();
        let file = dir.join("a.wasm");
        let key = "plugin/wasm:a";
        let hash = extensions::digest(b"snapshot");
        std::fs::write(&file, b"widget").unwrap();
        std::fs::write(archive.join(&hash), b"snapshot").unwrap();
        std::fs::write(archive.join("notes"), b"keep").unwrap();
        let mut s = Settings {
            spotlight: Some(key.into()),
            ..Default::default()
        };
        s.boards[0].cells = vec![key.into(), "Time".into(), key.into()];
        s.boards[0].widths = vec![1, 3, 2];
        s.wasm_grants
            .insert(key.into(), extensions::digest(b"widget"));
        s.versions.insert("a.wasm".into(), vec![hash.clone()]);
        assert!(Removal::review(&dir, &s, "plugin/../a").is_err());
        let mut plan = Removal::review(&dir, &s, key).unwrap();
        plan.keep = keep;
        assert!(plan.approved && plan.pinned && plan.boards.len() == 1);
        std::fs::write(&file, b"changed").unwrap();
        assert!(plan.apply(&dir, &mut s, |_| Ok(())).is_err());
        std::fs::write(&file, b"widget").unwrap();
        assert!(
            plan.apply(&dir, &mut s, |_| Err(
                std::io::ErrorKind::PermissionDenied.into()
            ))
            .is_err()
        );
        assert!(file.exists() && s.spotlight.is_some());
        plan.apply(&dir, &mut s, |_| Ok(())).unwrap();
        assert!(!file.exists() && s.spotlight.is_none() && s.wasm_grants.is_empty());
        assert_eq!(s.boards[0].cells, ["Time"]);
        assert_eq!(s.boards[0].widths, [3]);
        assert_eq!(archive.join(hash).exists(), keep);
        assert!(archive.join("notes").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
