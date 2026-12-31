//! Signed application releases. The catalog key cannot authorize executables.
use crate::{Bar, extensions::digest, publisher, settings::atomic_write};
use gpui::Context;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Read,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};
type Result<T> = std::result::Result<T, &'static str>;
const BASE: &str = "https://github.com/ersinkoc/RustBar/releases";
const KEY: &str = include_str!("../packaging/update-public.hex");
const CURRENT: &str = env!("CARGO_PKG_VERSION");
const BAD: &str = "Update verification failed";
const IO: &str = "Update storage unavailable";
const NET: &str = "Could not download update";
const CACHE: &str = ".rustbar-update";
const RECEIPT: &str = ".rustbar-install.json";
const MAX: u64 = 256 * 1024 * 1024;

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Release {
    product: String,
    platform: String,
    version: String,
    size: u64,
    sha256: String,
}
#[derive(Deserialize, Serialize)]
struct Record {
    repository: String,
    version: String,
    sha256: String,
}
fn version(s: &str) -> Result<[u32; 3]> {
    let mut parts = s.split('.');
    let mut values = [0; 3];
    for n in &mut values {
        let v = parts.next().ok_or(BAD)?;
        *n = v.parse::<u32>().map_err(|_| BAD)?;
        if v != n.to_string() {
            return Err(BAD);
        }
    }
    if parts.next().is_some() {
        return Err(BAD);
    }
    Ok(values)
}
fn verify(bytes: &[u8], key: &str) -> Result<Release> {
    let payload = publisher::authenticated_with(bytes, key).map_err(|_| BAD)?;
    let r: Release = serde_json::from_str(&payload).map_err(|_| BAD)?;
    version(&r.version)?;
    if r.product != publisher::OFFICIAL
        || r.platform != "windows-x64"
        || !(1..=MAX).contains(&r.size)
        || r.sha256.len() != 64
        || !r.sha256.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err(BAD);
    }
    Ok(r)
}
fn hash(path: &Path) -> Result<String> {
    use sha2::{Digest, Sha256};
    let meta = path.symlink_metadata().map_err(|_| IO)?;
    if !meta.is_file() || meta.len() > MAX {
        return Err(BAD);
    }
    let mut file = fs::File::open(path).map_err(|_| IO)?.take(MAX + 1);
    let mut sha = Sha256::new();
    let mut buf = [0; 65536];
    loop {
        let n = file.read(&mut buf).map_err(|_| IO)?;
        if n == 0 {
            break;
        }
        sha.update(&buf[..n]);
    }
    use std::fmt::Write;
    let mut hex = String::with_capacity(64);
    for b in sha.finalize() {
        write!(hex, "{b:02x}").unwrap();
    }
    Ok(hex)
}
fn matches(path: &Path, r: &Release) -> bool {
    path.metadata().is_ok_and(|m| m.len() == r.size) && hash(path).is_ok_and(|s| s == r.sha256)
}
fn root() -> Result<PathBuf> {
    let exe = std::env::current_exe().map_err(|_| IO)?;
    if !exe
        .file_name()
        .is_some_and(|s| s.eq_ignore_ascii_case("rustbar.exe"))
    {
        return Err(IO);
    }
    exe.parent().map(Path::to_owned).ok_or(IO)
}
fn cache(root: &Path) -> Result<PathBuf> {
    let path = root.join(CACHE);
    fs::create_dir_all(&path).map_err(|_| IO)?;
    if !path
        .symlink_metadata()
        .is_ok_and(|m| m.is_dir() && !m.is_symlink())
    {
        return Err(IO);
    }
    Ok(path)
}
fn metadata(path: &Path) -> Result<Vec<u8>> {
    if !path
        .symlink_metadata()
        .is_ok_and(|m| m.is_file() && m.len() <= 16384)
    {
        return Err(BAD);
    }
    fs::read(path).map_err(|_| IO)
}
fn part(dir: &Path, r: &Release) -> PathBuf {
    dir.join(format!("{}.part", r.sha256))
}
fn save(path: &Path, bytes: &[u8]) -> Result<()> {
    atomic_write(path, bytes).map_err(|_| IO)
}
fn curl(url: &str, limit: u64, seconds: u32) -> Result<Command> {
    let mut c = Command::new(
        PathBuf::from(std::env::var_os("SystemRoot").ok_or(NET)?).join("System32/curl.exe"),
    );
    c.creation_flags(0x08000000).args([
        "-q",
        "--globoff",
        "--silent",
        "--fail",
        "--proto",
        "=https",
        "--proto-redir",
        "=https",
        "--location",
        "--max-redirs",
        "5",
        "--max-time",
        &seconds.to_string(),
        "--max-filesize",
        &limit.to_string(),
        "--url",
        url,
    ]);
    Ok(c)
}
fn fetch_manifest() -> Result<Vec<u8>> {
    let output = curl(
        &format!("{BASE}/latest/download/RustBar-update.json"),
        16384,
        25,
    )?
    .output()
    .map_err(|_| NET)?;
    if !output.status.success() || output.stdout.len() > 16384 {
        return Err(NET);
    }
    Ok(output.stdout)
}
fn prepare(dir: &Path, bytes: &[u8], r: &Release) -> Result<()> {
    let file = part(dir, r);
    if file.exists() && !file.symlink_metadata().is_ok_and(|m| m.is_file()) {
        return Err(IO);
    }
    if !matches(&file, r) {
        if file.metadata().is_ok_and(|m| m.len() >= r.size) {
            fs::remove_file(&file).map_err(|_| IO)?;
        }
        let url = format!("{BASE}/download/v{}/rustbar.exe", r.version);
        let status = curl(&url, r.size, 300)?
            .args(["--continue-at", "-", "--output"])
            .arg(&file)
            .status()
            .map_err(|_| NET)?;
        if !status.success() {
            if matches!(status.code(), Some(33 | 36 | 63)) {
                let _ = fs::remove_file(file);
            }
            return Err(NET);
        }
        if !matches(&file, r) {
            let _ = fs::remove_file(file);
            return Err(BAD);
        }
    }
    save(&dir.join("ready.json"), bytes)
}
fn ready(dir: &Path) -> Result<Release> {
    let r = verify(&metadata(&dir.join("ready.json"))?, KEY)?;
    if version(&r.version)? <= version(CURRENT)? || !matches(&part(dir, &r), &r) {
        return Err(BAD);
    }
    Ok(r)
}
fn record(path: &Path) -> Result<Record> {
    let rec: Record = serde_json::from_slice(&metadata(path)?).map_err(|_| BAD)?;
    version(&rec.version)?;
    if rec.repository != publisher::OFFICIAL {
        return Err(BAD);
    }
    Ok(rec)
}
fn write_record(path: &Path, rec: &Record) -> Result<()> {
    save(path, &serde_json::to_vec(rec).map_err(|_| IO)?)
}
fn previous(dir: &Path) -> Result<Record> {
    let old = record(&dir.join("previous.json"))?;
    if version(&old.version)? >= version(CURRENT)? || hash(&dir.join("previous.exe"))? != old.sha256
    {
        return Err(BAD);
    }
    Ok(old)
}
fn installed(root: &Path) -> Result<Record> {
    let sha256 = hash(&root.join("rustbar.exe"))?;
    if root.join(RECEIPT).try_exists().map_err(|_| IO)? {
        let old = record(&root.join(RECEIPT))?;
        if old.version != CURRENT || !old.sha256.eq_ignore_ascii_case(&sha256) {
            return Err(BAD);
        }
    }
    Ok(Record {
        repository: publisher::OFFICIAL.into(),
        version: CURRENT.into(),
        sha256,
    })
}
fn launch_flag(flag: &str) -> bool {
    matches!(
        flag,
        "--standalone"
            | "--top"
            | "--bottom"
            | "--taskbar"
            | "--no-audio"
            | "--no-downloads"
            | "--show-dock"
    )
}
fn handoff(rollback: bool, taskbar: bool) -> Result<()> {
    let root = root()?;
    let dir = cache(&root)?;
    let old = installed(&root)?;
    if rollback {
        previous(&dir)?;
    } else {
        ready(&dir)?;
    }
    let helper = dir.join("worker.exe");
    let bytes = fs::read(root.join("rustbar.exe")).map_err(|_| IO)?;
    if digest(&bytes) != old.sha256 {
        return Err(BAD);
    }
    save(&helper, &bytes)?;
    let mut helper = Command::new(helper);
    helper
        .arg(if rollback {
            "--restore-build"
        } else {
            "--finish-update"
        })
        .arg(std::process::id().to_string())
        .args(
            std::env::args()
                .skip(1)
                .filter(|a| launch_flag(a) && a != "--taskbar"),
        )
        .args(taskbar.then_some("--taskbar"))
        .creation_flags(0x08000000)
        .spawn()
        .map_err(|_| IO)?;
    Ok(())
}
fn switch(root: &Path, dir: &Path, rollback: bool) -> Result<()> {
    let exe = root.join("rustbar.exe");
    let current = installed(root)?;
    let (source, next) = if rollback {
        (dir.join("previous.exe"), previous(dir)?)
    } else {
        let release = ready(dir)?;
        (
            part(dir, &release),
            Record {
                repository: publisher::OFFICIAL.into(),
                version: release.version,
                sha256: release.sha256,
            },
        )
    };
    replace(root, dir, &exe, &source, &current, &next, rollback)
}
// Windows can briefly retain an image or scan handle after process exit.
// Never delete the installed binary to get around a failed rename.
fn commit_binary(staged: &Path, exe: &Path, current: &Record, next: &Record) -> Result<()> {
    for delay in [0, 40, 80, 160, 320, 640, 1000, 1500] {
        if delay != 0 {
            std::thread::sleep(Duration::from_millis(delay));
            if hash(exe)? != current.sha256 || hash(staged)? != next.sha256 {
                return Err(BAD);
            }
        }
        match fs::rename(staged, exe) {
            Ok(()) => return Ok(()),
            Err(e) => {
                let code = e.raw_os_error().unwrap_or_default();
                if !matches!(code, 5 | 32 | 33 | 1224) || delay == 1500 {
                    eprintln!("RustBar executable replacement failed (Windows error {code})");
                    return Err(IO);
                }
            }
        }
    }
    Err(IO)
}
fn replace(
    root: &Path,
    dir: &Path,
    exe: &Path,
    source: &Path,
    current: &Record,
    next: &Record,
    rollback: bool,
) -> Result<()> {
    let staged = dir.join("incoming.exe");
    let data = fs::read(source).map_err(|_| IO)?;
    if digest(&data) != next.sha256 {
        return Err(BAD);
    }
    save(&staged, &data)?;
    drop(data);
    let old = fs::read(exe).map_err(|_| IO)?;
    if digest(&old) != current.sha256 {
        return Err(BAD);
    }
    let receipt = root.join(RECEIPT);
    let managed = receipt.exists();
    if !rollback {
        save(&dir.join("previous.exe"), &old)?;
        write_record(&dir.join("previous.json"), current)?;
    }
    commit_binary(&staged, exe, current, next)?;
    if managed && write_record(&receipt, next).is_err() {
        save(exe, &old)?;
        return Err(IO);
    }
    let _ = fs::remove_file(dir.join("ready.json"));
    let _ = fs::remove_file(source);
    if rollback {
        let _ = fs::remove_file(dir.join("previous.json"));
    }
    Ok(())
}
pub fn worker(rollback: bool) -> bool {
    use windows_sys::Win32::{Foundation::CloseHandle, System::Threading::*};
    let Ok(path) = std::env::current_exe() else {
        return false;
    };
    let Some(dir) = path.parent() else {
        return false;
    };
    if !path.ends_with(".rustbar-update/worker.exe") {
        return false;
    }
    let Some(root) = dir.parent() else {
        return false;
    };
    let Some(pid) = std::env::args().nth(2).and_then(|v| v.parse::<u32>().ok()) else {
        return false;
    };
    unsafe {
        let handle = OpenProcess(0x00100000, 0, pid);
        if !handle.is_null() {
            let status = WaitForSingleObject(handle, 20000);
            CloseHandle(handle);
            if status != 0 {
                return false;
            }
        }
    }
    let exe = root.join("rustbar.exe");
    if hash(&path)
        .ok()
        .zip(hash(&exe).ok())
        .is_none_or(|(a, b)| a != b)
    {
        return false;
    }
    let result = switch(root, dir, rollback);
    let mut cmd = Command::new(&exe);
    cmd.args(std::env::args().skip(3).filter(|a| launch_flag(a)));
    if result.is_err() {
        cmd.args(["--updates", "--update-failed"]);
    }
    if cmd.spawn().is_err() && result.is_ok() && !rollback {
        if let Ok(old) = record(&dir.join("previous.json"))
            && let Ok(data) = fs::read(dir.join("previous.exe"))
            && digest(&data) == old.sha256
            && save(&exe, &data).is_ok()
        {
            if root.join(RECEIPT).exists() {
                let _ = write_record(&root.join(RECEIPT), &old);
            }
            let _ = Command::new(exe)
                .args(["--updates", "--update-failed"])
                .spawn();
        }
        return false;
    }
    result.is_ok()
}
pub fn on_start(auto: bool) -> bool {
    auto && std::env::args().skip(1).all(|a| launch_flag(&a))
        && root().is_ok_and(|r| r.join(CACHE).join("ready.json").is_file())
        && handoff(false, std::env::args().any(|a| a == "--taskbar")).is_ok()
}
pub fn verify_package(manifest: &Path, exe: &Path) -> bool {
    metadata(manifest)
        .and_then(|data| verify(&data, KEY))
        .is_ok_and(|r| r.version == CURRENT && matches(exe, &r))
}

