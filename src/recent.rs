//! Session-only file references. Never change, move, launch or delete a source file.
use crate::Bar;
use gpui::Context;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime},
};
use windows::{
    Win32::{
        Foundation::HWND,
        System::{Com::IDataObject, Ole::DROPEFFECT_COPY},
        UI::Shell::*,
    },
    core::HSTRING,
};

const LIFE: Duration = Duration::from_secs(600);
#[derive(Clone, Copy, PartialEq, Eq)]
struct Stamp {
    modified: SystemTime,
    bytes: u64,
    shot: bool,
}
#[derive(Clone)]
pub struct File {
    pub path: PathBuf,
    pub bytes: u64,
    pub shot: bool,
    pub since: Instant,
}
type Files = BTreeMap<PathBuf, Stamp>;
#[derive(Default)]
pub struct Shelf {
    pub files: Vec<File>,
    pub sources: usize,
    pub busy: bool,
    next: Option<Instant>,
    epoch: u64,
    previous: Option<Files>,
    pending: Files,
    started: Option<SystemTime>,
    folders: [Option<PathBuf>; 2],
}
fn scan_dir(root: &Path, shot: bool, files: &mut Files) -> std::io::Result<()> {
    for entry in root.read_dir()?.flatten() {
        let path = entry.path();
        let ext = path
            .extension()
            .unwrap_or_default()
            .to_string_lossy()
            .to_ascii_lowercase();
        if entry.file_name().to_string_lossy().starts_with('.')
            || matches!(
                ext.as_str(),
                "tmp"
                    | "temp"
                    | "part"
                    | "crdownload"
                    | "opdownload"
                    | "download"
                    | "partial"
                    | "aria2"
                    | "ini"
            )
            || shot && !matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "webp" | "jxr")
        {
            continue;
        }
        let Ok(m) = entry.metadata() else { continue };
        if !m.is_file() || m.is_symlink() || m.len() == 0 {
            continue;
        }
        let Ok(modified) = m.modified() else { continue };
        files.insert(
            path,
            Stamp {
                modified,
                bytes: m.len(),
                shot,
            },
        );
    }
    Ok(())
}
fn scan() -> (Files, [Option<PathBuf>; 2]) {
    let mut files = Files::new();
    let mut folders = [None, None];
    for (id, shot) in [(&FOLDERID_Downloads, false), (&FOLDERID_Screenshots, true)] {
        let Ok(ptr) = (unsafe { SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None) }) else {
            continue;
        };
        let path = unsafe { crate::downloads::take_string(ptr) };
        if !path.is_empty() && scan_dir(Path::new(&path), shot, &mut files).is_ok() {
            folders[usize::from(shot)] = Some(PathBuf::from(path))
        }
    }
    (files, folders)
}
impl Shelf {
    pub fn reset(&mut self) {
        *self = Self {
            epoch: self.epoch.wrapping_add(1),
            ..Default::default()
        }
    }
    fn update(&mut self, rows: Files, now: Instant) -> bool {
        let mut arrived = false;
        self.files
            .retain(|v| now.duration_since(v.since) < LIFE && rows.contains_key(&v.path));
        if let Some(old) = &self.previous {
            self.pending.retain(|p, _| rows.contains_key(p));
            for (path, stamp) in &rows {
                if old.get(path) != Some(stamp) {
                    self.files.retain(|v| v.path != *path);
                    if !old.contains_key(path)
                        || self.pending.contains_key(path)
                        || self.started.is_some_and(|t| stamp.modified >= t)
                    {
                        self.pending.insert(path.clone(), *stamp);
                    }
                } else if self.pending.remove(path) == Some(*stamp) {
                    self.files.insert(
                        0,
                        File {
                            path: path.clone(),
                            shot: stamp.shot,
                            bytes: stamp.bytes,
                            since: now,
                        },
                    );
                    arrived = true;
                }
            }
        }
        self.files
            .sort_by_key(|v| std::cmp::Reverse((v.since, rows.get(&v.path).map(|s| s.modified))));
        self.files.truncate(12);
        self.previous = Some(rows);
        arrived
    }
}
impl Bar {
    pub fn poll_shelf(&mut self, cx: &mut Context<Self>) {
        let shelf = &mut self.tools.recent;
        if !self.prefs.dynamic_shelf
            || shelf.busy
            || shelf.next.is_some_and(|t| t > Instant::now())
            || std::env::args().any(|a| matches!(a.as_str(), "--no-downloads" | "--visual-test"))
        {
            return;
        }
        shelf.busy = true;
        shelf.started.get_or_insert_with(SystemTime::now);
        let epoch = shelf.epoch;
        // Only the small card list stays on the UI thread during a scan.
        let mut next = Shelf {
            previous: shelf.previous.take(),
            pending: std::mem::take(&mut shelf.pending),
            started: shelf.started,
            folders: shelf.folders.clone(),
            files: shelf.files.clone(),
            ..Default::default()
        };
        cx.spawn(async move |this, cx| {
            let (mut next, stamp, arrived) = cx
                .background_executor()
                .spawn(async move {
                    let (rows, folders) = scan();
                    let stamp = Instant::now();
                    // Recovered or redirected folders get a new silent baseline.
                    if next.folders != folders {
                        if let Some(old) = &mut next.previous {
                            for (path, entry) in &rows {
                                let i = usize::from(entry.shot);
                                if next.folders[i] != folders[i] {
                                    old.insert(path.clone(), *entry);
                                    next.pending.remove(path);
                                }
                            }
                        }
                        next.folders = folders;
                    }
                    next.sources = next.folders.iter().flatten().count();
                    let arrived = next.update(rows, stamp);
                    (next, stamp, arrived)
                })
                .await;
            let _ = this.update(cx, |bar, cx| {
                let shelf = &mut bar.tools.recent;
                if epoch != shelf.epoch {
                    return;
                }
                next.files.retain(|v| {
                    v.since == stamp
                        || shelf
                            .files
                            .iter()
                            .any(|f| f.path == v.path && f.since == v.since)
                });
                next.next = Some(Instant::now() + Duration::from_secs(4));
                next.epoch = epoch;
                *shelf = next;
                if arrived && !(bar.expanded && bar.tab == 6) {
                    bar.note(bar.tr("New files on Shelf").into())
                }
                cx.notify()
            });
        })
        .detach();
    }
}

