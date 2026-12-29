#![windows_subsystem = "windows"]
mod boards;
mod desktop;
mod i18n;
mod launcher;
mod media;
mod model;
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
    media: std::sync::mpsc::Sender<u8>,
    track: media::Track,
    notifications: Vec<(String, String)>,
    unread: bool,
    last_notice: Option<Instant>,
    icons: Vec<Option<Arc<gpui::RenderImage>>>,
    history: [u8; 40],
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
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(150))
                    .await;
                let event = shell::event();
                let update = updates.try_recv().ok();
                if event == 0 && update.is_none() {
                    let _ = this.update(cx, |s, cx| {
                        if s.expanded && s.tab == 8 && !s.tools.sessions.is_empty() {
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
                        if bar.tab == 9 && bar.expanded {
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
                        }
                        bar.state = snapshot;
                        bar.page = bar.page.min(bar.results().len().saturating_sub(1) / 5);
                        let running = matches!(bar.focus, Focus::Running(_));
                        bar.focus.tick(Instant::now());
                        if running && matches!(bar.focus, Focus::Done) {
                            bar.note(bar.tr("Focus complete").into())
                        }
                        let screens = desktop::screens();
                        if bar.takeover.as_mut().is_some_and(|lease| !lease.healthy())
                            || (bar.takeover.is_some() && screens != bar.screens)
                        {
                            bar.change_mode();
                        }
                        if bar
                            .takeover
                            .as_ref()
                            .is_some_and(|t| t.covered_by_explorer())
                        {
                            bar.place()
                        }
                        if bar.screens != screens {
                            bar.screens = screens;
                            bar.prefs.screen %= bar.screens.len();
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
        let standalone = std::env::args().any(|arg| arg == "--standalone")
            || (prefs.standalone && !std::env::args().any(|arg| arg == "--bridge"));
        let host = native_tray::Host::start();
        let auto_tray = !standalone && !host.as_ref().is_some_and(|h| h.standard);
        if !auto_tray && host.is_none() {
            cx.quit()
        }
        #[cfg(feature = "visual-tests")]
        if std::env::args().any(|a| a == "--visual-test") {
            cx.spawn_in(window, async move |this, cx| {
                cx.background_executor().timer(Duration::from_secs(5)).await;
                let _ = this.update_in(cx, |s, w, cx| {
                    if s.expanded && (s.tab == 5 || (s.tab == 9 && !s.auto_tray)) {
                        let frame = w.render_to_image().expect("Render test image");
                        let h = frame
                            .height()
                            .saturating_sub((w.scale_factor() * 68.) as u32);
                        image::imageops::crop_imm(&frame, 0, 0, frame.width(), h)
                            .to_image()
                            .save(if s.tab == 9 {
                                "target/standalone-preview.png"
                            } else {
                                "target/home-preview.png"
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
            query: String::new(),
            id,
            expanded,
            top: prefs.top,
            screens: desktop::screens(),
            icons: prefs.pins.iter().map(|p| desktop::pin_icon(p)).collect(),
            prefs,
            tab: if std::env::args().any(|a| a == "--tray") {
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
            tray: shell::Tray::install(id, host.as_ref()),
            host,
            media,
            track: Default::default(),
            notifications: vec![],
            unread: false,
            last_notice: None,
            state: Snapshot::default(),
            history: [0; 40],
            focus: Focus::Ready,
            minutes: 25,
            page: 0,
            error: false,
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
        if self.tab == 9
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
            "enter" if self.tab == 3 && self.query.starts_with('/') => {
                if let Some((_, tab)) = launcher::COMMANDS
                    .iter()
                    .find(|(cmd, _)| cmd.starts_with(&self.query))
                {
                    self.navigate(*tab, cx)
                }
            }
            "enter" if self.tab == 3 && self.query.starts_with('@') => {
                if let Some(&i) = self.results().first() {
                    self.switch(self.state.tasks[i].id)
                }
            }
            "enter" if self.tab == 3 && self.query.starts_with('#') => {
                if let Some(&i) = launcher::filter_files(&self.prefs.shelf, &self.query).first() {
                    self.open_file(i)
                }
            }
            "enter" if self.tab == 3 => {
                if let Some(&i) = launcher::matches(&self.apps, &self.query).first() {
                    self.run_app(i)
                }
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
                let text = key.key_char.as_deref().unwrap_or(&key.key);
                if text.chars().count() != 1 || self.query.len() > 100 {
                    return;
                }
                self.query.push_str(text);
            }
        }
        self.page = 0;
        cx.notify();
    }
    fn navigate(&mut self, tab: usize, cx: &mut gpui::Context<Self>) {
        self.open_tab(tab);
        if tab == 7 {
            self.inspect(cx)
        }
        if tab == 9 {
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
        self.tools.targets.clear();
        self.tools.clips.clear();
        self.tools.notices.clear();
        self.tools.clip_epoch += 1;
        self.tab = index;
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
        self.tools.targets.clear();
        self.tools.clips.clear();
        self.tools.notices.clear();
        self.tools.clip_epoch += 1;
        self.expanded = !self.expanded;
        self.tab = 5;
        self.selected = None;
        self.preview.borrow_mut().clear();
        self.place();
    }
    fn switch_provider(&mut self, cx: &mut gpui::Context<Self>) {
        if self.host.as_ref().is_some_and(|host| host.standard) {
            return;
        }
        if self.host.is_none() {
            self.note(self.tr("Tray action unavailable").into());
            return;
        }
        let full = self.takeover.is_some();
        if full {
            self.change_mode()
        }
        self.auto_tray = !self.auto_tray;
        self.tools.catalog.invalidate();
        for tile in &self.tools.tray_tiles {
            tile.borrow_mut().clear()
        }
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
    fn change_mode(&mut self) {
        if self.takeover.is_some() {
            self.takeover = None;
            self.top = self.prefs.top;
        } else if let Some(lease) = if !self.auto_tray {
            Some(taskbar::Lease::standalone(self.screens[0]))
        } else {
            taskbar::Lease::acquire()
        } {
            self.top = false;
            self.takeover = Some(lease)
        } else {
            self.note(self.tr("Taskbar unavailable").into());
            return;
        }
        self.place()
    }
    fn place(&self) {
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
    let expanded = std::env::args().any(|a| a == "--panel" || a == "--boards" || a == "--tray");
    let mut prefs = Settings::load();
    if std::env::args().any(|a| a == "--coast") {
        prefs.choose_scene(2)
    }
    if std::env::args().any(|a| a == "--metro") {
        prefs.choose_scene(3)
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
