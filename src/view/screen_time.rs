use super::*;
use crate::screen_time::{RETENTION, Report, shift};
const SEA: u32 = 0x77f0cf;
const SKY: u32 = 0x8bcaff;
const PINK: u32 = 0xf9a6c8;
const GOLD: u32 = 0xffc48c;
const INKS: [u32; 6] = [SEA, IRIS, SKY, GOLD, PINK, 0xaccf83];
fn duration(ms: u64) -> String {
    let m = ms / 60000;
    if m >= 60 {
        format!("{}h {:02}m", m / 60, m % 60)
    } else if m > 0 {
        format!("{m}m")
    } else {
        format!("{}s", ms / 1000)
    }
}
fn ring(r: &Report) -> impl IntoElement {
    let total = r.apps.iter().map(|(_, n)| *n).sum::<u64>().max(1);
    let parts: Vec<_> = r
        .apps
        .iter()
        .enumerate()
        .take(6)
        .map(|(i, (_, n))| (*n as f32 / total as f32, INKS[i]))
        .collect();
    canvas(
        |_, _, _| (),
        move |bounds, _, w, _| {
            let center = bounds.center();
            let draw = |a: f32, b: f32, ink: u32, w: &mut Window| {
                let mut path = PathBuilder::stroke(px(9.));
                for j in 0..=96 {
                    let t = (a + (b - a) * j as f32 / 96.) * std::f32::consts::TAU;
                    let p = center + point(px(48. * t.sin()), px(-48. * t.cos()));
                    if j == 0 {
                        path.move_to(p)
                    } else {
                        path.line_to(p)
                    }
                }
                if let Ok(p) = path.build() {
                    w.paint_path(p, rgb(ink))
                }
            };
            draw(0., 1., 0x30374c, w);
            let mut start = 0.;
            for &(size, ink) in &parts {
                draw(start, start + (size - 0.007).max(size * 0.65), ink, w);
                start += size;
            }
        },
    )
    .absolute()
    .inset_0()
}
impl Bar {
    pub(super) fn screen_time_panel(&self, cx: &mut Context<Self>) -> Div {
        let t = &self.tools.screen_time;
        let on = t.data.enabled && t.available();
        let head =
            row()
                .h(px(42.))
                .flex_shrink_0()
                .gap(px(10.))
                .child(bold(self.tr("Screen Time"), 25., TEXT).truncate())
                .child(div().flex_1())
                .child(
                    button("privacy-view")
                        .h(px(34.))
                        .px(px(13.))
                        .gap(px(7.))
                        .rounded_full()
                        .bg(rgb(LINE))
                        .child(glyph(if t.privacy { "\u{e72b}" } else { "\u{e72e}" }))
                        .child(bold(
                            self.tr(if t.privacy { "Overview" } else { "Privacy" }),
                            13.,
                            TEXT,
                        ))
                        .on_click(cx.listener(|bar, _, _, cx| {
                            let t = &mut bar.tools.screen_time;
                            t.privacy = !t.privacy;
                            t.confirm = false;
                            cx.notify()
                        })),
                )
                .child(
                    button("screen-toggle")
                        .rounded_full()
                        .h(px(35.))
                        .px(px(13.))
                        .gap(px(6.))
                        .bg(if on {
                            gradient(0x1d463f, 0x172b37)
                        } else {
                            gradient(SEA, SKY)
                        })
                        .child(
                            glyph(if on { "\u{e769}" } else { "\u{e768}" })
                                .text_color(rgb(if on { SEA } else { BG })),
                        )
                        .child(bold(
                            self.tr(if on { "Pause" } else { "Start tracking" }),
                            13.,
                            if on { SEA } else { BG },
                        ))
                        .on_click(cx.listener(|bar, _, _, cx| {
                            bar.tools.screen_time.toggle();
                            cx.notify()
                        })),
                );
        let mut body = col().size_full().gap(px(12.)).child(head);
        if !t.available() {
            return body.child(bold(
                self.tr("Tracking stopped. Local storage unavailable."),
                14.,
                GOLD,
            ));
        }
        if t.privacy {
            return body.child(self.time_privacy(cx));
        }
        let report = t.report();
        let date = if t.week {
            format!(
                "{} – {}",
                report.start.strftime("%d %b"),
                shift(report.start, 6).strftime("%d %b %Y")
            )
        } else {
            t.date.strftime("%d %b %Y").to_string()
        };
        let count = report.apps.len();
        let summary = row()
            .relative()
            .h(px(140.))
            .flex_shrink_0()
            .gap(px(20.))
            .px(px(21.))
            .rounded(px(18.))
            .overflow_hidden()
            .bg(rgb(CARD))
            .child(self.panorama(3))
            .child(
                row()
                    .relative()
                    .size(px(112.))
                    .flex_shrink_0()
                    .justify_center()
                    .child(ring(&report))
                    .child(
                        col()
                            .items_center()
                            .child(bold(count.to_string(), 23., TEXT))
                            .child(label(self.tr("apps"), 12., DIM)),
                    ),
            )
            .child(
                col()
                    .relative()
                    .min_w_0()
                    .flex_1()
                    .gap(px(4.))
                    .child(
                        row()
                            .gap(px(7.))
                            .child(div().size(px(7.)).rounded_full().bg(rgb(if on {
                                SEA
                            } else {
                                GOLD
                            })))
                            .child(bold(
                                self.tr(if on {
                                    "Tracking locally"
                                } else {
                                    "Tracking off"
                                }),
                                12.,
                                if on { SEA } else { GOLD },
                            )),
                    )
                    .child(bold(duration(report.total), 34., TEXT).truncate())
                    .child(
                        label(
                            t.selected.clone().unwrap_or_else(|| {
                                self.tr(if !on && count == 0 {
                                    "Start tracking to build your history"
                                } else {
                                    "All applications"
                                })
                                .to_owned()
                            }),
                            13.,
                            TEXT,
                        )
                        .truncate(),
                    ),
            )
            .child(
                col()
                    .relative()
                    .items_end()
                    .gap(px(12.))
                    .child(
                        row()
                            .rounded_full()
                            .p(px(4.))
                            .bg(rgba(0x080c1ae0))
                            .children([false, true].into_iter().map(|week| {
                                let active = t.week == week;
                                button(("period", week as usize))
                                    .px(px(16.))
                                    .h(px(29.))
                                    .rounded_full()
                                    .when(active, |b| b.bg(rgb(SEA)))
                                    .child(bold(
                                        self.tr(if week { "Weekly" } else { "Daily" }),
                                        13.,
                                        if active { BG } else { TEXT },
                                    ))
                                    .on_click(cx.listener(move |bar, _, _, cx| {
                                        bar.tools.screen_time.week = week;
                                        cx.notify()
                                    }))
                            })),
                    )
                    .child(
                        row()
                            .gap(px(7.))
                            .rounded_full()
                            .bg(rgba(0x080c1ad4))
                            .p(px(4.))
                            .child(
                                button("time-back")
                                    .size(px(26.))
                                    .rounded_full()
                                    .child(glyph("\u{e76b}"))
                                    .on_click(cx.listener(|bar, _, _, cx| {
                                        bar.tools.screen_time.move_by(-1);
                                        cx.notify()
                                    })),
                            )
                            .child(
                                button("time-today")
                                    .h(px(25.))
                                    .px(px(7.))
                                    .child(bold(date, 12., TEXT))
                                    .on_click(cx.listener(|bar, _, _, cx| {
                                        let t = &mut bar.tools.screen_time;
                                        t.date = t.today;
                                        cx.notify()
                                    })),
                            )
                            .child(
                                button("time-next")
                                    .size(px(26.))
                                    .rounded_full()
                                    .child(glyph("\u{e76c}"))
                                    .on_click(cx.listener(|bar, _, _, cx| {
                                        bar.tools.screen_time.move_by(1);
                                        cx.notify()
                                    })),
                            ),
                    ),
            );
        body = body.child(summary);
        body.child(
            row()
                .flex_1()
                .min_h_0()
                .items_stretch()
                .gap(px(12.))
                .child(self.time_graph(&report, cx))
                .child(self.time_rank(&report, cx)),
        )
    }

