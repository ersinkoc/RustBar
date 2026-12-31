//! Named dock configurations. Preserve the user's pins, boards, display mapping and window seats.
use crate::{Bar, settings::Settings, themes::Style};
use gpui::Context;
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};
pub const NAMES: [&str; 10] = [
    "Minimal",
    "Classic Windows",
    "macOS Style",
    "Developer",
    "AI Engineer",
    "Creator",
    "Focus",
    "Productivity",
    "Gaming",
    "System Monitor",
];
pub const DETAILS: [&str; 10] = [
    "Apps, clock and tray",
    "Full taskbar on the primary display",
    "Floating apps with magnification",
    "Git, terminal, Docker, CPU and RAM",
    "Agent sessions and quota windows",
    "Media, colors and clipboard shelf",
    "Timer, tasks and quiet mode",
    "Calendar, meetings and notifications",
    "GPU, temperature, CPU, sound and UI FPS",
    "Live CPU and memory graphs",
];
pub const COLORS: [u32; 10] = [
    0xc6d8ff, 0x83baff, 0xffb7cf, 0x76ebc3, 0xcab4ff, 0xffa777, 0x9fe0c8, 0xffda87, 0xff739b,
    0x79daff,
];
pub const SCENES: [usize; 10] = [2, 3, 5, 4, 0, 1, 2, 4, 3, 0];
#[derive(Clone, Serialize, Deserialize)]
pub struct Backup {
    style: Style,
    design: Option<usize>,
    motion: bool,
    widgets: [bool; 4],
    hide: usize,
    taskbar: bool,
}
impl Backup {
    fn capture(p: &Settings, taskbar: bool) -> Self {
        Self {
            style: Style::capture(p),
            design: p.design,
            motion: p.motion,
            widgets: p.widgets,
            hide: p.hide_mode,
            taskbar,
        }
    }
    fn restore(self, p: &mut Settings) -> bool {
        self.style.restore(p);
        p.design = self.design.filter(|i| *i < NAMES.len());
        p.motion = self.motion;
        p.widgets = self.widgets;
        p.hide_mode = self.hide % 3;
        self.taskbar
    }
}
pub fn apply(p: &mut Settings, i: usize, taskbar: bool) {
    if p.design != Some(i) || p.before_design.is_none() {
        p.before_design = Some(Backup::capture(p, taskbar));
    }
    p.design = Some(i);
    p.choose_scene(SCENES[i]);
    p.accent = Some(COLORS[i]);
    p.density = match i {
        0 | 1 | 3 | 9 => 0,
        2 | 5 => 2,
        _ => 1,
    };
    p.material = if i == 1 { 2 } else { 1 };
    p.motion = !matches!(i, 0 | 1);
    p.widgets = match i {
        0 => [false; 4],
        6 => [false, true, false, false],
        5 => [false, false, true, true],
        _ => [true; 4],
    };
    p.hide_mode = 0;
}
impl Bar {
    pub fn designs(&mut self, cx: &mut Context<Self>) {
        self.tools.design_choice = Some(self.prefs.design.unwrap_or(2));
        self.load_themes(cx);
        cx.notify()
    }
    pub fn commit_design(&mut self, undo: bool, cx: &mut Context<Self>) {
        let mut next = self.prefs.clone();
        let taskbar = if undo {
            let Some(prev) = next.before_design.take() else {
                return;
            };
            prev.restore(&mut next)
        } else {
            let Some(i) = self.tools.design_choice else {
                return;
            };
            apply(&mut next, i, self.takeover.is_some());
            i == 1
        };
        if next.save().is_err() {
            self.note(self.tr("Could not save preferences").into());
            cx.notify();
            return;
        }
        self.prefs = next;
        self.tools.design_choice = Some(self.prefs.design.unwrap_or(2));
        self.tools.sensors = Default::default();
        if self.takeover.is_some() != taskbar {
            self.change_mode()
        }
        self.refresh_hero(cx);
        cx.notify()
    }
    pub fn sensor_tick(&mut self, cx: &mut Context<Self>) {
        if self.prefs.design != Some(8)
            || self.tools.sensors.busy
            || self
                .tools
                .sensors
                .at
                .is_some_and(|t| t.elapsed() < Duration::from_secs(5))
        {
            return;
        }
        self.tools.sensors.busy = true;
        cx.spawn(async move |this, cx| {
            let sample = cx.background_executor().spawn(async { read_gpu() }).await;
            let _ = this.update(cx, |bar, cx| {
                if bar.prefs.design == Some(8) {
                    bar.tools.sensors = Sensors {
                        busy: false,
                        at: Some(Instant::now()),
                        sample,
                    };
                    cx.notify()
                }
            });
        })
        .detach();
    }
}
#[derive(Default)]
pub struct Sensors {
    busy: bool,
    at: Option<Instant>,
    pub sample: Option<(u8, i16)>,
}
fn read_gpu() -> Option<(u8, i16)> {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    let exe =
        std::path::PathBuf::from(std::env::var_os("SystemRoot")?).join("System32/nvidia-smi.exe");
    let mut child = Command::new(exe)
        .args([
            "-i",
            "0",
            "--query-gpu=utilization.gpu,temperature.gpu",
            "--format=csv,noheader,nounits",
        ])
        .creation_flags(0x08000000)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .ok()?;
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => break,
            Ok(Some(_)) => return None,
            Ok(None) if start.elapsed() < Duration::from_secs(2) => {
                std::thread::sleep(Duration::from_millis(40))
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
    let out = child.wait_with_output().ok()?;
    let text = std::str::from_utf8(&out.stdout).ok()?;
    parse_gpu(text)
}
fn parse_gpu(text: &str) -> Option<(u8, i16)> {
    let (load, temp) = text.trim().split_once(',')?;
    let load = load.trim().parse::<f32>().ok()?;
    let temp = temp.trim().parse::<f32>().ok()?;
    ((0.0..=100.0).contains(&load) && (-40.0..=150.0).contains(&temp))
        .then_some((load.round() as u8, temp.round() as i16))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn decimal_readings_and_missing_sensors() {
        assert_eq!(parse_gpu("7, 55.34"), Some((7, 55)));
        assert_eq!(parse_gpu("N/A, 52"), None);
        assert_eq!(parse_gpu("1, NaN"), None);
    }
    #[test]
    fn presets_keep_custom_layout_and_undo_after_restart() {
        for (i, &accent) in COLORS.iter().enumerate() {
            let mut p = Settings {
                accent: Some(0x345678),
                wallpaper: Some("custom.png".into()),
                pins: vec!["Demo.exe".into()],
                hide_mode: 2,
                motion: false,
                ..Default::default()
            };
            let original = serde_json::to_value(&p).unwrap();
            apply(&mut p, i, true);
            assert_eq!(p.pins, ["Demo.exe"]);
            assert_eq!(p.design, Some(i));
            assert_eq!(p.accent, Some(accent));
            let mut reloaded: Settings =
                serde_json::from_slice(&serde_json::to_vec(&p).unwrap()).unwrap();
            assert!(
                reloaded
                    .before_design
                    .take()
                    .unwrap()
                    .restore(&mut reloaded)
            );
            assert_eq!(serde_json::to_value(reloaded).unwrap(), original);
        }
    }
    #[test]
    #[ignore = "Requires NVIDIA telemetry on this Windows machine"]
    fn live_gpu() {
        assert!(read_gpu().is_some())
    }
}
