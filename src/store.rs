//! Public GitHub catalogs. Automatic updates require explicit opt-in and a signed catalog.
use crate::{Bar, boards, extensions, plugins, publisher};
use gpui::Context;
use std::{io::Read, os::windows::process::CommandExt, path::Path, process::Command};
type Result<T> = std::result::Result<T, &'static str>;
#[derive(Default)]
pub struct Store {
    pub removal: Option<crate::removal::Removal>,
    pub confirm_restore: Option<(String, String)>,
    pub index: Option<publisher::Index>,
    pub next: Option<std::time::Instant>,
    pub summary: Option<(usize, usize)>,
    pub items: Vec<String>,
    pub review: Option<Review>,
    pub busy: bool,
    pub connected: bool,
}
pub struct Review {
    pub details: Option<crate::store_details::Details>,
    pub existing: bool,
    pub id: String,
    pub wasm: bool,
    pub data: Vec<u8>,
    pub source: String,
    pub title: String,
}
pub fn repo() -> String {
    std::env::var("RUSTBAR_STORE").unwrap_or_else(|_| "ersinkoc/RustBar".into())
}
pub(crate) fn get(url: &str) -> Result<Vec<u8>> {
    let path = std::path::PathBuf::from(std::env::var_os("SystemRoot").ok_or("Store unavailable")?)
        .join("System32/curl.exe");
    let response = Command::new(path)
        .args([
            "-q",
            "--globoff",
            "--fail",
            "--silent",
            "--max-time",
            "9",
            "--max-filesize",
            "131072",
            "--proto",
            "=https",
            "--url",
            url,
        ])
        .creation_flags(0x08000000)
        .output()
        .map_err(|_| "Store unavailable")?;
    if !response.status.success() || response.stdout.len() > extensions::LIMIT {
        return Err("Store unavailable");
    }
    Ok(response.stdout)
}
pub(crate) fn split(name: &str) -> Option<(&str, bool)> {
    let (id, ext) = name.rsplit_once('.')?;
    (plugins::valid_id(id) && matches!(ext, "json" | "wasm")).then_some((id, ext == "wasm"))
}
fn repository() -> Result<String> {
    let repo = repo();
    if repo.split('/').count() != 2 || !repo.split('/').all(plugins::valid_id) {
        return Err("Invalid repository");
    }
    Ok(repo)
}
pub fn list(floor: u64) -> Result<(Vec<String>, Option<publisher::Index>)> {
    if repository()? == publisher::OFFICIAL {
        let index = publisher::download(floor)?;
        let mut files: Vec<_> = index.files.keys().cloned().collect();
        files.sort_by_key(|name| !name.ends_with(".wasm"));
        return Ok((files, Some(index)));
    }
    #[derive(serde::Deserialize)]
    struct Entry {
        name: String,
        #[serde(rename = "type")]
        kind: String,
    }
    let body = get(&format!(
        "https://api.github.com/repos/{}/contents/examples/plugins?ref=main",
        repository()?
    ))?;
    let entries: Vec<Entry> = serde_json::from_slice(&body).map_err(|_| "Store unavailable")?;
    Ok((
        entries
            .into_iter()
            .filter(|e| e.kind == "file" && split(&e.name).is_some())
            .take(64)
            .map(|e| e.name)
            .collect(),
        None,
    ))
}
pub(crate) fn inspect(name: &str, data: Vec<u8>, source: String) -> Result<Review> {
    let (id, wasm) = split(name).ok_or("Invalid plugin name")?;
    let title = if wasm {
        if !extensions::valid(&data) {
            return Err("Invalid plugin");
        }
        id.to_string()
    } else {
        boards::parse(&data).ok_or("Invalid plugin")?.title
    };
    Ok(Review {
        details: None,
        existing: false,
        id: id.into(),
        wasm,
        data,
        source,
        title,
    })
}
fn fetch(name: &str, index: Option<&publisher::Index>) -> Result<Review> {
    split(name).ok_or("Invalid plugin name")?;
    let repo = repository()?;
    let data = get(&format!(
        "https://raw.githubusercontent.com/{repo}/main/examples/plugins/{name}"
    ))?;
    if repo == publisher::OFFICIAL {
        index
            .ok_or("Publisher verification failed")?
            .check(name, &data)?
    }
    let mut review = inspect(name, data, repo)?;
    review.details = crate::store_details::describe(name, &review, index);
    Ok(review)
}
pub fn local(path: &Path) -> Result<Review> {
    let file = std::fs::File::open(path).map_err(|_| "Invalid plugin")?;
    if !path
        .symlink_metadata()
        .is_ok_and(|m| m.is_file() && m.len() <= extensions::LIMIT as u64)
    {
        return Err("Invalid plugin");
    }
    let mut bytes = vec![];
    file.take(extensions::LIMIT as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "Invalid plugin")?;
    inspect(
        path.file_name()
            .and_then(|n| n.to_str())
            .ok_or("Invalid plugin name")?,
        bytes,
        "Local file".into(),
    )
}
enum Response {
    Widget(Review),
    Listing(
        Vec<String>,
        Option<publisher::Index>,
        Option<publisher::Updates>,
    ),
}
fn refresh(floor: u64, receipts: Option<publisher::Receipts>) -> Result<Response> {
    let (items, index) = list(floor)?;
    let updates = match (&index, receipts, boards::folder()) {
        (Some(i), Some(r), Some(dir)) => Some(publisher::apply(&dir, i, &r, |file| {
            let publisher = publisher::OFFICIAL;
            get(&format!(
                "https://raw.githubusercontent.com/{publisher}/main/examples/plugins/{file}"
            ))
        })),
        _ => None,
    };
    Ok(Response::Listing(items, index, updates))
}
impl Bar {
    pub fn tick_store(&mut self, cx: &mut Context<Self>) {
        if self.prefs.automatic_updates
            && !self.prefs.store_receipts.is_empty()
            && repo() == publisher::OFFICIAL
            && !self.workspace.store.busy
            && self.workspace.store.removal.is_none()
            && self.workspace.store.review.is_none()
            && self
                .workspace
                .store
                .next
                .is_none_or(|t| t <= std::time::Instant::now())
        {
            self.browse_store(None, cx);
        }
    }
    pub fn browse_store(&mut self, name: Option<String>, cx: &mut Context<Self>) {
        if self.workspace.store.busy || self.workspace.store.removal.is_some() {
            return;
        }
        let floor = self.prefs.catalog_revision;
        let current = self.workspace.store.index.clone();
        let receipts = self.prefs.automatic_updates.then(|| {
            let mut active = self.prefs.store_receipts.clone();
            active.retain(|file, _| !self.prefs.held_widgets.contains(file));
            active
        });
        if name.is_none() {
            self.workspace.store.next =
                Some(std::time::Instant::now() + std::time::Duration::from_secs(6 * 3600));
        }
        self.workspace.store.busy = true;
        self.workspace.gallery_status = None;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    match name {
                        Some(file) => fetch(&file, current.as_ref()).map(Response::Widget),
                        None => refresh(floor, receipts),
                    }
                })
                .await;
            let _ = this.update(cx, |bar, cx| {
                bar.finish_store(result);
                cx.notify()
            });
        })
        .detach()
    }
    fn finish_store(&mut self, result: Result<Response>) {
        let store = &mut self.workspace.store;
        store.busy = false;
        store.summary = None;
        match result {
            Ok(Response::Widget(review)) => {
                if self.tab == 14 && self.workspace.gallery_filter == 3 && store.review.is_none() {
                    store.review = Some(review)
                }
            }
            Ok(Response::Listing(items, index, updates)) => {
                store.items = items;
                store.connected = true;
                store.index = index;
                let mut save = false;
                if let Some(idx) = &store.index
                    && idx.revision > self.prefs.catalog_revision
                {
                    self.prefs.catalog_revision = idx.revision;
                    save = true
                }
                if let Some(updates) = updates {
                    store.summary = Some((updates.installed.len(), updates.blocked));
                    for (name, hash) in updates.installed {
                        self.register_change(name, hash);
                        save = true
                    }
                }
                if save {
                    self.save()
                }
            }
            Err(e) => self.workspace.gallery_status = Some(e),
        }
    }
    fn register_change(&mut self, name: String, hash: String) {
        if name.ends_with(".wasm") {
            self.workspace.gallery_status = Some("Updated WebAssembly · review to run");
        }
        self.prefs
            .record_widget(boards::folder().as_deref(), name, hash);
        self.workspace.store.confirm_restore = None;
    }
    pub fn restore_widget(&mut self, name: &str, wanted: &str, cx: &mut Context<Self>) {
        if self.workspace.store.busy
            || !self
                .prefs
                .versions
                .get(name)
                .is_some_and(|v| v.iter().any(|h| h == wanted))
        {
            return;
        }
        let pair = (name.to_owned(), wanted.to_owned());
        if self.workspace.store.confirm_restore.as_ref() != Some(&pair) {
            self.workspace.store.confirm_restore = Some(pair);
            cx.notify();
            return;
        }
        self.workspace.store.confirm_restore = None;
        let Some(current) = self.prefs.store_receipts.get(name).cloned() else {
            return;
        };
        let Some(dir) = boards::folder() else { return };
        self.workspace.store.busy = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let (file, hash) = pair.clone();
            let result = cx
                .background_executor()
                .spawn(async move { publisher::restore(&dir, &file, &current, &hash) })
                .await;
            let _ = this.update(cx, |bar, cx| {
                bar.workspace.store.busy = false;
                match result {
                    Ok(()) => {
                        bar.workspace.gallery_status = Some("Restored · updates paused");
                        bar.prefs.held_widgets.insert(pair.0.clone());
                        bar.register_change(pair.0, pair.1);
                        bar.save();
                    }
                    Err(e) => bar.workspace.gallery_status = Some(e),
                }
                cx.notify()
            });
        })
        .detach()
    }
    pub fn review_installed_wasm(&mut self, id: &str) {
        if self.workspace.store.busy || !plugins::valid_id(id) {
            return;
        }
        let Some(dir) = boards::folder() else { return };
        let name = format!("{id}.wasm");
        self.workspace.store.confirm_restore = None;
        match local(&dir.join(&name)) {
            Ok(mut review) => {
                review.existing = true;
                if self.prefs.store_receipts.get(&name) == Some(&extensions::digest(&review.data)) {
                    review.source = publisher::OFFICIAL.into();
                }
                self.workspace.store.review = Some(review);
            }
            Err(e) => self.workspace.gallery_status = Some(e),
        }
    }
    pub fn approve_widget(&mut self) -> Result<()> {
        let r = self.workspace.store.review.take().ok_or("Invalid plugin")?;
        let dir = boards::folder().ok_or("Install failed")?;
        if r.existing
            && !publisher::matches_file(
                &dir.join(format!("{}.wasm", r.id)),
                &extensions::digest(&r.data),
            )
        {
            return Err("Local changes preserved");
        }
        if !r.existing {
            plugins::save_file(&dir, &r.id, if r.wasm { "wasm" } else { "json" }, &r.data)?;
            let filename = format!("{}.{}", r.id, if r.wasm { "wasm" } else { "json" });
            if let Some(history) = self.prefs.versions.get_mut(&filename) {
                let hash = extensions::digest(&r.data);
                history.retain(|v| v != &hash);
                self.prefs
                    .archive_dates
                    .remove(&format!("{filename}/{hash}"));
            }
            self.prefs.held_widgets.remove(&filename);
            if r.source == publisher::OFFICIAL {
                self.prefs
                    .store_receipts
                    .insert(filename, extensions::digest(&r.data));
            } else {
                self.prefs.store_receipts.remove(&filename);
            }
        }
        if r.wasm {
            let key = extensions::key(&r.id);
            self.prefs
                .wasm_grants
                .insert(key.clone(), extensions::digest(&r.data));
            self.prefs.disabled_plugins.retain(|k| k != &key);
        }
        self.save();
        self.workspace.gallery_filter = 1;
        self.query.clear();
        Ok(())
    }
}
impl crate::settings::Settings {
    pub(crate) fn record_widget(&mut self, dir: Option<&Path>, name: String, hash: String) {
        if let Some(id) = name.strip_suffix(".wasm") {
            let key = extensions::key(id);
            self.wasm_grants.remove(&key);
            if !self.disabled_plugins.contains(&key) {
                self.disabled_plugins.push(key)
            }
        }
        if let Some(old) = self.store_receipts.insert(name.clone(), hash.clone()) {
            let versions = self.versions.entry(name.clone()).or_default();
            versions.retain(|h| h != &hash && h != &old);
            let time = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
            self.archive_dates.remove(&format!("{name}/{hash}"));
            self.archive_dates.insert(
                format!("{name}/{old}"),
                format!(
                    "{:04}-{:02}-{:02}  {:02}:{:02}",
                    time.wYear, time.wMonth, time.wDay, time.wHour, time.wMinute
                ),
            );
            versions.insert(0, old);
            if let Some(dir) = dir {
                for expired in versions.drain(versions.len().min(5)..) {
                    self.archive_dates.remove(&format!("{name}/{expired}"));
                    publisher::discard(dir, &name, &expired)
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Requires the published official catalog and public downloads"]
    fn published_daily_collection() {
        assert_eq!(repo(), publisher::OFFICIAL);
        let embedded = publisher::verify(include_bytes!("../examples/catalog.json"), 0).unwrap();
        let live = publisher::download(embedded.revision).unwrap();
        assert_eq!(live.revision, embedded.revision);
        assert_eq!(live.files, embedded.files);
        for name in live.files.keys() {
            let review = fetch(name, Some(&live)).unwrap_or_else(|e| panic!("{name}: {e}"));
            let d = review.details.unwrap();
            assert!(
                d.image.is_some() && d.notes.is_some() && d.revision == Some(live.revision),
                "{name}"
            );
        }
    }
    #[test]
    fn restrict_catalog_names() {
        for n in [
            "../bad.wasm",
            "x.json?query",
            "example.cmd",
            "x.exe",
            "a/b.json",
            "a..wasm",
        ] {
            assert!(split(n).is_none())
        }
        assert!(inspect("test.json", b"{}".into(), "demo".into()).is_err());
    }
    #[test]
    #[ignore = "Contacts the selected public GitHub catalog"]
    fn online_catalog() {
        let (names, index) = list(0).unwrap();
        assert!(!names.is_empty());
        for n in &names {
            let r = fetch(n, index.as_ref()).unwrap();
            eprintln!("Validated {} ({} bytes)", r.id, r.data.len())
        }
    }
}
