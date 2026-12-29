#![windows_subsystem = "windows"]
mod boards;
mod desktop;
mod i18n;
mod launcher;
mod media;
mod meter;
mod model;
mod overflow;
mod settings;
mod shell;
mod surfaces;
mod taskbar;
mod tray_catalog;
mod view;
mod workbench;
use settings::Settings;
use std::{cell::RefCell, rc::Rc, sync::Arc};

use desktop::{Monitor, Snapshot};
use gpui::{App, Bounds, WindowBounds, WindowKind, WindowOptions, point, prelude::*, px, size};
use model::Focus;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::time::{Duration, Instant};

struct Bar {
    tools: workbench::Tools,
    id: isize,
    takeover: Option<taskbar::Lease>,
    keyboard: gpui::FocusHandle,
    query: String,
    expanded: bool,
    top: bool,
    state: Snapshot,
    prefs: Settings,
    screens: Vec<desktop::Screen>,
    tab: usize,
    workspace: boards::Workspace,
    apps: Vec<launcher::Entry>,
    selected: Option<isize>,
    preview: Rc<RefCell<shell::Preview>>,
    tray: Option<shell::Tray>,
    host: Option<native_tray::Host>,
    auto_tray: bool,
    local_icons: bool,
    media: std::sync::mpsc::Sender<u8>,
    track: media::Track,
    levels: meter::Meter,
    notifications: Vec<(String, String)>,
    unread: bool,
    last_notice: Option<Instant>,
    icons: Vec<Option<Arc<gpui::RenderImage>>>,
    history: [u8; 40],
    ram_history: [u8; 40],
    sample_count: usize,
    focus: Focus,
    minutes: u64,
    page: usize,
    error: bool,
}

