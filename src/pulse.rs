//! Board-scoped counters. Network requests require an explicit action.
use crate::Bar;
use gpui::Context;
use std::{
    collections::BTreeMap,
    net::IpAddr,
    os::windows::process::CommandExt,
    path::PathBuf,
    process::Command,
    ptr::{null, null_mut},
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::CloseHandle,
    System::{Performance::*, ProcessStatus::*, Threading::*},
};

#[derive(Default)]
pub struct Pulse {
    pub cores: Vec<Option<u8>>,
    pub page: usize,
    pub memory: Vec<(String, u64)>,
    pub local_ready: bool,
    busy: bool,
    next: Option<Instant>,
    pub latency: Vec<Option<u32>>,
    pub remaining: u8,
    probing: bool,
    next_probe: Option<Instant>,
    pub address: Option<IpAddr>,
    pub looking: bool,
    pub failed: bool,
    pub reveal: bool,
    pub expires: Option<Instant>,
    pub demo: bool,
    generation: u64,
    series: u64,
}
impl Pulse {
    pub fn reset(&mut self) {
        let generation = self.generation.wrapping_add(1);
        *self = Self {
            generation,
            ..Default::default()
        }
    }
    pub fn stop(&mut self) {
        self.series = self.series.wrapping_add(1);
        self.remaining = 0;
        self.probing = false;
        self.next_probe = None;
    }
    fn record(&mut self, value: Option<u32>) {
        self.latency.push(value);
        self.probing = false;
        self.remaining = self.remaining.saturating_sub(1);
        self.next_probe = Some(Instant::now() + Duration::from_secs(3));
    }
    pub fn average(&self) -> Option<u32> {
        let n = self.latency.iter().flatten().count();
        (n != 0).then(|| self.latency.iter().flatten().sum::<u32>() / n as u32)
    }
}

struct Query(PDH_HQUERY);
impl Drop for Query {
    fn drop(&mut self) {
        unsafe {
            PdhCloseQuery(self.0);
        }
    }
}
fn cores() -> Vec<Option<u8>> {
    unsafe {
        let mut raw = null_mut();
        if PdhOpenQueryW(null(), 0, &mut raw) != 0 {
            return vec![];
        }
        let query = Query(raw);
        let mut counters = Vec::new();
        for group in 0..GetActiveProcessorGroupCount() {
            for index in 0..GetActiveProcessorCount(group) {
                let path = format!(r"\Processor Information({group},{index})\% Processor Time")
                    .encode_utf16()
                    .chain([0])
                    .collect::<Vec<_>>();
                let mut handle = null_mut();
                counters.push(
                    (PdhAddEnglishCounterW(query.0, path.as_ptr(), 0, &mut handle) == 0)
                        .then_some(handle),
                );
            }
        }
        if PdhCollectQueryData(query.0) != 0 {
            return vec![];
        }
        std::thread::sleep(Duration::from_millis(450));
        if PdhCollectQueryData(query.0) != 0 {
            return vec![];
        }
        counters
            .into_iter()
            .map(|counter| {
                let mut value = PDH_FMT_COUNTERVALUE::default();
                if PdhGetFormattedCounterValue(counter?, PDH_FMT_DOUBLE, null_mut(), &mut value)
                    != 0
                    || value.CStatus > 1
                {
                    return None;
                }
                let n = value.Anonymous.doubleValue;
                n.is_finite().then(|| n.clamp(0., 100.).round() as u8)
            })
            .collect()
    }
}

fn rank(rows: impl IntoIterator<Item = (String, u64)>) -> Vec<(String, u64)> {
    let mut groups = BTreeMap::<String, u64>::new();
    for (name, size) in rows {
        let total = groups.entry(name.to_lowercase()).or_default();
        *total = total.saturating_add(size);
    }
    let mut result = groups.into_iter().collect::<Vec<_>>();
    result.sort_by_key(|(_, bytes)| std::cmp::Reverse(*bytes));
    result.truncate(4);
    result
}

fn memory() -> Vec<(String, u64)> {
    unsafe {
        let mut ids = vec![0u32; 2048];
        loop {
            let mut bytes = 0;
            let cap = std::mem::size_of_val(ids.as_slice()) as u32;
            if K32EnumProcesses(ids.as_mut_ptr(), cap, &mut bytes) == 0 {
                return vec![];
            }
            if bytes < cap {
                ids.truncate(bytes as usize / 4);
                break;
            }
            if ids.len() >= 131072 {
                return vec![];
            }
            ids.resize(ids.len() * 2, 0);
        }
        let mut buf = vec![0u16; 32768];
        rank(ids.into_iter().filter_map(|pid| {
            let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if h.is_null() {
                return None;
            }
            let mut len = buf.len() as u32;
            let mut usage = PROCESS_MEMORY_COUNTERS::default();
            let size = std::mem::size_of_val(&usage) as u32;
            usage.cb = size;
            let ok = K32GetProcessMemoryInfo(h, &mut usage, size) != 0
                && QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len) != 0;
            CloseHandle(h);
            if !ok {
                return None;
            }
            let path = String::from_utf16_lossy(&buf[..len as usize]);
            let name = std::path::Path::new(&path).file_stem()?.to_str()?;
            Some((name.into(), usage.WorkingSetSize as u64))
        }))
    }
}

