use super::*;
use crate::boards::{self, Action, Edit};

#[derive(Clone)]
pub(super) struct Drag {
    pub board: usize,
    pub index: usize,
    pub title: String,
}
impl Render for Drag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        row()
            .rounded(px(12.))
            .bg(rgb(ACTIVE))
            .p(px(13.))
            .gap(px(10.))
            .child(glyph("\u{e700}"))
            .child(bold(self.title.clone(), 14., TEXT))
    }
}
#[derive(Clone)]
pub(super) struct PinDrag(pub usize);
impl Render for PinDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        row()
            .rounded(px(10.))
            .bg(rgb(ACTIVE))
            .p(px(12.))
            .child(glyph("\u{e718}"))
    }
}
fn bars(values: &[u8], accent: u32) -> Div {
    let mut chart = row().h(px(45.)).items_end().gap(px(3.));
    for v in values {
        chart = chart.child(
            div()
                .flex_1()
                .rounded_full()
                .bg(gradient(accent, LINE))
                .h(px(3. + *v as f32 * 0.42)),
        );
    }
    chart
}
impl Bar {
    pub(super) fn change_board(&mut self, edit: impl FnOnce(&mut boards::Board)) {
        self.tools.utilities.leave();
        self.tools.pulse.reset();
        let i = self.workspace.index;
        let board = &mut self.prefs.boards[i];
        self.workspace.undo = Some((i, board.clone()));
        edit(board);
        self.save()
    }
    fn board_page(&mut self, step: usize) {
        self.tools.utilities.leave();
        self.tools.pulse.reset();
        self.workspace.index = (self.workspace.index + step) % self.prefs.boards.len();
        self.workspace.edit = None;
        self.workspace.confirm = false;
        self.workspace.picker = None;
        self.query.clear()
    }
    pub(crate) fn board_key(&mut self, key: &Keystroke) {
        if self.workspace.import.is_some() {
            if key.key == "escape" {
                self.workspace.import = None;
            }
            return;
        }
        if self.tools.world.picker {
            self.tools.world.keyboard(key);
            return;
        }
        if self.tools.planner.draft.is_some() {
            self.planner_key(key);
            return;
        }
        if let Some(edit) = self.workspace.edit {
            match key.key.as_str() {
                "enter" | "escape" => {
                    if key.key == "enter" && !self.query.trim().is_empty() {
                        let text = self.query.trim().to_owned();
                        match edit {
                            Edit::Title => self.prefs.boards[self.workspace.index].name = text,
                            Edit::Task => self.prefs.tasks.insert(0, text),
                        }
                        self.save();
                    }
                    self.query.clear();
                    self.workspace.edit = None;
                }
                "backspace" => {
                    self.query.pop();
                }
                _ => {
                    let text = key.key_char.as_deref().unwrap_or(&key.key);
                    let limit = if matches!(edit, Edit::Task) { 120 } else { 24 };
                    if text.chars().count() == 1 && self.query.chars().count() < limit {
                        self.query.push_str(text)
                    }
                }
            }
        } else {
            match key.key.as_str() {
                "left" => self.board_page(self.prefs.boards.len() - 1),
                "right" => self.board_page(1),
                "escape" if self.workspace.picker.is_some() => self.workspace.picker = None,
                "escape" => self.toggle(),
                _ => {}
            }
        }
    }
    fn tile_name(&self, key: &str) -> String {
        if let Some(plugin) = self.workspace.catalog.get(key) {
            return self.plugin_title(key, plugin);
        }
        boards::BUILTINS
            .iter()
            .find(|k| **k == key)
            .map(|name| self.tr(name).to_owned())
            .unwrap_or_else(|| self.tr("Choose widget").into())
    }
    pub(super) fn tile_content(&self, key: &str, i: usize, cx: &mut Context<Self>) -> Div {
        let (a, b, tint) = self.colors();
        let body = col().flex_1().min_h_0().justify_between();
        match key {
            "Exchange rates" => self.market_card(i, false, cx),
            "Crypto watchlist" => self.market_card(i, true, cx),
            "Market hours" => self.sessions(),
            "Water" => self.reminder_card(i, 0, cx),
            "Breaks" => self.reminder_card(i, 1, cx),
            "Quiet hours" => self.quiet_card(i, cx),
            "Unit converter" => self.converter(body, i, cx),
            "Word counter" => self.counter_card(body, i, cx),
            "Keep Awake" => self.awake_card(i, cx),
            "World clocks" => self.clocks(body, i, cx),
            "Shared hours" => self.overlap(body, i, cx),
            "Year progress" => self.year_card(),
            "Habits" => self.habits(body, i, cx),
            "Daily three" => self.three_tasks(body, i, cx),
            "Workday" => self.workday(i, cx),
            "Bills & renewals" => self.bills(body, i, cx),
            "CPU cores" => self.core_card(body, i, cx),
            "Top memory" => self.memory_card(body),
            "Latency" => self.latency_card(body, i, cx),
            "Public IP" => self.ip_card(i, cx),
            "Time" => body
                .relative()
                .overflow_hidden()
                .rounded(px(12.))
                .bg(gradient(tint, BG))
                .child(crate::art::horizon(self.prefs.theme))
                .child(
                    bold(self.state.time.clone(), 37., TEXT)
                        .relative()
                        .ml(px(14.))
                        .mt(px(6.)),
                )
                .child(
                    bold(self.state.date.clone(), 12., TEXT)
                        .relative()
                        .ml(px(15.))
                        .mb(px(9.)),
                ),
            "System" => body
                .child(
                    row()
                        .justify_between()
                        .child(bold(format!("{}%", self.state.usage.unwrap_or(0)), 29., b))
                        .child(label("CPU   /   40 s", 12., DIM)),
                )
                .child(crate::art::trace(self.history, self.sample_count, b)),
            "Memory" => body
                .child(bold(format!("{}%", self.state.ram), 35., a))
                .child(meter(self.state.ram, a))
                .child(label(
                    format!("{}%  {}", 100 - self.state.ram, self.tr("Available")),
                    12.,
                    DIM,
                )),
            "Focus" => {
                let progress = 1.
                    - self
                        .focus
                        .remaining(Instant::now(), self.minutes)
                        .as_secs_f32()
                        / (self.minutes * 60) as f32;
                body.justify_center().child(
                    row()
                        .justify_between()
                        .child(
                            col()
                                .gap(px(5.))
                                .child(bold(self.timer(), 35., TEXT))
                                .child(label(
                                    format!(
                                        "{} min   ·   {}%",
                                        self.minutes,
                                        (progress * 100.) as u32
                                    ),
                                    13.,
                                    a,
                                )),
                        )
                        .child(
                            row()
                                .relative()
                                .size(px(92.))
                                .justify_center()
                                .child(crate::art::dial(progress, a))
                                .child(
                                    button(("focus-action", i))
                                        .size(px(46.))
                                        .rounded_full()
                                        .bg(rgb(tint))
                                        .child(glyph(if matches!(self.focus, Focus::Running(_)) {
                                            "\u{e769}"
                                        } else {
                                            "\u{e768}"
                                        }))
                                        .on_click(cx.listener(|s, _, _, cx| {
                                            s.focus.toggle(Instant::now(), s.minutes);
                                            cx.notify()
                                        })),
                                ),
                        ),
                )
            }
            "Windows" => body
                .child(bold(self.state.tasks.len().to_string(), 32., a))
                .child(
                    row()
                        .gap(px(8.))
                        .children(self.state.tasks.iter().take(7).map(icon)),
                )
                .child(
                    button(("switcher", i))
                        .h(px(25.))
                        .child(label(self.tr("Overview"), 12., b))
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.tab = 0;
                            cx.notify()
                        })),
                ),
            "Layout" => body
                .child(bold(
                    format!("{}  {}", self.prefs.layout.len(), self.tr("Windows")),
                    21.,
                    TEXT,
                ))
                .child(
                    row()
                        .gap(px(10.))
                        .child(
                            row()
                                .gap(px(3.))
                                .w(px(49.))
                                .h(px(28.))
                                .border_1()
                                .border_color(rgb(a))
                                .p(px(3.))
                                .rounded(px(5.))
                                .child(div().h_full().flex_1().rounded(px(2.)).bg(rgb(a)))
                                .child(
                                    col()
                                        .flex_1()
                                        .h_full()
                                        .gap(px(2.))
                                        .child(div().flex_1().bg(rgb(b)))
                                        .child(div().flex_1().bg(rgb(tint))),
                                ),
                        )
                        .child(
                            label(self.tr("Save visible window positions"), 12., DIM).truncate(),
                        ),
                )
                .child(
                    row()
                        .gap(px(8.))
                        .child(
                            button(("capture", i))
                                .h(px(33.))
                                .flex_1()
                                .bg(rgb(tint))
                                .child(bold(self.tr("Save"), 13., a))
                                .on_click(cx.listener(|s, _, _, cx| {
                                    s.prefs.layout =
                                        crate::desktop::capture(&s.state.tasks, &s.screens);
                                    s.save();
                                    cx.notify()
                                })),
                        )
                        .child(
                            button(("apply", i))
                                .h(px(33.))
                                .flex_1()
                                .bg(rgb(LINE))
                                .child(bold(self.tr("Restore"), 13., TEXT))
                                .on_click(cx.listener(|s, _, _, cx| {
                                    let n = crate::desktop::restore_layout(
                                        &s.prefs.layout,
                                        &s.state.tasks,
                                        &s.screens,
                                    );
                                    let missing = s.prefs.layout.len().saturating_sub(n);
                                    s.note(format!(
                                        "{} · {n}    {} · {missing}",
                                        s.tr("Windows matched"),
                                        s.tr("Unmatched")
                                    ));
                                    cx.notify()
                                })),
                        ),
                ),
            "Tasks" => {
                let mut tasks = col()
                    .id(("todos", i))
                    .overflow_y_scroll()
                    .flex_1()
                    .gap(px(3.));
                if self.prefs.tasks.is_empty() {
                    tasks = tasks.child(
                        row()
                            .size_full()
                            .justify_center()
                            .gap(px(8.))
                            .child(glyph("\u{e73e}").opacity(0.55))
                            .child(label(self.tr("No tasks yet"), 13., DIM)),
                    )
                }
                for (j, text) in self.prefs.tasks.iter().enumerate() {
                    tasks = tasks.child(
                        button(("done", i * 10000 + j))
                            .flex_shrink_0()
                            .h(px(22.))
                            .justify_start()
                            .px(px(6.))
                            .gap(px(9.))
                            .child(
                                div()
                                    .size(px(13.))
                                    .rounded_full()
                                    .border_1()
                                    .border_color(rgb(b)),
                            )
                            .child(label(text.clone(), 13., TEXT).truncate())
                            .on_click(cx.listener(move |s, _, _, cx| {
                                if j < s.prefs.tasks.len() {
                                    s.prefs.tasks.remove(j);
                                    s.save();
                                    cx.notify()
                                }
                            })),
                    );
                }
                body.child(tasks).child(
                    button(("add", i))
                        .bg(rgb(tint))
                        .h(px(30.))
                        .child(bold(self.tr("Add task"), 13., a))
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.query.clear();
                            if s.tab != 4 {
                                s.open_tab(4)
                            }
                            s.workspace.edit = Some(Edit::Task);
                            cx.notify()
                        })),
                )
            }
            "Uptime" => {
                let minutes =
                    unsafe { windows::Win32::System::SystemInformation::GetTickCount64() } / 60000;
                body.justify_center().child(bold(
                    format!(
                        "{}d  {}h  {}m",
                        minutes / 1440,
                        minutes / 60 % 24,
                        minutes % 60
                    ),
                    28.,
                    b,
                ))
            }
            "Calendar" => {
                let now = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
                let start = (now.wDayOfWeek + 36 - now.wDay) % 7;
                let days = boards::days_in_month(now.wYear, now.wMonth);
                let mut grid = body;
                for week in 0..(start + days).div_ceil(7) {
                    let mut line = row();
                    for j in 0..7 {
                        let day = (week * 7 + j + 1).saturating_sub(start);
                        line = line.child(
                            row()
                                .flex_1()
                                .justify_center()
                                .rounded(px(6.))
                                .when(day == now.wDay, |d| d.bg(rgb(tint)))
                                .child(bold(
                                    if day == 0 || day > days {
                                        String::new()
                                    } else {
                                        day.to_string()
                                    },
                                    11.,
                                    if day == now.wDay { a } else { TEXT },
                                )),
                        );
                    }
                    grid = grid.child(line)
                }
                grid
            }
            "Media" => body.child(self.player(cx).h_full().p(px(6.)).border_0()),
            _ => {
                if self.prefs.disabled_plugins.iter().any(|k| k == key) {
                    return body
                        .justify_center()
                        .child(label(self.tr("Disabled"), 14., DIM));
                }
                let Some(plugin) = self.workspace.catalog.get(key) else {
                    return body.child(label(self.tr("Choose widget"), 14., DIM));
                };
                let mut content = body
                    .child(bold(plugin.value.clone(), 24., a).truncate())
                    .child(label(plugin.detail.clone(), 12., DIM).truncate());
                if !plugin.series.is_empty() {
                    content = content.child(bars(&plugin.series, b).h(px(32.)).overflow_hidden())
                } else if let Some(value) = plugin.progress {
                    content = content.child(meter(value as u32, b))
                }
                if let Some(action) = plugin.action.clone() {
                    let name = match action {
                        Action::Activity => "Activity",
                        Action::Launcher => "Launcher",
                        Action::Overview => "Overview",
                        Action::Focus => "Focus",
                    };
                    content = content.child(
                        button(("plugin", i))
                            .h(px(24.))
                            .child(bold(self.tr(name), 12., b))
                            .on_click(cx.listener(move |s, _, _, cx| {
                                match action {
                                    Action::Focus => s.focus.toggle(Instant::now(), s.minutes),
                                    Action::Activity => s.navigate(1, cx),
                                    Action::Launcher => s.navigate(3, cx),
                                    Action::Overview => s.navigate(13, cx),
                                }
                                cx.notify()
                            })),
                    );
                }
                content
            }
        }
    }
    fn picker(&self, index: usize, cx: &mut Context<Self>) -> Div {
        let (a, b, tint) = self.colors();
        let mut list = col().id("catalog").flex_1().gap(px(5.)).overflow_y_scroll();
        for (i, key) in boards::BUILTINS
            .iter()
            .map(|s| s.to_string())
            .chain(
                self.workspace
                    .catalog
                    .keys()
                    .filter(|k| !self.prefs.disabled_plugins.contains(k))
                    .cloned(),
            )
            .enumerate()
        {
            let name = self.tile_name(&key);
            let custom = self.workspace.catalog.contains_key(&key);
            let p = key.clone();
            let pinned = self.prefs.spotlight.as_ref() == Some(&key);
            list = list.child(
                row()
                    .h(px(43.))
                    .flex_shrink_0()
                    .gap(px(10.))
                    .rounded(px(11.))
                    .bg(rgb(CARD))
                    .child(
                        button(("choose", i))
                            .flex_1()
                            .h_full()
                            .gap(px(15.))
                            .px(px(15.))
                            .justify_start()
                            .child(label(format!("{:02}", i + 1), 12., a))
                            .child(bold(name, 14., TEXT))
                            .child(div().flex_1())
                            .child(label(if custom { "JSON" } else { "RustBar" }, 12., DIM))
                            .on_click(cx.listener(move |s, _, _, cx| {
                                let insert = s.workspace.insert.take();
                                s.change_board(|b| {
                                    if let Some(at) = insert
                                        && at <= b.cells.len()
                                        && b.cells.len() < boards::MAX_WIDGETS
                                    {
                                        b.cells.insert(at, key.clone());
                                        b.widths.insert(at, 1)
                                    } else {
                                        b.put(index, key.clone());
                                    }
                                });
                                s.workspace.picker = None;
                                cx.notify()
                            })),
                    )
                    .when(custom, |r| {
                        r.child(
                            button(("spotlight", i))
                                .h_full()
                                .px(px(14.))
                                .child(bold(self.tr(if pinned { "Pinned" } else { "Pin" }), 13., b))
                                .on_click(cx.listener(move |s, _, _, cx| {
                                    s.prefs.spotlight = if pinned { None } else { Some(p.clone()) };
                                    s.save();
                                    cx.notify()
                                })),
                        )
                    }),
            );
        }
        col()
            .size_full()
            .gap(px(10.))
            .child(
                row()
                    .gap(px(14.))
                    .child(
                        button("back")
                            .size(px(34.))
                            .bg(rgb(tint))
                            .child(glyph("\u{e72b}"))
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.workspace.picker = None;
                                cx.notify()
                            })),
                    )
                    .child(bold(self.tr("Choose widget"), 17., TEXT))
                    .child(label(
                        format!(
                            "{} {}   ·   {} {}",
                            self.workspace.catalog.len(),
                            self.tr("Plugins"),
                            self.workspace.invalid,
                            self.tr("Invalid")
                        ),
                        13.,
                        DIM,
                    ))
                    .child(div().flex_1())
                    .child(
                        button("folder")
                            .h(px(34.))
                            .bg(rgb(tint))
                            .px(px(13.))
                            .child(bold(self.tr("Open plugins folder"), 13., a))
                            .on_click(cx.listener(|s, _, _, cx| {
                                if let Some(path) = boards::folder()
                                    && (std::fs::create_dir_all(&path).is_err()
                                        || !crate::integrations::open(&path))
                                {
                                    s.note(s.tr("Could not launch this app").into());
                                    cx.notify()
                                }
                            })),
                    ),
            )
            .child(list)
    }
    fn board_review(&self, board: &boards::Board, cx: &mut Context<Self>) -> Div {
        let (a, b, tint) = self.colors();
        let name = crate::board_file::destination(&board.name, &self.prefs.boards);
        let full = self.prefs.boards.len() >= 12;
        let mut missing = 0;
        let mut grid = col()
            .id("layout-preview")
            .gap(px(9.))
            .flex_1()
            .min_h_0()
            .overflow_y_scroll();
        for entries in board.rows(board.columns) {
            let mut line = row().gap(px(9.)).h(px(77.)).flex_shrink_0().items_stretch();
            let mut used = 0;
            for (i, span) in entries {
                used += span;
                let key = &board.cells[i];
                let available = boards::BUILTINS.contains(&key.as_str())
                    || self.workspace.catalog.contains_key(key);
                if !available {
                    missing += 1
                }
                let ink = if available {
                    [b, a, 0x9dc6ff][i % 3]
                } else {
                    0xffb477
                };
                let title = if available {
                    self.tile_name(key)
                } else {
                    key.clone()
                };
                line = line.child(
                    col()
                        .relative()
                        .flex_grow(span as f32)
                        .flex_basis(px(0.))
                        .min_w_0()
                        .rounded(px(16.))
                        .overflow_hidden()
                        .p(px(13.))
                        .justify_between()
                        .border_1()
                        .border_color(rgba((ink << 8) | 66))
                        .bg(gradient(super::motion::blend(BG, ink, 0.19), CARD))
                        .child(crate::art::contours(ink, i))
                        .child(
                            row()
                                .relative()
                                .justify_between()
                                .child(
                                    glyph(if available { "\u{e8a9}" } else { "\u{e7ba}" })
                                        .text_color(rgb(ink)),
                                )
                                .child(bold(format!("{span}×"), 12., ink)),
                        )
                        .child(bold(title, 15., ink).truncate()),
                );
            }
            if used < board.columns {
                line = line.child(
                    div()
                        .flex_grow((board.columns - used) as f32)
                        .flex_basis(px(0.)),
                )
            }
            grid = grid.child(line);
        }
        col()
            .size_full()
            .gap(px(14.))
            .child(
                self.landscape()
                    .h(px(150.))
                    .flex_shrink_0()
                    .child(crate::art::filaments(a, b))
                    .child(
                        col()
                            .relative()
                            .size_full()
                            .justify_center()
                            .gap(px(8.))
                            .px(px(23.))
                            .child(bold(self.tr("Board preview").to_uppercase(), 12., b))
                            .child(bold(name.clone(), 28., TEXT).truncate())
                            .child(
                                row()
                                    .gap(px(8.))
                                    .when(name != board.name, |r| {
                                        r.child(bold(self.tr("Name conflict"), 13., 0xffb477))
                                    })
                                    .child(label(
                                        self.tr("No plugins or permissions will be imported."),
                                        13.,
                                        TEXT,
                                    )),
                            ),
                    ),
            )
            .child(grid)
            .child(
                row()
                    .gap(px(12.))
                    .h(px(44.))
                    .flex_shrink_0()
                    .child(bold(
                        format!("{}  ·  {}", self.tr("Missing widgets"), missing),
                        14.,
                        if missing > 0 { 0xffb477 } else { b },
                    ))
                    .child(div().flex_1())
                    .child(
                        button("cancel-import")
                            .h(px(40.))
                            .rounded_full()
                            .px(px(17.))
                            .bg(rgb(tint))
                            .child(bold(self.tr("Cancel"), 13., TEXT))
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.workspace.import = None;
                                cx.notify()
                            })),
                    )
                    .child(
                        button("accept-import")
                            .h(px(40.))
                            .rounded_full()
                            .px(px(17.))
                            .gap(px(8.))
                            .bg(rgb(if full { LINE } else { a }))
                            .child(glyph("\u{e710}").text_color(rgb(BG)))
                            .child(bold(
                                self.tr(if full {
                                    "Board limit reached"
                                } else {
                                    "Import copy"
                                }),
                                13.,
                                if full { DIM } else { BG },
                            ))
                            .on_click(cx.listener(|s, _, _, cx| {
                                if s.prefs.boards.len() >= 12 {
                                    return;
                                }
                                if let Some(mut item) = s.workspace.import.clone() {
                                    item.name =
                                        crate::board_file::destination(&item.name, &s.prefs.boards);
                                    s.prefs.boards.push(item);
                                    if s.prefs.save().is_err() {
                                        s.prefs.boards.pop();
                                        s.note(s.tr("Could not save preferences").into());
                                    } else {
                                        s.workspace.index = s.prefs.boards.len() - 1;
                                        s.workspace.import = None;
                                        s.workspace.undo = None;
                                        s.workspace.insert = None;
                                    }
                                    cx.notify()
                                }
                            })),
                    ),
            )
    }
    pub(super) fn board(&self, width: f32, cx: &mut Context<Self>) -> Div {
        if let Some(board) = &self.workspace.import {
            return self.board_review(board, cx);
        }
        if let Some(edit) = self.tools.utilities.edit {
            return self.utility_editor(edit, cx);
        }
        if self.tools.world.picker {
            return self.zone_picker(cx);
        }
        if let Some(d) = &self.tools.planner.draft {
            return self.planner_form(d, cx);
        }
        if let Some(i) = self.workspace.picker {
            return self.picker(i, cx);
        }
        let (a, b, tint) = self.colors();
        let board = &self.prefs.boards[self.workspace.index];
        let count = self.prefs.boards.len();
        let mut header = row().gap(px(7.)).h(px(35.)).flex_shrink_0();
        if let Some(edit) = self.workspace.edit {
            header = header
                .child(bold(
                    self.tr(match edit {
                        Edit::Task => "Add task",
                        Edit::Title => "Rename",
                    }),
                    14.,
                    a,
                ))
                .child(
                    bold(format!("{}│", self.query), 15., TEXT)
                        .flex_1()
                        .truncate(),
                )
                .child(label("Enter   /   Esc", 13., DIM));
        } else {
            header =
                header
                    .child(
                        button("previous-board")
                            .size(px(32.))
                            .child(glyph("\u{e76b}"))
                            .on_click(cx.listener(move |s, _, _, cx| {
                                s.board_page(count - 1);
                                cx.notify()
                            })),
                    )
                    .child(bold(
                        format!("{} / {}", self.workspace.index + 1, count),
                        13.,
                        DIM,
                    ))
                    .child(
                        button("next-board")
                            .size(px(32.))
                            .child(glyph("\u{e76c}"))
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.board_page(1);
                                cx.notify()
                            })),
                    )
                    .child(
                        button("rename")
                            .gap(px(9.))
                            .px(px(10.))
                            .h(px(32.))
                            .child(
                                bold(board.name.clone(), 16., TEXT)
                                    .max_w(px(155.))
                                    .truncate(),
                            )
                            .child(glyph("\u{e70f}"))
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.workspace.edit = Some(Edit::Title);
                                s.query.clear();
                                cx.notify()
                            })),
                    )
                    .child(div().flex_1())
                    .when(
                        self.workspace
                            .undo
                            .as_ref()
                            .is_some_and(|(i, _)| *i == self.workspace.index),
                        |d| {
                            d.child(
                                button("undo-board")
                                    .px(px(9.))
                                    .gap(px(6.))
                                    .h(px(32.))
                                    .child(glyph("\u{e7a7}"))
                                    .child(label(self.tr("Undo"), 12., TEXT))
                                    .on_click(cx.listener(|s, _, _, cx| {
                                        if let Some((i, b)) = s.workspace.undo.take()
                                            && i == s.workspace.index
                                        {
                                            s.prefs.boards[i] = b;
                                            s.save();
                                            cx.notify()
                                        }
                                    })),
                            )
                        },
                    )
                    .when(
                        self.tools.planner.undo.is_some()
                            && board.cells.iter().any(|k| {
                                matches!(
                                    k.as_str(),
                                    "Habits" | "Daily three" | "Workday" | "Bills & renewals"
                                )
                            }),
                        |h| {
                            h.child(
                                button("undo-planner")
                                    .size(px(32.))
                                    .bg(rgb(LINE))
                                    .child(glyph("\u{e7a7}").text_color(rgb(0x77edcd)))
                                    .on_click(cx.listener(|bar, _, _, cx| bar.undo_planner(cx))),
                            )
                        },
                    )
                    .child(
                        button("market-preset")
                            .h(px(32.))
                            .gap(px(5.))
                            .px(px(8.))
                            .bg(rgb(tint))
                            .child(glyph("\u{e9d9}").text_color(rgb(a)))
                            .when(width > 1120., |r| r.child(bold(self.tr("Markets"), 12., a)))
                            .on_click(cx.listener(|bar, _, _, cx| {
                                bar.open_preset(boards::markets_board(), cx)
                            })),
                    )
                    .child(
                        button("reminder-preset")
                            .h(px(32.))
                            .gap(px(5.))
                            .px(px(9.))
                            .bg(rgb(tint))
                            .child(glyph("\u{ea8f}").text_color(rgb(a)))
                            .when(width > 1120., |r| {
                                r.child(bold(self.tr("Reminders"), 12., a))
                            })
                            .on_click(cx.listener(|bar, _, _, cx| {
                                bar.open_preset(boards::reminder_board(), cx)
                            })),
                    )
                    .child(
                        button("tools-preset")
                            .h(px(32.))
                            .gap(px(5.))
                            .px(px(9.))
                            .bg(rgb(tint))
                            .child(glyph("\u{e90f}").text_color(rgb(a)))
                            .when(width > 1120., |r| r.child(bold(self.tr("Tools"), 12., a)))
                            .on_click(cx.listener(|bar, _, _, cx| {
                                bar.open_preset(boards::tools_board(), cx)
                            })),
                    )
                    .child(
                        button("world-preset")
                            .h(px(32.))
                            .gap(px(5.))
                            .px(px(9.))
                            .bg(rgb(tint))
                            .child(glyph("\u{e774}").text_color(rgb(a)))
                            .when(width > 1300., |r| r.child(bold(self.tr("World"), 12., a)))
                            .on_click(cx.listener(|bar, _, _, cx| {
                                bar.open_preset(boards::world_board(), cx)
                            })),
                    )
                    .child(
                        button("planner-preset")
                            .h(px(32.))
                            .gap(px(5.))
                            .px(px(9.))
                            .bg(rgb(tint))
                            .child(glyph("\u{e787}").text_color(rgb(a)))
                            .when(width > 1120., |r| r.child(bold(self.tr("Planner"), 12., a)))
                            .on_click(cx.listener(|bar, _, _, cx| {
                                bar.open_preset(boards::planner_board(), cx)
                            })),
                    )
                    .child(
                        button("pulse-preset")
                            .h(px(32.))
                            .gap(px(6.))
                            .px(px(9.))
                            .bg(rgb(tint))
                            .child(glyph("\u{e9d9}").text_color(rgb(a)))
                            .when(width > 1300., |b| b.child(bold(self.tr("Pulse"), 12., a)))
                            .on_click(cx.listener(|bar, _, _, cx| {
                                bar.open_preset(boards::system_board(), cx)
                            })),
                    )
                    .child(
                        button("export-board")
                            .h(px(32.))
                            .gap(px(5.))
                            .px(px(9.))
                            .bg(rgb(CARD))
                            .child(glyph("\u{e898}"))
                            .on_click(cx.listener(|s, _, _, cx| {
                                let copy = s.prefs.boards[s.workspace.index].clone();
                                cx.spawn(async move |this, cx| {
                                    let ok = cx
                                        .background_executor()
                                        .spawn(async move {
                                            crate::board_file::export(copy)
                                                .is_some_and(|dir| crate::integrations::open(&dir))
                                        })
                                        .await;
                                    if !ok {
                                        let _ = this.update(cx, |s, cx| {
                                            s.note(s.tr("Could not export board").into());
                                            cx.notify()
                                        });
                                    }
                                })
                                .detach()
                            })),
                    )
                    .child(
                        button("board-columns")
                            .h(px(32.))
                            .px(px(11.))
                            .gap(px(6.))
                            .bg(rgb(CARD))
                            .child(glyph("\u{e8a9}"))
                            .child(bold(format!("{}×", board.columns), 13., TEXT))
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.change_board(|b| b.columns = if b.columns == 2 { 3 } else { 2 });
                                cx.notify()
                            })),
                    )
                    .when(board.cells.len() < boards::MAX_WIDGETS, |d| {
                        d.child(
                            button("add-widget")
                                .px(px(11.))
                                .gap(px(7.))
                                .h(px(32.))
                                .bg(rgb(a))
                                .child(glyph("\u{e710}").text_color(rgb(BG)))
                                .child(bold(self.tr("Add widget"), 13., BG))
                                .on_click(cx.listener(|s, _, _, cx| {
                                    s.tools.utilities.leave();
                                    s.tools.pulse.reset();
                                    s.workspace.insert = None;
                                    s.workspace.picker =
                                        Some(s.prefs.boards[s.workspace.index].cells.len());
                                    s.workspace.confirm = false;
                                    cx.notify()
                                })),
                        )
                    })
                    .when(count < 12, |h| {
                        h.child(
                            button("add-board")
                                .bg(rgb(tint))
                                .px(px(12.))
                                .h(px(32.))
                                .child(bold(self.tr("New board"), 13., a))
                                .on_click(cx.listener(|s, _, _, cx| {
                                    s.tools.utilities.leave();
                                    s.tools.pulse.reset();
                                    s.prefs.boards.push(boards::Board::new(
                                        &format!("{} {}", s.tr("Board"), s.prefs.boards.len() + 1),
                                        ["Time", "Calendar", "Tasks", "Focus", "Layout", "Media"],
                                    ));
                                    s.workspace.index = s.prefs.boards.len() - 1;
                                    s.workspace.confirm = false;
                                    s.save();
                                    cx.notify()
                                })),
                        )
                    })
                    .when(count > 1, |h| {
                        h.child(
                            button("delete-board")
                                .px(px(11.))
                                .h(px(32.))
                                .child(if self.workspace.confirm {
                                    bold(self.tr("Confirm delete"), 12., 0xff9999)
                                } else {
                                    glyph("\u{e74d}")
                                })
                                .on_click(cx.listener(|s, _, _, cx| {
                                    if s.workspace.confirm {
                                        s.workspace.undo = None;
                                        s.tools.utilities.leave();
                                        s.tools.pulse.reset();
                                        s.prefs.boards.remove(s.workspace.index);
                                        s.workspace.index = 0;
                                        s.save()
                                    }
                                    s.workspace.confirm = !s.workspace.confirm;
                                    cx.notify()
                                })),
                        )
                    });
        }
        let columns = board.columns.min(if width < 720. {
            1
        } else if width < 960. {
            2
        } else {
            3
        });
        let rows = board.rows(columns);
        let mut grid = col()
            .id(("board-grid", self.workspace.index))
            .flex_1()
            .min_h_0()
            .gap(px(11.))
            .overflow_y_scroll();
        if rows.is_empty() {
            grid = grid.child(
                self.landscape().h(px(205.)).child(
                    col()
                        .relative()
                        .size_full()
                        .justify_end()
                        .p(px(24.))
                        .child(bold(self.tr("Add widget"), 24., TEXT)),
                ),
            );
        }
        for (row_index, entries) in rows.into_iter().enumerate() {
            let used = entries.iter().map(|(_, width)| *width).sum::<usize>();
            let after = entries.last().map(|(i, _)| i + 1).unwrap_or_default();
            let mut line = row()
                .gap(px(12.))
                .items_stretch()
                .h(px(237.))
                .flex_shrink_0();
            for (i, span) in entries {
                let key = &board.cells[i];
                let title = self.tile_name(key);
                let drag = Drag {
                    board: self.workspace.index,
                    index: i,
                    title: title.clone(),
                };
                let hue = [a, 0x88e5d6, 0xc3acff, 0xffcb89, 0x82c9ff, 0xffa6bd][i % 6];
                let base = [tint, 0x12353b, 0x2e2550, 0x3e2e26, 0x162e4a, 0x412239][i % 6];
                let tile = card()
                    .id(("tile", i))
                    .relative()
                    .overflow_hidden()
                    .flex_basis(px(0.))
                    .flex_grow(span as f32)
                    .min_w_0()
                    .p(px(13.))
                    .gap(px(7.))
                    .bg(gradient(base, 0x0d1120))
                    .border_color(rgba((hue << 8) | 62))
                    .child(crate::art::contours(hue, i))
                    .drag_over::<Drag>(move |style, _, _, _| {
                        style.border_color(rgb(b)).bg(rgb(tint))
                    })
                    .on_drop(cx.listener(move |s, item: &Drag, _, cx| {
                        if item.board != s.workspace.index || item.index == i {
                            return;
                        }
                        s.change_board(|board| board.swap(item.index, i));
                        cx.notify()
                    }))
                    .child(
                        row()
                            .h(px(25.))
                            .gap(px(9.))
                            .child(
                                row()
                                    .id(("grip", i))
                                    .cursor_move()
                                    .gap(px(10.))
                                    .flex_1()
                                    .h_full()
                                    .child(glyph("\u{e700}").opacity(0.65))
                                    .min_w_0()
                                    .child(bold(title, 14., hue).flex_1().truncate())
                                    .on_drag(drag, |item, _, _, cx| cx.new(|_| item.clone())),
                            )
                            .child(
                                button(("span", i))
                                    .h(px(24.))
                                    .px(px(8.))
                                    .rounded(px(7.))
                                    .bg(rgba((hue << 8) | 22))
                                    .child(bold(format!("{}×", span), 12., hue))
                                    .on_click(cx.listener(move |s, _, _, cx| {
                                        s.change_board(|b| b.widths[i] = b.widths[i] % columns + 1);
                                        cx.notify()
                                    })),
                            )
                            .child(
                                button(("remove-widget", i))
                                    .size(px(24.))
                                    .child(glyph("\u{e711}").text_color(rgb(DIM)))
                                    .on_click(cx.listener(move |s, _, _, cx| {
                                        s.change_board(|b| {
                                            b.widths.remove(i);
                                            b.cells.remove(i);
                                        });
                                        cx.notify()
                                    })),
                            )
                            .child(
                                button(("edit", i))
                                    .size(px(27.))
                                    .child(glyph("\u{e712}"))
                                    .on_click(cx.listener(move |s, _, _, cx| {
                                        s.workspace.edit = None;
                                        s.query.clear();
                                        s.workspace.insert = None;
                                        s.tools.utilities.leave();
                                        s.tools.pulse.reset();
                                        s.workspace.picker = Some(i);
                                        cx.notify()
                                    })),
                            ),
                    )
                    .child(if key == "Time" && span > 1 {
                        self.landscape().flex_1().child(
                            col()
                                .relative()
                                .size_full()
                                .justify_center()
                                .pl(px(24.))
                                .child(bold(self.state.time.clone(), 52., TEXT))
                                .child(label(self.state.date.clone(), 15., TEXT)),
                        )
                    } else {
                        self.tile_content(key, i, cx)
                    });
                line = if self.motion_allowed() {
                    line.child(
                        tile.with_animation(
                            ("appear", self.workspace.index * boards::MAX_WIDGETS + i),
                            Animation::new(std::time::Duration::from_millis(200 + 35 * i as u64))
                                .with_easing(ease_in_out),
                            |d, t| d.opacity(0.42 + 0.58 * t),
                        ),
                    )
                } else {
                    line.child(tile)
                };
            }
            if used < columns && board.cells.len() < boards::MAX_WIDGETS {
                line = line.child(
                    button(("free-space", row_index))
                        .flex_basis(px(0.))
                        .flex_grow((columns - used) as f32)
                        .h_full()
                        .rounded(px(18.))
                        .border_1()
                        .border_color(rgb(LINE))
                        .bg(rgba(0xffffff04))
                        .gap(px(9.))
                        .child(glyph("\u{e710}"))
                        .child(label(self.tr("Add widget"), 13., DIM))
                        .on_click(cx.listener(move |s, _, _, cx| {
                            if s.prefs.boards[s.workspace.index].cells.len() < boards::MAX_WIDGETS {
                                s.workspace.insert = Some(after);
                                s.workspace.picker =
                                    Some(s.prefs.boards[s.workspace.index].cells.len());
                                cx.notify()
                            }
                        })),
                );
            }
            grid = grid.child(line);
        }
        col().size_full().gap(px(11.)).child(header).child(grid)
    }
}
