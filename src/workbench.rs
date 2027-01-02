use crate::{
    Bar,
    boards::Catalog,
    console::Console,
    integrations::{self, Notice},
};
use gpui::{Context, ExternalPaths, RenderImage};
use std::{
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
};

#[derive(Default)]
pub struct Tools {
    pub materials: bool,
    pub glass: crate::glass::Cache,
    pub drop_link: crate::drop_link::Hub,
    pub markets: crate::markets::Session,
    pub reminders: crate::reminders::Session,
    pub utilities: crate::utilities::Utilities,
    pub world: crate::world::World,
    pub planner: crate::planner::Session,
    pub pulse: crate::pulse::Pulse,
    pub screen_time: crate::screen_time::Tracker,
    pub sets: crate::work_sets::Library,
    pub quick: crate::quick::Panel,
    pub schedule: crate::schedule::Schedule,
    pub nearby: crate::accessory::Inventory,
    pub recent: crate::recent::Shelf,
    pub show_recent: bool,

    pub library: crate::library::Library,
    pub design_choice: Option<usize>,
    pub form: Option<crate::forms::Draft>,
    pub form_art: Option<(PathBuf, Arc<RenderImage>)>,
    pub form_epoch: u64,
    pub form_loading: bool,
    pub sensors: crate::designs::Sensors,

    pub quota: crate::quota::Monitor,
    pub browser: crate::browser_tabs::Search,
    pub scenes: Vec<Arc<RenderImage>>,
    pub desks: crate::desks::Manager,
    pub meeting: crate::meeting::Meeting,
    pub light: crate::dynamics::Light,
    pub hover: Option<(crate::groups::Key, std::time::Instant)>,
    pub signals: crate::signals::Signals,
    pub operations: crate::operations::Inventory,
    pub update: crate::update::Status,
    pub backdrop: Option<gpui::WindowBackgroundAppearance>,
    pub center: crate::center::Center,
    pub feed: crate::feed::Feed,
    pub downloads: crate::downloads::Inventory,
    pub agents: Vec<crate::console::Agent>,

    pub lens: crate::dynamics::Lens,
    pub overview_pid: Option<u32>,
    pub motion_pending: bool,
    pub last_draw: Option<std::time::Instant>,
    pub motion_clock: crate::dynamics::MotionClock,
    pub motion_priority: Option<MotionPriority>,
    pub island: crate::dynamics::Island,
    pub tucked: bool,
    pub smart: crate::smart::Runtime,
    pub fullscreen: bool,
    pub hide_since: Option<std::time::Instant>,
    pub groups: crate::groups::Groups,
    pub pins: crate::groups::Pins,
    pub window_tiles: [std::rc::Rc<std::cell::RefCell<crate::shell::Preview>>; 6],
    #[cfg(feature = "visual-tests")]
    pub sample_windows: Vec<Arc<RenderImage>>,
    pub cursor: usize,
    pub app_icons: std::collections::BTreeMap<usize, Option<Arc<RenderImage>>>,
    pub controls: crate::controls::Status,
    pub polling: bool,
    pub audio_queue: std::collections::VecDeque<crate::controls::Change>,
    pub clips: crate::clips::History,
    pub notices: Vec<Notice>,
    pub trays: Vec<crate::surfaces::Item>,
    pub catalog: crate::tray_catalog::Catalog,
    pub tray_page: usize,
    pub inspecting: bool,
    pub inspection: Option<crate::overflow::Report>,
    pub inspected_at: String,
    pub arranging: bool,
    pub audit_visible: bool,
    pub checked_only: bool,
    pub agenda: bool,
    pub music: bool,
    pub notice_id: usize,
    pub track_id: usize,
    #[cfg(feature = "visual-tests")]
    pub demo_frame: usize,
    pub opening_menu: bool,
    pub tray_filter: usize,
    pub tray_tiles: Vec<std::rc::Rc<std::cell::RefCell<crate::shell::Preview>>>,
    pub message_app: Option<&'static str>,
    pub test_chats: bool,
    pub checks: [crate::surfaces::ChatCheck; 2],
    pub checked_at: String,
    pub stored_chats: Option<integrations::MessengerIds>,
    pub watch_until: Option<std::time::Instant>,
    pub targets: Vec<crate::surfaces::Target>,
    pub reply: Option<Reply>,
    pub sending: bool,
    pub scanning: bool,
    pub sessions: Vec<Console>,
    pub active: usize,
    pub status: String,
    pub git: String,
    pub worktrees: Vec<Worktree>,
    pub worktree_epoch: u64,
    pub show_worktrees: bool,
    pub show_usage: bool,
    pub usage: Option<crate::usage::Report>,
    pub reading_usage: bool,
    pub usage_epoch: u64,
    pub insights: crate::insights::Board,
    pub show_actions: bool,
    pub actions: crate::actions::Dashboard,
    pub show_docker: bool,
    pub gemini_available: Option<bool>,
    pub docker: crate::docker::Inventory,
    pub branch: String,
    pub commits: String,
    pub feeds: Catalog,
    pub failures: usize,
    pub loading: bool,
    pub launched: usize,
    pub project: PathBuf,
    pub hero: Option<Arc<RenderImage>>,
    pub clip_epoch: u64,
}