impl Bar {
    fn new(
        window: &mut gpui::Window,
        id: isize,
        expanded: bool,
        prefs: Settings,
        cx: &mut gpui::Context<Self>,
    ) -> Self {
        cx.spawn(async move |this, cx| {
            let apps = cx
                .background_executor()
                .spawn(async { launcher::scan() })
                .await;
            let _ = this.update(cx, |bar, cx| {
                bar.apps = apps;
                bar.launcher_icons(cx);
                cx.notify()
            });
        })
        .detach();
        let wallpaper = prefs.wallpaper.clone();
        let scene = prefs.scene();
        cx.spawn(async move |this, cx| {
            let hero = cx
                .background_executor()
                .spawn(async move { workbench::landscape(wallpaper.as_deref(), scene) })
                .await;
            let _ = this.update(cx, |bar, cx| {
                bar.tools.hero = hero;
                bar.refresh_services(cx);
                cx.notify()
            });
        })
        .detach();
        let (media, updates) = media::start();
        cx.spawn(async move |this, cx| {
            let mut animate = false;
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(if animate { 40 } else { 150 }))
                    .await;
                let event = shell::event();
                let update = updates.try_recv().ok();
                if event == 0 && update.is_none() {
                    let _ = this.update(cx, |s, cx| {
                        animate = s.animate_levels();
                        s.levels.enable(animate);
                        if animate || (s.expanded && s.tab == 8 && !s.tools.sessions.is_empty()) {
                            cx.notify()
                        }
                    });
                    if this.upgrade().is_none() {
                        break;
                    }
                    continue;
                }
                if this
                    .update(cx, |bar, cx| {
                        if event == 3 {
                            if bar.takeover.is_some() {
                                bar.change_mode()
                            }
                        } else if event != 0 {
                            if event == 1 || !bar.expanded {
                                bar.toggle()
                            }
                            if event == 2 {
                                bar.open_tab(2)
                            } else {
                                bar.tab = 5;
                            }
                        }
                        #[cfg(feature = "visual-tests")]
                        let update = if std::env::args().any(|a| a == "--visual-test") {
                            None
                        } else {
                            update
                        };
                        if let Some((track, failed)) = update {
                            if failed {
                                bar.note(bar.tr("Media control unavailable").into())
                            } else if !track.title.is_empty() && track.title != bar.track.title {
                                bar.note(track.title.clone())
                            }
                            if let Some(old) = &bar.track.art
                                && !track.art.as_ref().is_some_and(|new| Arc::ptr_eq(old, new))
                            {
                                cx.drop_image(old.clone(), None)
                            }
                            if track.title != bar.track.title || track.artist != bar.track.artist {
                                bar.tools.track_id = bar.tools.track_id.wrapping_add(1);
                            }
                            bar.track = track;
                        }
                        cx.notify()
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
        cx.spawn(async move |this, cx| {
            let mut monitor = Monitor::default();
            let mut refresh = true;
            let executor = cx.background_executor().clone();
            loop {
                let (next, snapshot, plugins) = executor
                    .spawn(async move {
                        let snapshot = monitor.read();
                        (monitor, snapshot, refresh.then(boards::scan))
                    })
                    .await;
                monitor = next;
                refresh = !refresh;
                if this
                    .update(cx, |bar, cx| {
                        let changed = bar
                            .host
                            .as_mut()
                            .is_some_and(|host| host.refresh(Instant::now()));
                        if changed {
                            bar.tools.audit_visible = false;
                            bar.tools.catalog.invalidate();
                            for tile in &bar.tools.tray_tiles {
                                tile.borrow_mut().clear()
                            }
                            bar.read_tray(None, cx);
                        }
                        if let Some((catalog, invalid)) = plugins {
                            bar.workspace.catalog = catalog;
                            bar.workspace.catalog.extend(bar.tools.feeds.clone());
                            bar.tools.launched += 1;
                            if bar.tools.launched.is_multiple_of(150) {
                                bar.refresh_services(cx)
                            }
                            bar.workspace.invalid = invalid;
                            bar.read_tray(None, cx);
                        } else if bar.host.is_some() {
                            bar.reconcile_tray(cx)
                        }
                        if matches!(bar.tab, 9 | 11 | 12) || !bar.expanded {
                            bar.controls(controls::Change::Read, cx)
                        }

                        if let Some(host) = &bar.host {
                            let notes = host.drain_notices();
                            for message in notes {
                                bar.note(message)
                            }
                        }
                        for task in &bar.state.tasks {
                            if let Some(icon) = &task.icon
                                && !snapshot.tasks.iter().any(|t| t.pid == task.pid)
                            {
                                cx.drop_image(icon.clone(), None);
                            }
                        }
                        if let Some(cpu) = snapshot.usage {
                            bar.history.rotate_left(1);
                            bar.history[39] = cpu;
                            bar.ram_history.rotate_left(1);
                            bar.ram_history[39] = snapshot.ram.min(100) as u8;
                            bar.sample_count = (bar.sample_count + 1).min(40);
                        }
                        bar.state = snapshot;
                        bar.page = bar.page.min(bar.results().len().saturating_sub(1) / 5);
                        let running = matches!(bar.focus, Focus::Running(_));
                        bar.focus.tick(Instant::now());
                        if running && matches!(bar.focus, Focus::Done) {
                            bar.note(bar.tr("Focus complete").into())
                        }
                        let screens = desktop::screens();
                        let resized = bar.screens != screens;
                        if resized {
                            bar.screens = screens;
                            bar.prefs.screen %= bar.screens.len();
                        }
                        let refresh_layout = bar
                            .takeover
                            .as_ref()
                            .is_some_and(|lease| changed || resized || !lease.healthy());
                        if refresh_layout {
                            bar.takeover = Some(bar.taskbar_layout());
                        }
                        if resized
                            || refresh_layout
                            || bar
                                .takeover
                                .as_ref()
                                .is_some_and(|t| t.covered_by_explorer())
                        {
                            bar.place()
                        }
                        cx.notify();
                    })
                    .is_err()
                {
                    break;
                }
                executor.timer(Duration::from_secs(1)).await;
            }
        })
        .detach();
        if std::env::args().any(|a| a == "--taskbar") {
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(500))
                    .await;
                let _ = this.update(cx, |bar, cx| {
                    bar.change_mode();
                    cx.notify()
                });
            })
            .detach();
        }
        if std::env::args().any(|a| a == "--verify-tray") {
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(1100))
                    .await;
                let _ = this.update(cx, |bar, cx| {
                    if bar.expanded && bar.tab == 9 {
                        bar.inspect_hidden(cx)
                    }
                });
            })
            .detach();
        }
        let mode =
            tray_catalog::Mode::resolve(prefs.standalone, prefs.local_icons, std::env::args());
        let local_icons = mode == tray_catalog::Mode::Local;
        let auto_tray = mode == tray_catalog::Mode::Automatic;
        let host = native_tray::Host::start();
        if host.is_none() {
            cx.quit()
        }
        #[cfg(feature = "visual-tests")]
        if std::env::args().any(|a| a == "--visual-test") {
            cx.spawn_in(window, async move |this, cx| {
                cx.background_executor().timer(Duration::from_secs(2)).await;
                let _ = this.update_in(cx, |s, _, cx| {
                    if std::env::args().any(|a| a == "--visual-media") {
                        s.track = media::Track {
                            title: "Last Train Home".into(),
                            artist: "RustBar  ·  Visual preview".into(),
                            playing: false,
                            elapsed: 102,
                            duration: 245,
                            art: None,
                            accent: Some(0x4654ac),
                        };
                    }
                    if std::env::args().any(|a| a == "--visual-notice") {
                        s.note(s.tr("Focus complete").into())
                    }
                    cx.notify()
                });
                if std::env::args().any(|a| a == "--command-reel") {
                    use std::io::Write;
                    let mut output = std::io::BufWriter::new(
                        std::fs::File::create("target/launcher.rgba").unwrap(),
                    );
                    for frame in 0..156usize {
                        let ok = this.update_in(cx, |s, w, cx| {
                            if !s.expanded
                                || s.auto_tray
                                || s.local_icons
                                || !matches!(s.tab, 3 | 9 | 5)
                            {
                                return false;
                            }
                            match frame {
                                0 => {
                                    s.open_tab(3);
                                    s.query = "/".into();
                                }
                                14 | 21 | 28 | 35 | 42 | 49 => {
                                    s.tools.cursor += 1;
                                }
                                58 => {
                                    s.navigate(9, cx);
                                }
                                77 => {
                                    s.tools.tray_filter = 2;
                                }
                                93 => {
                                    s.tools.tray_filter = 0;
                                }
                                106 => {
                                    s.open_tab(3);
                                    s.query = "/".into();
                                    s.tools.cursor = 0;
                                }
                                124 => s.navigate(5, cx),
                                _ => {}
                            }
                            if s.tab == 3 && s.query != "/" {
                                return false;
                            }
                            cx.notify();
                            let pixels = w.render_to_image().expect("Render launcher");
                            let h = pixels
                                .height()
                                .saturating_sub((w.scale_factor() * 68.) as u32);
                            if frame == 0 {
                                std::fs::write(
                                    "target/launcher-size.txt",
                                    format!("{}x{h}", pixels.width()),
                                )
                                .unwrap()
                            }
                            output
                                .write_all(
                                    &pixels.as_raw()[..pixels.width() as usize * h as usize * 4],
                                )
                                .unwrap();
                            true
                        });
                        if !matches!(ok, Ok(true)) {
                            break;
                        }
                        cx.background_executor()
                            .timer(Duration::from_millis(32))
                            .await;
                    }
                    output.flush().unwrap();
                    let _ = this.update_in(cx, |_, _, cx| cx.quit());
                    return;
                }
                if std::env::args().any(|a| a == "--visual-reel") {
                    use std::io::Write;
                    let mut out =
                        std::io::BufWriter::new(std::fs::File::create("target/reel.rgba").unwrap());
                    for frame in 0..252usize {
                        let ok = this.update_in(cx, |s, w, cx| {
                            if !matches!(s.tab, 11 | 12)
                                || !s.expanded
                                || s.auto_tray
                                || s.local_icons
                            {
                                return false;
                            }
                            if frame == 149 || frame == 220 {
                                s.tab = if frame == 149 { 12 } else { 11 };
                                s.reconcile_tray(cx);
                            }
                            if frame == 185 {
                                s.tools.tray_filter = 2
                            }
                            if frame == 207 {
                                s.tools.tray_filter = 0
                            }
                            s.tools.demo_frame = frame;
                            s.tools.music = (22..106).contains(&frame);
                            s.tools.agenda = (106..139).contains(&frame);
                            s.track.playing = frame < 99;
                            s.track.elapsed = 102 + frame.min(99) as u64 / 24;
                            if frame == 49 {
                                s.note(s.tr("Focus complete").into())
                            }
                            if frame == 106 {
                                s.last_notice = None
                            }
                            cx.notify();
                            let pixels = w.render_to_image().expect("Render compact panel");
                            if frame == 0 {
                                std::fs::write(
                                    "target/reel-size.txt",
                                    format!("{}x{}", pixels.width(), pixels.height()),
                                )
                                .unwrap()
                            }
                            out.write_all(pixels.as_raw()).unwrap();
                            true
                        });
                        if !matches!(ok, Ok(true)) {
                            break;
                        }
                        cx.background_executor()
                            .timer(Duration::from_millis(32))
                            .await;
                    }
                    out.flush().unwrap();
                    let _ = this.update_in(cx, |_, _, cx| cx.quit());
                    return;
                }
                cx.background_executor().timer(Duration::from_secs(3)).await;
                if std::env::args().any(|a| a == "--audit-reel") {
                    use std::io::Write;
                    let mut output = std::io::BufWriter::new(
                        std::fs::File::create("target/audit.rgba").unwrap(),
                    );
                    for frame in 0..144usize {
                        let ok = this.update_in(cx, |s, w, cx| {
                            if s.tab != 9
                                || !s.expanded
                                || !s.tools.audit_visible
                                || s.tools.checked_only
                                || s.tools.inspection.is_none()
                            {
                                return false;
                            }
                            cx.notify();
                            let pixels = w.render_to_image().expect("Render verification panel");
                            let h = pixels
                                .height()
                                .saturating_sub((w.scale_factor() * 68.) as u32);
                            if frame == 0 {
                                std::fs::write(
                                    "target/audit-size.txt",
                                    format!("{}x{h}", pixels.width()),
                                )
                                .unwrap()
                            }
                            output
                                .write_all(
                                    &pixels.as_raw()[..pixels.width() as usize * h as usize * 4],
                                )
                                .unwrap();
                            true
                        });
                        if !matches!(ok, Ok(true)) {
                            break;
                        }
                        cx.background_executor()
                            .timer(Duration::from_millis(40))
                            .await;
                    }
                    output.flush().unwrap();
                }
                let _ = this.update_in(cx, |s, w, cx| {
                    if (!s.expanded && !s.auto_tray && !s.local_icons)
                        || s.expanded
                            && ((s.tab == 9 && s.tools.audit_visible)
                                || s.tab == 11
                                || (s.tab == 3 && s.query == "/")
                                || s.tab == 5
                                || (matches!(s.tab, 9 | 12) && !s.auto_tray && !s.local_icons))
                    {
                        if !s.expanded {
                            desktop::check_islands(s.id, w.scale_factor());
                        }
                        let frame = w.render_to_image().expect("Render test image");
                        let h = if !s.expanded || matches!(s.tab, 11 | 12) {
                            frame.height()
                        } else {
                            frame
                                .height()
                                .saturating_sub((w.scale_factor() * 68.) as u32)
                        };
                        image::imageops::crop_imm(&frame, 0, 0, frame.width(), h)
                            .to_image()
                            .save(if !s.expanded {
                                "target/dock-preview.png"
                            } else if s.tab == 12 {
                                "target/pocket-preview.png"
                            } else if s.tab == 11 {
                                if s.tools.music {
                                    "target/media-preview.png"
                                } else if s.tools.agenda {
                                    "target/agenda-preview.png"
                                } else {
                                    "target/glance-preview.png"
                                }
                            } else if s.tab == 3 {
                                "target/commands-preview.png"
                            } else if s.tab == 9 && s.tools.audit_visible {
                                "target/inspector-preview.png"
                            } else if s.tab == 9 {
                                "target/standalone-preview.png"
                            } else {
                                if std::env::args().any(|a| a == "--visual-notice") {
                                    "target/notice-preview.png"
                                } else {
                                    "target/home-preview.png"
                                }
                            })
                            .expect("Save home preview");
                    }
                    cx.quit();
                });
            })
            .detach();
        }
        let keyboard = cx.focus_handle();
        keyboard.focus(window, cx);
        Self {
            tools: workbench::Tools {
                music: std::env::args().any(|a| a == "--media"),
                agenda: std::env::args().any(|arg| arg == "--agenda"),
                tray_tiles: (0..44).map(|_| Default::default()).collect(),
                project: prefs
                    .project
                    .clone()
                    .filter(|p| p.is_dir())
                    .unwrap_or_else(|| std::env::current_dir().unwrap_or_default()),
                ..Default::default()
            },
            takeover: None,
            keyboard,
            query: if std::env::args().any(|a| a == "--commands") {
                "/".to_owned()
            } else {
                String::new()
            },
            id,
            expanded,
            top: prefs.top,
            screens: desktop::screens(),
            icons: prefs.pins.iter().map(|p| desktop::pin_icon(p)).collect(),
            prefs,
            tab: if std::env::args().any(|a| matches!(a.as_str(), "--commands" | "--launcher")) {
                3
            } else if std::env::args().any(|a| a == "--quick-tray") {
                12
            } else if desktop::GLANCE.get() {
                11
            } else if std::env::args().any(|a| matches!(a.as_str(), "--tray" | "--verify-tray")) {
                9
            } else if std::env::args().any(|a| a == "--boards") {
                4
            } else {
                5
            },
            workspace: Default::default(),
            apps: vec![],
            selected: None,
            preview: Default::default(),
            auto_tray,
            local_icons,
            tray: shell::Tray::install(id, host.as_ref()),
            host,
            media,
            track: Default::default(),
            levels: meter::Meter::start(),
            notifications: vec![],
            unread: false,
            last_notice: None,
            state: Snapshot::default(),
            history: [0; 40],
            ram_history: [0; 40],
            sample_count: 0,
            focus: Focus::Ready,
            minutes: 25,
            page: 0,
            error: false,
        }
    }
    fn animate_levels(&self) -> bool {
        #[cfg(feature = "visual-tests")]
        if std::env::args().any(|a| a == "--visual-test") {
            return false;
        }
        self.track.playing
            && self.prefs.motion
            && ((!self.expanded && self.prefs.widgets[2])
                || (self.expanded
                    && (self.tab == 11 && (self.tools.music || !self.tools.agenda)
                        || self.tab == 0 && self.prefs.widgets[2])))
    }
    fn levels(&self) -> meter::Peaks {
        #[cfg(feature = "visual-tests")]
        if std::env::args().any(|a| a == "--visual-media") {
            return meter::Peaks(std::array::from_fn(|i| {
                {
                    let x = i as f32 + self.tools.demo_frame as f32;
                    (x * 0.452).sin().abs() * 0.6 + (x * 1.52).cos().abs() * 0.33
                }
                .clamp(0., 1.)
            }));
        }
        if self.animate_levels() {
            self.levels.levels()
        } else {
            Default::default()
        }
    }
    fn results(&self) -> Vec<usize> {
        let q = model::normalize(if self.tab == 3 {
            self.query.trim_start_matches('@')
        } else {
            &self.query
        });
        self.state
            .tasks
            .iter()
            .enumerate()
            .filter(|(_, t)| {
                q.is_empty()
                    || model::normalize(&t.title).contains(&q)
                    || model::normalize(&t.name).contains(&q)
            })
            .map(|(i, _)| i)
            .collect()
    }
    fn key(
        &mut self,
        event: &gpui::KeyDownEvent,
        _: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        let key = &event.keystroke;
        if self.expanded && self.tab == 11 && self.tools.music && key.key == "escape" {
            self.tools.music = false;
            cx.notify();
            return;
        }
        if self.expanded && self.tab == 1 && self.tools.reply.is_some() {
            self.reply_key(key, cx);
            return;
        }
        if self.expanded
            && self.tab == 8
            && let Some(t) = self.tools.sessions.get_mut(self.tools.active)
        {
            if key.modifiers.control && key.modifiers.shift && key.key == "v" {
                if let Some(text) = cx.read_from_clipboard().and_then(|v| v.text()) {
                    t.input(text.replace(['\r', '\n'], " ").as_bytes())
                }
            } else {
                t.key(key)
            }
            cx.notify();
            return;
        }
        if self.tab == 4
            && self.expanded
            && !key.modifiers.control
            && !key.modifiers.alt
            && !key.modifiers.platform
        {
            self.board_key(key);
            cx.notify();
            return;
        }
        if self.expanded
            && self.tab == 5
            && !key.modifiers.control
            && !key.modifiers.alt
            && key.key.chars().count() == 1
        {
            self.open_tab(3)
        }
        if self.tab == 9 && self.tools.audit_visible {
            if key.key == "escape" {
                self.tools.audit_visible = false;
                cx.notify()
            }
            return;
        }
        if matches!(self.tab, 9 | 12)
            && self.expanded
            && !key.modifiers.control
            && !key.modifiers.alt
            && !key.modifiers.platform
        {
            match key.key.as_str() {
                "escape" if self.query.is_empty() => self.toggle(),
                "escape" => self.query.clear(),
                "backspace" => {
                    self.query.pop();
                }
                "left" | "right" => {
                    let n = self.filtered_tray().len().div_ceil(12).max(1);
                    self.tools.tray_page =
                        (self.tools.tray_page + if key.key == "right" { 1 } else { n - 1 }) % n;
                    cx.notify();
                    return;
                }
                _ => {
                    let ch = if key.key == "space" {
                        " "
                    } else {
                        key.key_char.as_deref().unwrap_or(&key.key)
                    };
                    if ch.chars().count() == 1 && self.query.len() < 80 {
                        self.query.push_str(ch)
                    }
                }
            }
            self.tools.tray_page = 0;
            cx.notify();
            return;
        }
        if self.tab != 0 && self.tab != 3 && key.key != "escape" {
            return;
        }
        if !self.expanded || key.modifiers.control || key.modifiers.alt || key.modifiers.platform {
            return;
        }
        match key.key.as_str() {
            "escape" if self.query.is_empty() => self.toggle(),
            "escape" => self.query.clear(),
            "backspace" => {
                self.query.pop();
            }
            "enter" if self.tab == 3 && self.query.starts_with('=') => {
                if let Some(value) = launcher::calculate(&self.query) {
                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(value));
                    self.note(self.tr("Result copied").into())
                }
            }
            "enter" if self.tab == 3 => {
                let hits = self.launch_hits();
                if let Some(&hit) = hits.get(self.tools.cursor.min(hits.len().saturating_sub(1))) {
                    self.select_hit(hit, cx)
                }
            }
            "left" | "right" | "up" | "down" | "pageup" | "pagedown" | "home" | "end"
                if self.tab == 3 =>
            {
                self.tools.cursor =
                    launcher::move_selection(self.tools.cursor, self.launch_hits().len(), &key.key);
                self.launcher_icons(cx);
                cx.notify();
                return;
            }
            "enter" => {
                if let Some(&i) = self.results().get(self.page * 5) {
                    self.switch(self.state.tasks[i].id)
                }
            }
            "left" => {
                self.page = self.page.saturating_sub(1);
                cx.notify();
                return;
            }
            "right" => {
                self.page = (self.page + 1).min(self.results().len().saturating_sub(1) / 5);
                cx.notify();
                return;
            }
            _ => {
                let text = if key.key == "space" {
                    " "
                } else {
                    key.key_char.as_deref().unwrap_or(&key.key)
                };
                if text.chars().count() != 1 || self.query.len() > 100 {
                    return;
                }
                self.query.push_str(text);
            }
        }
        self.page = 0;
        self.tools.cursor = 0;
        self.launcher_icons(cx);
        cx.notify();
    }
    fn navigate(&mut self, tab: usize, cx: &mut gpui::Context<Self>) {
        self.open_tab(tab);
        if tab == 3 {
            self.launcher_icons(cx)
        }
        if tab == 7 {
            self.inspect(cx)
        }
        if matches!(tab, 9 | 12) {
            self.read_tray(None, cx)
        }
        cx.notify()
    }
    fn open_file(&mut self, i: usize) {
        if let Some(path) = self.prefs.shelf.get(i) {
            if integrations::open(path) {
                self.toggle()
            } else {
                self.note(self.tr("Could not launch this app").into())
            }
        }
    }
    fn run_app(&mut self, i: usize) {
        if launcher::launch(&self.apps[i]) {
            self.toggle()
        } else {
            self.note(self.tr("Could not launch this app").into())
        }
    }
    fn open_tab(&mut self, index: usize) {
        if !self.expanded {
            self.toggle()
        }
        self.tools.reply = None;
        self.tools.test_chats = false;
        self.tools.targets.clear();
        self.tools.clips.clear();
        self.tools.notices.clear();
        self.tools.clip_epoch += 1;
        let resize = matches!(self.tab, 11 | 12) != matches!(index, 11 | 12);
        self.tab = index;
        self.tools.cursor = 0;
        if resize {
            self.place()
        }
        self.tools.audit_visible = false;
        self.tools.tray_page = 0;
        self.tools.tray_filter = 0;
        self.page = 0;
        self.query.clear();
        self.workspace.edit = None;
        self.workspace.picker = None;
        self.workspace.confirm = false;
        if index == 1 {
            self.unread = false
        }
    }
    fn toggle(&mut self) {
        self.query.clear();
        self.page = 0;
        self.workspace.edit = None;
        self.workspace.picker = None;
        self.workspace.confirm = false;
        self.tools.reply = None;
        self.tools.test_chats = false;
        self.tools.targets.clear();
        self.tools.clips.clear();
        self.tools.notices.clear();
        self.tools.clip_epoch += 1;
        self.tools.audit_visible = false;
        self.expanded = !self.expanded;
        self.tab = 5;
        self.selected = None;
        self.preview.borrow_mut().clear();
        self.place();
    }
    fn switch_provider(&mut self, mode: usize, cx: &mut gpui::Context<Self>) {
        if self.host.is_none() {
            self.note(self.tr("Tray action unavailable").into());
            return;
        }
        let full = self.takeover.is_some();
        if full {
            self.change_mode()
        }
        self.auto_tray = mode == 0;
        self.local_icons = mode == 1;
        self.prefs.local_icons = self.local_icons;
        self.tools.catalog.invalidate();
        for tile in &self.tools.tray_tiles {
            tile.borrow_mut().clear()
        }
        self.tools.audit_visible = false;
        self.tools.tray_page = 0;
        self.tools.tray_filter = 0;
        self.query.clear();
        self.prefs.standalone = !self.auto_tray;
        self.save();
        if full {
            self.change_mode()
        }
        self.read_tray(None, cx);
        cx.notify();
    }
    fn external_tray(&self) -> bool {
        self.host.as_ref().is_some_and(|h| h.has_external())
    }
    fn taskbar_layout(&self) -> taskbar::Lease {
        if self.auto_tray
            && self.external_tray()
            && let Some(lease) = taskbar::Lease::acquire()
        {
            return lease;
        }
        taskbar::Lease::standalone(self.screens[0])
    }
    fn change_mode(&mut self) {
        if self.takeover.is_some() {
            self.takeover = None;
            self.top = self.prefs.top
        } else {
            self.top = false;
            self.takeover = Some(self.taskbar_layout())
        }
        self.place()
    }
    fn place(&self) {
        desktop::GLANCE.set(self.expanded && matches!(self.tab, 11 | 12));
        taskbar::AREA.set(self.takeover.as_ref().map(|t| t.bounds));
        if self
            .tray
            .as_ref()
            .is_some_and(|tray| tray.reposition(self.prefs.screen, self.expanded, self.top))
        {
            return;
        }
        desktop::place(
            self.id,
            self.expanded,
            self.top,
            self.screens[self.prefs.screen % self.screens.len()],
        )
    }
    fn save(&mut self) {
        if self.takeover.is_none() {
            self.prefs.top = self.top;
        }
        if self.prefs.save().is_err() {
            self.note(self.tr("Could not save preferences").into())
        }
    }
    fn note(&mut self, message: String) {
        self.notifications
            .insert(0, (self.state.time.clone(), message));
        self.notifications.truncate(24);
        self.tools.notice_id = self.tools.notice_id.wrapping_add(1);
        self.last_notice = Some(Instant::now());
        self.unread = self.tab != 1 || !self.expanded;
    }
    fn pin(&mut self, path: String) {
        if let Some(i) = self.prefs.pins.iter().position(|p| *p == path) {
            self.prefs.pins.remove(i);
            self.icons.remove(i);
        } else if self.prefs.pins.len() < 6 && !path.is_empty() {
            self.icons.push(desktop::pin_icon(&path));
            self.prefs.pins.push(path);
        } else {
            self.note(self.tr("Pin up to six desktop apps").into());
            return;
        }
        self.save()
    }
    fn launch(&mut self, path: &str) {
        if let Some(t) = self.state.tasks.iter().find(|t| t.path == path) {
            self.switch(t.id)
        } else if std::process::Command::new(path).spawn().is_err() {
            self.note(self.tr("Could not launch this app").into())
        } else if self.expanded {
            self.toggle()
        }
    }
    fn switch(&mut self, id: isize) {
        if let Some(task) = self.state.tasks.iter().find(|t| t.id == id) {
            self.error = !desktop::select(task);
            if self.error {
                self.note(self.tr("Windows blocked the switch").into())
            }
            if self.expanded && !self.error {
                self.toggle()
            }
        }
    }
}