fn fetch(ip: bool) -> Option<String> {
    let exe = PathBuf::from(std::env::var_os("SystemRoot")?).join("System32/curl.exe");
    let mut cmd = Command::new(exe);
    cmd.creation_flags(0x08000000).args([
        "-q",
        "--silent",
        "--fail",
        "--proto",
        "=https",
        "--max-time",
        "6",
        "--max-filesize",
        "256",
    ]);
    if ip {
        cmd.arg("https://api64.ipify.org/");
    } else {
        cmd.args([
            "--output",
            "NUL",
            "--write-out",
            "%{response_code} %{time_starttransfer}",
            "https://www.gstatic.com/generate_204",
        ]);
    }
    let out = cmd.output().ok()?;
    if !out.status.success() || out.stdout.len() > 256 {
        return None;
    }
    Some(String::from_utf8(out.stdout).ok()?.trim().to_owned())
}
fn timing(s: &str) -> Option<u32> {
    let secs = s.strip_prefix("204 ")?.parse::<f64>().ok()?;
    (secs > 0. && secs <= 6.).then(|| (secs * 1000.).round().max(1.) as u32)
}
fn address(s: &str) -> Option<IpAddr> {
    let ip = s.parse::<IpAddr>().ok()?;
    (!ip.is_unspecified() && !ip.is_loopback() && !ip.is_multicast()).then_some(ip)
}

