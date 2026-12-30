//! Declarative local widget packs. No shell, executable or network permissions.
use crate::{
    Bar,
    boards::{self, Plugin, Source},
};
use std::{
    io::{Read, Write},
    path::Path,
};

pub const PACKS: [(&str, &[u8]); 6] = [
    (
        "rustbar-cpu",
        include_bytes!("../examples/plugins/rustbar-cpu.json"),
    ),
    (
        "rustbar-downloads",
        include_bytes!("../examples/plugins/rustbar-downloads.json"),
    ),
    (
        "rustbar-agents",
        include_bytes!("../examples/plugins/rustbar-agents.json"),
    ),
    (
        "rustbar-power",
        include_bytes!("../examples/plugins/rustbar-power.json"),
    ),
    (
        "rustbar-memory",
        include_bytes!("../examples/plugins/rustbar-memory.json"),
    ),
    (
        "rustbar-windows",
        include_bytes!("../examples/plugins/rustbar-windows.json"),
    ),
];

pub fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 80
        && id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
}
fn create(dir: &Path, id: &str, data: &[u8]) -> Result<(String, Plugin), &'static str> {
    if !valid_id(id) {
        return Err("Invalid plugin name");
    }
    let plugin = boards::parse(data).ok_or("Invalid plugin")?;
    save_file(dir, id, "json", data)?;
    Ok((format!("plugin/{id}"), plugin))
}
pub fn save_file(dir: &Path, id: &str, ext: &str, data: &[u8]) -> Result<(), &'static str> {
    if !valid_id(id) || !matches!(ext, "json" | "wasm") {
        return Err("Invalid plugin name");
    }
    std::fs::create_dir_all(dir).map_err(|_| "Install failed")?;
    let file = dir.join(format!("{id}.{ext}"));
    let mut output = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&file)
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::AlreadyExists {
                "Already installed"
            } else {
                "Install failed"
            }
        })?;
    if output.write_all(data).and_then(|_| output.flush()).is_err() {
        drop(output);
        let _ = std::fs::remove_file(file);
        return Err("Install failed");
    }
    Ok(())
}

pub fn import(path: &Path) -> Result<(String, Plugin), &'static str> {
    if path.extension().and_then(|e| e.to_str()) != Some("json")
        || !path
            .symlink_metadata()
            .is_ok_and(|m| m.is_file() && m.len() <= 16384)
    {
        return Err("Invalid plugin");
    }
    let id = path
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or("Invalid plugin name")?;
    let mut data = Vec::new();
    std::fs::File::open(path)
        .and_then(|f| f.take(16385).read_to_end(&mut data))
        .map_err(|_| "Install failed")?;
    create(&boards::folder().ok_or("Install failed")?, id, &data)
}

impl Bar {
    pub fn plugin_title(&self, key: &str, p: &Plugin) -> String {
        let defaults = [
            "CPU history",
            "Download monitor",
            "Agent sessions",
            "Power status",
            "Memory load",
            "Window groups",
        ];
        if let Some(i) = PACKS
            .iter()
            .position(|(id, _)| key.strip_prefix("plugin/") == Some(*id))
            && p.title == defaults[i]
        {
            return self.tr(defaults[i]).into();
        }
        p.title.clone()
    }
    pub fn install_pack(&mut self, idx: usize) {
        let Some((id, data)) = PACKS.get(idx) else {
            return;
        };
        let result = boards::folder()
            .ok_or("Install failed")
            .and_then(|dir| create(&dir, id, data));
        self.plugin_result(result)
    }
    pub fn plugin_result(&mut self, result: Result<(String, Plugin), &'static str>) {
        self.workspace.gallery_status = Some(match result {
            Ok((key, value)) => {
                self.workspace.catalog.insert(key, value);
                self.refresh_local_widgets();
                "Installed"
            }
            Err(msg) => msg,
        });
    }
    pub fn refresh_local_widgets(&mut self) {
        let mut updates = vec![];
        for (key, plugin) in &self.workspace.catalog {
            if plugin.source.is_some() && !self.prefs.disabled_plugins.contains(key) {
                let mut p = plugin.clone();
                self.fill_widget(&mut p);
                updates.push((key.clone(), p));
            }
        }
        self.workspace.catalog.extend(updates)
    }
    pub fn fill_widget(&self, p: &mut Plugin) {
        let Some(source) = p.source else { return };
        p.progress = None;
        p.series.clear();
        p.detail.clear();
        p.value = match source {
            Source::Cpu => {
                p.series = self.history.to_vec();
                p.detail = "CPU   /   40 s".into();
                self.state.usage.map_or("—".into(), |v| format!("{v}%"))
            }
            Source::Memory => {
                p.series = self.ram_history.to_vec();
                p.detail = self.tr("Memory").into();
                format!("{}%", self.state.ram)
            }
            Source::Power => {
                let status = &self.tools.controls;
                p.detail = self.tr(status.power_label()).into();
                p.progress = status.battery;
                status.battery.map_or("—".into(), |v| format!("{v}%"))
            }
            Source::Downloads => {
                let entries = &self.tools.downloads.items;
                if let Some(t) = entries
                    .iter()
                    .find(|t| t.active())
                    .or_else(|| entries.first())
                {
                    p.detail = self.tr(t.state).into();
                    p.progress = t.percent().map(|n| n as u8);
                    p.progress
                        .map_or_else(|| crate::downloads::bytes(t.bytes), |n| format!("{n}%"))
                } else {
                    p.detail = self.tr("No downloads detected").into();
                    "0".into()
                }
            }
            Source::Agents => {
                let sessions = &self.tools.agents;
                if let Some(t) = sessions.iter().find(|a| !a.ended) {
                    p.series = t.history.to_vec()
                }
                p.detail = self.tr("Open sessions").into();
                sessions.iter().filter(|a| !a.ended).count().to_string()
            }
            Source::Windows => {
                p.detail = format!(
                    "{} {}",
                    self.tools.groups.order.len(),
                    self.tr("App groups")
                );
                self.state.tasks.len().to_string()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_invalid_manifests_before_writing() {
        let folder = std::env::temp_dir().join(format!(
            "RustBar-packs-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        assert!(create(&folder, "../test", PACKS[0].1).is_err());
        assert!(
            create(
                &folder,
                "bad",
                br#"{"version":2,"title":"Bad","value":"","source":"exec"}"#
            )
            .is_err()
        );
        assert!(!folder.exists());
        for (id, bytes) in PACKS {
            assert!(create(&folder, id, bytes).unwrap().1.source.is_some());
            assert!(create(&folder, id, PACKS[1].1).is_err());
            let file = folder.join(format!("{id}.json"));
            assert_eq!(std::fs::read(&file).unwrap(), bytes);
            std::fs::remove_file(file).unwrap();
        }
        std::fs::remove_dir(folder).unwrap();
    }
}