    fn time_graph(&self, r: &Report, cx: &mut Context<Self>) -> Div {
        let t = &self.tools.screen_time;
        let peak = r.bins.iter().copied().max().unwrap_or_default();
        let mut plot = row()
            .relative()
            .flex_1()
            .min_h_0()
            .items_stretch()
            .gap(px(if t.week { 10. } else { 4. }));
        for k in 0..5 {
            plot = plot.child(
                div()
                    .absolute()
                    .top(relative(k as f32 * 0.24))
                    .w_full()
                    .h(px(1.))
                    .bg(rgba(0xffffff13)),
            )
        }
        let mut labels = row().justify_between().when(t.week, |r| r.gap(px(10.)));
        for (i, &value) in r.bins.iter().enumerate() {
            let best = peak > 0 && value == peak;
            let ht = 0.93 * value as f32 / peak.max(1) as f32;
            let ink = if !t.week && t.hour == Some(i) {
                GOLD
            } else if best {
                SEA
            } else {
                super::motion::blend(SKY, IRIS, i as f32 / r.bins.len() as f32)
            };
            let week = t.week;
            let date = shift(r.start, i as i32);
            let height = col()
                .relative()
                .w_full()
                .h(relative(ht))
                .min_h(px(2.))
                .rounded(px(5.))
                .bg(if value == 0 {
                    gradient(0x39435a, 0x39435a)
                } else {
                    gradient(ink, super::motion::blend(ink, BG, 0.68))
                })
                .when(value > 0, |d| {
                    d.child(div().rounded_full().w_full().h(px(3.)).bg(rgb(ink)))
                });
            plot = plot.child(
                button(("time-bin", i))
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .items_end()
                    .rounded(px(6.))
                    .hover(|d| d.bg(rgba(0xffffff10)))
                    .child(height)
                    .on_click(cx.listener(move |bar, _, _, cx| {
                        let t = &mut bar.tools.screen_time;
                        if week && date >= t.oldest() && date <= t.today {
                            t.date = date;
                            t.week = false
                        } else if !week {
                            t.hour = if t.hour == Some(i) { None } else { Some(i) }
                        }
                        cx.notify()
                    })),
            );
            if week {
                labels = labels.child(
                    col()
                        .flex_1()
                        .min_w_0()
                        .items_center()
                        .gap(px(3.))
                        .child(bold(duration(value), 11., ink).truncate())
                        .child(label(
                            self.tr(["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"][i]),
                            12.,
                            if best { SEA } else { DIM },
                        )),
                )
            }
        }
        if !t.week {
            for h in ["00", "04", "08", "12", "16", "20", "24"] {
                labels = labels.child(label(h, 11., DIM))
            }
        }
        col()
            .flex_1()
            .min_w_0()
            .gap(px(12.))
            .p(px(18.))
            .rounded(px(18.))
            .bg(gradient(0x192338, 0x101324))
            .border_1()
            .border_color(rgba(0xffffff16))
            .child(
                row()
                    .justify_between()
                    .child(bold(
                        self.tr(if t.week { "By day" } else { "By hour" }),
                        16.,
                        TEXT,
                    ))
                    .child(bold(
                        format!("{}  {}", self.tr("Peak"), duration(peak)),
                        12.,
                        SEA,
                    )),
            )
            .child(plot)
            .child(labels)
            .child(
                label(
                    if t.week {
                        self.tr("Select a day to see its hours").to_owned()
                    } else if let Some(i) = t.hour {
                        format!("{i:02}:00 – {i:02}:59    ·    {}", duration(r.bins[i]))
                    } else {
                        self.tr("Select an hour for its total").to_owned()
                    },
                    12.,
                    DIM,
                )
                .truncate(),
            )
    }
    fn time_rank(&self, r: &Report, cx: &mut Context<Self>) -> Div {
        let t = &self.tools.screen_time;
        let mut list = col()
            .id("time-rank")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .gap(px(5.));
        let total = r.apps.iter().map(|(_, n)| *n).sum::<u64>().max(1);
        for (i, (name, n)) in r.apps.iter().enumerate() {
            let ink = INKS[i % 6];
            let selected = t.selected.as_ref() == Some(name);
            let id = name.clone();
            list = list.child(
                button(("time-app", i))
                    .h(px(49.))
                    .flex_shrink_0()
                    .gap(px(10.))
                    .px(px(8.))
                    .rounded(px(11.))
                    .when(selected, |d| d.bg(rgba((ink << 8) | 34)))
                    .child(
                        row()
                            .size(px(32.))
                            .rounded(px(10.))
                            .justify_center()
                            .bg(rgba((ink << 8) | 30))
                            .child(bold(
                                name.chars().take(1).collect::<String>().to_uppercase(),
                                15.,
                                ink,
                            )),
                    )
                    .child(
                        col()
                            .flex_1()
                            .min_w_0()
                            .gap(px(7.))
                            .child(
                                row()
                                    .gap(px(6.))
                                    .child(bold(name.clone(), 13., TEXT).flex_1().truncate())
                                    .child(label(duration(*n), 12., ink)),
                            )
                            .child(
                                div().w_full().h(px(4.)).rounded_full().bg(rgb(LINE)).child(
                                    div()
                                        .rounded_full()
                                        .h_full()
                                        .w(relative(*n as f32 / total as f32))
                                        .bg(rgb(ink)),
                                ),
                            ),
                    )
                    .on_click(cx.listener(move |bar, _, _, cx| {
                        bar.tools.screen_time.selected = (!selected).then(|| id.clone());
                        cx.notify()
                    })),
            )
        }
        if r.apps.is_empty() {
            list = list.child(label(self.tr("No usage in this period"), 13., DIM))
        }
        col()
            .w(relative(0.37))
            .p(px(14.))
            .gap(px(8.))
            .rounded(px(18.))
            .bg(rgb(CARD))
            .child(
                row()
                    .justify_between()
                    .child(bold(self.tr("Applications"), 15., TEXT))
                    .child(
                        button("all-time-apps")
                            .px(px(9.))
                            .h(px(27.))
                            .rounded_full()
                            .bg(rgb(LINE))
                            .child(label(self.tr("All"), 12., SEA))
                            .on_click(cx.listener(|bar, _, _, cx| {
                                bar.tools.screen_time.selected = None;
                                cx.notify()
                            })),
                    ),
            )
            .child(list)
    }

