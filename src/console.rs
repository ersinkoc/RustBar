use portable_pty::{Child, CommandBuilder, MasterPty, PtySize, native_pty_system};
use std::path::PathBuf;
use std::{
    io::{Read, Write},
    num::NonZeroU16,
    path::Path,
    sync::{Arc, Mutex},
};

#[derive(Clone)]
pub struct Agent {
    pub slot: usize,
    pub name: &'static str,
    pub elapsed: u64,
    pub output: bool,
    pub sample_bytes: u64,
    pub ended: bool,
    pub history: [u8; 24],
}

pub struct Console {
    started: std::time::Instant,
    last_output: Arc<std::sync::atomic::AtomicU64>,
    stopped: Option<u64>,
    activity_history: [u8; 24],
    output_bytes: Arc<std::sync::atomic::AtomicU64>,
    pub title: String,
    child: Box<dyn Child + Send + Sync>,
    writer: Arc<Mutex<Box<dyn Write + Send>>>,
    _master: Box<dyn MasterPty + Send>,
    screen: Arc<Mutex<vt100::Parser>>,
}
pub const GEMINI_MISSING: &str =
    "Gemini CLI not found. Install Gemini CLI and Node.js, then refresh.";
fn gemini_command(paths: &[PathBuf]) -> Option<CommandBuilder> {
    // Resolve only absolute PATH entries. Never interpolate a project path
    // into cmd.exe or invoke a shim through a command string.
    for dir in paths.iter().filter(|d| d.is_absolute()) {
        let direct = dir.join("gemini.exe");
        if direct.is_file() {
            return Some(CommandBuilder::new(direct.as_os_str()));
        }
        if !dir.join("gemini.cmd").is_file() {
            continue;
        }
        let modules = if dir.ends_with(".bin") {
            dir.parent()?.to_owned()
        } else {
            dir.join("node_modules")
        };
        let bundle = modules.join("@google/gemini-cli/bundle/gemini.js");
        if !bundle.is_file() {
            continue;
        }
        if let Some(node) = paths
            .iter()
            .filter(|d| d.is_absolute())
            .map(|p| p.join("node.exe"))
            .find(|p| p.is_file())
        {
            let mut command = CommandBuilder::new(node.as_os_str());
            command.arg(bundle.as_os_str());
            return Some(command);
        }
    }
    None
}
fn gemini() -> Option<CommandBuilder> {
    gemini_command(&std::env::split_paths(&std::env::var_os("PATH")?).collect::<Vec<_>>())
}
pub fn gemini_available() -> bool {
    gemini().is_some()
}

