//! Read-only snapshots of current-user BITS downloads and local partial files.
use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime},
};
use windows::Win32::{
    Networking::BackgroundIntelligentTransferService::*,
    System::Com::{CLSCTX_LOCAL_SERVER, CoCreateInstance, CoTaskMemFree},
    UI::Shell::{FOLDERID_Downloads, KF_FLAG_DEFAULT, SHGetKnownFolderPath},
};

#[derive(Clone, Debug)]
pub struct Transfer {
    pub key: String,
    pub name: String,
    pub bytes: u64,
    pub total: Option<u64>,
    pub rate: f64,
    pub history: [f32; 24],
    pub state: &'static str,
    pub bits: bool,
}
impl Transfer {
    pub fn percent(&self) -> Option<u32> {
        self.total
            .filter(|&t| t > 0 && t != u64::MAX)
            .map(|total| ((self.bytes as u128 * 100 / total as u128).min(100)) as u32)
    }
    pub fn eta(&self) -> Option<u64> {
        let total = self.total?;
        (self.rate >= 1. && total > self.bytes && total != u64::MAX)
            .then(|| ((total - self.bytes) as f64 / self.rate).ceil() as u64)
    }
    pub fn active(&self) -> bool {
        matches!(self.state, "Downloading" | "Connecting" | "Queued") || self.rate > 0.
    }
}
pub fn bytes(n: u64) -> String {
    let mut value = n as f64;
    let mut units = ["B", "KiB", "MiB", "GiB", "TiB"].into_iter();
    let mut unit = units.next().unwrap();
    while value >= 1024. {
        let Some(next) = units.next() else { break };
        value /= 1024.;
        unit = next;
    }
    if unit == "B" {
        format!("{n} B")
    } else {
        format!("{value:.1} {unit}")
    }
}

pub(crate) unsafe fn take_string(s: windows::core::PWSTR) -> String {
    let value = unsafe { s.to_string() }.unwrap_or_default();
    unsafe { CoTaskMemFree(Some(s.0.cast())) };
    value
}
fn directory() -> Option<PathBuf> {
    let s = unsafe { SHGetKnownFolderPath(&FOLDERID_Downloads, KF_FLAG_DEFAULT, None) }.ok()?;
    let path = unsafe { take_string(s) };
    if path.is_empty() {
        return None;
    }
    Some(PathBuf::from(path))
}
fn partials(dir: &Path, now: SystemTime) -> std::io::Result<Vec<Transfer>> {
    let mut items = Vec::new();
    for file in dir.read_dir()?.flatten() {
        let path = file.path();
        let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
            continue;
        };
        if !matches!(
            ext.to_ascii_lowercase().as_str(),
            "crdownload" | "part" | "opdownload"
        ) {
            continue;
        }
        let Ok(meta) = file.metadata() else { continue };
        if !meta.is_file()
            || meta
                .modified()
                .ok()
                .and_then(|t| now.duration_since(t).ok())
                .is_none_or(|age| age > Duration::from_secs(120))
        {
            continue;
        }
        items.push(Transfer {
            key: file.file_name().to_string_lossy().into_owned(),
            name: path
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
            bytes: meta.len(),
            total: None,
            rate: 0.,
            history: [0.; 24],
            state: "Partial file",
            bits: false,
        });
        if items.len() >= 64 {
            break;
        }
    }
    Ok(items)
}
fn manager() -> windows::core::Result<IBackgroundCopyManager> {
    unsafe { CoCreateInstance(&BackgroundCopyManager, None, CLSCTX_LOCAL_SERVER) }
}
fn jobs() -> windows::core::Result<Vec<Transfer>> {
    let mut items = vec![];
    unsafe {
        let list = manager()?.EnumJobs(0)?;
        for _ in 0..128 {
            let mut slot = [None];
            let mut fetched = 0;
            list.Next(&mut slot, &mut fetched)?;
            let Some(job) = slot[0].take() else { break };
            if job.GetType().ok() != Some(BG_JOB_TYPE_DOWNLOAD) {
                continue;
            }
            let (Ok(id), Ok(state)) = (job.GetId(), job.GetState()) else {
                continue;
            };
            let label = if state == BG_JOB_STATE_TRANSFERRING {
                "Downloading"
            } else if state == BG_JOB_STATE_CONNECTING {
                "Connecting"
            } else if state == BG_JOB_STATE_QUEUED {
                "Queued"
            } else if state == BG_JOB_STATE_SUSPENDED {
                "Paused"
            } else if state == BG_JOB_STATE_TRANSIENT_ERROR {
                "Retrying"
            } else {
                continue;
            };
            let mut progress = BG_JOB_PROGRESS::default();
            if job.GetProgress(&mut progress).is_err() {
                continue;
            }
            let total = progress.BytesTotal;
            let name = job
                .GetDisplayName()
                .ok()
                .map(|s| take_string(s))
                .unwrap_or_default();
            items.push(Transfer {
                key: format!("{id:?}"),
                name: if name.trim().is_empty() {
                    "BITS".into()
                } else {
                    name
                },
                bytes: progress.BytesTransferred,
                total: (total > 0 && total != u64::MAX).then_some(total),
                rate: 0.,
                history: [0.; 24],
                state: label,
                bits: true,
            });
        }
    }
    Ok(items)
}

