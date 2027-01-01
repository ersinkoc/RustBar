use super::*;
use crate::utilities::{Count, Edit, GROUPS};
const SEA: u32 = 0x75edcf;
const SKY: u32 = 0x8bc4ff;
const GOLD: u32 = 0xffcb85;
const ROSE: u32 = 0xffa4bd;
fn timer(left: u64) -> String {
    format!("{:02}:{:02}:{:02}", left / 3600, left / 60 % 60, left % 60)
}
fn dial(percent: f32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, w, _| {
            let center = bounds.center();
            for i in 0..72 {
                let turn = i as f32 / 72.;
                let angle = turn * std::f32::consts::TAU;
                let p = |r| center + point(px(r * angle.sin()), px(-r * angle.cos()));
                let mut mark = PathBuilder::stroke(px(if i % 6 == 0 { 3. } else { 2. }));
                mark.move_to(p(if i % 6 == 0 { 43. } else { 47. }));
                mark.line_to(p(54.));
                if let Ok(path) = mark.build() {
                    let ink = super::motion::blend(SEA, SKY, turn);
                    w.paint_path(
                        path,
                        rgba((ink << 8) | if turn < percent { 245 } else { 52 }),
                    )
                }
            }
        },
    )
    .absolute()
    .inset_0()
}
impl Bar {
    pub(super) fn awake_chip(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let left = self.tools.utilities.left();
        button("awake-chip")
            .w(px(79.))
            .flex_shrink_0()
            .gap(px(5.))
            .rounded_full()
            .h(px(32.))
            .bg(gradient(0x173b40, 0x1a283e))
            .child(glyph("\u{e706}").text_color(rgb(SEA)))
            .child(bold(format!("{}m", left.div_ceil(60)), 12., TEXT))
            .on_click(cx.listener(|bar, _, _, cx| {
                bar.tools.utilities.stop();
                cx.notify()
            }))
    }
    pub(super) fn converter(&self, body: Div, index: usize, cx: &mut Context<Self>) -> Div {
        let u = &self.tools.utilities;
        let group = &GROUPS[u.group];
        let result = u.result();
        let mut line = row().gap(px(6.)).h(px(96.));
        for source in [true, false] {
            let ink = if source { SKY } else { SEA };
            let unit = group.units[if source { u.from } else { u.to }].0;
            let value = if source {
                u.input.clone()
            } else {
                result.clone().unwrap_or_else(|| "—".into())
            };
            let id = index * 2 + source as usize;
            line = line.child(
                col()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .rounded(px(15.))
                    .border_1()
                    .border_color(rgba((ink << 8) | 68))
                    .bg(gradient(super::motion::blend(BG, ink, 0.12), 0x0c1121))
                    .p(px(9.))
                    .justify_between()
                    .child(
                        button(("choose-unit", id))
                            .h(px(28.))
                            .gap(px(6.))
                            .px(px(8.))
                            .rounded_full()
                            .bg(rgba((ink << 8) | 26))
                            .child(bold(unit, 14., ink))
                            .child(glyph("\u{e70d}").text_color(rgb(ink)).text_size(px(11.)))
                            .on_click(cx.listener(move |bar, _, _, cx| {
                                bar.edit_utility(Edit::Units(source), cx)
                            })),
                    )
                    .child(
                        button(("unit-number", id))
                            .gap(px(4.))
                            .h(px(42.))
                            .child(
                                bold(
                                    value.clone(),
                                    if value.len() > 10 { 15. } else { 22. },
                                    TEXT,
                                )
                                .flex_1()
                                .truncate(),
                            )
                            .child(
                                glyph(if source { "\u{e70f}" } else { "\u{e8c8}" })
                                    .text_color(rgb(ink))
                                    .text_size(px(12.)),
                            )
                            .on_click(cx.listener(move |bar, _, _, cx| {
                                if source {
                                    bar.edit_utility(Edit::Number, cx)
                                } else if let Some(value) = bar.tools.utilities.result() {
                                    cx.write_to_clipboard(ClipboardItem::new_string(value));
                                    bar.note(bar.tr("Copied").into());
                                    cx.notify()
                                }
                            })),
                    ),
            );
            if source {
                line = line.child(
                    button(("swap", index))
                        .size(px(31.))
                        .rounded_full()
                        .bg(rgb(SEA))
                        .child(glyph("\u{e8ab}").text_color(rgb(BG)))
                        .on_click(cx.listener(|bar, _, _, cx| {
                            bar.tools.utilities.swap();
                            cx.notify()
                        })),
                )
            }
        }
        body.child(
            row()
                .gap(px(7.))
                .child(glyph("\u{e8ef}").text_color(rgb(SKY)))
                .child(bold(self.tr(group.name), 14., TEXT))
                .child(div().flex_1())
                .child(label(
                    format!("{} {}", GROUPS.len(), self.tr("categories")),
                    12.,
                    DIM,
                )),
        )
        .child(line)
        .child(label(self.tr("Select a unit to change category"), 12., DIM).truncate())
    }
    pub(super) fn counter_card(&self, body: Div, index: usize, cx: &mut Context<Self>) -> Div {
        let u = &self.tools.utilities;
        let c = &u.count;
        let mut stats = row().gap(px(6.));
        for (name, value, color) in [
            ("Words", c.words, SEA),
            ("Characters", c.characters, SKY),
            ("Lines", c.lines, IRIS),
            ("Read · min", c.minutes, GOLD),
        ] {
            stats = stats.child(
                col()
                    .flex_1()
                    .min_w_0()
                    .px(px(7.))
                    .py(px(6.))
                    .gap(px(1.))
                    .rounded(px(11.))
                    .bg(rgba(0x070b1a77))
                    .child(bold(value.to_string(), 19., color).truncate())
                    .child(label(self.tr(name), 11., DIM).truncate()),
            )
        }
        body.child(
            button(("counter-open", index))
                .h(px(53.))
                .w_full()
                .gap(px(9.))
                .px(px(12.))
                .rounded(px(12.))
                .bg(rgba(0xffffff0e))
                .child(glyph("\u{e8bd}").text_color(rgb(SEA)))
                .child(
                    label(
                        if u.text.is_empty() {
                            self.tr("Type or paste text").to_owned()
                        } else {
                            u.text
                                .lines()
                                .next()
                                .unwrap_or("")
                                .chars()
                                .take(100)
                                .collect()
                        },
                        14.,
                        TEXT,
                    )
                    .flex_1()
                    .truncate(),
                )
                .child(glyph("\u{e70f}").text_size(px(13.)).text_color(rgb(SEA)))
                .on_click(cx.listener(|bar, _, _, cx| bar.edit_utility(Edit::Text, cx))),
        )
        .child(stats)
        .child(
            row()
                .gap(px(7.))
                .child(glyph("\u{e72e}").text_color(rgb(DIM)).text_size(px(12.)))
                .child(label(self.tr("Session only"), 12., DIM).flex_1())
                .child(
                    button(("counter-clear", index))
                        .h(px(28.))
                        .px(px(8.))
                        .child(bold(self.tr("Clear"), 12., TEXT))
                        .on_click(cx.listener(|bar, _, _, cx| {
                            bar.tools.utilities.leave();
                            cx.notify()
                        })),
                )
                .child(
                    button(("paste-words", index))
                        .gap(px(5.))
                        .h(px(28.))
                        .px(px(11.))
                        .rounded_full()
                        .bg(rgba(0x75edcf24))
                        .child(glyph("\u{e77f}").text_color(rgb(SEA)).text_size(px(12.)))
                        .child(bold(self.tr("Paste"), 12., SEA))
                        .on_click(cx.listener(|bar, _, _, cx| {
                            if let Some(text) = cx.read_from_clipboard().and_then(|v| v.text()) {
                                if text.len() <= 65536 {
                                    let u = &mut bar.tools.utilities;
                                    u.text = text;
                                    u.count = Count::of(&u.text)
                                } else {
                                    bar.note(bar.tr("Input too long").into())
                                }
                            } else {
                                bar.note(bar.tr("No clipboard text").into())
                            }
                            cx.notify()
                        })),
                ),
        )
    }

