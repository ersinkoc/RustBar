//! Explicit provider quota reads. Token counts never enter this model.
use crate::Bar;
use gpui::Context;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    io::{BufRead, BufReader, Read, Write},
    os::windows::process::CommandExt,
    path::PathBuf,
    process::{Command, Stdio},
    time::{Duration, Instant},
};

pub const NAMES: [&str; 3] = ["Codex", "Claude", "Gemini"];
const AGE: i64 = 900;
const MAX: u64 = 256 * 1024;
pub fn now() -> i64 {
    time::OffsetDateTime::now_utc().unix_timestamp()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Limit {
    pub name: String,
    pub used: f64,
    pub reset: i64,
}
impl Limit {
    fn valid(&self) -> bool {
        !self.name.is_empty()
            && self.name.len() <= 48
            && self
                .name
                .bytes()
                .all(|v| v.is_ascii_alphanumeric() || b" .-_".contains(&v))
            && (0.0..=100.0).contains(&self.used)
            && self.reset > 0
    }
    pub fn remaining(&self) -> String {
        let left = 100. - self.used;
        if left > 0. && left < 1. {
            "<1%".into()
        } else {
            format!("{}%", (left + 1e-8).floor() as u32)
        }
    }
    pub fn countdown(&self, t: i64) -> String {
        let d = self.reset.saturating_sub(t).max(0);
        if d >= 86400 {
            format!("{}d {:02}h {:02}m", d / 86400, d / 3600 % 24, d / 60 % 60)
        } else {
            format!("{:02}:{:02}:{:02}", d / 3600, d / 60 % 60, d % 60)
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Snapshot {
    pub at: i64,
    pub limits: Vec<Limit>,
}
impl Snapshot {
    pub fn fresh(&self, l: &Limit, t: i64) -> bool {
        self.at <= t && t - self.at < AGE && l.reset > t
    }
    fn valid(&self) -> bool {
        self.at > 0
            && (1..=16).contains(&self.limits.len())
            && self
                .limits
                .iter()
                .all(|l| l.valid() && l.reset <= self.at.saturating_add(366 * 86400))
    }
}
fn parse(i: usize, v: &Value, at: i64) -> Option<Snapshot> {
    let mut limits = vec![];
    match i {
        0 => {
            let rate = v
                .pointer("/result/rateLimitsByLimitId/codex")
                .or_else(|| v.pointer("/result/rateLimits"))
                .or_else(|| v.get("rateLimits"))?;
            for k in ["primary", "secondary"] {
                let x = &rate[k];
                if x.is_null() {
                    continue;
                }
                let Some(m) = x["windowDurationMins"].as_u64() else {
                    continue;
                };
                let name = match m {
                    300 => "5h".into(),
                    10080 => "7d".into(),
                    1..=527040 => format!("{m}m"),
                    _ => continue,
                };
                if let (Some(used), Some(reset)) =
                    (x["usedPercent"].as_f64(), x["resetsAt"].as_i64())
                {
                    limits.push(Limit { name, used, reset })
                }
            }
        }
        1 => {
            for (key, name) in [("five_hour", "5h"), ("seven_day", "7d")] {
                let x = &v["rate_limits"][key];
                if let (Some(used), Some(reset)) =
                    (x["used_percentage"].as_f64(), x["resets_at"].as_i64())
                {
                    limits.push(Limit {
                        name: name.into(),
                        used,
                        reset,
                    })
                }
            }
        }
        2 => {
            for x in v["buckets"].as_array()? {
                let Some(f) = x["remainingFraction"].as_f64() else {
                    continue;
                };
                let Some(name) = x["modelId"].as_str() else {
                    continue;
                };
                let Some(reset) = x["resetTime"].as_i64().or_else(|| {
                    time::OffsetDateTime::parse(
                        x["resetTime"].as_str()?,
                        &time::format_description::well_known::Rfc3339,
                    )
                    .ok()
                    .map(|d| d.unix_timestamp())
                }) else {
                    continue;
                };
                if !(0.0..=1.).contains(&f) {
                    return None;
                }
                limits.push(Limit {
                    name: name.into(),
                    used: (1. - f) * 100.,
                    reset,
                })
            }
        }
        _ => return None,
    }
    limits.sort_by(|a, b| b.used.total_cmp(&a.used));
    let s = Snapshot { at, limits };
    s.valid().then_some(s)
}
fn dir() -> Option<PathBuf> {
    Some(
        PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
            .join("RustBar")
            .join("quotas"),
    )
}
fn read_json(r: impl Read) -> Option<Value> {
    let mut data = Vec::new();
    r.take(MAX + 1).read_to_end(&mut data).ok()?;
    if data.len() > MAX as usize {
        return None;
    }
    serde_json::from_slice(&data).ok()
}
pub fn receive(i: usize) -> bool {
    let Some(s) = read_json(std::io::stdin().lock()).and_then(|v| parse(i, &v, now())) else {
        return false;
    };
    let Some(d) = dir() else { return false };
    std::fs::create_dir_all(&d).is_ok()
        && crate::settings::atomic_write(
            &d.join(format!("{}.json", NAMES[i])),
            &serde_json::to_vec(&s).unwrap(),
        )
        .is_ok()
}
// Keep the cache timestamp. A local read must never renew an old window.
fn claude_cache() -> Option<Snapshot> {
    let path =
        PathBuf::from(std::env::var_os("USERPROFILE")?).join(".cache/ccstatusline/usage.json");
    if !path.symlink_metadata().ok()?.is_file() {
        return None;
    }
    let f = std::fs::File::open(path).ok()?;
    let at = i64::try_from(
        f.metadata()
            .ok()?
            .modified()
            .ok()?
            .duration_since(std::time::UNIX_EPOCH)
            .ok()?
            .as_secs(),
    )
    .ok()?;
    let v = read_json(f)?;
    let reset = |k: &str| {
        v[k].as_str()
            .and_then(|s| {
                time::OffsetDateTime::parse(s, &time::format_description::well_known::Rfc3339).ok()
            })
            .map(|d| d.unix_timestamp())
    };
    parse(
        1,
        &json!({"rate_limits":{
        "five_hour":{"used_percentage":v["sessionUsage"],"resets_at":reset("sessionResetAt")},
        "seven_day":{"used_percentage":v["weeklyUsage"],"resets_at":reset("weeklyResetAt")}
        }}),
        at,
    )
}
fn local(i: usize) -> Option<Snapshot> {
    let imported = stored(i);
    if i != 1 {
        return imported;
    }
    imported
        .into_iter()
        .chain(claude_cache())
        .max_by_key(|s| s.at)
}
fn stored(i: usize) -> Option<Snapshot> {
    let path = dir()?.join(format!("{}.json", NAMES[i]));
    if !path.symlink_metadata().ok()?.is_file() {
        return None;
    }
    let s: Snapshot = serde_json::from_value(read_json(std::fs::File::open(path).ok()?)?).ok()?;
    s.valid().then_some(s)
}

fn codex() -> Option<Snapshot> {
    let root = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
    let exe = root.join("Programs/OpenAI/Codex/bin/codex.exe");
    let mut child = Command::new(exe)
        .current_dir(root)
        .arg("app-server")
        .creation_flags(0x08000000)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let (send, recv) = std::sync::mpsc::sync_channel(1);
    let mut input = child.stdin.take()?;
    let output = child.stdout.take()?;
    let worker = std::thread::spawn(move || -> Option<()> {
        let mut lines = BufReader::new(output.take(MAX)).lines();
        writeln!(input,"{}",json!({"id":1,"method":"initialize","params":{"clientInfo":{"name":"rustbar","version":env!("CARGO_PKG_VERSION")}}})).ok()?;
        for id in [1, 2] {
            loop {
                let line = lines.next()?.ok()?;
                let v: Value = serde_json::from_str(&line).ok()?;
                if v["id"].as_u64() != Some(id) {
                    continue;
                }
                if v.get("error").is_some() {
                    return None;
                }
                if id == 2 {
                    send.send(parse(0, &v, now())?).ok()?;
                    return Some(());
                }
                writeln!(input, "{}", json!({"method":"initialized"})).ok()?;
                writeln!(
                    input,
                    "{}",
                    json!({"id":2,"method":"account/rateLimits/read"})
                )
                .ok()?;
                break;
            }
        }
        None
    });
    let result = recv.recv_timeout(Duration::from_secs(12)).ok();
    let _ = child.kill();
    let _ = child.wait();
    if worker.is_finished() {
        let _ = worker.join();
    }
    result
}

#[derive(Default)]
pub struct Monitor {
    pub rows: [Option<Snapshot>; 3],
    pub enabled: [bool; 3],
    pub busy: [bool; 3],
    pub failed: [bool; 3],
    next: [Option<Instant>; 3],
    generation: [u64; 3],
    sent: HashMap<(usize, String, i64), u8>,
    pub index: [usize; 3],
}
impl Monitor {
    pub fn strongest(&self, t: i64) -> Option<(usize, &Limit)> {
        self.rows
            .iter()
            .enumerate()
            .filter_map(|(i, row)| {
                let s = row.as_ref()?;
                s.limits
                    .iter()
                    .find(|l| s.fresh(l, t) && !self.failed[i])
                    .map(|l| (i, l))
            })
            .max_by(|a, b| a.1.used.total_cmp(&b.1.used))
    }
    fn apply(&mut self, i: usize, s: Option<Snapshot>, t: i64) -> Vec<String> {
        self.busy[i] = false;
        self.failed[i] = s.is_none();
        self.next[i] = Some(Instant::now() + Duration::from_secs(if i == 0 { 300 } else { 15 }));
        let mut messages = vec![];
        self.sent.retain(|(_, _, reset), _| *reset > t);
        if let Some(mut s) = s {
            s.limits.sort_by(|a, b| {
                s_key(a, t)
                    .cmp(&s_key(b, t))
                    .then_with(|| b.used.total_cmp(&a.used))
            });
            for l in &s.limits {
                if !s.fresh(l, t) {
                    continue;
                }
                let level = if l.used >= 95. {
                    95
                } else if l.used >= 80. {
                    80
                } else {
                    0
                };
                if level == 0 {
                    continue;
                }
                let old = self.sent.entry((i, l.name.clone(), l.reset)).or_default();
                if level > *old {
                    *old = level;
                    messages.push(format!("{} · {} ≥ {level}%", NAMES[i], l.name))
                }
            }
            if self.index[i] >= s.limits.len() {
                self.index[i] = 0
            }
            self.rows[i] = Some(s)
        }
        messages
    }
}
fn s_key(l: &Limit, t: i64) -> bool {
    l.reset <= t
}

impl Bar {
    pub fn quota_toggle(&mut self, i: usize, cx: &mut Context<Self>) {
        let m = &mut self.tools.quota;
        m.enabled[i] = !m.enabled[i];
        m.generation[i] = m.generation[i].wrapping_add(1);
        m.rows[i] = None;
        m.failed[i] = false;
        m.busy[i] = false;
        m.next[i] = None;
        m.index[i] = 0;
        self.poll_quota(cx);
        cx.notify()
    }
    pub fn poll_quota(&mut self, cx: &mut Context<Self>) {
        for i in 0..3 {
            let m = &mut self.tools.quota;
            if !m.enabled[i] || m.busy[i] || m.next[i].is_some_and(|t| t > Instant::now()) {
                continue;
            }
            m.busy[i] = true;
            let version = m.generation[i];
            cx.spawn(async move |this, cx| {
                let s = cx
                    .background_executor()
                    .spawn(async move { if i == 0 { codex() } else { local(i) } })
                    .await;
                let _ = this.update(cx, |bar, cx| {
                    if bar.tools.quota.generation[i] != version {
                        return;
                    }
                    let messages = bar.tools.quota.apply(i, s, now());
                    if !messages.is_empty() {
                        bar.note(messages.join("  ·  "))
                    }
                    cx.notify()
                });
            })
            .detach();
        }
    }
}

#[cfg(feature = "visual-tests")]
pub fn sample() -> Monitor {
    let t = now();
    let mut m = Monitor::default();
    for (i, pairs) in [
        [("5h", 63., 7219), ("7d", 38., 389915)],
        [("5h", 84., 2529), ("7d", 57., 205400)],
        [("Gemini Pro", 42., 37462), ("Gemini Flash", 16., 37462)],
    ]
    .into_iter()
    .enumerate()
    {
        m.enabled[i] = true;
        m.rows[i] = Some(Snapshot {
            at: t,
            limits: pairs
                .into_iter()
                .map(|(name, used, r)| Limit {
                    name: name.into(),
                    used,
                    reset: t + r,
                })
                .collect(),
        });
        m.next[i] = Some(Instant::now() + Duration::from_secs(3600))
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    fn claude(u: f64, r: i64) -> Option<Snapshot> {
        parse(
            1,
            &json!({"rate_limits":{"five_hour":{"used_percentage":u,"resets_at":r}}}),
            100,
        )
    }
    #[test]
    fn thresholds_once_per_window_and_provider() {
        let mut m = Monitor::default();
        for (v, n) in [(79.9, 0), (80., 1), (81., 0), (95., 1), (91., 0), (100., 0)] {
            assert_eq!(m.apply(1, claude(v, 200), 100).len(), n)
        }
        assert_eq!(m.apply(1, claude(95., 300), 100).len(), 1);
        assert_eq!(m.apply(0, claude(95., 300), 100).len(), 1);
        assert!(m.apply(1, claude(99., 80), 100).is_empty());
    }
    #[test]
    fn no_guesses_from_tokens_or_expired_data() {
        for i in 0..3 {
            assert!(parse(i, &json!({"usage":{"input_tokens":1234}}), 100).is_none())
        }
        assert!(claude(100.1, 200).is_none());
        let mut m = Monitor::default();
        m.apply(1, claude(74.5, 3000), 100);
        assert_eq!(m.strongest(999).unwrap().1.remaining(), "25%");
        assert!(m.strongest(1000).is_none());
        m.apply(1, None, 101);
        assert!(m.strongest(102).is_none());
        m.apply(1, claude(1., 200), 101);
        assert!(m.strongest(200).is_none());
    }
    #[test]
    fn provider_windows_and_countdowns() {
        let c=parse(0,&json!({"result":{"rateLimits":{"primary":{"usedPercent":23,"windowDurationMins":300,"resetsAt":3761},"secondary":{"usedPercent":12,"windowDurationMins":10080,"resetsAt":86500}}}}),100).unwrap();
        assert_eq!(c.limits[0].countdown(100), "01:01:01");
        assert_eq!(c.limits[1].countdown(100), "1d 00h 00m");
        let g=parse(2,&json!({"buckets":[{"modelId":"gemini-pro","remainingFraction":0.73,"resetTime":"1970-01-02T00:00:00Z"}]}),100).unwrap();
        assert_eq!(g.limits[0].remaining(), "73%");
        assert_eq!(g.limits[0].reset, 86400);
        assert!(
            parse(
                2,
                &json!({"buckets":[{"modelId":"bad","remainingFraction":-0.1,"resetTime":200}]}),
                100
            )
            .is_none()
        );
    }
    #[test]
    fn private_fields_are_not_forwarded() {
        let s=parse(1,&json!({"workspace":"private","rate_limits":{"seven_day":{"used_percentage":11,"resets_at":200}}}),100).unwrap();
        assert!(!serde_json::to_string(&s).unwrap().contains("private"));
    }
    #[test]
    #[ignore = "Explicit permission for Claude quota cache metadata"]
    fn check_claude_cache() {
        let s = claude_cache().expect("No supported cache");
        println!(
            "Claude quota windows = {}, current = {}",
            s.limits.len(),
            s.limits.iter().filter(|l| s.fresh(l, now())).count()
        );
    }
    #[test]
    #[ignore = "Explicit permission for a signed-in Codex quota read"]
    fn live_codex_limits() {
        let s = codex().expect("No Codex rate limits available");
        assert!(s.limits.iter().any(|l| s.fresh(l, now())));
        println!("{} current provider windows received", s.limits.len());
    }
}