fn main() {
    if std::env::args().any(|a| a == "--restore") {
        return taskbar::restore();
    }
    desktop::GLANCE.set(
        std::env::args()
            .any(|a| a == "--quick-tray" || a == "--glance" || a == "--agenda" || a == "--media"),
    );
    let expanded = desktop::GLANCE.get()
        || std::env::args().any(|a| {
            matches!(a.as_str(), "--launcher" | "--commands")
                || a == "--panel"
                || a == "--boards"
                || matches!(a.as_str(), "--tray" | "--verify-tray")
        });
    let mut prefs = Settings::load();
    if std::env::args().any(|a| a == "--coast") {
        prefs.choose_scene(2)
    }
    if std::env::args().any(|a| a == "--metro") {
        prefs.choose_scene(3)
    }
    if std::env::args().any(|a| a == "--beacon") {
        prefs.choose_scene(4)
    }
    if std::env::args().any(|a| a == "--orbit") {
        prefs.choose_scene(5)
    }
    if std::env::args().any(|a| a == "--top") {
        prefs.top = true
    }
    if std::env::args().any(|a| a == "--bottom") {
        prefs.top = false
    }
    let screens = desktop::screens();
    prefs.screen %= screens.len();
    let screen = screens[prefs.screen];
    let top = prefs.top;
    gpui_platform::application().run(move |cx: &mut App| {
        let (x, y, w, h, s) = desktop::geometry(expanded, top, screen);
        let unit = |v: i32| px(v as f32 / s);
        let bounds = Bounds::new(point(unit(x), unit(y)), size(unit(w), unit(h)));
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: None,
                window_background: prefs.appearance(),
                kind: WindowKind::PopUp,
                focus: false,
                is_resizable: false,
                is_movable: false,
                ..Default::default()
            },
            move |window, cx| {
                window.set_window_title("RustBar");
                let RawWindowHandle::Win32(handle) =
                    HasWindowHandle::window_handle(window).unwrap().as_raw()
                else {
                    unreachable!()
                };
                let id = handle.hwnd.get();
                desktop::place(id, expanded, top, screen);
                cx.new(|cx| Bar::new(window, id, expanded, prefs, cx))
            },
        )
        .detach_and_log_err(cx);
    });
}

mod art;
mod console;
mod controls;
mod integrations;
mod native_tray;
mod services;