    pub(super) fn awake_card(&self, index: usize, cx: &mut Context<Self>) -> Div {
        let u = &self.tools.utilities;
        let left = u.left();
        let active = left > 0;
        let remaining = if active {
            left
        } else {
            u64::from(u.minutes) * 60
        };
        let until = jiff::Timestamp::now().as_second() + remaining as i64;
        let finish = if u.demo {
            "16:45".into()
        } else {
            jiff::Timestamp::from_second(until)
                .unwrap()
                .to_zoned_datetime(jiff::tz::TimeZone::system())
                .strftime("%H:%M")
                .to_string()
        };
        let progress = remaining as f32 / (u.minutes as f32 * 60.);
        let mut choices = row().gap(px(5.));
        for (j, m) in [15, 30, 60, 90, 120].into_iter().enumerate() {
            let on = m == u.minutes;
            choices = choices.child(
                button(("minutes", index * 5 + j))
                    .h(px(30.))
                    .flex_1()
                    .rounded(px(9.))
                    .bg(rgb(if on { SEA } else { 0x222b43 }))
                    .child(bold(format!("{m}m"), 12., if on { BG } else { TEXT }))
                    .on_click(cx.listener(move |bar, _, _, cx| {
                        if bar.tools.utilities.end.is_none() {
                            bar.tools.utilities.minutes = m;
                            cx.notify()
                        }
                    })),
            )
        }
        let color = if active { SEA } else { GOLD };
        let control = col()
            .relative()
            .flex_1()
            .min_w_0()
            .gap(px(9.))
            .child(
                row()
                    .gap(px(7.))
                    .child(div().rounded_full().size(px(7.)).bg(rgb(color)))
                    .child(bold(
                        self.tr(if active { "Awake until" } else { "Ends at" }),
                        13.,
                        color,
                    ))
                    .child(bold(finish, 14., TEXT))
                    .child(div().flex_1())
                    .when(!active, |r| {
                        r.child(
                            button(("custom", index))
                                .px(px(10.))
                                .h(px(26.))
                                .rounded_full()
                                .bg(rgba(0xffffff21))
                                .child(label(self.tr("Custom"), 12., TEXT))
                                .on_click(cx.listener(|bar, _, _, cx| {
                                    bar.edit_utility(Edit::Duration, cx)
                                })),
                        )
                    }),
            )
            .child(bold(timer(remaining), 28., TEXT).font_family("Cascadia Mono"))
            .when(!active, |c| c.child(choices))
            .when(active, |c| {
                c.child(
                    div()
                        .w_full()
                        .h(px(6.))
                        .rounded_full()
                        .bg(rgba(0xffffff22))
                        .child(
                            div()
                                .w(relative(progress.min(1.)))
                                .rounded_full()
                                .h_full()
                                .bg(gradient(SEA, SKY)),
                        ),
                )
            })
            .child(
                row()
                    .gap(px(6.))
                    .child(
                        button(("with-display", index))
                            .h(px(32.))
                            .gap(px(6.))
                            .px(px(6.))
                            .child(
                                glyph(if u.screen { "\u{e73a}" } else { "\u{e739}" })
                                    .text_color(rgb(SKY)),
                            )
                            .child(label(self.tr("Keep display on"), 12., TEXT))
                            .on_click(cx.listener(|bar, _, _, cx| {
                                let u = &mut bar.tools.utilities;
                                if u.end.is_none() {
                                    u.screen = !u.screen;
                                    cx.notify()
                                }
                            })),
                    )
                    .child(div().flex_1())
                    .child(
                        button(("awake-start", index))
                            .h(px(33.))
                            .gap(px(7.))
                            .px(px(14.))
                            .rounded_full()
                            .bg(if active {
                                gradient(ROSE, GOLD)
                            } else {
                                gradient(SEA, SKY)
                            })
                            .child(
                                glyph(if active { "\u{e71a}" } else { "\u{e768}" })
                                    .text_color(rgb(BG)),
                            )
                            .child(bold(
                                self.tr(if active { "Stop" } else { "Start" }),
                                13.,
                                BG,
                            ))
                            .on_click(cx.listener(|bar, _, _, cx| {
                                let u = &mut bar.tools.utilities;
                                if u.end.is_some() {
                                    u.stop()
                                } else if !u.demo && !u.start() {
                                    bar.note(bar.tr("Power request failed").into())
                                }
                                cx.notify()
                            })),
                    ),
            );
        row()
            .relative()
            .flex_1()
            .min_h_0()
            .rounded(px(18.))
            .overflow_hidden()
            .bg(rgb(BG))
            .child(self.panorama(3))
            .child(
                row()
                    .id(("awake-area", index))
                    .relative()
                    .size_full()
                    .overflow_x_scroll()
                    .px(px(14.))
                    .gap(px(20.))
                    .child(control.min_w(px(258.)).max_w(px(428.)))
                    .when(
                        self.prefs.boards[self.workspace.index]
                            .widths
                            .get(index)
                            .is_some_and(|n| *n > 1),
                        |r| {
                            r.child(div().flex_1()).child(
                                row()
                                    .relative()
                                    .flex_shrink_0()
                                    .size(px(122.))
                                    .mr(px(14.))
                                    .rounded_full()
                                    .bg(rgba(0x080e1fc9))
                                    .justify_center()
                                    .child(dial(progress))
                                    .child(
                                        col()
                                            .items_center()
                                            .gap(px(4.))
                                            .child(
                                                glyph("\u{e706}")
                                                    .text_size(px(23.))
                                                    .text_color(rgb(color)),
                                            )
                                            .child(bold(
                                                format!("{} min", remaining.div_ceil(60)),
                                                13.,
                                                TEXT,
                                            )),
                                    ),
                            )
                        },
                    ),
            )
    }
    pub(super) fn utility_editor(&self, edit: Edit, cx: &mut Context<Self>) -> Div {
        let u = &self.tools.utilities;
        let title = match edit {
            Edit::Text => "Word counter",
            Edit::Number => "Enter a number",
            Edit::Duration => "Minutes · 1 to 720",
            Edit::Units(true) => "Convert from",
            Edit::Units(false) => "Convert to",
        };
        let head = row()
            .gap(px(10.))
            .h(px(45.))
            .child(
                button("tool-back")
                    .size(px(34.))
                    .rounded_full()
                    .bg(rgb(LINE))
                    .child(glyph("\u{e72b}"))
                    .on_click(cx.listener(|bar, _, _, cx| {
                        bar.tools.utilities.edit = None;
                        bar.tools.utilities.draft.clear();
                        cx.notify()
                    })),
            )
            .child(bold(self.tr(title), 22., TEXT))
            .child(div().flex_1())
            .when_some(u.error, |r, key| r.child(label(self.tr(key), 13., ROSE)))
            .when(!matches!(edit, Edit::Units(_)), |r| {
                r.child(
                    button("erase-draft")
                        .px(px(12.))
                        .h(px(34.))
                        .child(label(self.tr("Clear"), 13., TEXT))
                        .on_click(cx.listener(|bar, _, _, cx| {
                            bar.tools.utilities.draft.clear();
                            cx.notify()
                        })),
                )
                .child(
                    button("apply-draft")
                        .h(px(35.))
                        .px(px(17.))
                        .rounded_full()
                        .bg(rgb(SEA))
                        .child(bold(self.tr("Done"), 13., BG))
                        .on_click(cx.listener(|bar, _, _, cx| {
                            bar.tools.utilities.accept();
                            cx.notify()
                        })),
                )
            });
        let mut body = col().size_full().gap(px(12.)).child(head);
        if let Edit::Units(source) = edit {
            let mut list = col()
                .id("units")
                .overflow_y_scroll()
                .min_h_0()
                .flex_1()
                .gap(px(8.));
            for (g, group) in GROUPS.iter().enumerate() {
                let mut line = row()
                    .flex_shrink_0()
                    .rounded(px(12.))
                    .bg(rgb(CARD))
                    .p(px(9.))
                    .gap(px(7.))
                    .flex_wrap()
                    .child(
                        bold(self.tr(group.name), 14., [SEA, SKY, GOLD, IRIS][g % 4]).w(px(108.)),
                    );
                for (i, (unit, _)) in group.units.iter().enumerate() {
                    let selected = g == u.group && i == if source { u.from } else { u.to };
                    line = line.child(
                        button(("unit", g * 16 + i))
                            .px(px(13.))
                            .h(px(31.))
                            .rounded(px(9.))
                            .bg(rgb(if selected { SEA } else { LINE }))
                            .child(bold(*unit, 13., if selected { BG } else { TEXT }))
                            .on_click(cx.listener(move |bar, _, _, cx| {
                                bar.tools.utilities.choose(g, i, source);
                                cx.notify()
                            })),
                    )
                }
                list = list.child(line)
            }
            return body.child(list);
        }
        if edit == Edit::Text {
            let n = Count::of(&u.draft);
            body = body.child(
                row()
                    .gap(px(16.))
                    .child(bold(format!("{} {}", n.words, self.tr("Words")), 15., SEA))
                    .child(label(
                        format!("{} {}", n.characters, self.tr("Characters")),
                        14.,
                        SKY,
                    ))
                    .child(label(
                        format!("{} {}", n.lines, self.tr("Lines")),
                        14.,
                        IRIS,
                    ))
                    .child(label(format!("{} min", n.minutes), 14., GOLD)),
            )
        }
        body.child(
            col()
                .id("draft-scroll")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .rounded(px(18.))
                .border_1()
                .border_color(rgb(SEA))
                .bg(gradient(0x182439, BG))
                .p(px(20.))
                .child(
                    div()
                        .text_size(px(if edit == Edit::Text { 16. } else { 32. }))
                        .child(format!("{}│", u.draft)),
                ),
        )
        .child(label(
            self.tr(if edit == Edit::Text {
                "Ctrl+V to paste · Ctrl+Enter to finish · Esc to cancel"
            } else {
                "Enter to finish · Esc to cancel"
            }),
            13.,
            DIM,
        ))
    }
}