pub struct Reply {
    pub target: crate::surfaces::Target,
    pub draft: String,
}
/// Downsample bundled artwork once off the UI thread. The live deck shares
/// these four textures instead of tessellating a background for every tile.
pub fn island_scenes() -> Vec<Arc<RenderImage>> {
    let mut panoramas = Vec::with_capacity(4);
    for bytes in [
        include_bytes!("../assets/beacon.png").as_slice(),
        include_bytes!("../assets/coast.png").as_slice(),
        include_bytes!("../assets/metro.png").as_slice(),
        include_bytes!("../assets/aurora.png").as_slice(),
    ] {
        let Ok(scene) = image::load_from_memory(bytes) else {
            return vec![];
        };
        // A live tile and the corresponding full page share an atlas
        // entry. Avoid a second upload when switching between the two.
        let mut pixels = scene.thumbnail(960, 320).into_rgba8();
        for p in pixels.pixels_mut() {
            p.0.swap(0, 2)
        }
        panoramas.push(Arc::new(RenderImage::new([image::Frame::new(pixels)])));
    }
    panoramas
}
pub fn picture(data: &[u8]) -> Option<Arc<RenderImage>> {
    if data.len() > 12 * 1024 * 1024 {
        return None;
    }
    let mut reader = image::ImageReader::new(std::io::Cursor::new(data))
        .with_guessed_format()
        .ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(6000);
    limits.max_image_height = Some(6000);
    limits.max_alloc = Some(128 * 1024 * 1024);
    reader.limits(limits);
    let mut img = reader.decode().ok()?.thumbnail(2160, 1080).into_rgba8();
    for p in img.pixels_mut() {
        p.0.swap(0, 2)
    }
    Some(Arc::new(RenderImage::new([image::Frame::new(img)])))
}
pub fn wallpaper(path: Option<&Path>) -> Option<Arc<RenderImage>> {
    path.filter(|p| p.metadata().is_ok_and(|m| m.len() <= 12 * 1024 * 1024))
        .and_then(|p| std::fs::read(p).ok())
        .and_then(|b| picture(&b))
        .or_else(|| picture(include_bytes!("../assets/twilight.png")))
}
#[derive(Default, Debug)]
pub struct Worktree {
    pub path: PathBuf,
    pub reference: String,
    pub locked: bool,
    pub prunable: bool,
}

