#![windows_subsystem = "windows"]
mod accessory;
mod actions;
mod board_file;
mod boards;
mod browser_tabs;
mod center;
mod clips;
mod collection;
mod color;
mod designs;
mod desks;
mod desktop;
mod docker;
mod downloads;
mod drop_link;
mod dynamics;
mod extensions;
mod feed;
mod forms;
mod frame_meter;
mod fullscreen;
mod glass;
mod groups;
mod i18n;
mod launcher;
mod library;
mod markets;
mod media;
mod meeting;
mod meter;
mod model;
mod operations;
mod overflow;
mod packaged;
#[cfg(feature = "visual-tests")]
mod perf;
mod planner;
mod plugins;
mod publisher;
mod pull;
mod pulse;
mod quick;
mod quota;
mod recent;
mod reminders;
mod removal;
mod schedule;
mod screen_time;
mod settings;
mod shell;
mod signals;
mod smart;
mod store;
mod store_details;
mod surfaces;
mod taskbar;
mod themes;
mod tray_catalog;
mod update;
mod usage;
mod utilities;
mod view;
mod work_sets;
mod workbench;
mod world;
use settings::Settings;
use std::{cell::RefCell, rc::Rc, sync::Arc};

use desktop::{Monitor, Snapshot};
use gpui::{App, Bounds, WindowBounds, WindowKind, WindowOptions, point, prelude::*, px, size};
use model::Focus;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::time::{Duration, Instant};

