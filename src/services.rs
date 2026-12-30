//! User-enabled, read-only JSON endpoints. Never inherit curl config or pass credentials.
use crate::boards::{Catalog, Plugin};
use serde::Deserialize;
use std::{os::windows::process::CommandExt, path::Path, process::Command};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Feed {
    title: String,
    url: String,
    value: String,
    detail: Option<String>,
    progress: Option<String>,
}
fn valid_url(url: &str) -> bool {
    let Some(host) = url
        .strip_prefix("https://")
        .and_then(|v| v.split('/').next())
    else {
        return false;
    };
    !host.is_empty()
        && host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-'))
        && !url.contains(['\r', '\n', ' '])
}
fn project(feed: &Feed, document: &serde_json::Value) -> Option<Plugin> {
    let field = |pointer: &str| {
        let v = document.pointer(pointer)?;
        match v {
            serde_json::Value::String(text) => Some(text.chars().take(120).collect::<String>()),
            serde_json::Value::Number(_) | serde_json::Value::Bool(_) => Some(v.to_string()),
            _ => None,
        }
    };
    Some(Plugin {
        version: 1,
        source: None,
        title: feed.title.chars().take(48).collect(),
        value: field(&feed.value)?,
        detail: feed.detail.as_deref().and_then(field).unwrap_or_default(),
        progress: feed
            .progress
            .as_deref()
            .and_then(|k| document.pointer(k)?.as_u64())
            .map(|n| n.min(100) as u8),
        series: vec![],
        action: None,
    })
}
fn fetch(feed: &Feed) -> Option<Plugin> {
    if !valid_url(&feed.url) {
        return None;
    }
    let path = std::env::var_os("SystemRoot")
        .map(std::path::PathBuf::from)?
        .join("System32/curl.exe");
    let response = Command::new(path)
        .args([
            "-q",
            "--globoff",
            "--fail",
            "--silent",
            "--max-time",
            "6",
            "--max-filesize",
            "1048576",
            "--proto",
            "=https",
            "--url",
            &feed.url,
        ])
        .creation_flags(0x08000000)
        .output()
        .ok()?;
    if !response.status.success() {
        return None;
    }
    project(feed, &serde_json::from_slice(&response.stdout).ok()?)
}
pub fn refresh(path: &Path) -> (Catalog, usize) {
    let mut result = Catalog::new();
    let mut errors = 0;
    let Ok(items) = path.read_dir() else {
        return (result, 0);
    };
    for file in items.flatten().take(8) {
        if !file.file_type().is_ok_and(|f| f.is_file())
            || !file.path().extension().is_some_and(|ext| ext == "json")
        {
            continue;
        }
        let load = || {
            if file.metadata().ok()?.len() > 8192 {
                return None;
            }
            let bytes = std::fs::read(file.path()).ok()?;
            let config: Feed =
                serde_json::from_slice(bytes.strip_prefix(&[239, 187, 191]).unwrap_or(&bytes))
                    .ok()?;
            fetch(&config)
        };
        if let Some(plugin) = load() {
            result.insert(
                format!("service/{}", file.file_name().to_string_lossy()),
                plugin,
            );
        } else {
            errors += 1
        }
    }
    (result, errors)
}
#[test]
fn json_mapping() {
    let feed = Feed {
        title: "Build".into(),
        url: "https://example.org/api".into(),
        value: "/state".into(),
        detail: Some("/jobs/0".into()),
        progress: Some("/percent".into()),
    };
    let plugin = project(
        &feed,
        &serde_json::json!({"state":"ready","jobs":["check"],"percent":38}),
    )
    .unwrap();
    assert_eq!(plugin.detail, "check");
    assert_eq!(plugin.progress, Some(38));
    assert!(valid_url(&feed.url));
    assert!(!valid_url("https://user@example.com/"));
    assert!(!valid_url("file:///data"))
}