fn worktrees(data: &[u8]) -> Vec<Worktree> {
    let mut result = Vec::new();
    let mut entry = None;
    for field in data.split(|b| *b == 0) {
        if field.is_empty() {
            if let Some(tree) = entry.take() {
                result.push(tree)
            }
            continue;
        }
        if let Some(raw) = field.strip_prefix(b"worktree ") {
            entry = std::str::from_utf8(raw)
                .ok()
                .filter(|s| !s.is_empty())
                .map(|s| Worktree {
                    path: s.into(),
                    ..Default::default()
                });
            continue;
        }
        if field == b"bare" {
            entry = None;
            continue;
        }
        let Some(tree) = entry.as_mut() else { continue };
        if let Some(branch) = field.strip_prefix(b"branch refs/heads/") {
            tree.reference = String::from_utf8_lossy(branch).into_owned();
        } else if let Some(hash) = field.strip_prefix(b"HEAD ") {
            tree.reference = String::from_utf8_lossy(hash).chars().take(8).collect();
        } else if field == b"locked" || field.starts_with(b"locked ") {
            tree.locked = true;
        } else if field == b"prunable" || field.starts_with(b"prunable ") {
            tree.prunable = true;
        }
    }
    result
}
fn git_output(path: &Path, args: &[&str]) -> Option<Vec<u8>> {
    let out = Command::new("git.exe")
        .args([
            "--no-optional-locks",
            "-c",
            "core.fsmonitor=false",
            "-c",
            "color.ui=false",
            "-C",
        ])
        .arg(path)
        .args(args)
        .creation_flags(0x08000000)
        .output()
        .ok()?;
    out.status.success().then_some(out.stdout)
}
fn git(path: &Path, args: &[&str]) -> Option<String> {
    git_output(path, args).map(|data| {
        String::from_utf8_lossy(&data)
            .lines()
            .take(80)
            .collect::<Vec<_>>()
            .join("\n")
    })
}
impl Bar {
    #[cfg(feature = "visual-tests")]
    pub fn sample_worktrees(&mut self) {
        self.tools.project = PathBuf::from(r"D:\Studio\Northstar");
        self.tools.branch = "main".into();
        self.tools.worktrees = [
            ("Northstar", "main"),
            ("Northstar Mobile", "feature/mobile"),
            ("Northstar Review", "review/visuals"),
        ]
        .into_iter()
        .map(|(name, branch)| Worktree {
            path: PathBuf::from(r"D:\Studio").join(name),
            reference: branch.into(),
            locked: branch.starts_with("review/"),
            prunable: false,
        })
        .collect()
    }
    pub fn inspect(&mut self, cx: &mut Context<Self>) {
        let dir = self.tools.project.clone();
        self.tools.worktree_epoch = self.tools.worktree_epoch.wrapping_add(1);
        let epoch = self.tools.worktree_epoch;
        self.tools.worktrees.clear();
        self.tools.actions = Default::default();
        if self.tools.insights.open {
            self.tools.insights.leave();
            self.tools.insights.enter()
        }
        cx.spawn(async move |this, cx| {
            let (dir, branch, files, log, trees, gemini, repo) = cx
                .background_executor()
                .spawn(async move {
                    let dir_for_origin = dir.clone();
                    let b = git(&dir, &["branch", "--show-current"]).unwrap_or_default();
                    let files = git(&dir, &["status", "--short", "-uno"]);
                    let log = git(&dir, &["log", "-10", "--format=%h  %s"]).unwrap_or_default();
                    let trees = git_output(&dir, &["worktree", "list", "--porcelain", "-z"])
                        .map(|bytes| worktrees(&bytes))
                        .unwrap_or_default();
                    (
                        dir,
                        b,
                        files,
                        log,
                        trees,
                        crate::console::gemini_available(),
                        git(
                            &dir_for_origin,
                            &[
                                "config",
                                "--local",
                                "--no-includes",
                                "--get",
                                "remote.origin.url",
                            ],
                        )
                        .as_deref()
                        .and_then(crate::actions::origin),
                    )
                })
                .await;
            let _ = this.update(cx, |s, cx| {
                if dir == s.tools.project && epoch == s.tools.worktree_epoch {
                    s.tools.actions.repo = repo;
                    s.tools.worktrees = trees;
                    s.tools.gemini_available = Some(gemini);
                    s.tools.branch = branch;
                    s.tools.commits = log;
                    s.tools.git = match files {
                        Some(t) if t.is_empty() => s.tr("No tracked changes").into(),
                        Some(t) => t,
                        None => s.tr("No repository").into(),
                    };
                    cx.notify()
                }
            });
        })
        .detach();
    }
    pub fn start_console(&mut self, program: &str) {
        self.console_at(program, &self.tools.project.clone())
    }
    pub fn console_at(&mut self, program: &str, dir: &Path) {
        if !dir.is_dir() {
            self.note(self.tr("Folder unavailable").into());
            return;
        }
        if self.tools.sessions.len() >= 4 {
            self.note(self.tr("Close a session first").into());
            return;
        }
        match Console::start(program, dir) {
            Ok(t) => {
                self.tools.sessions.push(t);
                self.tools.active = self.tools.sessions.len() - 1;
                self.open_tab(8)
            }
            Err(e) if e == crate::console::GEMINI_MISSING => {
                self.note(self.tr(crate::console::GEMINI_MISSING).into())
            }
            Err(e) => self.note(e),
        }
    }
    pub fn load_clips(&mut self, cx: &mut Context<Self>) {
        if self.tools.clips.reading {
            return;
        }
        self.tools.clips.confirmation = None;
        self.tools.clips.reading = true;
        self.tools.clip_epoch += 1;
        cx.notify();
        let epoch = self.tools.clip_epoch;
        cx.spawn(async move |this, cx| {
            let list = cx
                .background_executor()
                .spawn(async { crate::clips::read() })
                .await;
            let _ = this.update(cx, |s, cx| {
                if s.tab == 6 && s.expanded && s.tools.clip_epoch == epoch {
                    if let Ok(rows) = list {
                        s.tools.clips.replace(rows);
                        s.tools.clips.select_first();
                    } else {
                        s.tools.clips.reading = false;
                        s.note(s.tr("Clipboard history unavailable").into())
                    }
                    cx.notify()
                }
            });
        })
        .detach();
    }
    pub fn poll_feed(&mut self, cx: &mut Context<Self>) {
        let f = &mut self.tools.feed;
        if !f.enabled || self.tools.fullscreen {
            return;
        }
        if self.tools.center.quiet() || matches!(self.focus, crate::model::Focus::Running(_)) {
            f.silence()
        }
        if f.busy
            || self.tools.center.refreshing
            || f.next.is_some_and(|t| t > std::time::Instant::now())
        {
            return;
        }
        f.busy = true;
        let version = f.generation;
        cx.spawn(async move |this, cx| {
            let items = cx
                .background_executor()
                .spawn(async { integrations::dock_metadata() })
                .await;
            let _ = this.update(cx, |s, cx| {
                if s.tools.feed.generation != version {
                    return;
                }
                if let Ok(rows) = items {
                    s.tools.feed.update(
                        &rows,
                        &s.tools.center,
                        s.tools.fullscreen || matches!(s.focus, crate::model::Focus::Running(_)),
                        std::time::Instant::now(),
                    );
                } else {
                    s.tools.feed.reset(false);
                    s.tools.status = s.tr("Read notifications to enable the ticker").into();
                }
                cx.notify()
            });
        })
        .detach();
    }
    pub fn sync_notices(
        &mut self,
        dismiss: Option<crate::center::NoticeKey>,
        cx: &mut Context<Self>,
    ) {
        self.read_center(dismiss, true, cx)
    }
    pub fn read_center(
        &mut self,
        dismiss: Option<crate::center::NoticeKey>,
        manual: bool,
        cx: &mut Context<Self>,
    ) {
        use crate::center::Issue;
        use windows::UI::Notifications::Management::{
            UserNotificationListener as Listener, UserNotificationListenerAccessStatus as Access,
        };
        self.tools.center.epoch = self.tools.center.epoch.wrapping_add(1);
        self.tools.center.refreshing = false;
        self.tools.center.issue = Issue::listener(false, Issue::disabled());
        if let Some(issue) = self.tools.center.issue {
            self.tools.feed.reset(false);
            self.tools.center.live = false;
            self.tools.status = self.tr(issue.copy().0).into();
            cx.notify();
            return;
        }
        let Ok(listener) = Listener::Current() else {
            self.tools.feed.reset(false);
            self.tools.center.live = false;
            self.tools.center.issue = Issue::listener(true, false);
            self.tools.status = self.tr(Issue::Denied.copy().0).into();
            cx.notify();
            return;
        };
        let access = if listener.GetAccessStatus().ok() == Some(Access::Allowed) {
            None
        } else if manual {
            listener.RequestAccessAsync().ok()
        } else {
            self.tools.feed.reset(false);
            self.tools.center.live = false;
            self.tools.center.issue = Issue::listener(true, false);
            self.tools.status = self.tr(Issue::Denied.copy().0).into();
            cx.notify();
            return;
        };
        self.tools.center.refreshing = true;
        if manual {
            self.tools.status = self.tr("Loading").into();
        }
        let epoch = self.tools.center.epoch;

        cx.spawn(async move |this, cx| {
            let list = cx
                .background_executor()
                .spawn(async move {
                    if let Some(op) = access {
                        let _ = op.join();
                    }
                    integrations::notices(dismiss)
                })
                .await;
            let _ = this.update(cx, |s, cx| {
                if s.tab == 1 && s.expanded && s.tools.center.epoch == epoch && !s.tools.test_chats
                {
                    s.tools.center.refreshing = false;
                    s.tools.center.next =
                        Some(std::time::Instant::now() + std::time::Duration::from_secs(8));
                    if list.is_err() {
                        s.tools.feed.reset(false);
                        s.tools.center.live = false
                    }
                    s.tools.center.issue = list.as_ref().err().cloned().map(Issue::from);
                    s.tools.status = if let Some(issue) = s.tools.center.issue {
                        s.tr(issue.copy().0).into()
                    } else {
                        format!(
                            "{} · {}",
                            s.tr("Notifications"),
                            list.as_ref().map(Vec::len).unwrap_or_default()
                        )
                    };
                    if let Ok(items) = list {
                        if s.tools
                            .center
                            .source
                            .as_ref()
                            .is_some_and(|id| !items.iter().any(|n| n.source() == *id))
                        {
                            s.tools.center.source = None
                        }
                        s.tools.center.absorb(&items);
                        s.tools.feed.update(
                            &items,
                            &s.tools.center,
                            s.tools.fullscreen
                                || matches!(s.focus, crate::model::Focus::Running(_)),
                            std::time::Instant::now(),
                        );
                        s.tools.notices = items
                    }
                    cx.notify()
                }
            });
        })
        .detach();
    }
    pub fn visible_icon(&self, item: &crate::surfaces::Item) -> bool {
        !self.auto_tray || item.snapshot.is_none() || item.confirmed
    }
    pub fn on_dock(&self, item: &crate::surfaces::Item) -> bool {
        self.visible_icon(item)
            && if item.native {
                !item.overflow
            } else {
                !self.prefs.hidden_from_dock.contains(&item.label())
            }
    }
    pub fn live_count(&self) -> usize {
        self.tools
            .trays
            .iter()
            .filter(|v| self.visible_icon(v))
            .count()
    }
    pub fn inspect_hidden(&mut self, cx: &mut Context<Self>) {
        if self.tools.inspecting
            || self.tools.opening_menu
            || !self.external_tray()
            || !self.auto_tray
        {
            return;
        }
        self.tools.inspecting = true;
        self.tools.audit_visible = true;
        self.tools.checked_only = false;
        self.query.clear();
        let generation = self.tools.catalog.generation;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let report = cx
                .background_executor()
                .spawn(async { crate::overflow::inspect().ok() })
                .await;
            let _ = this.update(cx, |bar, cx| {
                bar.tools.inspecting = false;
                if generation == bar.tools.catalog.generation {
                    if let Some(old) = bar.tools.inspection.take() {
                        for picture in old.entries.into_iter().filter_map(|row| row.picture) {
                            cx.drop_image(picture, None)
                        }
                    }
                    bar.tools.inspection = report;
                    bar.tools.inspected_at = bar.state.time.clone();
                    bar.tools.catalog.next_scan = None;
                    bar.read_tray(None, cx);
                }
                cx.notify()
            });
        })
        .detach()
    }
    pub fn filtered_tray(&self) -> Vec<&crate::surfaces::Item> {
        let q = crate::model::normalize(&self.query);
        self.tools
            .trays
            .iter()
            .filter(|item| {
                let source = match self.tools.tray_filter {
                    1 => item.native,
                    6 => self.on_dock(item),
                    7 => true,
                    2 => !item.native && (item.snapshot.is_none() || item.confirmed),
                    4 => item.overflow && self.visible_icon(item),
                    5 => item.snapshot.is_some() && !item.confirmed,
                    3 => self.prefs.favorites.contains(&item.label()),
                    _ => self.visible_icon(item),
                };
                source && (q.is_empty() || crate::model::normalize(&item.name).contains(&q))
            })
            .collect()
    }
    pub fn reconcile_tray(&mut self, cx: &mut Context<Self>) {
        let direct = self.host.as_ref().map(|h| h.items()).unwrap_or_default();
        let items = self.tools.catalog.merge(direct, &self.prefs.favorites);
        #[cfg(feature = "visual-tests")]
        let items = if matches!(self.tab, 5 | 9 | 12)
            && std::env::args().any(|a| a == "--visual-test")
            && std::env::args().any(|a| a == "--visual-tray")
        {
            let mut items = crate::tray_catalog::preview();
            items.sort_by_key(|v| {
                self.prefs
                    .favorites
                    .iter()
                    .position(|p| *p == v.label())
                    .unwrap_or(usize::MAX)
            });
            items
        } else {
            items
        };
        for pic in self.tools.trays.iter().filter_map(|i| i.picture.as_ref()) {
            if !items
                .iter()
                .filter_map(|i| i.picture.as_ref())
                .any(|new| Arc::ptr_eq(pic, new))
            {
                cx.drop_image(pic.clone(), None);
            }
        }
        self.tools.trays = items;
        self.tools.tray_page = self
            .tools
            .tray_page
            .min(self.filtered_tray().len().saturating_sub(1) / 12);
    }
    pub fn read_tray(
        &mut self,
        action: Option<(crate::surfaces::Identity, bool, bool)>,
        cx: &mut Context<Self>,
    ) {
        if let Some((key, context, native)) = action {
            if !self
                .tools
                .trays
                .iter()
                .any(|i| i.key == key && i.native == native)
            {
                return;
            }
            if native {
                if !self
                    .host
                    .as_ref()
                    .is_some_and(|host| host.click(&key, context))
                {
                    self.note(self.tr("Tray action unavailable").into())
                }
                cx.notify();
            }
            if !native && self.auto_tray && self.external_tray() {
                cx.spawn(async move |this, cx| {
                    let result = cx
                        .background_executor()
                        .spawn(async move { crate::surfaces::tray(Some((key, context))) })
                        .await;
                    if result.is_err() {
                        let _ = this.update(cx, |s, cx| {
                            s.note(s.tr("Tray action unavailable").into());
                            cx.notify()
                        });
                    }
                })
                .detach();
            }
            return;
        }
        self.reconcile_tray(cx);
        cx.notify();
        {
            if self.tools.inspecting
                || (!self.auto_tray && !self.local_icons)
                || self.tools.catalog.scanning
            {
                return;
            }
            let live = self.auto_tray && self.external_tray();
            if !live && !self.local_icons {
                return;
            }
            let generation = self.tools.catalog.generation;
            let refresh = self
                .tools
                .catalog
                .next_scan
                .is_none_or(|t| std::time::Instant::now() >= t);
            if !live && !refresh {
                return;
            }
            let probes = self.tools.catalog.probes.clone();
            self.tools.catalog.scanning = true;
            if refresh {
                self.tools.catalog.next_scan =
                    Some(std::time::Instant::now() + std::time::Duration::from_secs(12))
            }
            cx.spawn(async move |this, cx| {
                let (result, saved) = cx
                    .background_executor()
                    .spawn(async move {
                        (
                            if live {
                                crate::surfaces::tray(None).ok()
                            } else {
                                Some(Vec::new())
                            },
                            (refresh || (live && probes.iter().any(|id| !id.present())))
                                .then(|| crate::overflow::scan(live)),
                        )
                    })
                    .await;
                let _ = this.update(cx, |bar, cx| {
                    if bar.tools.catalog.finish(generation, result) {
                        if let Some((saved, probes)) = saved {
                            bar.tools.catalog.probes = probes;
                            bar.tools.catalog.snapshots = saved;
                        }
                        bar.reconcile_tray(cx);
                        cx.notify()
                    }
                });
            })
            .detach();
        }
    }

    pub fn refresh_services(&mut self, cx: &mut Context<Self>) {
        if self.tools.loading || !self.prefs.services {
            return;
        }
        let Some(dir) =
            crate::boards::folder().and_then(|p| p.parent().map(|p| p.join("services")))
        else {
            return;
        };
        self.tools.loading = true;
        cx.spawn(async move |this, cx| {
            let (items, failures) = cx
                .background_executor()
                .spawn(async move { crate::services::refresh(&dir) })
                .await;
            let _ = this.update(cx, |s, cx| {
                if s.prefs.services {
                    s.tools.feeds = items;
                    s.tools.failures = failures;
                }
                s.tools.loading = false;
                cx.notify()
            });
        })
        .detach();
    }
    pub fn drop_paths(&mut self, paths: &ExternalPaths, cx: &mut Context<Self>) {
        if self.expanded && self.tab == 19 {
            for p in paths.paths().iter().take(32) {
                self.tools.drop_link.offer(p)
            }
            cx.notify();
            return;
        }
        if !self.expanded && self.tools.island.wide && self.tools.island.pane == 6 {
            if let [path] = paths.paths()
                && path
                    .extension()
                    .is_some_and(|s| s.eq_ignore_ascii_case("ics"))
            {
                self.set_calendar(Some(path.clone()), cx);
            } else {
                self.note(self.tr("Drop one .ics file").to_string());
                cx.notify()
            }
            return;
        }
        if self.tab == 10
            && self.tools.form.is_some()
            && let [path] = paths.paths()
        {
            self.preview_wallpaper(path.clone(), cx);
            return;
        }
        if self.tools.form.is_some()
            || self.tools.design_choice.is_some()
            || self.tools.library.open
        {
            return;
        }
        if self.tab == 7
            && self.tools.show_usage
            && let [file] = paths.paths()
            && !file.is_dir()
        {
            self.tools.clear_usage();
            self.tools.reading_usage = true;
            let epoch = self.tools.usage_epoch;
            let path = file.clone();
            cx.notify();
            cx.spawn(async move |this, cx| {
                let report = cx
                    .background_executor()
                    .spawn(async move { crate::usage::load(&path) })
                    .await;
                let _ = this.update(cx, |bar, cx| {
                    if !bar.expanded
                        || bar.tab != 7
                        || !bar.tools.show_usage
                        || bar.tools.usage_epoch != epoch
                    {
                        return;
                    }
                    bar.tools.reading_usage = false;
                    bar.tools.usage = report;
                    if report.is_none() {
                        bar.note(bar.tr("Invalid usage report").into());
                    }
                    cx.notify()
                });
            })
            .detach();
            return;
        }
        if self.tab == 4
            && let Some(file) = paths.paths().iter().find(|p| {
                p.extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|s| s.eq_ignore_ascii_case("rustbar-board"))
            })
        {
            let path = file.clone();
            self.workspace.import_epoch = self.workspace.import_epoch.wrapping_add(1);
            let epoch = self.workspace.import_epoch;
            self.workspace.import = None;
            cx.spawn(async move |this, cx| {
                let result = cx
                    .background_executor()
                    .spawn(async move { crate::board_file::load(&path) })
                    .await;
                let _ = this.update(cx, |bar, cx| {
                    if bar.workspace.import_epoch != epoch || bar.tab != 4 || !bar.expanded {
                        return;
                    }
                    if let Some(board) = result {
                        bar.workspace.import = Some(board);
                        bar.workspace.picker = None;
                        bar.workspace.edit = None;
                        bar.workspace.confirm = false;
                        bar.query.clear();
                    } else {
                        bar.note(bar.tr("Invalid board file").into())
                    }
                    cx.notify()
                });
            })
            .detach();
            return;
        }
        if self.tab == 14 {
            if let Some(path) = paths.paths().first() {
                if path.extension().is_some_and(|e| e == "wasm") {
                    match crate::store::local(path) {
                        Ok(r) => {
                            self.workspace.store.review = Some(r);
                            self.workspace.gallery_status = None;
                        }
                        Err(e) => self.workspace.gallery_status = Some(e),
                    }
                    cx.notify();
                    return;
                }
                let result = crate::plugins::import(path);
                self.plugin_result(result);
                self.workspace.gallery_filter = 1;
                self.query.clear();
                cx.notify()
            }
            return;
        }
        if self.tab == 7
            && let Some(path) = paths.paths().iter().find(|p| p.is_dir())
        {
            self.tools.clear_usage();
            self.tools.project = path.clone();
            self.prefs.project = Some(path.clone());
            self.inspect(cx)
        } else if self.tab == 10
            && let Some(path) = paths.paths().first()
        {
            if path.metadata().is_ok_and(|m| m.len() <= 12 * 1024 * 1024)
                && let Some(pic) = std::fs::read(path).ok().and_then(|data| picture(&data))
            {
                self.prefs.pack = None;
                self.prefs.wallpaper = Some(path.clone());
                self.tools.hero = Some(pic)
            } else {
                self.note(self.tr("Choose a PNG or JPEG").into())
            }
        } else {
            for p in paths.paths().iter().take(40) {
                self.prefs.shelf.retain(|v| v != p);
                self.prefs.shelf.insert(0, p.clone());
            }
            self.prefs.shelf.truncate(40);
            self.open_tab(6)
        }
        self.save();
        cx.notify()
    }
}
#[test]
fn bundled_image_decodes() {
    assert!(wallpaper(None).is_some());
    assert!(picture(&[0, 1, 2]).is_none())
}

