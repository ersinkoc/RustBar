//! Explicit, read-only snapshot of the local Docker engine.
use crate::Bar;
use gpui::Context;
use std::{
    io::Read,
    os::windows::process::CommandExt,
    path::PathBuf,
    process::{Command, Stdio},
    time::{Duration, Instant},
};

#[derive(Clone, Debug)]
pub struct Container {
    pub name: String,
    pub image: String,
    pub state: String,
    pub status: String,
}
#[derive(Default)]
pub struct Inventory {
    pub items: Vec<Container>,
    pub loading: bool,
    pub error: Option<&'static str>,
    pub running_only: bool,
}
const UNAVAILABLE: &str = "Local Docker engine unavailable";
const LIMIT: u64 = 2 * 1024 * 1024;
type Result<T> = std::result::Result<T, &'static str>;
fn parse(raw: &[u8]) -> Result<Vec<Container>> {
    if raw.len() as u64 > LIMIT {
        return Err("Container list too large");
    }
    let mut list = Vec::new();
    for line in std::str::from_utf8(raw).map_err(|_| UNAVAILABLE)?.lines() {
        let mut f = line.split('\t');
        let mut next = || {
            f.next()
                .filter(|v| !v.is_empty() && v.len() <= 1024 && !v.chars().any(char::is_control))
                .map(str::to_owned)
                .ok_or(UNAVAILABLE)
        };
        let item = Container {
            name: next()?,
            image: next()?,
            state: next()?,
            status: next()?,
        };
        if f.next().is_some() {
            return Err(UNAVAILABLE);
        }
        list.push(item);
    }
    list.sort_by(|a, b| (a.state != "running", &a.name).cmp(&(b.state != "running", &b.name)));
    Ok(list)
}
fn snapshot() -> Result<Vec<Container>> {
    let cli = std::env::var_os("ProgramFiles")
        .map(PathBuf::from)
        .map(|p| p.join(r"Docker\Docker\resources\bin\docker.exe"))
        .filter(|p| p.is_file())
        .or_else(|| {
            std::env::split_paths(&std::env::var_os("PATH")?)
                .filter(|p| p.is_absolute())
                .map(|p| p.join("docker.exe"))
                .find(|p| p.is_file())
        })
        .ok_or("Docker CLI not installed")?;
    let mut child = Command::new(cli)
        .args([
            "--host",
            "npipe:////./pipe/docker_engine",
            "container",
            "ls",
            "--all",
            "--format",
            "{{.Names}}\t{{.Image}}\t{{.State}}\t{{.Status}}",
        ])
        .env_remove("DOCKER_CONTEXT")
        .env_remove("DOCKER_HOST")
        .env_remove("DOCKER_TLS_VERIFY")
        .env_remove("DOCKER_TLS")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped())
        .creation_flags(0x08000000)
        .spawn()
        .map_err(|_| UNAVAILABLE)?;
    let stdout = child.stdout.take().ok_or(UNAVAILABLE)?;
    let reader = std::thread::spawn(move || {
        let mut data = Vec::new();
        stdout.take(LIMIT + 1).read_to_end(&mut data).map(|_| data)
    });
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => break,
            Ok(Some(_)) => return Err(UNAVAILABLE),
            Ok(None) if started.elapsed() < Duration::from_secs(5) => {
                std::thread::sleep(Duration::from_millis(25))
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(UNAVAILABLE);
            }
        }
    }
    parse(
        &reader
            .join()
            .map_err(|_| UNAVAILABLE)?
            .map_err(|_| UNAVAILABLE)?,
    )
}
impl Bar {
    pub fn refresh_docker(&mut self, cx: &mut Context<Self>) {
        if self.tools.docker.loading {
            return;
        }
        self.tools.docker.loading = true;
        self.tools.docker.error = None;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = cx.background_executor().spawn(async { snapshot() }).await;
            let _ = this.update(cx, |s, cx| {
                let d = &mut s.tools.docker;
                d.loading = false;
                match result {
                    Ok(items) => d.items = items,
                    Err(message) => {
                        d.items.clear();
                        d.error = Some(message)
                    }
                }
                cx.notify()
            });
        })
        .detach()
    }
}
#[cfg(feature = "visual-tests")]
pub fn sample() -> Inventory {
    let raw=b"atlas-api\tatlas/api:1.9\trunning\tUp 23 minutes (healthy)\natlas-db\tpostgres:18\trunning\tUp 2 hours\nqueue\tredis:8\tpaused\tUp 2 hours (Paused)\nweb\tnginx:stable\trunning\tUp 35 minutes\nworker\tatlas/jobs:1.9\texited\tExited (0)";
    Inventory {
        items: parse(raw).unwrap(),
        ..Default::default()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_inventory() {
        let list = parse(
            b"worker\tbatch:v1\texited\tExited (0)\r\napi\tserver\trunning\tUp 4 minutes\r\n",
        )
        .unwrap();
        assert_eq!(list[0].name, "api");
        assert!(parse(b"").unwrap().is_empty());
        assert!(parse(b"missing\tfields").is_err());
        assert!(parse(&vec![0; LIMIT as usize + 1]).is_err());
    }
    #[test]
    #[ignore = "Read the local engine without printing container identifiers"]
    fn local_engine() {
        let rows = snapshot().unwrap();
        eprintln!(
            "Containers={}, running={}",
            rows.len(),
            rows.iter().filter(|r| r.state == "running").count()
        );
    }
}