impl Console {
    pub fn running(&mut self) -> bool {
        !matches!(self.child.try_wait(), Ok(Some(_)))
    }
    pub fn start(program: &str, dir: &Path) -> Result<Self, String> {
        Self::start_args(program, dir, &[])
    }
    fn start_args(program: &str, dir: &Path, args: &[&str]) -> Result<Self, String> {
        let mut command = if program == "gemini.exe" {
            gemini().ok_or_else(|| GEMINI_MISSING.to_owned())?
        } else {
            CommandBuilder::new(program)
        };
        let pair = native_pty_system()
            .openpty(PtySize {
                rows: 23,
                cols: 94,
                pixel_width: 0,
                pixel_height: 0,
            })
            .map_err(|e| e.to_string())?;
        if program == "powershell.exe" {
            command.args(["-NoLogo", "-NoProfile"])
        }
        if program == "cmd.exe" {
            command.arg("/d")
        }
        command.args(args.iter().copied());
        command.cwd(dir);
        let mut reader = pair.master.try_clone_reader().map_err(|e| e.to_string())?;
        let writer = pair.master.take_writer().map_err(|e| e.to_string())?;
        let child = pair
            .slave
            .spawn_command(command)
            .map_err(|e| e.to_string())?;
        let screen = Arc::new(Mutex::new(vt100::Parser::new(
            NonZeroU16::new(23).unwrap(),
            NonZeroU16::new(94).unwrap(),
            1500,
        )));
        let output = screen.clone();
        let started = std::time::Instant::now();
        let last_output = Arc::new(std::sync::atomic::AtomicU64::new(0));
        let activity = last_output.clone();
        let output_bytes = Arc::new(std::sync::atomic::AtomicU64::new(0));
        let counter = output_bytes.clone();
        let writer = Arc::new(Mutex::new(writer));
        let response = writer.clone();
        std::thread::spawn(move || {
            let mut chunk = [0; 8192];
            let mut tail = Vec::new();
            while let Ok(n) = reader.read(&mut chunk) {
                if n == 0 {
                    break;
                }
                if let Ok(mut parser) = output.lock() {
                    counter.fetch_add(n as u64, std::sync::atomic::Ordering::Relaxed);
                    activity.store(
                        started.elapsed().as_millis() as u64 + 1,
                        std::sync::atomic::Ordering::Relaxed,
                    );
                    parser.process(&chunk[..n]);
                    tail.extend_from_slice(&chunk[..n]);
                    if tail.windows(4).any(|s| s == b"\x1b[6n")
                        && let Ok(mut w) = response.lock()
                    {
                        let (r, c) = parser.screen().cursor_position();
                        let _ = w.write_all(format!("\x1b[{};{}R", r + 1, c + 1).as_bytes());
                        let _ = w.flush();
                    }
                    if chunk[..n].windows(3).any(|s| s == b"\x1b[c")
                        && let Ok(mut w) = response.lock()
                    {
                        let _ = w.write_all(b"\x1b[?1;2c");
                        let _ = w.flush();
                    }
                    tail.drain(..tail.len().saturating_sub(3));
                }
            }
        });
        Ok(Self {
            started,
            last_output,
            stopped: None,
            activity_history: [0; 24],
            output_bytes,
            title: program.to_owned(),
            child,
            writer,
            _master: pair.master,
            screen,
        })
    }
    pub fn agent(&mut self, slot: usize) -> Option<Agent> {
        let name = match self.title.as_str() {
            "codex.exe" => "Codex",
            "claude.exe" => "Claude",
            "gemini.exe" => "Gemini",
            _ => return None,
        };
        let elapsed = self.started.elapsed();
        if self.stopped.is_none() && self.child.try_wait().ok().flatten().is_some() {
            self.stopped = Some(elapsed.as_secs());
        }
        let last = self.last_output.load(std::sync::atomic::Ordering::Relaxed);
        self.activity_history.rotate_left(1);
        let count = self
            .output_bytes
            .swap(0, std::sync::atomic::Ordering::Relaxed);
        self.activity_history[23] = ((count as f32 + 1.).log2() * 6.).min(100.) as u8;
        Some(Agent {
            slot,
            name,
            history: self.activity_history,
            sample_bytes: count,
            elapsed: self.stopped.unwrap_or(elapsed.as_secs()),
            ended: self.stopped.is_some(),
            output: self.stopped.is_none()
                && last > 0
                && (elapsed.as_millis() as u64 + 1).saturating_sub(last) < 3000,
        })
    }
    pub fn input(&mut self, bytes: &[u8]) {
        if let Ok(mut p) = self.screen.lock() {
            p.screen_mut().set_scrollback(0)
        }
        if let Ok(mut writer) = self.writer.lock() {
            let _ = writer.write_all(bytes);
            let _ = writer.flush();
        }
    }
    pub fn scroll(&self, delta: isize) {
        if let Ok(mut p) = self.screen.lock() {
            let offset = p.screen().scrollback().saturating_add_signed(delta);
            p.screen_mut().set_scrollback(offset);
        }
    }
    pub fn frame(&self) -> String {
        let Ok(p) = self.screen.lock() else {
            return String::new();
        };
        let screen = p.screen();
        let (row, col) = screen.cursor_position();
        let mut lines = screen.rows(0, 94).collect::<Vec<_>>();
        if screen.scrollback() == 0
            && let Some(line) = lines.get_mut(row as usize)
        {
            while line.chars().count() < col as usize {
                line.push(' ')
            }
            let offset = line
                .char_indices()
                .nth(col as usize)
                .map(|p| p.0)
                .unwrap_or(line.len());
            line.insert(offset, '▏');
        }
        lines.join("\n")
    }
    pub fn key(&mut self, k: &gpui::Keystroke) {
        if k.modifiers.control
            && let Some(c) = k.key.as_bytes().first()
            && k.key.len() == 1
            && c.is_ascii_alphabetic()
        {
            self.input(&[c.to_ascii_uppercase() - 64]);
            return;
        }
        let text = match k.key.as_str() {
            "enter" => "\r",
            "backspace" => "\x7f",
            "space" => " ",
            "tab" => "\t",
            "escape" => "\x1b",
            "left" => "\x1b[D",
            "right" => "\x1b[C",
            "up" => "\x1b[A",
            "down" => "\x1b[B",
            "home" => "\x1b[H",
            "end" => "\x1b[F",
            "delete" => "\x1b[3~",
            "pageup" => return self.scroll(18),
            "pagedown" => return self.scroll(-18),
            _ => k
                .key_char
                .as_deref()
                .unwrap_or(if k.key.chars().count() == 1 {
                    &k.key
                } else {
                    ""
                }),
        };
        self.input(text.as_bytes());
    }
}
impl Drop for Console {
    fn drop(&mut self) {
        let _ = self.child.kill();
    }
}
#[test]
fn conpty_round_trip() {
    let mut t = Console::start("cmd.exe", &std::env::current_dir().unwrap()).unwrap();
    std::thread::sleep(std::time::Duration::from_secs(1));
    t.input(b"echo result=%PROCESSOR_ARCHITECTURE%\r");
    for _ in 0..60 {
        if t.frame().contains("result=AMD64") {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(100))
    }
    panic!("Console did not render response {:?}", t.frame());
}