impl Bar {
    pub fn watch_chats(&mut self, cx: &mut Context<Self>) {
        use std::time::{Duration, Instant};
        if self.tools.watch_until.take().is_some() {
            cx.notify();
            return;
        }
        if self.tools.scanning || self.tools.sending || self.tools.stored_chats.is_none() {
            return;
        }
        let deadline = Instant::now() + Duration::from_secs(60);
        if self.tools.clips.reading {
            return;
        }
        self.tools.clips.confirmation = None;
        self.tools.clips.reading = true;
        self.tools.clip_epoch += 1;
        cx.notify();
        let epoch = self.tools.clip_epoch;
        self.tools.watch_until = Some(deadline);
        cx.notify();
        cx.spawn(async move |this, cx| {
            let active = |s: &Self| {
                s.tools.watch_until == Some(deadline)
                    && s.tools.clip_epoch == epoch
                    && s.expanded
                    && s.tab == 1
                    && s.tools.test_chats
                    && s.tools.reply.is_none()
            };
            loop {
                cx.background_executor().timer(Duration::from_secs(2)).await;
                if !this.update(cx, |s, _| active(s)).unwrap_or(false) {
                    break;
                }
                let current = cx
                    .background_executor()
                    .spawn(async { integrations::messenger_ids() })
                    .await;
                let ongoing = this.update(cx, |s, cx| {
                    if !active(s) {
                        return false;
                    }
                    let fresh = s
                        .tools
                        .stored_chats
                        .as_ref()
                        .zip(current.as_ref())
                        .is_some_and(|(old, new)| integrations::has_new_card(old, new));
                    s.tools.stored_chats = current;
                    if fresh || Instant::now() >= deadline || s.tools.stored_chats.is_none() {
                        s.tools.watch_until = None;
                        if s.tools.stored_chats.is_some() {
                            s.read_replies(true, cx)
                        }
                        cx.notify();
                        return false;
                    }
                    cx.notify();
                    true
                });
                if !ongoing.unwrap_or(false) {
                    break;
                }
            }
        })
        .detach()
    }
    pub fn reply_from_notice(&mut self, notice: Notice, cx: &mut Context<Self>) {
        if self.tools.sending || self.tools.scanning {
            return;
        }
        self.tools.scanning = true;
        self.tools.status = self.tr("Looking for reply fields").into();
        self.tools.center.leave();
        if self.tools.clips.reading {
            return;
        }
        self.tools.clips.confirmation = None;
        self.tools.clips.reading = true;
        self.tools.clip_epoch += 1;
        cx.notify();
        let epoch = self.tools.clip_epoch;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let matched = cx
                .background_executor()
                .spawn(async move { crate::surfaces::prepare_notice(&notice) })
                .await;
            let _ = this.update(cx, |bar, cx| {
                bar.tools.scanning = false;
                if epoch != bar.tools.clip_epoch || bar.tab != 1 || !bar.expanded {
                    return;
                }
                if let Ok((candidate, target)) = matched {
                    bar.tools.targets = vec![candidate];
                    bar.tools.reply = Some(Reply {
                        target,
                        draft: String::new(),
                    });
                    bar.tools.status = bar.tr("Ready to reply").into();
                    cx.notify()
                } else {
                    let issue = matched.err().unwrap();
                    bar.tools.center.issue = Some(issue);
                    bar.tools.status = bar.tr(issue.copy().0).into();
                    cx.notify()
                }
            });
        })
        .detach()
    }
    pub fn prepare_reply(&mut self, dest: crate::surfaces::Target, cx: &mut Context<Self>) {
        if self.tools.sending || self.tools.scanning {
            return;
        }
        self.tools.watch_until = None;
        self.tools.scanning = true;
        self.tools.status = self.tr("Looking for reply fields").into();
        if self.tools.clips.reading {
            return;
        }
        self.tools.clips.confirmation = None;
        self.tools.clips.reading = true;
        self.tools.clip_epoch += 1;
        cx.notify();
        let epoch = self.tools.clip_epoch;
        let is_test = self.tools.test_chats;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { crate::surfaces::prepare(&dest) })
                .await;
            let _ = this.update(cx, |s, cx| {
                s.tools.scanning = false;
                if epoch != s.tools.clip_epoch {
                    return;
                }
                if let Ok(target) = result {
                    s.tools.reply = Some(Reply {
                        target,
                        draft: if is_test {
                            "RustBar reply test".to_owned()
                        } else {
                            String::new()
                        },
                    });
                    s.tools.status = s.tr("Ready to reply").into()
                } else {
                    s.tools.status = s.tr(crate::center::Issue::Unsupported.copy().0).into()
                }
                cx.notify()
            });
        })
        .detach()
    }
    pub fn read_replies(&mut self, tests_only: bool, cx: &mut Context<Self>) {
        if self.tools.scanning || self.tools.sending {
            return;
        }
        self.tools.scanning = true;
        if self.tools.clips.reading {
            return;
        }
        self.tools.clips.confirmation = None;
        self.tools.clips.reading = true;
        self.tools.clip_epoch += 1;
        cx.notify();
        let epoch = self.tools.clip_epoch;
        self.tools.status = self.tr("Looking for reply fields").into();
        self.tools.targets.clear();
        self.tools.watch_until = None;
        self.tools.center.leave();
        self.tools.test_chats = tests_only;
        self.tools.checks = Default::default();
        self.tools.checked_at.clear();
        self.tools.stored_chats = None;
        if tests_only {
            self.tools.notices.clear()
        }
        self.tools.message_app = None;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let (targets, stored) = cx
                .background_executor()
                .spawn(async move {
                    let targets = crate::surfaces::replies(tests_only.then_some("RustBar test"));
                    let stored = if tests_only {
                        crate::integrations::messenger_ids()
                    } else {
                        None
                    };
                    (targets, stored)
                })
                .await;
            let _ = this.update(cx, |s, cx| {
                s.tools.scanning = false;
                if s.tab != 1 || !s.expanded || s.tools.clip_epoch != epoch {
                    return;
                }
                s.tools.stored_chats = stored;
                let Ok(targets) = targets else {
                    s.tools.status = s.tr("Notification Center unavailable").into();
                    cx.notify();
                    return;
                };
                let targets = if tests_only {
                    let (reports, candidates) = crate::surfaces::inspect_chats(&targets);
                    s.tools.checks = reports;
                    s.tools.checked_at = s.state.time.clone();
                    candidates
                } else {
                    targets
                };
                s.tools.status = if tests_only && targets.is_empty() {
                    s.tr("No unique self-chat test notification").into()
                } else if tests_only {
                    s.tr("Check the recipient before sending the test reply")
                        .into()
                } else if targets.is_empty() {
                    let issue = if crate::center::Issue::disabled() {
                        crate::center::Issue::Disabled
                    } else {
                        crate::center::Issue::Missing
                    };
                    s.tools.center.issue = Some(issue);
                    s.tr(issue.copy().0).into()
                } else {
                    s.tr("Select a notification to check reply support").into()
                };
                s.tools.targets = targets;
                cx.notify()
            });
        })
        .detach()
    }
    pub fn reply_key(&mut self, key: &gpui::Keystroke, cx: &mut Context<Self>) {
        if self.tools.sending {
            return;
        }
        if key.key == "escape" {
            self.tools.reply = None;
            cx.notify();
            return;
        }
        let Some(reply) = self.tools.reply.as_mut() else {
            return;
        };
        if key.key == "backspace" {
            reply.draft.pop();
        } else if key.modifiers.control && key.key == "v" {
            if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                reply.draft.extend(
                    text.chars()
                        .filter(|c| !c.is_control())
                        .take(1000 - reply.draft.chars().count()),
                );
            }
        } else if !key.modifiers.control
            && !key.modifiers.platform
            && reply.draft.chars().count() < 1000
        {
            let value = if key.key == "space" {
                " "
            } else {
                key.key_char.as_deref().unwrap_or(&key.key)
            };
            if value.chars().count() == 1 && !value.contains(char::is_control) {
                reply.draft.push_str(value)
            }
        }
        cx.notify()
    }
    pub fn submit_reply(&mut self, cx: &mut Context<Self>) {
        let Some(reply) = self.tools.reply.as_ref() else {
            return;
        };
        if self.tools.sending || reply.draft.trim().is_empty() {
            return;
        }
        self.tools.sending = true;
        let target = reply.target.clone();
        let body = reply.draft.clone();
        if self.tools.clips.reading {
            return;
        }
        self.tools.clips.confirmation = None;
        self.tools.clips.reading = true;
        self.tools.clip_epoch += 1;
        cx.notify();
        let epoch = self.tools.clip_epoch;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let ok = cx
                .background_executor()
                .spawn(async move { crate::surfaces::send(&target, &body).is_ok() })
                .await;
            let _ = this.update(cx, |s, cx| {
                s.tools.sending = false;
                if epoch == s.tools.clip_epoch {
                    if ok {
                        s.tools.reply = None;
                        s.tools.test_chats = false;
                        s.tools.targets.clear()
                    }
                    s.tools.status = s
                        .tr(if ok {
                            "Send invoked"
                        } else {
                            "Target changed or unavailable"
                        })
                        .into();
                }
                cx.notify()
            });
        })
        .detach()
    }
}
pub fn landscape(path: Option<&Path>, scene: usize) -> Option<Arc<RenderImage>> {
    if path.is_none() && scene == 5 {
        picture(include_bytes!("../assets/orbit.png"))
    } else if path.is_none() && scene == 4 {
        picture(include_bytes!("../assets/beacon.png"))
    } else if path.is_none() && scene == 3 {
        picture(include_bytes!("../assets/metro.png"))
    } else if path.is_none() && scene == 2 {
        picture(include_bytes!("../assets/coast.png"))
    } else if path.is_none() && scene == 1 {
        picture(include_bytes!("../assets/aurora.png"))
    } else {
        wallpaper(path)
    }
}