impl Bar {
    pub fn open_preset(&mut self, template: crate::boards::Board, cx: &mut Context<Self>) {
        self.tools.utilities.leave();
        let index = self
            .prefs
            .boards
            .iter()
            .position(|b| b.cells == template.cells);
        if let Some(i) = index {
            self.workspace.index = i
        } else if self.prefs.boards.len() < 12 {
            let mut board = template;
            board.name = crate::board_file::destination(&board.name, &self.prefs.boards);
            self.workspace.index = self.prefs.boards.len();
            self.prefs.boards.push(board);
            self.save();
        } else {
            self.note(self.tr("Board limit reached").into());
            return;
        }
        self.tools.pulse.reset();
        self.workspace.confirm = false;
        self.workspace.undo = None;
        self.poll_pulse(cx);
        self.world_tick(cx);
        cx.notify()
    }
    fn pulse_visible(&self, key: &str) -> bool {
        self.expanded
            && self.tab == 4
            && self.workspace.import.is_none()
            && self.workspace.picker.is_none()
            && self
                .prefs
                .boards
                .get(self.workspace.index)
                .is_some_and(|b| b.cells.iter().any(|k| k == key))
    }
    pub fn poll_pulse(&mut self, cx: &mut Context<Self>) {
        if self.tools.pulse.demo {
            return;
        }
        let cpu = self.pulse_visible("CPU cores");
        let ram = self.pulse_visible("Top memory");
        let latency = self.pulse_visible("Latency");
        let ip = self.pulse_visible("Public IP");
        let now = Instant::now();
        let p = &mut self.tools.pulse;
        if !ip || p.expires.is_some_and(|t| t <= now) {
            p.address = None;
            p.expires = None;
            p.reveal = false;
        }
        if !latency && p.remaining > 0 {
            p.stop()
        }
        let generation = p.generation;
        if latency && p.remaining > 0 && !p.probing && p.next_probe.is_none_or(|t| t <= now) {
            p.probing = true;
            let series = p.series;
            cx.spawn(async move |this, cx| {
                let sample = cx
                    .background_executor()
                    .spawn(async { fetch(false).and_then(|s| timing(&s)) })
                    .await;
                let _ = this.update(cx, |bar, cx| {
                    let p = &mut bar.tools.pulse;
                    if p.generation == generation && p.series == series {
                        p.record(sample);
                        cx.notify()
                    }
                });
            })
            .detach();
        }
        if !(cpu || ram) || p.busy || p.next.is_some_and(|t| now < t) {
            return;
        }
        p.busy = true;
        cx.spawn(async move |this, cx| {
            let (cores, rows) = cx
                .background_executor()
                .spawn(async move {
                    let cores = if cpu { cores() } else { vec![] };
                    let rows = if ram { memory() } else { vec![] };
                    (cores, rows)
                })
                .await;
            let _ = this.update(cx, |bar, cx| {
                let p = &mut bar.tools.pulse;
                if generation != p.generation {
                    return;
                }
                p.busy = false;
                p.local_ready = true;
                p.page = p.page.min(cores.len().div_ceil(32).saturating_sub(1));
                p.cores = cores;
                p.memory = rows;
                p.next = Some(Instant::now() + Duration::from_secs(2));
                cx.notify()
            });
        })
        .detach()
    }
    pub fn request_ip(&mut self, cx: &mut Context<Self>) {
        if !self.pulse_visible("Public IP") {
            return;
        }
        let p = &mut self.tools.pulse;
        if p.demo || p.looking {
            return;
        }
        p.looking = true;
        p.failed = false;
        p.address = None;
        p.reveal = false;
        p.expires = None;
        let generation = p.generation;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let value = cx
                .background_executor()
                .spawn(async { fetch(true).and_then(|s| address(&s)) })
                .await;
            let _ = this.update(cx, |bar, cx| {
                let visible = bar.pulse_visible("Public IP");
                let p = &mut bar.tools.pulse;
                if generation != p.generation {
                    return;
                }
                p.looking = false;
                if visible {
                    p.failed = value.is_none();
                    p.address = value;
                    p.expires = Some(Instant::now() + Duration::from_secs(30));
                }
                cx.notify()
            });
        })
        .detach()
    }
    pub fn run_latency(&mut self, cx: &mut Context<Self>) {
        if !self.pulse_visible("Latency") {
            return;
        }
        let p = &mut self.tools.pulse;
        if p.demo {
            return;
        }
        if p.remaining > 0 {
            p.stop()
        } else {
            p.latency.clear();
            p.next_probe = None;
            p.remaining = 12;
            self.poll_pulse(cx)
        }
        cx.notify()
    }
}
#[cfg(feature = "visual-tests")]
pub fn sample() -> Pulse {
    Pulse {
        cores: [
            32, 67, 48, 21, 6, 14, 55, 43, 85, 80, 54, 23, 11, 45, 46, 22, 25, 76, 15, 34, 65, 21,
            43, 26, 34, 93, 7, 23, 76, 12, 25, 42,
        ]
        .into_iter()
        .map(Some)
        .collect(),
        memory: vec![
            ("Studio".into(), 2200 << 20),
            ("Atlas".into(), 1470 << 20),
            ("Terminal".into(), 724 << 20),
            ("Gallery".into(), 448 << 20),
        ],
        latency: [56, 48, 61, 72, 48, 50, 45, 38, 72, 53, 56, 42]
            .into_iter()
            .map(Some)
            .collect(),
        address: Some("203.0.113.42".parse().unwrap()),
        reveal: true,
        demo: true,
        local_ready: true,
        ..Default::default()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_network_results_and_cancellation() {
        assert_eq!(timing("204 0.0454"), Some(45));
        for value in ["200 0.01", "204 NaN", "204 -1", "204 10", "204 0.1 extra"] {
            assert_eq!(timing(value), None)
        }
        assert!(address("2001:db8::1").is_some());
        assert!(address("203.0.113.5").is_some());
        assert!(address("127.0.0.1").is_none());
        assert!(address("invalid data").is_none());
        let mut p = Pulse {
            remaining: 12,
            ..Default::default()
        };
        p.record(Some(41));
        p.record(None);
        p.record(Some(51));
        assert_eq!(p.average(), Some(46));
        assert_eq!(p.remaining, 9);
        let before = p.series;
        p.stop();
        assert_ne!(p.series, before);
        assert_eq!(p.remaining, 0);
        p.address = address("203.0.113.5");
        p.reset();
        assert!(p.address.is_none());
        assert_eq!(p.generation, 1);
    }
    #[test]
    fn group_memory_case_insensitively() {
        let rows = rank([
            ("Studio".into(), 100),
            ("studio".into(), 42),
            ("Editor".into(), 125),
        ]);
        assert_eq!(rows, [("studio".into(), 142), ("editor".into(), 125)]);
    }
    #[test]
    #[ignore = "Read-only Windows performance counters"]
    fn live_local() {
        let cpu = cores();
        let mem = memory();
        println!(
            "{} of {} logical processors and {} memory groups available",
            cpu.iter().flatten().count(),
            cpu.len(),
            mem.len()
        );
        assert!(!cpu.is_empty() && cpu.iter().all(|n| n.is_some_and(|v| v <= 100)));
        assert!(!mem.is_empty() && mem.iter().all(|(_, n)| *n > 0));
    }
    #[test]
    #[ignore = "Explicit external requests. No addresses printed."]
    fn live_network() {
        let ip = fetch(true).and_then(|s| address(&s));
        let values = (0..3)
            .map(|_| fetch(false).and_then(|s| timing(&s)))
            .collect::<Vec<_>>();
        println!(
            "Valid IP response: {}. HTTPS timings in ms: {values:?}",
            ip.is_some()
        );
        assert!(ip.is_some() && values.iter().all(Option::is_some));
    }
}