#[test]
fn powershell_round_trip() {
    let mut t = Console::start("powershell.exe", &std::env::current_dir().unwrap()).unwrap();
    for _ in 0..80 {
        if t.frame().contains("PS ") {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100))
    }
    t.input(b"Write-Output (173 * 59)\r");
    for _ in 0..80 {
        if t.frame().contains("10207") {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(100))
    }
    panic!("PowerShell response missing")
}

#[cfg(test)]
mod live_agents {
    use super::*;
    fn probe(name: &str, args: &[&str]) {
        let dir =
            std::env::temp_dir().join(format!("RustBar-agent-{}-{}", name, std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut t = Console::start_args(name, &dir, args).expect("Agent launcher");
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(90);
        let mut seen = false;
        while std::time::Instant::now() < deadline {
            std::thread::sleep(std::time::Duration::from_millis(100));
            let frame = t.frame();
            seen |= frame.contains("RUSTBAR-8177");
            if let Some(exit) = t.child.try_wait().unwrap() {
                std::thread::sleep(std::time::Duration::from_millis(250));
                let frame = t.frame();
                seen |= frame.contains("RUSTBAR-8177");
                eprintln!("{name}: success={}, response={seen}", exit.success());
                assert!(exit.success() && seen);
                return;
            }
        }
        panic!("No response from {name}")
    }
    #[test]
    #[ignore = "Starts real interactive agent UIs, with no user input or trust changes"]
    fn interactive_startup() {
        let mut agents = ["codex.exe", "claude.exe"].map(|name| {
            Console::start(name, &std::env::current_dir().unwrap()).expect("Interactive agent")
        });
        for (index, agent) in agents.iter_mut().enumerate() {
            let name = agent.title.clone();
            let mut ready = false;
            for _ in 0..160 {
                std::thread::sleep(std::time::Duration::from_millis(125));
                let frame = agent.frame().to_lowercase();
                if frame.contains(name.trim_end_matches(".exe"))
                    || frame.contains("trust this")
                    || frame.contains("workspace trust")
                {
                    std::thread::sleep(std::time::Duration::from_millis(600));
                    ready = agent.child.try_wait().unwrap().is_none();
                    break;
                }
            }
            let sample = agent.agent(index).expect("Agent session");
            assert!(!sample.ended && sample.slot == index && sample.history[23] > 0);
            eprintln!(
                "{name}: rendered interactive UI = {ready}, recent output={}",
                sample.output
            );
            assert!(ready);
        }
        assert!(
            agents
                .iter_mut()
                .all(|a| a.child.try_wait().unwrap().is_none())
        );
    }
    const CHECK: &str = "Terminal transport smoke test. Do not use any tools, files or network. Your entire response should be the word RUSTBAR, then a hyphen, then the numerical result of 61 times 134 plus 3. No spaces.";
    #[test]
    #[ignore = "Uses a real signed-in Codex session and model quota"]
    fn codex() {
        probe(
            "codex.exe",
            &[
                "exec",
                "--ephemeral",
                "--ignore-user-config",
                "--skip-git-repo-check",
                "--sandbox",
                "read-only",
                CHECK,
            ],
        )
    }
    #[test]
    #[ignore = "Uses a real signed-in Claude session and model quota"]
    fn claude() {
        probe(
            "claude.exe",
            &[
                "--print",
                "--no-session-persistence",
                "--strict-mcp-config",
                "--tools",
                "",
                "--output-format",
                "text",
                CHECK,
            ],
        )
    }
}

#[test]
fn gemini_ignores_relative_search_paths() {
    assert!(gemini_command(&[]).is_none());
    assert!(gemini_command(&[PathBuf::from(".")]).is_none());
}
#[test]
#[ignore = "Starts the detected Gemini CLI with --version only. No prompts."]
fn gemini_startup() {
    let mut cli = Console::start_args("gemini.exe", &std::env::temp_dir(), &["--version"]).unwrap();
    for _ in 0..160 {
        if let Some(exit) = cli.child.try_wait().unwrap() {
            assert!(exit.success());
            std::thread::sleep(std::time::Duration::from_millis(250));
            let frame = cli.frame();
            let version = frame
                .split_whitespace()
                .find(|word| {
                    word.split('.').count() == 3
                        && word.split('.').all(|part| part.parse::<u32>().is_ok())
                })
                .expect("Gemini version");
            assert_eq!(cli.agent(0).unwrap().name, "Gemini");
            eprintln!("Gemini CLI {version} started in ConPTY");
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(125));
    }
    panic!("Gemini version command did not finish")
}
