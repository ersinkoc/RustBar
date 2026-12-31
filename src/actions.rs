//! Project-scoped, opt-in GitHub Actions snapshots.
use crate::Bar;
use gpui::Context;
use std::{
    io::Read,
    os::windows::process::CommandExt,
    path::PathBuf,
    process::{Command, Stdio},
    time::{Duration, Instant},
};
#[derive(Default)]
pub struct Dashboard {
    pub repo: Option<String>,
    pub result: Option<Result<Vec<Run>, &'static str>>,
    pub loading: bool,
}
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Run {
    pub workflow_name: Option<String>,
    pub head_branch: Option<String>,
    pub number: u64,
    pub status: String,
    pub conclusion: Option<String>,
    pub database_id: u64,
}
impl Run {
    pub fn state(&self) -> (&'static str, u32) {
        match (self.status.as_str(), self.conclusion.as_deref()) {
            ("completed", Some("success")) => ("Passed", 0x66edc4),
            ("completed", Some("failure" | "timed_out" | "startup_failure")) => {
                ("Failed", 0xff829e)
            }
            ("completed", Some("cancelled")) => ("Cancelled", 0xb1b5d1),
            ("completed", Some("skipped")) => ("Skipped", 0xb1b5d1),
            ("in_progress", _) => ("Running", 0x80baff),
            ("queued" | "waiting" | "requested" | "pending", _) => ("Waiting", 0xffce81),
            _ => ("Other", 0xb1b5d1),
        }
    }
}
pub fn origin(url: &str) -> Option<String> {
    let path = [
        "https://github.com/",
        "git@github.com:",
        "ssh://git@github.com/",
    ]
    .iter()
    .find_map(|s| url.strip_prefix(s))?;
    let path = path.strip_suffix(".git").unwrap_or(path);
    let (owner, repo) = path.split_once('/')?;
    if owner.is_empty()
        || owner.len() > 39
        || owner.starts_with('-')
        || owner.ends_with('-')
        || !owner
            .bytes()
            .all(|x| x.is_ascii_alphanumeric() || x == b'-')
        || matches!(repo, "" | "." | "..")
        || repo.len() > 100
        || !repo
            .bytes()
            .all(|x| x.is_ascii_alphanumeric() || b"._-".contains(&x))
    {
        return None;
    }
    Some(path.into())
}
const ERROR: &str = "Offline or no access. Check GitHub CLI sign-in.";
fn snapshot(repo: &str) -> Result<Vec<Run>, &'static str> {
    github([
        "run",
        "list",
        "--repo",
        &format!("github.com/{repo}"),
        "--limit",
        "12",
        "--json",
        "workflowName,headBranch,number,status,conclusion,databaseId",
    ])
}
pub(crate) fn github<T: serde::de::DeserializeOwned, const N: usize>(
    args: [&str; N],
) -> Result<T, &'static str> {
    let exe = std::env::var_os("ProgramFiles")
        .map(PathBuf::from)
        .map(|p| p.join(r"GitHub CLI\gh.exe"))
        .filter(|p| p.is_file())
        .or_else(|| {
            std::env::split_paths(&std::env::var_os("PATH")?)
                .filter(|p| p.is_absolute())
                .map(|p| p.join("gh.exe"))
                .find(|p| p.is_file())
        })
        .ok_or("GitHub CLI not installed")?;
    let mut child = Command::new(exe)
        .args(args)
        .env_remove("GH_REPO")
        .env("GH_HOST", "github.com")
        .env("GH_PROMPT_DISABLED", "1")
        .env("GH_NO_UPDATE_NOTIFIER", "1")
        .creation_flags(0x08000000)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|_| ERROR)?;
    let out = child.stdout.take().ok_or(ERROR)?;
    let reader = std::thread::spawn(move || {
        let mut buf = Vec::new();
        out.take(262145).read_to_end(&mut buf).map(|_| buf)
    });
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(s)) if s.success() => break,
            Ok(Some(_)) => return Err(ERROR),
            Ok(None) if start.elapsed() < Duration::from_secs(12) => {
                std::thread::sleep(Duration::from_millis(40))
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(ERROR);
            }
        }
    }
    let bytes = reader.join().map_err(|_| ERROR)?.map_err(|_| ERROR)?;
    if bytes.len() > 262144 {
        return Err(ERROR);
    }
    serde_json::from_slice(&bytes).map_err(|_| ERROR)
}
impl Bar {
    pub fn load_actions(&mut self, cx: &mut Context<Self>) {
        let panel = &mut self.tools.actions;
        let Some(repo) = panel.repo.clone() else {
            return;
        };
        if panel.loading {
            return;
        }
        panel.loading = true;
        panel.result = None;
        let epoch = self.tools.worktree_epoch;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { snapshot(&repo) })
                .await;
            let _ = this.update(cx, |s, cx| {
                if s.tools.worktree_epoch == epoch {
                    s.tools.actions.loading = false;
                    s.tools.actions.result = Some(result);
                    cx.notify()
                }
            });
        })
        .detach()
    }
}
#[cfg(feature = "visual-tests")]
pub fn sample() -> Dashboard {
    let rows = [
        "success",
        "in_progress",
        "failure",
        "success",
        "queued",
        "success",
        "success",
        "success",
        "cancelled",
        "success",
        "success",
        "success",
    ];
    let runs = rows
        .into_iter()
        .enumerate()
        .map(|(i, state)| Run {
            workflow_name: Some(
                [
                    "Windows release",
                    "Build and test",
                    "WebAssembly SDK",
                    "Visual checks",
                ][i % 4]
                    .into(),
            ),
            head_branch: Some(["main", "feature/glass", "sdk/metrics", "main"][i % 4].into()),
            number: 418 - i as u64,
            status: if matches!(state, "queued" | "in_progress") {
                state
            } else {
                "completed"
            }
            .into(),
            conclusion: Some(state.into()),
            database_id: 0,
        })
        .collect();
    Dashboard {
        repo: Some("studio/northstar".into()),
        result: Some(Ok(runs)),
        loading: false,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn github_only() {
        for s in [
            "https://github.com/a/b.git",
            "ssh://git@github.com/a/b",
            "git@github.com:a/b",
        ] {
            assert_eq!(origin(s).as_deref(), Some("a/b"))
        }
        for s in [
            "https://github.com.evil/a/b",
            "https://github.com/a/../b",
            "https://github.com/a/b?x",
            "https://github.com/a/..",
            "git@github.com:-a/x",
            "https://user@github.com/a/b",
        ] {
            assert!(origin(s).is_none())
        }
    }
    #[test]
    fn missing_conclusions() {
        let mut r:Run=serde_json::from_str(r#"{"workflowName":null,"headBranch":null,"number":3,"databaseId":1,"status":"in_progress","conclusion":null}"#).unwrap();
        assert_eq!(r.state().0, "Running");
        r.status = "completed".into();
        assert_eq!(r.state().0, "Other");
        r.conclusion = Some("timed_out".into());
        assert_eq!(r.state().0, "Failed");
    }
    #[test]
    #[ignore = "Uses the signed-in GitHub CLI for the public RustBar repository"]
    fn live() {
        let rows = snapshot("ersinkoc/RustBar").unwrap();
        assert!(!rows.is_empty() && rows.len() <= 12);
        assert!(rows.iter().all(|r| r.database_id > 0));
    }
}