// Keep the normal process priority class. Only register the UI thread after
// a high-refresh burst and release the registration with the motion guard.
pub struct MotionPriority {
    priority: bool,
    hint: bool,
    streak: u8,
    playback: Option<windows::Win32::Foundation::HANDLE>,
}
fn motion_hint(enable: bool) -> bool {
    use windows_sys::Win32::System::Threading::*;
    unsafe {
        let thread = GetCurrentThread();
        let mut state = THREAD_POWER_THROTTLING_STATE {
            Version: THREAD_POWER_THROTTLING_CURRENT_VERSION,
            ControlMask: 0,
            StateMask: 0,
        };
        let len = std::mem::size_of_val(&state) as u32;
        if GetThreadInformation(
            thread,
            ThreadPowerThrottling,
            std::ptr::from_mut(&mut state).cast(),
            len,
        ) == 0
        {
            return false;
        }
        // Respect explicit power policy. Only release a hint that this guard installed.
        let mask = THREAD_POWER_THROTTLING_EXECUTION_SPEED;
        if state.StateMask != 0 || state.ControlMask != if enable { 0 } else { mask } {
            return false;
        }
        state.ControlMask = if enable { mask } else { 0 };
        SetThreadInformation(
            thread,
            ThreadPowerThrottling,
            std::ptr::from_ref(&state).cast(),
            len,
        ) != 0
    }
}
impl MotionPriority {
    pub fn acquire() -> Self {
        use windows_sys::Win32::System::Threading::*;
        unsafe {
            let thread = GetCurrentThread();
            Self {
                priority: GetThreadPriority(thread) == THREAD_PRIORITY_NORMAL
                    && SetThreadPriority(thread, THREAD_PRIORITY_HIGHEST) != 0,
                hint: motion_hint(true),
                streak: 0,
                playback: None,
            }
        }
    }
}
impl MotionPriority {
    pub fn observe(&mut self, fast: bool) {
        let previous = self.streak;
        self.streak = if fast {
            (previous + 1).min(12)
        } else {
            previous.saturating_sub(2)
        };
        if self.streak == 12 && previous < 12 && self.playback.is_none() && self.priority {
            let mut index = 0;
            self.playback = unsafe {
                windows::Win32::System::Threading::AvSetMmThreadCharacteristicsW(
                    windows::core::w!("Playback"),
                    &mut index,
                )
                .ok()
            };
        } else if self.streak == 0 {
            self.release()
        }
    }
    fn release(&mut self) {
        if let Some(h) = self.playback.take() {
            unsafe {
                let _ = windows::Win32::System::Threading::AvRevertMmThreadCharacteristics(h);
            }
        }
    }
}
impl Drop for MotionPriority {
    fn drop(&mut self) {
        use windows_sys::Win32::System::Threading::*;
        unsafe {
            let thread = GetCurrentThread();
            self.release();
            if self.hint {
                motion_hint(false);
            }
            if self.priority && GetThreadPriority(thread) == THREAD_PRIORITY_HIGHEST {
                SetThreadPriority(thread, THREAD_PRIORITY_NORMAL);
            }
        }
    }
}