fn object(path: &Path) -> windows::core::Result<IDataObject> {
    unsafe {
        let item: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(path.as_os_str()), None)?;
        item.BindToHandler(None, &BHID_DataObject)
    }
}
pub fn drag(hwnd: HWND, path: &Path) -> windows::core::Result<()> {
    let data = object(path)?;
    unsafe {
        SHDoDragDrop(Some(hwnd), &data, None, DROPEFFECT_COPY)?;
    }
    Ok(())
}

#[cfg(feature = "visual-tests")]
pub fn sample() -> Shelf {
    let mut s = Shelf {
        sources: 2,
        ..Default::default()
    };
    for (name, bytes, shot) in [
        ("Release notes.pdf", 865280, false),
        ("Screenshot 1024.png", 2840772, true),
        ("Motion kit.zip", 18922304, false),
    ] {
        s.files.push(File {
            path: PathBuf::from(r"D:\Studio").join(name),
            bytes,
            shot,
            since: Instant::now(),
        })
    }
    s
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stable_generation_and_dismissal() {
        let now = Instant::now();
        let mut shelf = Shelf::default();
        let one = |bytes| {
            BTreeMap::from([(
                PathBuf::from("demo.zip"),
                Stamp {
                    bytes,
                    modified: SystemTime::now() - LIFE,
                    shot: false,
                },
            )])
        };
        let base = one(8);
        assert!(!shelf.update(base.clone(), now));
        assert!(!shelf.update(base, now));
        shelf.update(Files::new(), now);
        assert!(!shelf.update(one(12), now));
        let final_file = one(24);
        assert!(!shelf.update(final_file.clone(), now));
        assert!(shelf.update(final_file.clone(), now));
        assert_eq!(shelf.files[0].bytes, 24);
        shelf.files.clear();
        assert!(!shelf.update(final_file.clone(), now));
        shelf.update(Files::new(), now);
        shelf.update(final_file.clone(), now);
        shelf.update(final_file.clone(), now);
        shelf.update(final_file, now + LIFE);
        assert!(shelf.files.is_empty());
    }
    #[test]
    fn isolated_file_transfer() {
        use windows::Win32::System::Ole::{OleInitialize, OleUninitialize};
        let dir = std::env::temp_dir().join(format!(
            "RustBar-transfer-{}-{}",
            std::process::id(),
            crate::quota::now()
        ));
        std::fs::create_dir(&dir).unwrap();
        let tmp = dir.join("sample.png.crdownload");
        let png = dir.join("sample.png");
        std::fs::write(&tmp, b"demo").unwrap();
        let mut files = Files::new();
        scan_dir(&dir, false, &mut files).unwrap();
        assert!(files.is_empty());
        std::fs::rename(&tmp, &png).unwrap();
        scan_dir(&dir, true, &mut files).unwrap();
        assert!(files[&png].shot);
        unsafe {
            OleInitialize(None).unwrap();
            {
                use windows::Win32::System::{
                    Com::{DVASPECT_CONTENT, FORMATETC, TYMED_HGLOBAL},
                    Ole::{CF_HDROP, ReleaseStgMedium},
                };
                let data = object(&png).unwrap();
                let format = FORMATETC {
                    cfFormat: CF_HDROP.0,
                    dwAspect: DVASPECT_CONTENT.0,
                    lindex: -1,
                    tymed: TYMED_HGLOBAL.0 as _,
                    ..Default::default()
                };
                let mut medium = data.GetData(&format).unwrap();
                let mut path = vec![0u16; 32768];
                let n = DragQueryFileW(HDROP(medium.u.hGlobal.0), 0, Some(&mut path));
                ReleaseStgMedium(&mut medium);
                use std::os::windows::ffi::OsStringExt;
                assert!(n > 0 && (n as usize) < path.len());
                // Shell can expand an 8.3 profile component in the temporary directory.
                let returned = PathBuf::from(std::ffi::OsString::from_wide(&path[..n as usize]));
                assert_eq!(
                    std::fs::canonicalize(returned).unwrap(),
                    std::fs::canonicalize(&png).unwrap()
                );
            }
            OleUninitialize()
        }
        assert_eq!(std::fs::read(&png).unwrap(), b"demo");
        std::fs::remove_file(png).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
}