#[derive(Default)]
pub struct Inventory {
    pub items: Vec<Transfer>,
    pub directory: Option<PathBuf>,
    pub bits_available: bool,
    pub folder_available: bool,
    last: Option<Instant>,
}
impl Inventory {
    pub fn sample() -> Self {
        let _apt = crate::integrations::Apartment::enter().ok();
        let directory = directory();
        let files = directory
            .as_deref()
            .and_then(|d| partials(d, SystemTime::now()).ok());
        let bits = _apt.as_ref().and_then(|_| jobs().ok());
        let mut result = Self {
            bits_available: bits.is_some(),
            folder_available: files.is_some(),
            directory,
            last: Some(Instant::now()),
            ..Default::default()
        };
        result.items = bits.unwrap_or_default();
        result.items.extend(files.unwrap_or_default());
        result
            .items
            .sort_by_key(|i| (!i.active(), !i.bits, i.key.clone()));
        result
    }
    pub fn replace(&mut self, mut new: Self) {
        if let (Some(a), Some(b)) = (self.last, new.last) {
            let seconds = b.saturating_duration_since(a).as_secs_f64();
            if (0.1..=15.).contains(&seconds) {
                for t in &mut new.items {
                    if let Some(old) = self
                        .items
                        .iter()
                        .find(|v| t.bits == v.bits && t.key == v.key)
                        && t.bytes >= old.bytes
                        && (!t.bits || t.state == "Downloading")
                    {
                        t.rate = (t.bytes - old.bytes) as f64 / seconds;
                        t.history = old.history;
                        t.history.rotate_left(1);
                        t.history[23] = t.rate as f32;
                    }
                }
            }
        }
        *self = new;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn known_and_unknown_progress() {
        let mut t = Transfer {
            key: "1".into(),
            name: "Fixture".into(),
            bytes: 1024,
            total: Some(4096),
            rate: 512.,
            history: [0.; 24],
            state: "Downloading",
            bits: true,
        };
        assert_eq!(t.percent(), Some(25));
        assert_eq!(t.eta(), Some(6));
        t.total = Some(u64::MAX);
        assert!(t.percent().is_none() && t.eta().is_none());
        t.total = Some(0);
        assert!(t.percent().is_none());
        assert_eq!(bytes(1536), "1.5 KiB");
    }
    #[test]
    fn local_progress_from_growth_then_truncation() {
        let dir = std::env::temp_dir().join(format!(
            "RustBar-partial-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&dir).unwrap();
        let file = dir.join("sample.bin.crdownload");
        let done = dir.join("sample.bin");
        let t = Instant::now();
        let sample = |secs| Inventory {
            items: partials(&dir, SystemTime::now()).unwrap(),
            last: Some(t + Duration::from_secs(secs)),
            ..Default::default()
        };
        std::fs::write(&file, [0; 64]).unwrap();
        let mut list = sample(0);
        std::fs::write(&file, [0; 1088]).unwrap();
        list.replace(sample(2));
        assert_eq!(list.items[0].rate, 512.);
        assert_eq!(list.items[0].history[23], 512.);
        list.replace(sample(3));
        assert_eq!(&list.items[0].history[22..], &[512., 0.]);
        assert_eq!(list.items[0].name, "sample.bin");
        assert!(list.items[0].percent().is_none());
        std::fs::write(&file, [0; 32]).unwrap();
        list.replace(sample(4));
        assert_eq!(list.items[0].rate, 0.);
        assert_eq!(list.items[0].history, [0.; 24]);
        std::fs::rename(&file, &done).unwrap();
        assert!(sample(5).items.is_empty());
        std::fs::remove_file(done).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
    #[test]
    #[ignore = "Registers one suspended local BITS job and cancels it without transferring data"]
    fn current_user_bits() {
        let _apt = crate::integrations::Apartment::enter().unwrap();
        let mut guid = windows::core::GUID::default();
        let mut job = None;
        unsafe {
            manager()
                .unwrap()
                .CreateJob(
                    windows::core::w!("RustBar progress fixture"),
                    BG_JOB_TYPE_DOWNLOAD,
                    &mut guid,
                    &mut job,
                )
                .unwrap()
        };
        let job = job.unwrap();
        let inventory = jobs();
        unsafe { job.Cancel().unwrap() };
        let items = inventory.unwrap();
        let item = items.iter().find(|i| i.key == format!("{guid:?}")).unwrap();
        assert_eq!(item.state, "Paused");
        assert_eq!(item.name, "RustBar progress fixture");
        assert!(jobs().unwrap().iter().all(|i| i.key != item.key));
    }
    #[test]
    #[ignore = "Local HTTP fixture checks a real BITS transfer and cancels its own job"]
    fn loopback_progress() {
        use std::{
            io::{Read, Write},
            net::TcpListener,
            sync::{
                Arc,
                atomic::{AtomicBool, Ordering},
            },
            thread,
        };
        use windows::core::HSTRING;
        const LEN: u64 = 8 * 1024 * 1024;
        let _apt = crate::integrations::Apartment::enter().unwrap();
        let server = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let url = format!("http://{}/rustbar-test.bin", server.local_addr().unwrap());
        let target = std::env::temp_dir().join(format!(
            "RustBar-loopback-{}-{}.bin",
            std::process::id(),
            SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        assert!(!target.exists());
        server.set_nonblocking(true).unwrap();
        let done = Arc::new(AtomicBool::new(false));
        let stopped = done.clone();
        let worker = thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(30);
            while Instant::now() < deadline && !stopped.load(Ordering::Relaxed) {
                let Ok((mut stream, _)) = server.accept() else {
                    thread::sleep(Duration::from_millis(20));
                    continue;
                };
                let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));
                let mut buffer = [0; 8192];
                let Ok(n) = stream.read(&mut buffer) else {
                    continue;
                };
                let request = String::from_utf8_lossy(&buffer[..n]).to_ascii_lowercase();
                let head = request.starts_with("head /rustbar-test.bin ");
                if !head && !request.starts_with("get /rustbar-test.bin ") {
                    continue;
                }
                let range = request
                    .lines()
                    .find_map(|s| s.strip_prefix("range: bytes="))
                    .and_then(|s| s.split_once('-'));
                let (start, end) = if let Some((a, b)) = range {
                    (
                        a.parse().unwrap_or(0u64),
                        b.parse().unwrap_or(LEN - 1).min(LEN - 1),
                    )
                } else {
                    (0, LEN - 1)
                };
                if start > end {
                    continue;
                }
                let mut left = end - start + 1;
                let status = if range.is_some() {
                    format!("206 Partial Content\r\nContent-Range: bytes {start}-{end}/{LEN}")
                } else {
                    "200 OK".to_owned()
                };
                if write!(stream,"HTTP/1.1 {status}\r\nConnection: close\r\nAccept-Ranges: bytes\r\nContent-Type: application/octet-stream\r\nLast-Modified: Wed, 01 Jan 2025 00:00:00 GMT\r\nContent-Length: {left}\r\n\r\n").is_err() || head{continue}
                while left > 0 && !stopped.load(Ordering::Relaxed) {
                    let count = left.min(65536);
                    if stream.write_all(&[0x41; 65536][..count as usize]).is_err() {
                        break;
                    }
                    left -= count;
                    thread::sleep(Duration::from_millis(35));
                }
            }
        });
        let mut guid = windows::core::GUID::default();
        let mut job = None;
        unsafe {
            manager()
                .unwrap()
                .CreateJob(
                    windows::core::w!("RustBar local transfer"),
                    BG_JOB_TYPE_DOWNLOAD,
                    &mut guid,
                    &mut job,
                )
                .unwrap()
        };
        let job = job.unwrap();
        let result = || -> windows::core::Result<bool> {
            unsafe {
                job.AddFile(&HSTRING::from(url), &HSTRING::from(target.as_os_str()))?;
                job.SetPriority(BG_JOB_PRIORITY_FOREGROUND)?;
                job.Resume()?;
            }
            let start = Instant::now();
            let mut list = Inventory::default();
            while start.elapsed() < Duration::from_secs(20) {
                let items = jobs()?;
                list.replace(Inventory {
                    items,
                    last: Some(Instant::now()),
                    ..Default::default()
                });
                if let Some(t) = list.items.iter().find(|i| i.key == format!("{guid:?}"))
                    && t.total == Some(LEN)
                    && t.rate > 0.
                    && t.percent().is_some_and(|p| (1..100).contains(&p))
                    && t.eta().is_some()
                {
                    eprintln!(
                        "Verified {} / {} bytes, {}%, nonzero rate, ETA available",
                        t.bytes,
                        LEN,
                        t.percent().unwrap()
                    );
                    return Ok(true);
                }
                thread::sleep(Duration::from_millis(220))
            }
            Ok(false)
        };
        let observed = result();
        let cancelled = unsafe { job.Cancel() };
        done.store(true, Ordering::Relaxed);
        worker.join().unwrap();
        cancelled.unwrap();
        assert!(!target.exists());
        assert!(observed.unwrap());
    }
}