#[test]
fn worktree_records_keep_paths_and_states_separate() {
    let list=worktrees(b"worktree D:/My project\0HEAD 123456789ab\0branch refs/heads/feature/glass\0locked release\0\0worktree D:/Archive\0HEAD abcdef01234\0detached\0prunable missing\0\0worktree D:/bare\0bare\0\0worktree \xff\0\0");
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].path, Path::new("D:/My project"));
    assert_eq!(list[0].reference, "feature/glass");
    assert!(list[0].locked && !list[0].prunable);
    assert_eq!(list[1].reference, "abcdef01");
    assert!(list[1].prunable && !list[1].locked);
}
#[test]
#[ignore = "Create a disposable Git worktree and open a local PowerShell terminal"]
fn worktree_terminal() {
    let dir = std::env::temp_dir().join(format!(
        "RustBar git {}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&dir).unwrap();
    let root = dir.join("project");
    let other = dir.join("review branch");
    std::fs::create_dir(&root).unwrap();
    git(&root, &["init", "--quiet"]).unwrap();
    git(
        &root,
        &[
            "-c",
            "user.name=RustBar",
            "-c",
            "user.email=test@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=NUL",
            "commit",
            "--allow-empty",
            "-m",
            "Fixture",
        ],
    )
    .unwrap();
    git(
        &root,
        &[
            "-c",
            "core.hooksPath=NUL",
            "worktree",
            "add",
            "-b",
            "review",
            other.to_str().unwrap(),
        ],
    )
    .unwrap();
    let marker = other.join("worktree.txt");
    std::fs::write(&marker, b"untouched").unwrap();
    let list = worktrees(&git_output(&root, &["worktree", "list", "--porcelain", "-z"]).unwrap());
    assert_eq!(list.len(), 2);
    let tree = list.iter().find(|tree| tree.reference == "review").unwrap();
    assert_eq!(
        tree.path.canonicalize().unwrap(),
        other.canonicalize().unwrap()
    );
    let mut shell = Console::start("powershell.exe", &tree.path).unwrap();
    shell.input(b"if ((Get-Content worktree.txt) -eq 'untouched') {Write-Host (173*59)}\r");
    for _ in 0..100 {
        if shell.frame().contains("10207") {
            assert_eq!(std::fs::read(marker).unwrap(), b"untouched");
            shell.input(b"exit\r");
            for _ in 0..50 {
                if !shell.running() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            assert!(!shell.running(), "PowerShell did not exit");
            drop(shell);
            std::fs::remove_dir_all(&dir).unwrap();
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    panic!("Unexpected terminal working directory")
}

impl Tools {
    pub fn clear_usage(&mut self) {
        self.usage = None;
        self.reading_usage = false;
        self.usage_epoch = self.usage_epoch.wrapping_add(1);
    }
}