// Windows can pump foreground tasks while GPUI is still dispatching input.
// AsyncApp::with_window uses a fallible borrow. Keep each event until it can
// run exactly once, including media changes and completed inventory scans.
trait BarTick {
    async fn apply_tick<R>(
        &self,
        cx: &mut gpui::AsyncApp,
        update: impl FnOnce(&mut Bar, &mut gpui::Context<Bar>) -> R,
    ) -> Result<R, ()>;
}
impl BarTick for gpui::WeakEntity<Bar> {
    async fn apply_tick<R>(
        &self,
        cx: &mut gpui::AsyncApp,
        update: impl FnOnce(&mut Bar, &mut gpui::Context<Bar>) -> R,
    ) -> Result<R, ()> {
        let mut pending = Some(update);
        while self.upgrade().is_some() {
            if let Ok(value) = self.update_in(cx, |bar, _, cx| {
                pending.take().expect("single dispatch")(bar, cx)
            }) {
                return Ok(value);
            }
            if pending.is_none() {
                break;
            }
            cx.background_executor()
                .timer(Duration::from_millis(16))
                .await;
        }
        Err(())
    }
}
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
    media: std::sync::mpsc::Sender<media::Command>,
    track: media::Track,
    levels: Option<meter::Meter>,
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
            let _ = this
                .apply_tick(cx, |bar, cx| {
                    bar.apps = apps;
                    bar.launcher_icons(cx);
                    cx.notify()
                })
                .await;
        })
        .detach();
        let wallpaper = prefs.wallpaper.clone();
        let initial_path = wallpaper.clone();
        let scene = prefs.scene();
        cx.spawn(async move |this, cx| {
            let hero = cx
                .background_executor()
                .spawn(async move { workbench::landscape(wallpaper.as_deref(), scene) })
                .await;
            let _ = this
                .apply_tick(cx, |bar, cx| {
                    if bar.prefs.wallpaper == initial_path && bar.prefs.scene() == scene {
                        bar.tools.hero = hero
                    }
                    bar.refresh_services(cx);
                    cx.notify()
                })
                .await;
        })
        .detach();
        cx.spawn(async move |this, cx| {
            let scenes = cx
                .background_executor()
                .spawn(async { workbench::island_scenes() })
                .await;
            let _ = this
                .apply_tick(cx, |bar, cx| {
                    bar.tools.scenes = scenes;
                    if bar.tools.island.page.is_some() {
                        cx.notify()
                    }
                })
                .await;
        })
        .detach();
        #[cfg(feature = "visual-tests")]
        if std::env::args().any(|a| a == "--smart-wake") {
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(Duration::from_secs(2)).await;
                for _ in 0..8 {
                    let _ = this
                        .apply_tick(cx, |bar, cx| {
                            bar.tools.smart.idle = true;
                            bar.tools.smart.last_wake = None;
                            bar.wake_dock(cx)
                        })
                        .await;
                    cx.background_executor()
                        .timer(Duration::from_millis(220))
                        .await;
                    let _ = this
                        .apply_tick(cx, |bar, _| {
                            eprintln!(
                                "Smart wake us={}",
                                bar.tools.smart.last_wake.expect("render after input")
                            );
                        })
                        .await;
                }
                cx.update(|app| app.quit());
            })
            .detach();
        }
        pull::install(id);
        signals::watch(cx);
        update::watch(cx);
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
                    let _ = this
                        .apply_tick(cx, |s, cx| {
                            s.drop_tick(cx);
                            if s.auto_tray
                                && s.external_tray()
                                && !s.tools.inspecting
                                && !s.tools.opening_menu
                                && s.tools.catalog.metadata_changed(Instant::now())
                            {
                                s.read_tray(None, cx);
                            }
                            if s.tools
                                .island
                                .transient
                                .is_some_and(|end| Instant::now() >= end)
                            {
                                s.close_island();
                                cx.notify()
                            }
                            if let Some((key, start)) = &s.tools.hover
                                && start.elapsed().as_millis() >= 480
                            {
                                let key = key.clone();
                                s.tools.hover = None;
                                if !s.expanded
                                    && !s.tools.tucked
                                    && s.prefs.hover_peek
                                    && (s.tools.island.page.is_none()
                                        || s.tools.island.transient.is_some()
                                            && s.tools.island.group.as_ref() != Some(&key))
                                    && s.tools.groups.members.contains_key(&key)
                                {
                                    s.peek_group(key, cx);
                                    s.tools.island.transient =
                                        Some(Instant::now() + Duration::from_secs(5))
                                }
                            }
                            s.update_visibility(cx);
                            if !s.tools.fullscreen {
                                s.poll_meeting(cx);
                            }
                            animate = !s.tools.tucked && !s.tools.fullscreen && s.animate_levels();
                            if let Some(meter) = &s.levels {
                                meter.enable(animate);
                            }
                            if (animate && !s.tools.motion_pending)
                                || (s.expanded && s.tab == 8 && !s.tools.sessions.is_empty())
                            {
                                cx.notify()
                            }
                        })
                        .await;
                    if this.upgrade().is_none() {
                        break;
                    }
                    continue;
                }
                if this
                    .apply_tick(cx, |bar, cx| {
                        bar.drop_tick(cx);
                        // Media changes can fill every tick. Still service the auto-hide timer.
                        bar.update_visibility(cx);
                        if bar.tools.fullscreen || !bar.motion_allowed() {
                            animate = false;
                            if let Some(meter) = &bar.levels {
                                meter.enable(false)
                            }
                        }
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
                    .await
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
        cx.spawn(async move |this, cx| {
            #[cfg(feature = "visual-tests")]
            if std::env::args().any(|a| a == "--visual-test")
                && std::env::args().any(|a| a == "--island-reel")
            {
                return;
            }
            let mut monitor = Monitor::default();
            let mut refresh = true;
            let executor = cx.background_executor().clone();
            loop {
                let Ok(grants) = this
                    .apply_tick(cx, |bar, _| bar.prefs.wasm_grants.clone())
                    .await
                else {
                    break;
                };
                let (next, snapshot, plugins, screens) = executor
                    .spawn(async move {
                        let snapshot = monitor.read();
                        let plugins = refresh.then(|| {
                            extensions::scan(
                                &grants,
                                snapshot.usage.map_or(-1, i32::from),
                                snapshot.ram as i32,
                            )
                        });
                        // Display interface queries can block on the graphics driver.
                        // Keep them on the same worker as the task inventory.
                        (monitor, snapshot, plugins, desktop::screens())
                    })
                    .await;
                monitor = next;
                refresh = !refresh;
                if this
                    .apply_tick(cx, |bar, cx| {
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
                        if let Some(extensions::Scan {
                            catalog,
                            invalid,
                            hashes,
                        }) = plugins
                        {
                            bar.workspace.hashes = hashes;
                            bar.tick_store(cx);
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
                        // Shared hosts can own different icons, and one icon can serve many windows.
                        let live: std::collections::HashSet<_> = snapshot
                            .tasks
                            .iter()
                            .filter_map(|t| t.icon.as_ref().map(Arc::as_ptr))
                            .collect();
                        let mut discarded = std::collections::HashSet::new();
                        for task in &bar.state.tasks {
                            if let Some(icon) = &task.icon
                                && !live.contains(&Arc::as_ptr(icon))
                                && discarded.insert(Arc::as_ptr(icon))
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
                        bar.tools.agents = bar
                            .tools
                            .sessions
                            .iter_mut()
                            .enumerate()
                            .filter_map(|(i, session)| session.agent(i))
                            .collect();
                        bar.tools.screen_time.tick(&snapshot.tasks);
                        bar.state = snapshot;
                        if bar.expanded && bar.tab == 14 && bar.workspace.gallery_filter == 4 {
                            bar.load_themes(cx)
                        }
                        let previous = bar.motion_allowed();
                        bar.tools.controls.refresh_power();
                        bar.tools.smart.reduced = smart::system_reduced();
                        if previous != bar.motion_allowed() {
                            cx.notify()
                        }
                        bar.tools.center.expire(Instant::now());
                        bar.poll_quota(cx);
                        bar.sensor_tick(cx);
                        bar.poll_shelf(cx);
                        bar.poll_calendar(cx);
                        bar.quick_action(quick::Action::Read, cx);
                        bar.poll_accessories(cx);
                        bar.poll_pulse(cx);
                        bar.tools.utilities.expire();
                        bar.reminder_tick();
                        bar.world_tick(cx);
                        if !cfg!(feature = "visual-tests")
                            || !std::env::args().any(|a| a == "--visual-test")
                        {
                            bar.poll_feed(cx);
                        }
                        #[cfg(feature = "visual-tests")]
                        if !bar.tools.sample_windows.is_empty() {
                            bar.state.tasks = groups::samples();
                        }
                        bar.tools.groups.refresh(&bar.state.tasks);
                        if let Some(order) = bar
                            .prefs
                            .group_orders
                            .get(&bar.prefs.slot(bar.dock_screen()))
                        {
                            bar.tools.groups.restore(order)
                        }
                        if bar
                            .tools
                            .island
                            .group
                            .as_ref()
                            .is_some_and(|k| !bar.tools.groups.members.contains_key(k))
                        {
                            bar.tools.island.group = None;
                            bar.tools.island.offset = 0;
                        }
                        bar.refresh_local_widgets();
                        if bar.tab == 1
                            && bar.expanded
                            && bar.tools.center.due(Instant::now())
                            && !bar.tools.test_chats
                            && bar.tools.reply.is_none()
                            && bar.tools.targets.is_empty()
                        {
                            bar.read_center(None, false, cx)
                        }
                        if bar.expanded
                            && bar.tab == 13
                            && bar.tools.desks.next.is_none_or(|t| t <= Instant::now())
                        {
                            bar.desktop_command(desks::Command::Read, cx)
                        }
                        let count = if bar.tab == 13 {
                            bar.overview_indices().len()
                        } else {
                            0
                        };
                        bar.tools.groups.cursor =
                            bar.tools.groups.cursor.min(count.saturating_sub(1));
                        if bar.page != 0 {
                            bar.page = bar.page.min(bar.results().len().saturating_sub(1) / 5);
                        }
                        let running = matches!(bar.focus, Focus::Running(_));
                        bar.focus.tick(Instant::now());
                        if running && matches!(bar.focus, Focus::Done) {
                            bar.note(bar.tr("Focus complete").into())
                        }
                        let resized = bar.screens != screens;
                        if resized {
                            bar.screens = screens;
                            if bar.prefs.bind_displays(&bar.screens) {
                                bar.save()
                            }
                        }
                        bar.sync_displays(cx);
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
                        // A spring callback already owns the next draw. Let that
                        // frame consume the newest snapshot instead of drawing twice.
                        if !bar.tools.fullscreen
                            && (resized
                                || changed
                                || refresh_layout
                                || (!bar.tools.motion_pending
                                    && bar.tools.smart.due(Instant::now())))
                        {
                            cx.notify()
                        }
                    })
                    .await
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
                let _ = this
                    .apply_tick(cx, |bar, cx| {
                        bar.change_mode();
                        cx.notify()
                    })
                    .await;
            })
            .detach();
        }
        if std::env::args().any(|a| matches!(a.as_str(), "--verify-tray" | "--test-chats")) {
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(1100))
                    .await;
                let _ = this
                    .apply_tick(cx, |bar, cx| {
                        if bar.expanded
                            && bar.tab == 1
                            && std::env::args().any(|a| a == "--test-chats")
                            && !bar.tools.test_chats
                            && bar.tools.reply.is_none()
                        {
                            bar.read_replies(true, cx)
                        } else if bar.expanded
                            && bar.tab == 9
                            && std::env::args().any(|a| a == "--verify-tray")
                        {
                            bar.inspect_hidden(cx)
                        }
                    })
                    .await;
            })
            .detach();
        }
        if !std::env::args().any(|a| {
            a == "--no-downloads" || (cfg!(feature = "visual-tests") && a == "--visual-test")
        }) {
            cx.spawn(async move |this, cx| {
                loop {
                    let Ok((visible, open)) = this
                        .apply_tick(cx, |s, _| {
                            (
                                (!s.expanded || matches!(s.tab, 4 | 14))
                                    && !s.tools.tucked
                                    && !s.tools.fullscreen,
                                s.tools.island.page.is_some(),
                            )
                        })
                        .await
                    else {
                        break;
                    };
                    if visible {
                        let snapshot = cx
                            .background_executor()
                            .spawn(async { downloads::Inventory::sample() })
                            .await;
                        if this
                            .apply_tick(cx, |s, cx| {
                                let previous = s
                                    .tools
                                    .downloads
                                    .items
                                    .get(s.tools.island.transfer)
                                    .map(|d| (d.bits, d.key.clone()));
                                s.tools.downloads.replace(snapshot);
                                s.tools.island.transfer = previous
                                    .and_then(|(bits, key)| {
                                        s.tools
                                            .downloads
                                            .items
                                            .iter()
                                            .position(|d| d.bits == bits && d.key == key)
                                    })
                                    .unwrap_or_default();
                                cx.notify();
                            })
                            .await
                            .is_err()
                        {
                            break;
                        }
                    }
                    cx.background_executor()
                        .timer(Duration::from_secs(if open { 2 } else { 6 }))
                        .await;
                }
            })
            .detach();
        }
        #[cfg(feature = "visual-tests")]
        perf::start(window, cx);
        let frame_timing = std::env::args().any(|a| a == "--frame-timing");
        let initial_activity = if frame_timing {
            Some(dynamics::Activity::System)
        } else {
            std::env::args().find_map(|arg| match arg.as_str() {
                "--island-downloads" => Some(dynamics::Activity::Downloads),
                "--quotas" | "--island-agents" => Some(dynamics::Activity::Agents),
                "--island-power" => Some(dynamics::Activity::Power),
                "--schedule" | "--batteries" | "--meeting" | "--island-wide" | "--island-live" => {
                    Some(dynamics::Activity::Live)
                }
                _ => None,
            })
        };
        if !expanded && (initial_activity.is_some() || std::env::args().any(|a| a == "--island")) {
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(850))
                    .await;
                let _ = this
                    .apply_tick(cx, |s, cx| {
                        if !s.expanded && s.tools.island.page.is_none() {
                            if let Some(page) = initial_activity {
                                let meeting = std::env::args().any(|a| a == "--meeting");
                                let quotas = std::env::args().any(|a| a == "--quotas");
                                let batteries = std::env::args().any(|a| a == "--batteries");
                                let schedule = std::env::args().any(|a| a == "--schedule");
                                let wide = schedule
                                    || frame_timing
                                    || batteries
                                    || quotas
                                    || meeting
                                    || std::env::args().any(|a| a == "--island-wide");
                                if meeting {
                                    s.tools.island.pane = 3;
                                }
                                s.open_activity(page, wide);
                                if schedule {
                                    s.tools.island.pane = 6;
                                }
                                if batteries {
                                    s.tools.island.pane = 5;
                                    s.poll_accessories(cx)
                                }
                                s.tools.island.quotas = quotas;
                                if frame_timing {
                                    s.tools.island.meter =
                                        Some(crate::frame_meter::Meter::on_display(s.id));
                                }
                            } else {
                                s.toggle_island();
                            }
                            cx.notify()
                        }
                    })
                    .await;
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
                if std::env::args().any(|a| a == "--sample-windows") {
                    let images = cx
                        .background_executor()
                        .spawn(async {
                            [3, 2, 5, 4, 0, 1]
                                .into_iter()
                                .filter_map(|n| workbench::landscape(None, n))
                                .collect::<Vec<_>>()
                        })
                        .await;
                    let _ = this.update_in(cx, |s, _, cx| {
                        s.tools.sample_windows = images;
                        s.state.tasks = groups::samples();
                        s.tools.groups.refresh(&s.state.tasks);
                        cx.notify()
                    });
                }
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
                if std::env::args().any(|a| a == "--online-preview") {
                    let (items, index) = cx
                        .background_executor()
                        .spawn(async { store::list(0) })
                        .await
                        .expect("Public catalog");
                    let _ = this.update_in(cx, |s, _, cx| {
                        s.workspace.gallery_filter = 3;
                        s.workspace.store.items = items;
                        s.workspace.store.index = index;
                        s.workspace.store.connected = true;
                        cx.notify()
                    });
                }
                if let Some(i) = std::env::args()
                    .find_map(|s| s.strip_prefix("--sample-form=")?.parse::<usize>().ok())
                    .filter(|i| *i < forms::NAMES.len())
                {
                    let _ = this.update_in(cx, |bar, _, cx| {
                        let scene = [2, 3, 4, 0, 5][i];
                        let theme = [1, 3, 4, 0, 2][i];
                        if bar.tab == 10 {
                            bar.tools.form = Some(forms::Draft {
                                form: i,
                                scene: Some(scene),
                                theme: Some(theme),
                            })
                        } else {
                            bar.prefs.form = i;
                            bar.prefs.theme = theme;
                            bar.place()
                        }
                        cx.notify()
                    });
                }
                if let Some(i) = std::env::args()
                    .find_map(|s| s.strip_prefix("--sample-design=")?.parse::<usize>().ok())
                    .filter(|i| *i < 10)
                {
                    let _ = this.update_in(cx, |bar, _, cx| {
                        if bar.tab == 10 {
                            bar.tools.design_choice = Some(i)
                        } else {
                            designs::apply(&mut bar.prefs, i, bar.takeover.is_some());
                            bar.sensor_tick(cx);
                        }
                        cx.notify()
                    });
                }
                if std::env::args().any(|a| a == "--sample-quotas") {
                    let _ = this.update_in(cx, |s, _, cx| {
                        s.tools.quota = quota::sample();
                        s.tools.island.quotas = true;
                        if std::env::args().any(|a| a == "--sample-stale") {
                            s.tools.quota.rows[0].as_mut().unwrap().at -= 1000;
                            s.tools.quota.rows[1] = None;
                            s.tools.quota.enabled[1] = false;
                            s.tools.quota.failed[2] = true;
                        }
                        cx.notify()
                    });
                }
                if std::env::args().any(|a| a == "--sample-drop") {
                    let _ = this.update_in(cx, |bar, _, cx| {
                        bar.tools.drop_link =
                            drop_link::sample(std::env::args().any(|a| a == "--drop-connected"));
                        cx.notify()
                    });
                }
                if std::env::args().any(|a| a == "--sample-markets") {
                    let _ = this.update_in(cx, |bar, _, cx| {
                        bar.prefs.boards = vec![boards::markets_board()];
                        bar.workspace.index = 0;
                        bar.prefs.watch = Default::default();
                        bar.tools.markets = markets::sample();
                        cx.notify()
                    });
                }
                if std::env::args().any(|a| a == "--sample-reminders") {
                    let _ = this.update_in(cx, |bar, _, cx| {
                        bar.prefs.boards = vec![boards::reminder_board()];
                        bar.workspace.index = 0;
                        bar.prefs.reminders = reminders::Schedule {
                            enabled: [true; 2],
                            ..Default::default()
                        };
                        bar.tools.reminders.preview = Some(915);
                        bar.tools.reminders.next =
                            [14, 38].map(|m| Some(Instant::now() + Duration::from_secs(m * 60)));
                        cx.notify()
                    });
                }
                if std::env::args().any(|a| a == "--sample-utilities") {
                    let _ = this.update_in(cx, |bar, _, cx| {
                        bar.prefs.boards = vec![boards::tools_board()];
                        bar.workspace.index = 0;
                        bar.tools.utilities =
                            utilities::sample(std::env::args().any(|a| a == "--sample-awake"));
                        cx.notify()
                    });
                }
                if std::env::args().any(|a| a == "--sample-world") {
                    let _ = this.update_in(cx, |bar, _, cx| {
                        bar.prefs.boards = vec![boards::world_board()];
                        bar.workspace.index = 0;
                        bar.prefs.zones = vec![
                            "Europe/London".into(),
                            "America/New_York".into(),
                            "Europe/Paris".into(),
                        ];
                        bar.prefs.planner.end = 18 * 60;
                        bar.tools.world.sample = Some("2027-07-14T13:15:00Z".parse().unwrap());
                        bar.world_tick(cx);
                        if std::env::args().any(|a| a == "--sample-zone-list") {
                            bar.show_zones(cx);
                            bar.tools.world.search = "America".into()
                        }
                        cx.notify()
                    });
                }
                if std::env::args().any(|a| a == "--sample-planner") {
                    let _ = this.update_in(cx, |bar, _, cx| {
                        bar.prefs.boards = vec![boards::planner_board()];
                        bar.workspace.index = 0;
                        (bar.prefs.planner, bar.tools.planner) = planner::sample();
                        if std::env::args().any(|a| a == "--sample-bill") {
                            bar.planner_edit(planner::Item::Bill(Some(2)), cx)
                        }
                        cx.notify()
                    });
                }
                if std::env::args().any(|a| a == "--sample-pulse") {
                    let _ = this.update_in(cx, |bar, _, cx| {
                        bar.prefs.boards = vec![boards::system_board()];
                        bar.workspace.index = 0;
                        bar.tools.pulse = pulse::sample();
                        cx.notify()
                    });
                }
                if std::env::args().any(|a| a == "--sample-time") {
                    let _ = this.update_in(cx, |bar, _, cx| {
                        bar.tools.screen_time = screen_time::sample(
                            std::env::args().any(|a| a == "--time-week"),
                            std::env::args().any(|a| a == "--time-privacy"),
                        );
                        cx.notify()
                    });
                }
                if std::env::args().any(|a| a == "--sample-sets") {
                    let _ = this.update_in(cx, |bar, _, cx| {
                        bar.prefs.work_sets = work_sets::samples();
                        bar.tools.sets.demo = true;
                        cx.notify()
                    });
                }
                if std::env::args().any(|a| a == "--sample-controls") {
                    let _ = this.update_in(cx, |bar, _, cx| {
                        bar.tools.quick = quick::sample();
                        cx.notify()
                    });
                }
                if std::env::args().any(|a| a == "--sample-recent") {
                    let _ = this.update_in(cx, |bar, _, cx| {
                        bar.tools.recent = recent::sample();
                        bar.prefs.dynamic_shelf = true;
                        cx.notify()
                    });
                }
                if std::env::args().any(|a| a == "--sample-schedule") {
                    let _ = this.update_in(cx, |bar, _, cx| {
                        bar.tools.schedule = schedule::sample();
                        bar.tools.island.pane = 6;
                        cx.notify()
                    });
                }
                if std::env::args().any(|a| a == "--sample-batteries") {
                    let _ = this.update_in(cx, |bar, _, cx| {
                        bar.tools.nearby = accessory::sample();
                        bar.tools.island.pane = 5;
                        cx.notify()
                    });
                }
                if std::env::args().any(|a| a == "--sample-clips") {
                    let _ = this.update_in(cx, |s, _, cx| {
                        s.tools.clips = crate::clips::sample();
                        if std::env::args().any(|a| a == "--image-clip") {
                            s.tools.clips.selected = 1
                        }
                        s.prefs.shelf = ["Palette.png", "Northstar.pdf", "Design notes.md"]
                            .into_iter()
                            .map(|n| std::path::Path::new(r"D:\Studio").join(n))
                            .collect();
                        s.tools.signals.mic = Some(false);
                        s.tools.signals.camera = Some(false);
                        cx.notify()
                    });
                }
                if std::env::args().any(|a| a == "--sample-update-badge") {
                    let _ = this.update_in(cx, |s, _, cx| {
                        s.tools.update.available = Some("0.3.24".into());
                        cx.notify()
                    });
                }
                if std::env::args().any(|a| a == "--sample-collection") {
                    let _ = this.update_in(cx, |s, _, cx| {
                        s.workspace.gallery_filter = 3;
                        if std::env::args().any(|a| a == "--sample-card") {
                            s.workspace.store.review = collection::bundled("daily-markets.json", 0);
                        }
                        cx.notify()
                    });
                }
                if std::env::args().any(|a| a == "--sample-store") {
                    let name = "load-meter.wasm";
                    let data = include_bytes!("../examples/plugins/load-meter.wasm").to_vec();
                    let index =
                        publisher::verify(include_bytes!("../examples/catalog.json"), 0).unwrap();
                    index.check(name, &data).unwrap();
                    let mut r = store::inspect(name, data, publisher::OFFICIAL.into()).unwrap();
                    r.details = store_details::describe(name, &r, Some(&index));
                    if let Some(d) = &mut r.details {
                        d.proof = std::env::args().any(|a| a == "--sample-proof");
                    }
                    let _ = this.update_in(cx, |s, _, cx| {
                        s.workspace.gallery_filter = 3;
                        s.workspace.store.index = Some(index);
                        s.workspace.store.review = Some(r);
                        cx.notify()
                    });
                }
                if std::env::args().any(|a| a == "--wasm-preview") {
                    let r = store::local(std::path::Path::new("examples/plugins/load-meter.wasm"))
                        .unwrap();
                    let _ = this.update_in(cx, |s, _, cx| {
                        s.workspace.store.review = Some(r);
                        cx.notify()
                    });
                }
                if std::env::args().any(|a| a == "--native-center") {
                    let rows = cx
                        .background_executor()
                        .spawn(async { integrations::center_fixture() })
                        .await
                        .expect("Windows notification fixture");
                    let _ = this.update_in(cx, |s, _, cx| {
                        s.tools.notices = rows;
                        s.tools.status = "Windows  /  RustBar Studio".into();
                        s.tools.center.open = Some(s.tools.notices[0].identity());
                        cx.notify()
                    });
                } else if std::env::args().any(|a| a == "--remove-preview") {
                    let _ = this.update_in(cx, |s, _, cx| {
                        s.workspace.gallery_filter = 1;
                        s.review_removal("plugin/wasm:headroom");
                        cx.notify()
                    });
                } else if std::env::args().any(|a| a == "--sample-center") {
                    let _ = this.update_in(cx, |s, _, cx| {
                        s.tools.notices = [
                            (
                                "Atlas",
                                "Project exports  ·  Three files are ready to review.",
                            ),
                            ("Atlas", "The shared library has finished syncing."),
                            ("Studio", "Preview rendered at 1920 × 1080."),
                            ("Calendar", "Design review · 14:30"),
                            ("Calendar", "Weekly planning · Friday"),
                        ]
                        .into_iter()
                        .enumerate()
                        .map(|(i, (app, body))| integrations::Notice {
                            id: i as u32,
                            created: (std::time::SystemTime::now()
                                .duration_since(std::time::UNIX_EPOCH)
                                .unwrap_or_default()
                                .as_secs() as i64
                                + 11644473600
                                - [45, 900, 165, 7200, 10860][i])
                                * 10_000_000,
                            app: app.into(),
                            app_id: format!("sample-{app}"),
                            message: body.into(),
                        })
                        .collect();
                        s.tools.status = s.tr("Sample notifications").into();
                        use crate::center::Issue::*;
                        s.tools.center.issue = std::env::args().find_map(|v| match v.as_str() {
                            "--preview-denied" => Some(Denied),
                            "--preview-disabled" => Some(Disabled),
                            "--preview-missing" => Some(Missing),
                            "--preview-unsupported" => Some(Unsupported),
                            _ => None,
                        });
                        s.prefs.priority_sources.insert("sample-Atlas".into());
                        s.tools.center.read.insert(s.tools.notices[1].identity());
                        if std::env::args().any(|a| a == "--timeline-preview") {
                            s.tools.center.toggle_history(&s.tools.notices);
                            s.tools.center.timeline = true;
                            s.tools.center.open = Some(s.tools.notices[0].identity());
                        }
                        s.tools
                            .center
                            .defer(s.tools.notices.last().unwrap().identity(), Instant::now());
                        if std::env::args().any(|a| a == "--sample-feed") {
                            let t = Instant::now();
                            s.tools.center.read.clear();
                            s.tools.feed.reset(true);
                            if std::env::args().any(|a| a == "--sample-pulse") {
                                s.tools.feed.update(&[], &s.tools.center, false, t);
                            }
                            s.tools
                                .feed
                                .update(&s.tools.notices, &s.tools.center, false, t);
                        }
                        cx.notify()
                    });
                }
                if std::env::args().any(|a| a == "--island-reel") {
                    use dynamics::Activity;
                    use std::io::Write;
                    let live = std::env::args().any(|a| a == "--live-reel");
                    let samples = cx
                        .background_executor()
                        .spawn(async {
                            let base = std::env::var("SystemRoot").unwrap();
                            [
                                "explorer.exe",
                                "System32\\cmd.exe",
                                "System32\\notepad.exe",
                                "System32\\Taskmgr.exe",
                                "System32\\WindowsPowerShell\\v1.0\\powershell.exe",
                                "System32\\mstsc.exe",
                                "System32\\charmap.exe",
                            ]
                            .map(|name| desktop::pin_icon(&format!("{base}\\{name}")))
                        })
                        .await;
                    let _ = this.update_in(cx, |s, _, cx| {
                        s.tools.island.select(Activity::Media);
                        s.track.playing = true;
                        s.state.time = "20:48".into();
                        s.state.date = "30 / 12".into();
                        s.notifications.clear();
                        s.note(s.tr("Ready to reply").into());
                        s.note(s.tr("Focus complete").into());
                        s.unread = false;
                        s.focus = Focus::Paused(Duration::from_secs(682));
                        s.prefs.pins = (0..4).map(|i| format!("Preview {i}")).collect();
                        s.icons = samples[..4].to_vec();
                        s.state.tasks = groups::samples();
                        for (i, t) in s.state.tasks.iter_mut().enumerate() {
                            t.icon = samples[[4, 5, 4, 5, 6, 6][i]].clone();
                        }
                        s.tools.groups.refresh(&s.state.tasks);
                        s.place();
                        cx.notify()
                    });
                    cx.background_executor()
                        .timer(Duration::from_millis(450))
                        .await;
                    let mut stream = std::io::BufWriter::new(
                        std::fs::File::create("target/island.rgba").unwrap(),
                    );
                    let mut mask: Vec<bool> = vec![];
                    for frame in 0..if live { 384usize } else { 240usize } {
                        let ok = this.update_in(cx, |s, w, cx| {
                            if s.expanded
                                || s.auto_tray
                                || s.local_icons
                                || s.tools.island.page.is_none()
                            {
                                return false;
                            }
                            if s.tools.island.wide {
                                s.tools.island.pane = [3, 2, 2, 3, 3, 1, 0, 3][frame / 48];
                                s.tools.meeting.calls =
                                    vec![meeting::sample(!(192..336).contains(&frame))];
                                s.tools.island.offset = usize::from((192..336).contains(&frame));

                                s.tools.light.target = 300. * (frame as f32 / 40.).sin();
                                s.tools.signals = signals::Signals {
                                    sampled: true,
                                    mic: Some(false),
                                    camera: Some(false),
                                    connected: 2,
                                    ble: Some(1),
                                };
                            }
                            s.tools.operations.update(operations::demo(frame));
                            if (48..96).contains(&frame) {
                                s.tools.island.pane = 4;
                            }
                            s.tools.demo_frame = frame;
                            s.track.elapsed = 102 + frame as u64 / 24;
                            if live {
                                s.tools.island.select(
                                    [
                                        Activity::Live,
                                        Activity::Downloads,
                                        Activity::Power,
                                        Activity::Agents,
                                        Activity::Media,
                                        Activity::Focus,
                                        Activity::System,
                                        Activity::Live,
                                    ][frame / 48],
                                );
                                s.tools.island.agent = if (144..192).contains(&frame) {
                                    2
                                } else {
                                    usize::from(frame >= 288)
                                };
                                let pct = 28 + (frame as u64 * 61) / 384;
                                s.tools.downloads.items = vec![
                                    downloads::Transfer {
                                        key: "sample".into(),
                                        name: "Atlas-Studio.zip".into(),
                                        bytes: 1_048_576 * pct * 8,
                                        total: Some(1_048_576 * 800),
                                        rate: 32. * 1_048_576.,
                                        history: [
                                            4., 7., 6., 11., 16., 12., 13., 8., 9., 6., 5., 12.,
                                            21., 27., 18., 16., 17., 13., 21., 25., 23., 31., 29.,
                                            32.,
                                        ]
                                        .map(|x| x * 1_048_576.),
                                        state: "Downloading",
                                        bits: true,
                                    },
                                    downloads::Transfer {
                                        key: "sample2".into(),
                                        name: "Field-notes.pdf".into(),
                                        bytes: 2048000,
                                        total: None,
                                        rate: 0.,
                                        history: [0.; 24],
                                        state: "Partial file",
                                        bits: false,
                                    },
                                ];
                                s.tools.controls.battery = Some(68 + (frame / 120) as u8);
                                s.tools.controls.power = Some("Plugged in");
                                s.tools.controls.charging = true;
                                s.tools.agents = ["Codex", "Claude", "Gemini"]
                                    .into_iter()
                                    .enumerate()
                                    .map(|(slot, name)| console::Agent {
                                        slot,
                                        name,
                                        elapsed: if slot == 0 { 317 } else { 155 }
                                            + frame as u64 / 24,
                                        ended: false,
                                        output: true,
                                        sample_bytes: 18245,
                                        history: std::array::from_fn(|i| {
                                            (((i * 19 + frame / 3 + slot * 7) as f32 * 0.71)
                                                .sin()
                                                .abs()
                                                * 80.)
                                                as u8
                                                + 10
                                        }),
                                    })
                                    .collect();
                                s.focus = Focus::Running(
                                    Instant::now() + Duration::from_secs(682 - frame as u64 / 24),
                                );
                            } else {
                                s.tools.island.select(
                                    [
                                        Activity::Media,
                                        Activity::Focus,
                                        Activity::System,
                                        Activity::Alerts,
                                        Activity::Media,
                                    ][frame / 48],
                                );
                            }
                            s.history = std::array::from_fn(|i| {
                                let u = i as f32 + frame as f32 / 12.;
                                (38. + 12. * (u * 0.35).sin()
                                    + 7. * (u * 1.3).sin()
                                    + 28. * (-0.15 * (u - 31.).powi(2)).exp())
                                    as u8
                            });
                            s.ram_history = std::array::from_fn(|i| {
                                let u = i as f32 + frame as f32 / 16.;
                                (50. + 6. * (u * 0.19).cos() + 4. * (u * 0.6).sin()) as u8
                            });
                            s.sample_count = 40;
                            s.state.usage = Some(s.history[39]);
                            s.state.ram = u32::from(s.ram_history[39]);
                            let position =
                                3. - 3. * (frame as f32 * std::f32::consts::TAU / 120.).cos();
                            let slot = position.round() as usize;
                            if live && (323..335).contains(&frame) {
                                s.tools.island.meter = Some(crate::frame_meter::Meter::sample());
                            }
                            s.tools.lens.point(slot, position - slot as f32);
                            cx.notify();
                            let mut pixels = w.render_to_image().expect("Render island");
                            if frame == 0 {
                                desktop::check_islands(s.id, w.scale_factor(), s.top);
                                mask = desktop::island_mask(s.id, pixels.width(), pixels.height());
                                std::fs::write(
                                    "target/island-size.txt",
                                    format!("{}x{}", pixels.width(), pixels.height()),
                                )
                                .unwrap();
                            }
                            desktop::apply_region(&mut pixels, &mask);
                            if live && frame % 48 == 32 {
                                pixels
                                    .save(format!("target/live{}-preview.png", frame / 48))
                                    .unwrap()
                            }
                            if live && frame == 331 {
                                pixels.save("target/frame-meter-preview.png").unwrap();
                            }
                            if frame == 28 && live {
                                pixels.save("target/live-preview.png").unwrap()
                            }
                            if frame == 28 && !live {
                                pixels.save("target/island-preview.png").unwrap()
                            }
                            stream.write_all(pixels.as_raw()).unwrap();
                            true
                        });
                        if !matches!(ok, Ok(true)) {
                            break;
                        }
                        cx.background_executor()
                            .timer(Duration::from_millis(35))
                            .await;
                    }
                    stream.flush().unwrap();
                    let _ = this.update_in(cx, |_, _, cx| cx.quit());
                    return;
                }
                if std::env::args().any(|a| a == "--test-chats") {
                    cx.background_executor().timer(Duration::from_secs(5)).await;
                }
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
                    let player = std::env::args().any(|a| a == "--player-reel");
                    for frame in 0..252usize {
                        let ok = this.update_in(cx, |s, w, cx| {
                            if !matches!(s.tab, 11 | 12)
                                || !s.expanded
                                || s.auto_tray
                                || s.local_icons
                            {
                                return false;
                            }
                            if player {
                                s.tools.music = true;
                                s.tools.demo_frame = frame;
                                s.track.playing = true;
                                s.track.elapsed = 102 + frame as u64 / 24;
                                s.prefs.radial_player = (84..168).contains(&frame);
                                s.prefs.horizon_player = frame >= 168;
                            } else {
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
                                s.prefs.radial_player = (77..106).contains(&frame);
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
                let routes = std::env::args().any(|a| a == "--routes-reel");
                let arrange = std::env::args().any(|a| a == "--arrange-reel")
                    && std::env::args().any(|a| a == "--visual-tray");
                if arrange || routes || std::env::args().any(|a| a == "--audit-reel") {
                    use std::io::Write;
                    let mut output = std::io::BufWriter::new(
                        std::fs::File::create("target/audit.rgba").unwrap(),
                    );
                    for frame in 0..144usize {
                        let ok = this.update_in(cx, |s, w, cx| {
                            if s.tab != 9
                                || !s.expanded
                                || (!routes
                                    && !arrange
                                    && (!s.tools.audit_visible
                                        || s.tools.checked_only
                                        || s.tools.inspection.is_none()))
                            {
                                return false;
                            }
                            if arrange && s.tools.arranging {
                                s.preview_arrangement(frame, cx)
                            } else if routes {
                                s.tools.tray_filter = [7, 1, 2, 7][frame / 36];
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
                                || (s.tab == 1
                                    && s.tools.test_chats
                                    && !s.tools.scanning
                                    && s.tools.reply.is_none())
                                || s.tab == 11
                                || (s.tab == 3 && s.query == "/")
                                || (s.tab == 13 && !s.tools.sample_windows.is_empty())
                                || s.takeover.is_some()
                                || s.tab == 7
                                || (s.tab == 2 && s.tools.materials)
                                || matches!(s.tab, 4 | 5 | 6 | 10 | 14 | 15 | 18 | 19)
                                || (s.tab == 1
                                    && std::env::args().any(|a| {
                                        matches!(a.as_str(), "--sample-center" | "--native-center")
                                    }))
                                || s.tools.screen_time.demo
                                || s.tools.sets.demo
                                || s.tools.quick.sample
                                || (matches!(s.tab, 9 | 12) && !s.auto_tray && !s.local_icons))
                    {
                        if !s.expanded && !s.tools.tucked && s.takeover.is_none() {
                            desktop::check_islands(s.id, w.scale_factor(), s.top);
                        }
                        let mut frame = w.render_to_image().expect("Render test image");
                        if let Some(scale) = perf::dashboard_scale() {
                            perf::verify_controls(w, scale, frame.width(), frame.height());
                        }
                        if !s.expanded || s.takeover.is_some() {
                            let mask = desktop::island_mask(s.id, frame.width(), frame.height());
                            desktop::apply_region(&mut frame, &mask);
                        }
                        let h = if !s.expanded || s.takeover.is_some() || matches!(s.tab, 11 | 12) {
                            frame.height()
                        } else {
                            frame
                                .height()
                                .saturating_sub((w.scale_factor() * 68.) as u32)
                        };
                        let dock_only =
                            !s.expanded && s.takeover.is_none() && s.tools.island.page.is_none();
                        let h = if dock_only {
                            h.min((68. * w.scale_factor()).round() as u32)
                        } else {
                            h
                        };
                        let y = if dock_only && !s.top {
                            frame.height() - h
                        } else {
                            0
                        };
                        image::imageops::crop_imm(&frame, 0, y, frame.width(), h)
                            .to_image()
                            .save(if s.takeover.is_some() {
                                "target/taskbar-preview.png"
                            } else if !s.expanded && s.tools.island.quotas {
                                "target/quotas-preview.png"
                            } else if !s.expanded {
                                "target/dock-preview.png"
                            } else if s.tab == 2 && s.tools.materials {
                                "target/materials-preview.png"
                            } else if s.tab == 19 {
                                "target/drop-preview.png"
                            } else if s.tab == 18 {
                                "target/performance-preview.png"
                            } else if s.tab == 4 && s.workspace.import.is_some() {
                                "target/import-preview.png"
                            } else if s.tab == 4 {
                                "target/widgets-preview.png"
                            } else if s.tab == 10 && s.tools.form.is_some() {
                                "target/forms-preview.png"
                            } else if s.tab == 10 {
                                "target/designs-preview.png"
                            } else if s.tab == 7 && s.tools.library.open {
                                "target/snippets-preview.png"
                            } else if s.tab == 7 && s.tools.insights.open {
                                "target/insights-preview.png"
                            } else if s.tab == 7 && s.tools.show_usage {
                                "target/usage-preview.png"
                            } else if s.tab == 7 && s.tools.show_actions {
                                "target/actions-preview.png"
                            } else if s.tab == 7 && s.tools.show_docker {
                                "target/docker-preview.png"
                            } else if s.tab == 7 {
                                "target/worktrees-preview.png"
                            } else if s.tab == 6 {
                                "target/shelf-preview.png"
                            } else if s.tab == 17 {
                                "target/screen-time-preview.png"
                            } else if s.tab == 16 {
                                "target/work-sets-preview.png"
                            } else if s.tab == 15 {
                                "target/updates-preview.png"
                            } else if s.tab == 14 {
                                "target/gallery-preview.png"
                            } else if s.tab == 1 && !s.tools.test_chats {
                                "target/center-preview.png"
                            } else if s.tab == 13 {
                                "target/windows-preview.png"
                            } else if s.tab == 1 {
                                "target/chat-preview.png"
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
                            } else if s.tab == 9 && s.tools.arranging {
                                "target/arrange-preview.png"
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
                drop_link: drop_link::Hub::new(std::env::args().any(|a| a == "--drop")),
                screen_time: screen_time::Tracker::open(),
                update: update::Status::new(),
                overview_pid: std::env::args().find_map(|s| {
                    s.strip_prefix("--overview-pid=")
                        .map(|v| v.parse().unwrap_or(0))
                }),
                quick: quick::Panel {
                    open: std::env::args().any(|a| a == "--quick-controls"),
                    ..Default::default()
                },
                show_recent: std::env::args().any(|a| a == "--recent"),
                arranging: std::env::args().any(|a| a == "--arrange-tray"),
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
            tab: if std::env::args().any(|a| a == "--drop") {
                19
            } else if std::env::args().any(|a| a == "--performance") {
                18
            } else if std::env::args().any(|a| matches!(a.as_str(), "--commands" | "--launcher")) {
                3
            } else if std::env::args().any(|a| a == "--quick-controls" || a == "--quick-tray") {
                12
            } else if desktop::GLANCE.get() {
                11
            } else if std::env::args()
                .any(|a| matches!(a.as_str(), "--tray" | "--verify-tray" | "--arrange-tray"))
            {
                9
            } else if std::env::args().any(|a| a == "--test-chats") {
                1
            } else if std::env::args().any(|a| matches!(a.as_str(), "--overview" | "--desktops")) {
                13
            } else if std::env::args()
                .any(|a| matches!(a.as_str(), "--plugins" | "--themes" | "--versions"))
            {
                14
            } else if std::env::args().any(|a| {
                matches!(
                    a.as_str(),
                    "--insights" | "--worktrees" | "--docker" | "--actions" | "--usage"
                )
            }) {
                7
            } else if std::env::args().any(|a| a == "--shelf" || a == "--recent") {
                6
            } else if std::env::args().any(|a| a == "--screen-time") {
                17
            } else if std::env::args().any(|a| a == "--work-sets") {
                16
            } else if std::env::args().any(|a| a == "--updates") {
                15
            } else if std::env::args().any(|a| a == "--activity") {
                1
            } else if std::env::args().any(|a| a == "--boards") {
                4
            } else {
                5
            },
            workspace: boards::Workspace {
                gallery_filter: if std::env::args().any(|a| a == "--themes") {
                    4
                } else if std::env::args().any(|a| a == "--versions") {
                    5
                } else {
                    0
                },
                ..Default::default()
            },
            apps: vec![],
            selected: None,
            preview: Default::default(),
            auto_tray,
            local_icons,
            tray: shell::Tray::install(id, host.as_ref()),
            host,
            media,
            track: Default::default(),
            levels: (!std::env::args().any(|a| {
                a == "--no-audio" || (cfg!(feature = "visual-tests") && a == "--visual-test")
            }))
            .then(meter::Meter::start),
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
        self.levels.is_some()
            && self.track.playing
            && self.motion_allowed()
            && ((!self.expanded && self.prefs.widgets[2])
                || (self.expanded
                    && (self.tab == 12 && self.tools.quick.open
                        || self.tab == 11 && (self.tools.music || !self.tools.agenda)
                        || self.tab == 0 && self.prefs.widgets[2])))
    }
    fn levels(&self) -> meter::Peaks {
        #[cfg(feature = "visual-tests")]
        if self.tools.quick.sample || std::env::args().any(|a| a == "--visual-media") {
            return meter::Peaks(std::array::from_fn(|i| {
                {
                    let x = i as f32 + self.tools.demo_frame as f32;
                    (x * 0.452).sin().abs() * 0.6 + (x * 1.52).cos().abs() * 0.33
                }
                .clamp(0., 1.)
            }));
        }
        if self.animate_levels() {
            self.levels
                .as_ref()
                .map(meter::Meter::levels)
                .unwrap_or_default()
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
        self.wake_dock(cx);
        let key = &event.keystroke;
        if let Some(page) = self.tools.island.page {
            match key.key.as_str() {
                "escape" => self.close_island(),
                "up" | "down" => self.size_island((key.key == "down") == self.top),
                "tab" => {
                    self.tools.island.pane = (self.tools.island.pane + 1) % 4;
                    self.size_island(true)
                }
                "pageup" | "pagedown" => self.page_peek(key.key == "pagedown"),
                "left" | "right" => self.select_live_activity(page.next(key.key == "right")),
                _ => return,
            }
            cx.notify();
            return;
        }
        if self.expanded
            && self.tab == 16
            && !key.modifiers.control
            && !key.modifiers.alt
            && !key.modifiers.platform
        {
            self.set_key(key, cx);
            return;
        }
        if self.expanded
            && self.tab == 13
            && key.modifiers.control
            && !key.modifiers.alt
            && !key.modifiers.platform
            && self.tools.desks.rename.is_none()
            && matches!(key.key.as_str(), "left" | "right")
        {
            let list = &self.tools.desks.list;
            if let Some(index) = list.iter().position(|d| d.current)
                && list.len() > 1
            {
                let target = list[(index
                    + if key.key == "right" {
                        1
                    } else {
                        list.len() - 1
                    })
                    % list.len()]
                .id;
                if key.modifiers.shift {
                    if let Some(&i) = self.overview_indices().get(self.tools.groups.cursor) {
                        let t = &self.state.tasks[i];
                        self.desktop_command(desks::Command::Move(target, t.id, t.pid), cx)
                    }
                } else {
                    self.desktop_command(desks::Command::Switch(target), cx)
                }
            }
            return;
        }
        if self.expanded
            && self.tab == 13
            && !key.modifiers.control
            && !key.modifiers.alt
            && !key.modifiers.platform
        {
            if let Some((id, name)) = &mut self.tools.desks.rename {
                match key.key.as_str() {
                    "escape" => self.tools.desks.rename = None,
                    "enter" => {
                        let action = desks::Command::Rename(*id, name.clone());
                        self.desktop_command(action, cx)
                    }
                    "backspace" => {
                        name.pop();
                    }
                    _ => {
                        let ch = if key.key == "space" {
                            " "
                        } else {
                            key.key_char.as_deref().unwrap_or(&key.key)
                        };
                        if ch.chars().count() == 1 && name.chars().count() < 40 {
                            name.push_str(ch)
                        }
                    }
                }
                cx.notify();
                return;
            }
            if key.key == "escape" && self.tools.desks.remove.take().is_some() {
                cx.notify();
                return;
            }
            self.overview_key(&key.key, cx);
            return;
        }
        if self.expanded && self.tab == 11 && self.tools.music && key.key == "escape" {
            self.tools.music = false;
            cx.notify();
            return;
        }
        if self.expanded
            && (self.tab == 14
                || (self.tab == 1
                    && self.tools.reply.is_none()
                    && self.tools.targets.is_empty()
                    && !self.tools.test_chats))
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
                _ => {
                    let ch = if key.key == "space" {
                        " "
                    } else {
                        key.key_char.as_deref().unwrap_or(&key.key)
                    };
                    if ch.chars().count() == 1 && self.query.len() < 128 {
                        self.query.push_str(ch)
                    }
                }
            }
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
        if self.tab == 4 && self.expanded && self.tools.utilities.edit.is_some() {
            self.utility_key(key, cx);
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
        if self.tab == 9 && self.tools.arranging {
            if key.key == "escape" {
                self.tools.arranging = false;
                cx.notify()
            }
            return;
        }
        if self.tab == 9 && self.tools.audit_visible {
            if key.key == "escape" {
                self.tools.arranging = false;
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
        if self.expanded && self.tab == 7 && self.tools.library.open {
            self.library_key(key, cx);
            return;
        }
        if self.expanded && self.tab == 10 && self.tools.form.is_some() && key.key == "escape" {
            self.clear_form_art();
            self.tools.form = None;
            cx.notify();
            return;
        }
        if self.expanded
            && self.tab == 10
            && self.tools.design_choice.is_some()
            && key.key == "escape"
        {
            self.tools.design_choice = None;
            cx.notify();
            return;
        }
        if self.tab == 7
            && self.expanded
            && self.tools.insights.open
            && !key.modifiers.control
            && !key.modifiers.alt
            && !key.modifiers.platform
        {
            let b = &mut self.tools.insights;
            match key.key.as_str() {
                "escape" if b.editing => {
                    b.input = b
                        .trend
                        .as_ref()
                        .map_or_else(|| "typescript".into(), |t| t.package.clone());
                    b.editing = false
                }
                "escape" => b.leave(),
                "enter" => self.read_insights(&[4], cx),
                "backspace" => {
                    b.editing = true;
                    b.input.pop();
                }
                _ => {
                    let ch = key.key_char.as_deref().unwrap_or(&key.key);
                    if ch.len() == 1
                        && (ch.as_bytes()[0].is_ascii_alphanumeric()
                            || b"@/_.-".contains(&ch.as_bytes()[0]))
                    {
                        if !b.editing {
                            b.input.clear();
                            b.editing = true
                        }
                        if b.input.len() < 214 {
                            b.input.push_str(&ch.to_ascii_lowercase())
                        }
                    }
                }
            }
            cx.notify();
            return;
        }
        if self.tab == 6
            && !self.tools.show_recent
            && self.expanded
            && !key.modifiers.control
            && !key.modifiers.alt
            && !key.modifiers.platform
        {
            let h = &mut self.tools.clips;
            let confirming = h.confirmation.take().is_some();
            match key.key.as_str() {
                "escape" if confirming => {}
                "escape" if h.query.is_empty() => self.toggle(),
                "escape" => {
                    h.query.clear();
                    h.select_first()
                }
                "enter" if !confirming => {
                    if h.matches().contains(&h.selected) {
                        cx.write_to_clipboard(h.rows[h.selected].copy())
                    }
                }
                "backspace" => {
                    h.query.pop();
                    h.select_first()
                }
                _ => {
                    let ch = if key.key == "space" {
                        " "
                    } else {
                        key.key_char.as_deref().unwrap_or(&key.key)
                    };
                    if ch.chars().count() == 1 && h.query.chars().count() < 80 {
                        h.query.push_str(ch);
                        h.select_first()
                    }
                }
            }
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
        self.close_quick();
        self.tools.design_choice = None;
        self.clear_form_art();
        self.tools.form = None;
        self.tools.library = Default::default();
        self.tools.show_recent = false;
        self.tools.insights.leave();
        self.tools.clear_usage();
        if !self.expanded {
            self.toggle()
        }
        self.tools.reply = None;
        self.tools.watch_until = None;
        self.tools.stored_chats = None;
        self.tools.test_chats = false;
        self.tools.targets.clear();
        self.tools.clips.clear();
        self.tools.notices.clear();
        self.tools.center.leave();
        self.workspace.store.confirm_restore = None;
        self.workspace.store.removal = None;
        self.workspace.store.review = None;
        self.tools.clip_epoch += 1;
        let resize = matches!(self.tab, 11 | 12) != matches!(index, 11 | 12);
        self.tab = index;
        if index == 19 && !self.tools.drop_link.running() {
            self.tools.drop_link.ips = drop_link::addresses();
            self.tools.drop_link.selected = 0;
        }
        self.tools.desks.rename = None;
        self.tools.desks.remove = None;
        self.tools.desks.next = None;
        self.tools.groups.selected = None;
        self.tools.overview_pid = None;
        self.tools.groups.cursor = 0;
        self.tools.cursor = 0;
        if resize {
            self.place()
        }
        self.tools.arranging = false;
        self.tools.audit_visible = false;
        self.tools.tray_page = 0;
        self.tools.tray_filter = 0;
        self.page = 0;
        self.query.clear();
        self.tools.browser.clear();
        self.workspace.edit = None;
        self.workspace.picker = None;
        self.workspace.confirm = false;
        if index == 1 {
            self.tools.status.clear();
            self.unread = false
        }
    }
    fn close_quick(&mut self) {
        self.tools.utilities.leave();
        self.tools.world.close();
        self.tools.planner.draft = None;
        self.tools.planner.all = false;
        self.tools.planner.offset = 0;
        self.tools.pulse.reset();
        self.tools.screen_time.confirm = false;
        self.tools.screen_time.privacy = false;
        self.tools.sets.leave();
        self.tools.sets.selected = self
            .tools
            .sets
            .selected
            .min(self.prefs.work_sets.len().saturating_sub(1));
        self.tools.quick.mixer = false;
        self.tools.quick.outputs.clear();
        self.tools.quick.open = false;
        self.tools.quick.pending = None;
        self.tools.quick.queue = None;
    }
    fn toggle(&mut self) {
        self.close_quick();
        self.tools.browser.clear();
        self.tools.design_choice = None;
        self.clear_form_art();
        self.tools.form = None;
        self.tools.library = Default::default();
        self.tools.show_recent = false;
        self.tools.insights.leave();
        self.tools.clear_usage();
        self.query.clear();
        self.page = 0;
        self.workspace.edit = None;
        self.workspace.picker = None;
        self.workspace.confirm = false;
        self.tools.reply = None;
        self.tools.watch_until = None;
        self.tools.stored_chats = None;
        self.tools.test_chats = false;
        self.tools.targets.clear();
        self.tools.clips.clear();
        self.tools.notices.clear();
        self.tools.center.leave();
        self.workspace.store.confirm_restore = None;
        self.workspace.store.removal = None;
        self.workspace.store.review = None;
        self.tools.clip_epoch += 1;
        self.tools.arranging = false;
        self.tools.audit_visible = false;
        self.tools.meeting.close();
        self.tools.island = Default::default();
        self.expanded = !self.expanded;
        self.tools.smart.wake();
        self.tools.tucked = false;
        self.tools.hide_since = None;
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
        self.tools.arranging = false;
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
        // Screen placement is independent of the selected tray provider.
        if let Some(lease) = taskbar::Lease::acquire() {
            return lease;
        }
        taskbar::Lease::standalone(self.screens[0])
    }
    fn change_mode(&mut self) {
        self.tools.meeting.close();
        self.tools.island = Default::default();
        self.tools.tucked = false;
        self.tools.hide_since = None;
        if self.takeover.is_some() {
            self.takeover = None;
            self.top = self.prefs.top
        } else {
            self.top = false;
            self.takeover = Some(self.taskbar_layout())
        }
        self.place()
    }
    fn update_visibility(&mut self, cx: &mut gpui::Context<Self>) {
        #[cfg(feature = "visual-tests")]
        if crate::perf::fixed_hidden() {
            return;
        }
        let screen = self.screens[self.dock_screen() % self.screens.len()];
        let locked = shell::locked();
        if locked != self.tools.smart.locked {
            self.tools.smart.locked = locked;
            self.sync_displays(cx);
        }
        let pause =
            locked || (self.prefs.smart.fullscreen && !self.expanded && fullscreen::active(screen));
        if pause != self.tools.fullscreen && fullscreen::set_hidden(self.id, pause) {
            self.tools.fullscreen = pause;
            self.tools.feed.reset(self.tools.feed.enabled);
            self.tools.motion_priority = None;
            self.tools.motion_pending = false;
            self.tools.last_draw = None;
            self.tools.hover = None;
            self.tools.hide_since = None;
            if pause {
                if let Some(meter) = &self.levels {
                    meter.enable(false);
                }
                self.last_notice = None;
                if self.tools.island.transient.is_some() {
                    self.close_island()
                }
            } else {
                self.place();
            }
            cx.notify();
        }
        self.smart_tick(cx);
        if self.tools.fullscreen {
            return;
        }
        let enabled = self.prefs.hide_mode != 0
            && self.takeover.is_none()
            && !self.expanded
            && self.tools.island.page.is_none();
        let should_hide = enabled
            && desktop::dock_obstructs(
                self.screens[self.prefs.screen % self.screens.len()],
                self.top,
                self.prefs.hide_mode,
                self.tools.tucked,
            );
        if !should_hide {
            self.tools.hide_since = None
        }
        let hidden = should_hide
            && self
                .tools
                .hide_since
                .get_or_insert_with(Instant::now)
                .elapsed()
                >= Duration::from_millis(950);
        if hidden != self.tools.tucked {
            self.tools.tucked = hidden;
            self.place();
            cx.notify()
        }
    }
    fn dock_screen(&self) -> usize {
        if self.takeover.is_some() {
            0
        } else {
            self.prefs.screen
        }
    }
    fn place(&self) {
        forms::CURRENT.set(self.prefs.form);
        desktop::WIDE.set(self.tools.island.wide);
        desktop::ISLAND.set(self.tools.island.page.map(|_| self.top));
        desktop::TUCKED.set(self.tools.tucked && self.takeover.is_none() && !self.expanded);
        desktop::GLANCE.set(self.expanded && matches!(self.tab, 11 | 12));
        taskbar::AREA.set(self.takeover.as_ref().map(|t| t.bounds));
        let screen = self.screens[self.dock_screen() % self.screens.len()];
        if self
            .tray
            .as_ref()
            .is_some_and(|tray| tray.reposition(screen, self.expanded, self.top))
        {
            return;
        }
        desktop::place(self.id, self.expanded, self.top, screen)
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
        if self.tools.fullscreen || self.tools.center.quiet() {
            self.last_notice = None;
            return;
        }
        self.last_notice = Some(Instant::now());
        self.unread = self.tab != 1 || !self.expanded;
        self.flash_activity(dynamics::Activity::Alerts);
    }
    fn flash_activity(&mut self, activity: dynamics::Activity) {
        if self.prefs.island_popups
            && !self.tools.fullscreen
            && !self.tools.center.quiet()
            && !self.expanded
            && !self.tools.tucked
            && (self.tools.island.page.is_none() || self.tools.island.transient.is_some())
        {
            self.tools.island.select(activity);
            self.tools.island.transient = Some(Instant::now() + Duration::from_secs(6));
            self.place()
        }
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
        } else if !packaged::launch(path) {
            self.note(self.tr("Could not launch this app").into())
        } else if self.expanded {
            self.toggle()
        }
    }
    fn switch(&mut self, id: isize) {
        if self.tools.island.group.is_some() {
            self.close_island()
        }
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
    match std::env::args_os()
        .nth(1)
        .and_then(|v| v.into_string().ok())
        .as_deref()
    {
        Some("--quota-claude" | "--quota-gemini") => {
            let i = if std::env::args_os().nth(1).unwrap() == "--quota-claude" {
                1
            } else {
                2
            };
            std::process::exit(i32::from(!quota::receive(i)));
        }
        Some("--finish-update" | "--restore-build") => {
            std::process::exit(i32::from(!update::worker(
                std::env::args().nth(1).as_deref() == Some("--restore-build"),
            )));
        }
        Some("--verify-update") => {
            let mut args = std::env::args_os().skip(2);
            let valid = args.next().zip(args.next()).is_some_and(|(m, b)| {
                update::verify_package(std::path::Path::new(&m), std::path::Path::new(&b))
            });
            std::process::exit(if valid { 0 } else { 2 });
        }
        _ => {}
    }
    if std::env::args_os().nth(1).is_some_and(|s| s == "--version") {
        println!("RustBar {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    let mut args = std::env::args_os().skip(1);
    if args.next().is_some_and(|s| s == "--check-widget") {
        let valid = args
            .next()
            .is_some_and(|p| extensions::check(std::path::Path::new(&p)));
        std::process::exit(if valid { 0 } else { 2 })
    }
    if std::env::args().any(|a| a == "--restore") {
        return taskbar::restore();
    }
    desktop::GLANCE.set(std::env::args().any(|a| {
        a == "--quick-controls"
            || a == "--quick-tray"
            || a == "--glance"
            || a == "--agenda"
            || a == "--media"
    }));
    let onboarding = std::env::args_os().len() == 1 && Settings::first_launch();
    let expanded = onboarding
        || desktop::GLANCE.get()
        || std::env::args().any(|a| {
            matches!(a.as_str(), "--launcher" | "--commands")
                || a == "--panel"
                || a == "--test-chats"
                || matches!(a.as_str(), "--overview" | "--desktops")
                || matches!(
                    a.as_str(),
                    "--boards"
                        | "--plugins"
                        | "--themes"
                        | "--versions"
                        | "--activity"
                        | "--recent"
                        | "--shelf"
                        | "--updates"
                        | "--work-sets"
                        | "--materials"
                        | "--drop"
                        | "--performance"
                        | "--screen-time"
                        | "--worktrees"
                        | "--docker"
                        | "--forms"
                        | "--designs"
                        | "--snippets"
                        | "--colors"
                        | "--insights"
                        | "--actions"
                        | "--usage"
                )
                || matches!(a.as_str(), "--tray" | "--verify-tray" | "--arrange-tray")
        });
    let mut prefs = Settings::load();
    if update::on_start(prefs.app_updates) {
        return;
    }
    #[cfg(feature = "visual-tests")]
    if std::env::args().any(|a| a == "--visual-test") {
        prefs.language = 0;
    }
    let screens = desktop::screens();
    if prefs.bind_displays(&screens) {
        let _ = prefs.save();
    }
    if std::env::args().any(|a| a == "--all-displays") {
        prefs.all_displays = true
    }
    if std::env::args().any(|a| a == "--auto-hide") {
        prefs.hide_mode = 2
    }
    if std::env::args().any(|a| a == "--show-dock") {
        prefs.hide_mode = 0
    }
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
    let screen = screens[prefs.screen];
    let top = prefs.top;
    gpui_platform::application().run(move |cx: &mut App| {
        let (x, y, w, h, s) = desktop::initial_geometry(expanded, top, screen);
        let unit = |v: i32| px(v as f32 / s);
        let bounds = Bounds::new(point(unit(x), unit(y)), size(unit(w), unit(h)));

        let display_id = cx
            .displays()
            .iter()
            .find(|display| display.bounds().contains(&bounds.center()))
            .map(|display| display.id());
        cx.open_window(
            WindowOptions {
                display_id,
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: None,
                window_background: gpui::WindowBackgroundAppearance::Transparent,
                kind: WindowKind::PopUp,
                focus: false,
                // A dock intentionally leaves focus on the foreground app.
                // Let its requested frames follow the compositor while retaining
                // GPUI's low-power and thermal limits. Idle windows stay demand-driven.
                inactive_frame_interval: None,
                is_resizable: false,
                is_movable: false,
                ..Default::default()
            },
            move |window, cx| {
                let main_id = gpui::Window::window_handle(window).window_id();
                cx.on_window_closed(move |cx, id| {
                    if id == main_id {
                        cx.quit()
                    }
                })
                .detach();
                window.set_window_title("RustBar");
                #[cfg(feature = "visual-tests")]
                if let Some(scale) = perf::dashboard_scale() {
                    window.set_scale_factor(scale);
                }
                let RawWindowHandle::Win32(handle) =
                    HasWindowHandle::window_handle(window).unwrap().as_raw()
                else {
                    unreachable!()
                };
                let id = handle.hwnd.get();
                forms::CURRENT.set(prefs.form);
                desktop::place(id, expanded, top, screen);
                cx.new(|cx| {
                    let mut bar = Bar::new(window, id, expanded, prefs, cx);
                    #[cfg(feature = "visual-tests")]
                    if bar.tab == 4 && std::env::args().any(|a| a == "--sample-import") {
                        let mut sample = boards::defaults().remove(0);
                        sample.cells[3] = "plugin/wasm:solar".into();
                        sample.widths[0] = 2;
                        bar.workspace.import = Some(sample);
                    }
                    if std::env::args().any(|a| a == "--forms") {
                        bar.tab = 10;
                        bar.open_forms(cx)
                    }
                    if std::env::args().any(|a| a == "--materials") {
                        bar.tab = 2;
                        bar.tools.materials = true;
                        #[cfg(feature = "visual-tests")]
                        if std::env::args().any(|a| a == "--visual-test") {
                            bar.prefs.material = 4;
                            bar.prefs.dispersion = true;
                            if std::env::args().any(|a| a == "--clear-glass") {
                                bar.prefs.glass.blur = 0;
                                bar.prefs.glass.shade = 0;
                                bar.prefs.glass.bend = 2;
                            }
                        }
                    } else if onboarding || std::env::args().any(|a| a == "--designs") {
                        bar.tab = 10;
                        bar.designs(cx)
                    }
                    if std::env::args().any(|a| matches!(a.as_str(), "--snippets" | "--colors")) {
                        bar.tab = 7;
                        if cfg!(feature = "visual-tests")
                            && std::env::args().any(|a| a == "--visual-test")
                        {
                            #[cfg(feature = "visual-tests")]
                            {
                                bar.tools.library = library::sample();
                                if std::env::args().any(|a| a == "--colors") {
                                    bar.tools.library.color = "hsla(265, 85%, 68%, 0.72)".into();
                                    bar.tools.library.focus(4)
                                }
                            }
                        } else {
                            bar.tools
                                .library
                                .start(std::env::args().any(|a| a == "--colors"))
                        }
                    }
                    if bar.tab == 7 {
                        if std::env::args().any(|a| a == "--insights") {
                            bar.tools.insights.enter()
                        }
                        bar.tools.show_docker = std::env::args().any(|a| a == "--docker");
                        bar.tools.show_actions = std::env::args().any(|a| a == "--actions");
                        bar.tools.show_usage = std::env::args().any(|a| a == "--usage");
                        bar.tools.show_worktrees = !bar.tools.show_docker
                            && !bar.tools.show_actions
                            && !bar.tools.show_usage;
                        if cfg!(feature = "visual-tests")
                            && std::env::args().any(|a| a == "--visual-test")
                        {
                            #[cfg(feature = "visual-tests")]
                            {
                                bar.sample_worktrees();
                                if bar.tools.insights.open {
                                    bar.tools.insights = insights::sample();
                                    bar.tools.actions.repo = Some("orbit-labs/northstar".into());
                                    if std::env::args().any(|a| a == "--offline-insights") {
                                        let b = &mut bar.tools.insights;
                                        b.kind = 2;
                                        b.point = Some(23);
                                        for slot in &mut b.states {
                                            slot.failed = true;
                                            slot.checked = Instant::now()
                                                .checked_sub(Duration::from_secs(1140));
                                        }
                                        b.status[2] = None;
                                        b.states[7].checked = None;
                                    }
                                }
                                if bar.tools.show_usage {
                                    bar.tools.usage =
                                        usage::parse(include_bytes!("../examples/usage.json"));
                                }
                                if bar.tools.show_actions {
                                    bar.tools.actions = actions::sample();
                                }
                                if bar.tools.show_docker {
                                    bar.tools.docker = docker::sample();
                                }
                            }
                        } else {
                            bar.inspect(cx);
                            if bar.tools.show_docker {
                                bar.refresh_docker(cx)
                            }
                        }
                    }
                    if let Some(key) = bar.prefs.recovery {
                        bar.note(bar.tr(key).into())
                    }
                    bar
                })
            },
        )
        .detach_and_log_err(cx);
    });
}

mod art;
mod console;
mod controls;
mod insights;
mod integrations;
mod native_tray;
mod services;
