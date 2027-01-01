use super::*;
use crate::browser_tabs::{self, Host};
use crate::launcher::{self, Hit, PAGE};

impl Bar {
    pub(crate) fn launch_hits(&self) -> Vec<Hit> {
        if let Some(q) = self.query.strip_prefix('>') {
            let search = &self.tools.browser;
            search
                .matches(q)
                .map(|i| Hit::Tab(i, search.generation))
                .collect()
        } else if self.query.starts_with('@') {
            self.results()
                .into_iter()
                .map(|i| Hit::Window(self.state.tasks[i].id))
                .collect()
        } else if self.query.starts_with('#') {
            launcher::filter_files(&self.prefs.shelf, &self.query)
                .into_iter()
                .map(Hit::File)
                .collect()
        } else if self.query.starts_with('/') {
            launcher::COMMANDS
                .iter()
                .filter(|(cmd, _)| cmd.starts_with(&self.query))
                .map(|&(cmd, tab)| Hit::Command(cmd, tab))
                .collect()
        } else {
            launcher::matches(&self.apps, &self.query)
                .into_iter()
                .map(Hit::App)
                .collect()
        }
    }
    pub(crate) fn select_hit(&mut self, hit: Hit, cx: &mut Context<Self>) {
        match hit {
            Hit::Tab(i, generation) => {
                if self.tools.browser.generation != generation {
                    return;
                }
                let Some(tab) = self.tools.browser.rows.get(i).cloned() else {
                    return;
                };
                let host = tab.host;
                cx.spawn(async move |this, cx| {
                    let ok = cx
                        .background_executor()
                        .spawn(async move { browser_tabs::activate(&tab) })
                        .await;
                    let _ = this.update(cx, |bar, cx| {
                        if bar.tools.browser.generation != generation {
                            return;
                        }
                        if ok
                            && let Some(t) = bar
                                .state
                                .tasks
                                .iter()
                                .find(|t| Host::from_task(t) == Some(host))
                        {
                            let mut task = t.clone();
                            task.active = false;
                            if crate::desktop::select(&task) {
                                bar.toggle();
                            } else {
                                bar.note(bar.tr("Windows blocked the switch").into());
                            }
                        } else {
                            bar.note(bar.tr("Tab unavailable").into());
                            bar.tools.browser.clear();
                            bar.launcher_icons(cx);
                        }
                        cx.notify();
                    });
                })
                .detach();
            }
            Hit::Command(_, tab) => self.navigate(tab, cx),
            Hit::Window(id) => self.switch(id),
            Hit::App(i) => self.run_app(i),
            Hit::File(i) => self.open_file(i),
        }
        cx.notify()
    }
    pub(crate) fn launcher_icons(&mut self, cx: &mut Context<Self>) {
        if !self.query.starts_with('>') {
            self.tools.browser.clear();
        }
        if self.tab != 3 || !self.expanded {
            return;
        }
        if self.query.starts_with('>') {
            let Some(generation) = self.tools.browser.start() else {
                return;
            };
            let hosts = self
                .state
                .tasks
                .iter()
                .filter_map(Host::from_task)
                .collect();
            cx.spawn(async move |this, cx| {
                let rows = cx
                    .background_executor()
                    .spawn(async move { browser_tabs::scan(hosts) })
                    .await;
                let _ = this.update(cx, |bar, cx| {
                    bar.tools.browser.finish(generation, rows);
                    cx.notify();
                });
            })
            .detach();
            return;
        }
        let hits = self.launch_hits();
        let start = (self.tools.cursor.min(hits.len().saturating_sub(1)) / PAGE) * PAGE;
        let mut batch = vec![];
        for hit in hits.into_iter().skip(start).take(PAGE) {
            if let Hit::App(i) = hit
                && !self.tools.app_icons.contains_key(&i)
            {
                self.tools.app_icons.insert(i, None);
                batch.push((i, self.apps[i].path.clone()));
            }
        }
        if batch.is_empty() {
            return;
        }
        cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_executor()
                .spawn(async move {
                    let _apt = crate::integrations::Apartment::enter().ok();
                    batch
                        .into_iter()
                        .map(|(i, path)| (i, launcher::shortcut_icon(&path)))
                        .collect::<Vec<_>>()
                })
                .await;
            let _ = this.update(cx, |bar, cx| {
                for (i, pic) in loaded {
                    bar.tools.app_icons.insert(i, pic);
                }
                cx.notify()
            });
        })
        .detach()
    }
    fn hit_art(&self, hit: Hit, color: u32, d: f32) -> Div {
        let mut tile = row()
            .size(px(d))
            .flex_shrink_0()
            .rounded(px(d * 0.29))
            .justify_center()
            .bg(rgba((color << 8) | 28));
        let pic = match hit {
            Hit::App(i) => self.tools.app_icons.get(&i).and_then(|v| v.as_ref()),
            Hit::Window(id) => self
                .state
                .tasks
                .iter()
                .find(|t| t.id == id)
                .and_then(|t| t.icon.as_ref()),
            _ => None,
        };
        if let Some(pic) = pic {
            tile = tile.child(img(pic.clone()).size(px((d * 0.68).min(42.))))
        } else {
            let code = match hit {
                Hit::Tab(..) => "\u{e774}",
                Hit::App(_) => "\u{e8a9}",
                Hit::Window(_) => "\u{e737}",
                Hit::File(_) => "\u{e8a5}",
                Hit::Command(_, tab) => match tab {
                    0 => "\u{e737}",
                    1 => "\u{e715}",
                    2 => "\u{e713}",
                    4 => "\u{e80a}",
                    5 => "\u{e80f}",
                    6 => "\u{e8b7}",
                    7 => "\u{e943}",
                    8 => "\u{e756}",
                    9 => "\u{e74c}",
                    10 => "\u{e790}",
                    11 => "\u{e71d}",
                    _ => "\u{e8a7}",
                },
            };
            tile = tile.child(glyph(code).text_size(px(d * 0.48)).text_color(rgb(color)))
        }
        tile
    }
    fn hit_labels(&self, hit: Hit) -> (String, String) {
        match hit {
            Hit::Tab(i, _) => {
                let tab = &self.tools.browser.rows[i];
                (tab.title.clone(), tab.host.name.into())
            }
            Hit::App(i) => (self.apps[i].name.clone(), self.tr("Applications").into()),
            Hit::Window(id) => self
                .state
                .tasks
                .iter()
                .find(|t| t.id == id)
                .map(|t| (t.title.clone(), t.name.clone()))
                .unwrap_or_default(),
            Hit::File(i) => (
                self.prefs.shelf[i]
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned(),
                self.tr("Shelf").into(),
            ),
            Hit::Command(cmd, tab) => (
                self.tr(match tab {
                    0 => "Windows",
                    1 => "Activity",
                    2 => "Customize",
                    4 => "Boards",
                    5 => "Home",
                    6 => "Shelf",
                    7 => "Developer",
                    8 => "Terminal",
                    9 => "System tray",
                    10 => "Studio",
                    11 => "Glance",
                    13 => "Virtual desktops",
                    14 => "Plugins",
                    _ => "Quick tray",
                })
                .into(),
                cmd.into(),
            ),
        }
    }
    pub(super) fn launcher(&self, width: f32, cx: &mut Context<Self>) -> Div {
        let (a, b, tint) = self.colors();
        let hits = self.launch_hits();
        let selected = self.tools.cursor.min(hits.len().saturating_sub(1));
        let page = selected / PAGE;
        let pages = hits.len().div_ceil(PAGE).max(1);
        let math = self.query.starts_with('=');
        let mut tabs = row().gap(px(7.)).h(px(36.)).flex_shrink_0();
        for (i, (prefix, key, code)) in [
            ("", "Applications", "\u{e8a9}"),
            ("@", "Windows", "\u{e737}"),
            (">", "Tabs", "\u{e774}"),
            ("#", "Shelf", "\u{e8b7}"),
            ("/", "Commands", "\u{e943}"),
            ("=", "Calculator", "\u{e8ef}"),
        ]
        .into_iter()
        .enumerate()
        {
            let on = if i == 0 {
                !self.query.starts_with(['@', '#', '/', '=', '>'])
            } else {
                self.query.starts_with(prefix)
            };
            let ink = if on { BG } else { TEXT };
            tabs = tabs.child(
                button(("search-scope", i))
                    .px(px(if width < 950. { 6. } else { 11. }))
                    .gap(px(5.))
                    .h_full()
                    .rounded_full()
                    .bg(rgb(if on { a } else { CARD }))
                    .when(width >= 950., |r| r.child(glyph(code).text_color(rgb(ink))))
                    .child(bold(
                        self.tr(key),
                        if width < 810. { 11. } else { 13. },
                        ink,
                    ))
                    .when(i > 0, |r| {
                        r.child(
                            label(prefix, 12., if on { BG } else { DIM })
                                .font_family("Cascadia Mono"),
                        )
                    })
                    .on_click(cx.listener(move |bar, _, _, cx| {
                        bar.tools.browser.clear();
                        bar.query = prefix.into();
                        bar.tools.cursor = 0;
                        bar.launcher_icons(cx);
                        cx.notify()
                    })),
            );
        }
        let header = self
            .landscape()
            .h(px(132.))
            .flex_shrink_0()
            .child(crate::art::filaments(a, b))
            .child(
                col()
                    .relative()
                    .size_full()
                    .p(px(20.))
                    .justify_between()
                    .child(
                        row()
                            .gap(px(12.))
                            .child(bold(self.tr("Launcher"), 25., TEXT))
                            .child(div().flex_1())
                            .child(
                                row()
                                    .rounded_full()
                                    .px(px(13.))
                                    .h(px(29.))
                                    .gap(px(7.))
                                    .bg(rgba(0x080a19da))
                                    .child(div().rounded_full().size(px(6.)).bg(rgb(0x81ecc9)))
                                    .child(label(
                                        format!("{}  {}", self.apps.len(), self.tr("Applications")),
                                        12.,
                                        TEXT,
                                    )),
                            ),
                    )
                    .child(
                        row()
                            .rounded(px(16.))
                            .h(px(48.))
                            .w(relative(0.66))
                            .px(px(15.))
                            .gap(px(12.))
                            .border_1()
                            .border_color(rgba(0xffffff46))
                            .bg(rgba(0x0b0c1ceb))
                            .child(glyph("\u{e721}").text_color(rgb(a)))
                            .child(
                                label(
                                    if self.query.is_empty() {
                                        self.tr("Search apps and commands").to_owned()
                                    } else {
                                        format!("{}│", self.query)
                                    },
                                    16.,
                                    TEXT,
                                )
                                .flex_1()
                                .truncate(),
                            )
                            .when(!self.query.is_empty(), |r| {
                                r.child(
                                    button("reset-search")
                                        .size(px(28.))
                                        .child(glyph("\u{e711}"))
                                        .on_click(cx.listener(|s, _, _, cx| {
                                            s.query.clear();
                                            s.tools.cursor = 0;
                                            s.launcher_icons(cx);
                                            cx.notify()
                                        })),
                                )
                            }),
                    ),
            );
        let mut grid = col().flex_1().min_h_0().gap(px(8.));
        let mut detail = card()
            .w(relative(0.315))
            .bg(gradient(tint, 0x10131f))
            .gap(px(9.))
            .justify_center()
            .items_center();
        if math {
            let answer = launcher::calculate(&self.query);
            grid = grid.child(
                card()
                    .flex_1()
                    .justify_center()
                    .gap(px(12.))
                    .child(label(self.tr("Calculator"), 15., a))
                    .child(bold(answer.clone().unwrap_or_else(|| "…".into()), 36., TEXT).truncate())
                    .child(label(self.tr("Enter to copy"), 13., DIM)),
            );
            detail = detail
                .child(glyph("\u{e8ef}").text_size(px(44.)).text_color(rgb(a)))
                .child(bold("(12 + 8) * 3", 17., TEXT))
                .child(label("= 60", 15., b));
        } else if hits.is_empty() {
            grid = grid.child(
                card()
                    .flex_1()
                    .justify_center()
                    .items_center()
                    .gap(px(14.))
                    .child(glyph("\u{e721}").text_size(px(33.)).text_color(rgb(a)))
                    .child(bold(
                        self.tr(if self.tools.browser.loading {
                            "Searching tabs…"
                        } else {
                            "No results"
                        }),
                        17.,
                        TEXT,
                    )),
            );
            detail = detail.child(self.shortcuts(cx));
        } else {
            for y in 0..4 {
                let mut line = row().items_stretch().gap(px(8.)).flex_1().min_h_0();
                for x in 0..2 {
                    let rank = page * PAGE + y * 2 + x;
                    let Some(&hit) = hits.get(rank) else {
                        line = line.child(div().flex_1());
                        continue;
                    };
                    let (name, kind) = self.hit_labels(hit);
                    let hue = [
                        a, b, 0x78edc6, 0x96d5ff, 0xffaccc, 0xffca83, 0x96e3f6, 0xc3b7ff,
                    ][rank % PAGE];
                    let on = rank == selected;
                    line = line.child(
                        button(("hit", rank))
                            .justify_start()
                            .min_w_0()
                            .flex_1()
                            .rounded(px(16.))
                            .border_1()
                            .when(on, |d| d.border_2())
                            .border_color(rgb(if on { a } else { LINE }))
                            .relative()
                            .overflow_hidden()
                            .bg(gradient(if on { tint } else { 0x1b1d30 }, 0x111422))
                            .child(self.landscape_tile(rank, hue).opacity(if on {
                                0.56
                            } else {
                                0.21
                            }))
                            .child(div().absolute().inset_0().bg(linear_gradient(
                                90.,
                                linear_color_stop(rgba(0x0b1021b0), 0.),
                                linear_color_stop(rgba(0x0b102108), 1.),
                            )))
                            .hover(move |d| d.border_color(rgb(hue)))
                            .gap(px(12.))
                            .px(px(12.))
                            .child(self.hit_art(hit, hue, 39.))
                            .child(
                                col()
                                    .flex_1()
                                    .min_w_0()
                                    .gap(px(3.))
                                    .child(bold(name, 14., TEXT).truncate())
                                    .child(label(kind, 12., if on { a } else { DIM }).truncate()),
                            )
                            .when(on, |d| {
                                d.child(
                                    row()
                                        .gap(px(5.))
                                        .px(px(8.))
                                        .h(px(26.))
                                        .rounded(px(7.))
                                        .bg(rgb(a))
                                        .child(bold("Enter", 11., BG))
                                        .child(
                                            glyph("\u{e751}")
                                                .text_size(px(11.))
                                                .text_color(rgb(BG)),
                                        ),
                                )
                            })
                            .on_click(cx.listener(move |s, _, _, cx| s.select_hit(hit, cx))),
                    );
                }
                grid = grid.child(line)
            }
            let hit = hits[selected];
            let (name, kind) = self.hit_labels(hit);
            let (summary, shortcut) = match hit {
                Hit::Command(_, tab) => {
                    let msg = match tab {
                        0 => "Switch windows and arrange your desktop.",
                        1 => "Review alerts and reply to a notification.",
                        2 => "Choose colors, language and dock position.",
                        4 => "Arrange widgets and manage your checklist.",
                        5 => "See live system activity and start a focus session.",
                        6 => "Open a file from your shelf.",
                        7 => "Inspect your project and repository status.",
                        8 => "Open a terminal or return to an agent session.",
                        9 => "Manage tray icons, audio and connections.",
                        10 => "Change the landscape and accent palette.",
                        11 => "Open the compact dashboard.",
                        13 => "Manage desktops and move windows",
                        14 => "Plugin library",
                        _ => "Open the compact tray.",
                    };
                    (self.tr(msg).to_owned(), kind)
                }
                Hit::Window(_) => (kind, self.tr("Windows").to_owned()),
                Hit::Tab(..) => (kind, self.tr("Tabs").to_owned()),
                Hit::File(i) => (self.prefs.shelf[i].display().to_string(), kind),
                Hit::App(i) => (
                    self.apps[i]
                        .path
                        .parent()
                        .and_then(|p| p.file_name())
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_string(),
                    kind,
                ),
            };
            let index = selected % PAGE;
            let mut symbol = row()
                .relative()
                .justify_center()
                .size(px(108.))
                .child(crate::art::launcher_dial(index, a, b))
                .child(self.hit_art(hit, a, 60.).bg(rgba(0x0b1129d9)));
            if self.motion_allowed() {
                symbol = row().child(symbol.with_animation(
                    ("launch-detail", selected),
                    Animation::new(std::time::Duration::from_millis(220)),
                    |r, t| {
                        r.top(px(8. * (1. - t).powi(3)))
                            .opacity(1. - 0.65 * (1. - t).powi(2))
                    },
                ));
            }
            detail = detail
                .relative()
                .overflow_hidden()
                .child(self.landscape_tile(selected, a))
                .child(div().absolute().inset_0().bg(linear_gradient(
                    180.,
                    linear_color_stop(rgba(0x080c1630), 0.),
                    linear_color_stop(rgba(0x080c16db), 0.66),
                )))
                .child(symbol)
                .child(bold(name, 18., TEXT).max_w_full().truncate())
                .child(
                    row()
                        .rounded_full()
                        .px(px(11.))
                        .h(px(23.))
                        .bg(rgba(0xffffff12))
                        .child(label(shortcut, 12., b).font_family("Cascadia Mono")),
                )
                .child(
                    div()
                        .text_center()
                        .text_color(rgb(DIM))
                        .text_size(px(13.))
                        .line_height(px(18.))
                        .max_h(px(36.))
                        .overflow_hidden()
                        .child(summary),
                )
                .child(
                    button("launch-current")
                        .mt(px(7.))
                        .h(px(38.))
                        .px(px(25.))
                        .rounded_full()
                        .gap(px(12.))
                        .bg(rgb(a))
                        .child(bold(self.tr("Open"), 14., BG))
                        .child(glyph("\u{e751}").text_color(rgb(BG)))
                        .on_click(cx.listener(move |s, _, _, cx| s.select_hit(hit, cx))),
                );
        }
        let mut footer = row()
            .h(px(30.))
            .flex_shrink_0()
            .gap(px(10.))
            .child(label(
                self.tr("Arrow keys to select · Enter to open"),
                12.,
                DIM,
            ))
            .child(div().flex_1());
        if !math {
            let mut positions = row().gap(px(4.)).mr(px(10.));
            for rank in page * PAGE..((page + 1) * PAGE).min(hits.len()) {
                positions = positions.child(
                    button(("jump-result", rank))
                        .h(px(24.))
                        .px(px(2.))
                        .child(
                            div()
                                .rounded_full()
                                .h(px(5.))
                                .w(px(if rank == selected { 22. } else { 7. }))
                                .bg(rgb(if rank == selected { a } else { ACTIVE })),
                        )
                        .on_click(cx.listener(move |s, _, _, cx| {
                            s.tools.cursor = rank;
                            cx.notify()
                        })),
                );
            }
            footer = footer.child(positions).child(label(
                format!(
                    "{}  {}     ·     {} / {}",
                    hits.len(),
                    self.tr("Results"),
                    page + 1,
                    pages
                ),
                12.,
                DIM,
            ));
            for (i, step, code) in [(0usize, pages - 1, "\u{e76b}"), (1, 1, "\u{e76c}")] {
                footer = footer.child(
                    button(("result-page", i))
                        .rounded_full()
                        .size(px(28.))
                        .bg(rgb(CARD))
                        .child(glyph(code))
                        .on_click(cx.listener(move |s, _, _, cx| {
                            s.tools.cursor = (page + step) % pages * PAGE;
                            s.launcher_icons(cx);
                            cx.notify()
                        })),
                )
            }
        }
        col()
            .size_full()
            .gap(px(12.))
            .child(header)
            .child(tabs)
            .child(
                row()
                    .items_stretch()
                    .flex_1()
                    .min_h_0()
                    .gap(px(12.))
                    .child(grid)
                    .child(detail),
            )
            .child(footer)
    }
}