#[derive(Default)]
pub struct Status {
    pub busy: bool,
    pub message: Option<&'static str>,
    pub available: Option<String>,
    pub back: Option<String>,
    pub size: u64,
    pub confirmation: bool,
}
impl Status {
    pub fn new() -> Self {
        let mut s = Self::default();
        if std::env::args().any(|a| a == "--update-failed") {
            s.message = Some("Update could not be applied");
        }
        if let Ok(root) = root() {
            let dir = root.join(CACHE);
            s.back = record(&dir.join("previous.json"))
                .ok()
                .filter(|r| {
                    dir.join("previous.exe").exists() && version(&r.version) < version(CURRENT)
                })
                .map(|r| r.version);
        }
        s
    }
}
pub fn watch(cx: &mut Context<Bar>) {
    if std::env::args().any(|a| a.starts_with("--bench-") || a == "--visual-test") {
        return;
    }
    cx.spawn(async move |this, cx| {
        let mut delay = 15;
        loop {
            cx.background_executor()
                .timer(Duration::from_secs(delay))
                .await;
            if this
                .update(cx, |bar, cx| {
                    if bar.prefs.app_updates && bar.tools.update.available.is_none() {
                        bar.check_update(cx)
                    }
                })
                .is_err()
            {
                break;
            }
            delay = 21600;
        }
    })
    .detach();
}
impl Bar {
    pub(crate) fn check_update(&mut self, cx: &mut Context<Self>) {
        if self.tools.update.busy {
            return;
        }
        self.tools.update.busy = true;
        self.tools.update.message = None;
        self.tools.update.confirmation = false;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async {
                    let root = root()?;
                    let dir = cache(&root)?;
                    if let Ok(r) = ready(&dir) {
                        return Ok(Some(r));
                    }
                    let bytes = fetch_manifest()?;
                    let r = verify(&bytes, KEY)?;
                    if version(&r.version)? <= version(CURRENT)? {
                        return Ok(None);
                    }
                    installed(&root)?;
                    prepare(&dir, &bytes, &r)?;
                    Ok(Some(r))
                })
                .await;
            let _ = this.update(cx, |bar, cx| {
                let s = &mut bar.tools.update;
                s.busy = false;
                match result {
                    Ok(Some(r)) => {
                        s.available = Some(r.version);
                        s.size = r.size;
                        s.message = Some("Ready to install");
                    }
                    Ok(None) => s.message = Some("Up to date"),
                    Err(e) => s.message = Some(e),
                }
                cx.notify()
            });
        })
        .detach();
    }
    pub(crate) fn restart_update(&mut self, rollback: bool, cx: &mut Context<Self>) {
        if self.tools.update.busy {
            return;
        }
        if self.tools.sessions.iter_mut().any(|s| s.running()) {
            self.tools.update.message = Some("Close running terminals first");
            cx.notify();
            return;
        }
        if rollback && !self.tools.update.confirmation {
            self.tools.update.confirmation = true;
            cx.notify();
            return;
        }
        if rollback {
            self.prefs.app_updates = false;
        }
        if self.prefs.save().is_err() {
            self.tools.update.message = Some(IO);
            cx.notify();
            return;
        }
        match handoff(rollback, self.takeover.is_some()) {
            Ok(()) => cx.quit(),
            Err(e) => {
                self.tools.update.message = Some(e);
                cx.notify();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn update_ordering_and_signature_boundary() {
        assert!(version("0.3.20").unwrap() > version("0.3.9").unwrap());
        for v in ["0.3", "1.2.3-beta", "1.02.3", "0.1.3/", "v1.2.3", "1.2.3.4"] {
            assert!(version(v).is_err());
        }
        assert!(verify(include_bytes!("../examples/catalog.json"), KEY).is_err());
    }
    #[test]
    fn interrupted_stage_and_reversible_replacement() {
        let root = std::env::temp_dir().join(format!(
            "RustBar-update-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let dir = cache(&root).unwrap();
        let exe = root.join("rustbar.exe");
        let from = Record {
            repository: publisher::OFFICIAL.into(),
            version: "0.3.12".into(),
            sha256: digest(b"original"),
        };
        let to = Record {
            repository: publisher::OFFICIAL.into(),
            version: CURRENT.into(),
            sha256: digest(b"replacement"),
        };
        save(&exe, b"original").unwrap();
        write_record(&root.join(RECEIPT), &from).unwrap();
        let part = dir.join("test.part");
        save(&part, b"repl").unwrap();
        assert!(replace(&root, &dir, &exe, &part, &from, &to, false).is_err());
        assert_eq!(hash(&exe).unwrap(), from.sha256);
        save(&part, b"replacement").unwrap();
        replace(&root, &dir, &exe, &part, &from, &to, false).unwrap();
        assert_eq!(installed(&root).unwrap().sha256, to.sha256);
        use std::os::windows::fs::OpenOptionsExt;
        // Hold the installed image without FILE_SHARE_DELETE until staging completes.
        let lock = fs::OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(&exe)
            .unwrap();
        let staged = dir.join("incoming.exe");
        let unlock = std::thread::spawn(move || {
            for _ in 0..300 {
                if staged.exists() {
                    std::thread::sleep(Duration::from_millis(125));
                    drop(lock);
                    return;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            panic!("Rollback was not staged");
        });
        switch(&root, &dir, true).unwrap();
        unlock.join().unwrap();
        assert!(!dir.join("incoming.exe").exists());
        assert_eq!(hash(&exe).unwrap(), from.sha256);
        assert_eq!(record(&root.join(RECEIPT)).unwrap().version, from.version);
        fs::remove_dir_all(root).unwrap()
    }
}
