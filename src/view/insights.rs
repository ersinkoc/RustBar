use super::*;
use crate::insights::{self, Health, SERVICES};

const MINT: u32 = 0x75edcb;
const GOLD: u32 = 0xffbc86;
const BLUE: u32 = 0x86bfff;
const ROSE: u32 = 0xff899f;

fn compact(n: u64) -> String {
    for (x, u) in [(1_000_000_000, "B"), (1_000_000, "M"), (1_000, "k")] {
        if n >= x {
            return format!("{:.1}{u}", n as f64 / x as f64);
        }
    }
    n.to_string()
}
fn exact(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',')
        }
        out.push(c)
    }
    out
}
fn link(url: String) -> impl Fn(&ClickEvent, &mut Window, &mut App) {
    move |_, _, cx| cx.open_url(&url)
}
impl Bar {
    fn fetch_control(&self, i: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        let s = self.tools.insights.states[i];
        let wait = s.wait(i);
        let name = if s.busy {
            self.tr("Loading").to_string()
        } else if wait > 0 {
            format!("{wait}s")
        } else if s.failed {
            self.tr("Retry").into()
        } else if s.checked.is_some() {
            self.tr("Refresh").into()
        } else if i < 4 {
            self.tr("Read via gh").into()
        } else {
            self.tr("Load").into()
        };
        let available = !s.busy
            && wait == 0
            && (i != 0 || self.tools.actions.repo.is_some())
            && (i != 4 || insights::package(&self.tools.insights.input));
        button(("insight-load", i))
            .px(px(10.))
            .h(px(27.))
            .rounded_full()
            .gap(px(5.))
            .bg(rgba(0xffffff15))
            .child(
                glyph("\u{e72c}")
                    .text_size(px(11.))
                    .text_color(rgb(if available { MINT } else { DIM })),
            )
            .child(bold(name, 11., if available { TEXT } else { DIM }))
            .when(available, |r| {
                r.on_click(cx.listener(move |bar, _, _, cx| {
                    if i == 5 {
                        bar.read_insights(&[5, 6, 7], cx)
                    } else {
                        bar.read_insights(&[i], cx)
                    }
                }))
            })
    }
    fn stamp(&self, i: usize) -> Div {
        let s = self.tools.insights.states[i];
        let age = s.age().map(|n| format!("{n}m")).unwrap_or_default();
        let status = if s.failed {
            if s.checked.is_some() {
                "Stale"
            } else {
                "Unavailable"
            }
        } else if s.checked.is_some() {
            "Age"
        } else {
            "Not loaded"
        };
        label(
            format!("{} {age}", self.tr(status)),
            11.,
            if s.failed { GOLD } else { DIM },
        )
        .truncate()
    }
    pub(super) fn insights_panel(&self, cx: &mut Context<Self>) -> Div {
        let b = &self.tools.insights;
        let repo = self.tools.actions.repo.clone();
        let header = row()
            .h(px(39.))
            .gap(px(12.))
            .flex_shrink_0()
            .child(
                button("dev-back")
                    .size(px(34.))
                    .rounded_full()
                    .bg(rgb(CARD))
                    .child(glyph("\u{e72b}"))
                    .on_click(cx.listener(|bar, _, _, cx| {
                        bar.tools.insights.leave();
                        cx.notify()
                    })),
            )
            .child(bold(self.tr("Developer insights"), 23., TEXT))
            .child(div().flex_1())
            .child(label(self.tr("Manual refresh"), 12., DIM))
            .child(
                button("forget-insights")
                    .px(px(11.))
                    .h(px(29.))
                    .rounded_full()
                    .bg(rgb(CARD))
                    .gap(px(6.))
                    .child(glyph("\u{e74d}").text_color(rgb(GOLD)))
                    .child(bold(self.tr("Clear"), 12., TEXT))
                    .on_click(cx.listener(|bar, _, _, cx| {
                        bar.tools.insights.leave();
                        bar.tools.insights.enter();
                        cx.notify()
                    })),
            );
        let mut project = card()
            .relative()
            .flex_1()
            .min_w_0()
            .gap(px(11.))
            .overflow_hidden()
            .bg(gradient(0x382f59, 0x151932))
            .border_color(rgba(0xcab5ff55))
            .child(crate::art::contours(IRIS, 2))
            .child(
                row()
                    .relative()
                    .gap(px(8.))
                    .child(glyph("\u{e8ab}").text_color(rgb(IRIS)))
                    .child(bold("GitHub", 15., TEXT))
                    .child(self.stamp(0))
                    .child(div().flex_1())
                    .child(self.fetch_control(0, cx)),
            );
        if let Some(name) = repo {
            project = project.child(
                button("repo-link")
                    .relative()
                    .justify_start()
                    .gap(px(7.))
                    .child(bold(name.clone(), 20., TEXT).truncate())
                    .child(glyph("\u{e8a7}").text_color(rgb(IRIS)))
                    .on_click(link(format!("https://github.com/{name}"))),
            );
            if let Some(r) = &b.repo {
                let mut metrics = row().relative().gap(px(6.)).flex_1().items_stretch();
                for (name, n, color) in [
                    ("Stars", r.stargazers_count, GOLD),
                    ("Forks", r.forks_count, MINT),
                    ("Watching", r.subscribers_count, IRIS),
                    ("Open", r.open_issues_count, BLUE),
                ] {
                    metrics = metrics.child(
                        col()
                            .flex_1()
                            .min_w_0()
                            .justify_center()
                            .items_center()
                            .gap(px(4.))
                            .rounded(px(13.))
                            .bg(rgba(0x090c20b8))
                            .child(bold(compact(n), 20., color))
                            .child(label(self.tr(name), 11., TEXT).truncate()),
                    )
                }
                project = project.child(metrics).child(
                    label(self.tr("Open includes issues and pull requests"), 11., DIM)
                        .relative()
                        .truncate(),
                );
            } else {
                project = project.child(
                    label(
                        self.tr(if b.states[0].failed {
                            "Offline or no access. Check GitHub CLI sign-in."
                        } else {
                            "Read repository statistics using GitHub CLI."
                        }),
                        13.,
                        DIM,
                    )
                    .relative()
                    .truncate(),
                )
            }
        } else {
            project = project.child(
                label(self.tr("Select a project with a GitHub origin"), 14., TEXT).relative(),
            )
        }
        let mut graph = card()
            .relative()
            .w(relative(0.54))
            .gap(px(7.))
            .bg(gradient(0x18283c, 0x101a2b))
            .border_color(rgba(0x8be4dd45));
        graph = graph.child(
            row()
                .gap(px(8.))
                .child(bold("npm", 19., ROSE))
                .child(
                    button("package-edit")
                        .justify_start()
                        .gap(px(7.))
                        .rounded(px(9.))
                        .flex_1()
                        .min_w_0()
                        .h(px(28.))
                        .px(px(10.))
                        .bg(rgb(BG))
                        .child(glyph("\u{e721}").text_color(rgb(DIM)).text_size(px(12.)))
                        .child(
                            label(
                                if b.input.is_empty() {
                                    self.tr("Package name").into()
                                } else {
                                    b.input.clone()
                                },
                                13.,
                                if insights::package(&b.input) {
                                    TEXT
                                } else {
                                    ROSE
                                },
                            )
                            .truncate(),
                        )
                        .when(b.editing, |r| {
                            r.child(div().w(px(1.)).h(px(13.)).bg(rgb(MINT)))
                        })
                        .on_click(cx.listener(|bar, _, _, cx| {
                            bar.tools.insights.input.clear();
                            bar.tools.insights.editing = true;
                            cx.notify()
                        })),
                )
                .child(self.stamp(4))
                .child(self.fetch_control(4, cx)),
        );
        if let Some(t) = &b.trend {
            let peak = t
                .downloads
                .iter()
                .map(|d| d.downloads)
                .max()
                .unwrap_or(1)
                .max(1);
            let selected = b.hover.or(b.point);
            let point = selected.and_then(|i| t.downloads.get(i));
            graph = graph.child(
                row()
                    .gap(px(9.))
                    .child(bold(
                        point.map_or_else(|| compact(t.total()), |d| exact(d.downloads)),
                        22.,
                        TEXT,
                    ))
                    .child(label(
                        point.map_or_else(|| self.tr("28 days").into(), |d| d.day.clone()),
                        12.,
                        DIM,
                    ))
                    .child(
                        button("npm-link")
                            .min_w_0()
                            .flex_1()
                            .child(label(t.package.clone(), 12., BLUE).truncate())
                            .on_click(link(format!("https://www.npmjs.com/package/{}", t.package))),
                    )
                    .when_some(t.change(), |r, x| {
                        r.child(bold(
                            format!("{x:+.1}% {}", self.tr("vs last week")),
                            11.,
                            if x >= 0. { MINT } else { ROSE },
                        ))
                    }),
            );
            let mut bars = row().items_end().gap(px(4.)).flex_1().min_h_0();
            for (i, d) in t.downloads.iter().enumerate() {
                let color = if selected == Some(i) {
                    GOLD
                } else if i < 21 {
                    BLUE
                } else {
                    MINT
                };
                let height = d.downloads as f32 / peak as f32;
                let mark = div()
                    .rounded(px(4.))
                    .w_full()
                    .h(relative(height))
                    .bg(gradient(color, motion::blend(color, BG, 0.65)));
                let mark = if self.motion_allowed() {
                    mark.with_animation(
                        ("download-appear", i),
                        Animation::new(std::time::Duration::from_millis(220 + i as u64 * 9)),
                        move |d, p| d.h(relative(height * (1. - (1. - p).powi(3)))),
                    )
                    .into_any_element()
                } else {
                    mark.into_any_element()
                };
                bars = bars.child(
                    button(("day", i))
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .items_end()
                        .rounded(px(4.))
                        .child(mark)
                        .on_hover(cx.listener(move |bar, on: &bool, _, cx| {
                            let value = &mut bar.tools.insights.hover;
                            if *on {
                                *value = Some(i)
                            } else if *value == Some(i) {
                                *value = None
                            }
                            cx.notify()
                        }))
                        .on_click(cx.listener(move |bar, _, _, cx| {
                            let v = &mut bar.tools.insights.point;
                            *v = (*v != Some(i)).then_some(i);
                            cx.notify()
                        })),
                );
            }
            graph = graph.child(bars).child(row().justify_between().children(
                [0, 7, 14, 21, 27].map(|i| label(t.downloads[i].day[5..].to_string(), 10., DIM)),
            ));
        } else {
            graph = graph.child(
                col()
                    .flex_1()
                    .justify_center()
                    .items_center()
                    .gap(px(8.))
                    .child(glyph("\u{e9d9}").text_color(rgb(MINT)).text_size(px(30.)))
                    .child(label(
                        self.tr(if b.states[4].failed {
                            "Offline or package unavailable"
                        } else {
                            "Type a public package name and press Enter"
                        }),
                        13.,
                        DIM,
                    )),
            )
        }
        let mut tabs = row()
            .gap(px(5.))
            .child(bold(self.tr("My queue"), 16., TEXT))
            .child(div().w(px(6.)));
        for (i, key) in ["Reviews", "My PRs", "Issues"].iter().enumerate() {
            let color = [MINT, IRIS, GOLD][i];
            let count = b.queues[i]
                .as_ref()
                .map(|q| format!("  {}", q.total_count))
                .unwrap_or_default();
            tabs = tabs.child(
                button(("work-filter", i))
                    .px(px(9.))
                    .h(px(27.))
                    .rounded_full()
                    .bg(if b.kind == i {
                        rgba((color << 8) | 40)
                    } else {
                        rgba(0x080c1955)
                    })
                    .child(bold(
                        format!("{}{count}", self.tr(key)),
                        12.,
                        if b.kind == i { color } else { DIM },
                    ))
                    .on_click(cx.listener(move |bar, _, _, cx| {
                        bar.tools.insights.kind = i;
                        cx.notify()
                    })),
            );
        }
        let slot = 1 + b.kind;
        tabs = tabs
            .child(div().flex_1())
            .child(self.stamp(slot))
            .child(self.fetch_control(slot, cx));
        let mut queue = card().flex_1().min_w_0().gap(px(10.)).child(tabs);
        if let Some(q) = &b.queues[b.kind] {
            let mut list = col()
                .id(("insight-items", b.kind))
                .min_h_0()
                .flex_1()
                .gap(px(6.))
                .overflow_y_scroll();
            if q.incomplete_results {
                list = list.child(label(self.tr("Partial results"), 12., GOLD))
            }
            if q.items.is_empty() {
                list = list.child(label(self.tr("All caught up"), 15., MINT))
            }
            for (i, item) in q.items.iter().enumerate() {
                let Some((path, n)) = item.target(b.kind) else {
                    continue;
                };
                let color = [MINT, IRIS, GOLD][b.kind];
                list = list.child(
                    button(("work-item", i))
                        .justify_start()
                        .w_full()
                        .h(px(46.))
                        .flex_shrink_0()
                        .rounded(px(11.))
                        .gap(px(10.))
                        .px(px(11.))
                        .bg(rgb(BG))
                        .child(
                            glyph(if b.kind == 2 { "\u{e946}" } else { "\u{e8ab}" })
                                .text_color(rgb(color)),
                        )
                        .child(
                            col()
                                .flex_1()
                                .min_w_0()
                                .child(bold(item.title.clone(), 13., TEXT).truncate())
                                .child(label(path.to_string(), 11., DIM).truncate()),
                        )
                        .child(label(format!("#{n}"), 12., color))
                        .child(glyph("\u{e8a7}").text_color(rgb(DIM)).text_size(px(13.)))
                        .on_click(link(item.html_url.clone())),
                );
            }
            queue = queue.child(list)
        } else {
            queue = queue.child(
                col()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .gap(px(8.))
                    .child(glyph("\u{e8f1}").text_size(px(31.)).text_color(rgb(IRIS)))
                    .child(label(
                        self.tr(if b.states[slot].failed {
                            "Offline or no access. Check GitHub CLI sign-in."
                        } else {
                            [
                                "Open review requests across your repositories",
                                "Open pull requests assigned to you",
                                "Open issues assigned to you",
                            ][b.kind]
                        }),
                        13.,
                        DIM,
                    )),
            )
        }
        let mut services = card().w(relative(0.33)).gap(px(8.)).child(
            row()
                .justify_between()
                .child(bold(self.tr("Service status"), 16., TEXT))
                .child(self.fetch_control(5, cx)),
        );
        for (i, (name, host)) in SERVICES.into_iter().enumerate() {
            let (text, color) = match b.status[i] {
                Some(Health::Up) => ("Operational", MINT),
                Some(Health::Minor) => ("Degraded", GOLD),
                Some(Health::Maintenance) => ("Maintenance", BLUE),
                Some(Health::Major) => ("Major outage", ROSE),
                Some(Health::Critical) => ("Critical", ROSE),
                None => ("Unknown", DIM),
            };
            let c = if b.states[5 + i].failed { DIM } else { color };
            services = services.child(
                button(("health", i))
                    .flex_1()
                    .min_h_0()
                    .rounded(px(14.))
                    .gap(px(9.))
                    .px(px(10.))
                    .bg(gradient(motion::blend(BG, c, 0.12), BG))
                    .child(
                        row()
                            .justify_center()
                            .size(px(22.))
                            .rounded_full()
                            .bg(rgba((c << 8) | 35))
                            .child(div().size(px(8.)).rounded_full().bg(rgb(c))),
                    )
                    .child(
                        col()
                            .flex_1()
                            .min_w_0()
                            .child(bold(name, 14., TEXT))
                            .child(self.stamp(5 + i)),
                    )
                    .child(label(self.tr(text), 12., c))
                    .child(glyph("\u{e8a7}").text_size(px(12.)).text_color(rgb(DIM)))
                    .on_click(link(host.into())),
            );
        }
        col()
            .size_full()
            .gap(px(12.))
            .child(header)
            .child(
                row()
                    .items_stretch()
                    .gap(px(12.))
                    .h(px(207.))
                    .flex_shrink_0()
                    .child(project)
                    .child(graph),
            )
            .child(
                row()
                    .items_stretch()
                    .gap(px(12.))
                    .flex_1()
                    .min_h_0()
                    .child(queue)
                    .child(services),
            )
    }
}