    fn time_privacy(&self, cx: &mut Context<Self>) -> Div {
        let t = &self.tools.screen_time;
        let mut choices = row().gap(px(7.));
        for days in RETENTION {
            let on = t.data.keep == days;
            choices = choices.child(
                button(("keep", days as usize))
                    .h(px(36.))
                    .flex_1()
                    .rounded(px(11.))
                    .bg(rgb(if on { SEA } else { LINE }))
                    .child(bold(
                        format!("{days} {}", self.tr("days")),
                        13.,
                        if on { BG } else { TEXT },
                    ))
                    .on_click(cx.listener(move |bar, _, _, cx| {
                        bar.tools.screen_time.retain(days);
                        cx.notify()
                    })),
            )
        }
        let mut apps = col()
            .id("exclude-scroll")
            .overflow_y_scroll()
            .min_h_0()
            .flex_1()
            .gap(px(6.));
        for (i, name) in t.names(&self.state.tasks).into_iter().enumerate() {
            let blocked = t.data.excluded.contains(&name);
            apps = apps.child(
                button(("exclude", i))
                    .px(px(12.))
                    .h(px(42.))
                    .flex_shrink_0()
                    .gap(px(8.))
                    .bg(rgba(0xffffff0a))
                    .child(
                        glyph(if blocked { "\u{e72e}" } else { "\u{e737}" })
                            .text_color(rgb(if blocked { GOLD } else { SEA })),
                    )
                    .child(bold(name.clone(), 13., TEXT).flex_1().truncate())
                    .child(label(
                        self.tr(if blocked { "Allow again" } else { "Exclude" }),
                        12.,
                        if blocked { GOLD } else { SKY },
                    ))
                    .on_click(cx.listener(move |bar, _, _, cx| {
                        bar.tools.screen_time.exclude(&name);
                        cx.notify()
                    })),
            )
        }
        let left=col().flex_1().min_w_0().gap(px(12.)).p(px(19.)).rounded(px(18.)).bg(gradient(0x182b39,0x101324))
 .child(row().gap(px(9.)).child(glyph("\u{e72e}").text_color(rgb(SEA))).child(bold(self.tr("Local history"),18.,TEXT)))
 .child(div().text_size(px(14.)).text_color(rgb(DIM)).child(self.tr("Only app names and hourly totals stay on this PC. Tracking skips RustBar and pauses after one idle minute.")))
 .child(bold(self.tr("Keep history for"),14.,TEXT)).child(choices)
 .child(div().text_size(px(12.)).text_color(rgb(DIM)).child(self.tr("Shortening retention permanently removes older days.")))
 .child(div().flex_1())
 .child(div().text_size(px(13.)).text_color(rgb(DIM)).child(self.tr("Clearing history stops tracking and keeps your exclusions.")))
 .child(row().gap(px(8.)).when(t.confirm,|r|r.child(button("cancel-clear").h(px(36.)).px(px(10.)).child(label(self.tr("Cancel"),13.,TEXT)).on_click(cx.listener(|bar,_,_,cx|{bar.tools.screen_time.confirm=false;cx.notify()}))))
 .child(button("clear-usage").flex_1().gap(px(7.)).h(px(38.)).bg(rgba(0xff9ec726)).child(glyph("\u{e74d}").text_color(rgb(PINK))).child(bold(self.tr(if t.confirm{"Confirm deletion"}else{"Clear history"}),13.,PINK))
 .on_click(cx.listener(|bar,_,_,cx|{bar.tools.screen_time.clear();cx.notify()}))));
        let right=col().flex_1().min_w_0().gap(px(11.)).p(px(18.)).rounded(px(18.)).bg(rgb(CARD))
 .child(bold(self.tr("App exclusions"),18.,TEXT))
 .child(div().text_size(px(13.)).text_color(rgb(DIM)).child(self.tr("Excluding an app erases its history and prevents new entries. Apps with the same name share one rule.")))
 .child(apps);
        row()
            .flex_1()
            .min_h_0()
            .items_stretch()
            .gap(px(14.))
            .child(left)
            .child(right)
    }
}
