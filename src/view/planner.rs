use super::*;
use crate::{
    planner::{self, Item, Repeat},
    screen_time::shift,
};
const SEA: u32 = 0x77edcd;
const GOLD: u32 = 0xffc284;
const SKY: u32 = 0x91caff;
const PINK: u32 = 0xffacc7;
const DAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
impl Bar {
    pub(super) fn habits(&self, body: Div, index: usize, cx: &mut Context<Self>) -> Div {
        let today = self.tools.planner.time().0;
        let habits = &self.prefs.planner.habits;
        let mut rows = col()
            .id(("habit-list", index))
            .gap(px(5.))
            .flex_1()
            .min_h_0()
            .overflow_y_scroll();
        for (i, h) in habits.iter().enumerate() {
            let color = [SEA, SKY, GOLD, IRIS][i % 4];
            let mut line = row()
                .gap(px(4.))
                .h(px(37.))
                .flex_shrink_0()
                .child(
                    button(("edit-habit", index * 16 + i))
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .justify_start()
                        .child(bold(h.name.clone(), 13., TEXT).truncate())
                        .on_click(cx.listener(move |bar, _, _, cx| {
                            bar.planner_edit(Item::Habit(Some(i)), cx)
                        })),
                )
                .child(bold(format!("{}d", h.streak(today)), 12., color).mr(px(4.)));
            for j in 0..7 {
                let d = shift(today, j - 6).to_string();
                let done = h.days.contains(&d);
                line = line.child(
                    button(("habit-day", index * 100 + i * 7 + j as usize))
                        .w(px(19.))
                        .h(px(24.))
                        .rounded(px(6.))
                        .bg(if done {
                            gradient(color, super::motion::blend(color, BG, 0.28))
                        } else {
                            Background::from(rgba(0xffffff14))
                        })
                        .when(j == 6, |b| b.border_1().border_color(rgb(color)))
                        .when(done, |b| {
                            b.child(glyph("\u{e73e}").text_size(px(10.)).text_color(rgb(BG)))
                        })
                        .on_click(cx.listener(move |bar, _, _, cx| {
                            bar.change_planner(
                                |p| {
                                    let days = &mut p.habits[i].days;
                                    if !days.remove(&d) {
                                        days.insert(d.clone());
                                    }
                                },
                                cx,
                            )
                        })),
                )
            }
            rows = rows.child(line)
        }
        if habits.is_empty() {
            rows = rows.child(
                label(self.tr("Check in daily to start a streak"), 13., DIM)
                    .mt(px(18.))
                    .truncate(),
            )
        }
        let mut head = row()
            .gap(px(4.))
            .h(px(24.))
            .child(label(self.tr("Streak"), 12., DIM).flex_1());
        for j in 0..7 {
            let day = planner::day_index(shift(today, j - 6));
            head = head.child(row().w(px(19.)).justify_center().child(bold(
                self.tr(DAYS[day]).chars().take(1).collect::<String>(),
                11.,
                if j == 6 { SEA } else { DIM },
            )))
        }
        body.child(head).child(rows).child(
            row()
                .justify_between()
                .h(px(29.))
                .child(label(format!("{} / 12", habits.len()), 12., DIM))
                .when(habits.len() < 12, |r| {
                    r.child(
                        button(("new-habit", index))
                            .h_full()
                            .gap(px(7.))
                            .px(px(10.))
                            .rounded_full()
                            .bg(rgba(0x7ff8df20))
                            .child(glyph("\u{e710}").text_size(px(11.)).text_color(rgb(SEA)))
                            .child(bold(self.tr("Add habit"), 12., SEA))
                            .on_click(
                                cx.listener(|bar, _, _, cx| {
                                    bar.planner_edit(Item::Habit(None), cx)
                                }),
                            ),
                    )
                }),
        )
    }
    pub(super) fn three_tasks(&self, body: Div, index: usize, cx: &mut Context<Self>) -> Div {
        let today = shift(self.tools.planner.time().0, self.tools.planner.offset);
        let entries = self.prefs.planner.tasks.get(&today.to_string());
        let n = entries.map_or(0, |tasks| tasks.iter().filter(|t| t.done).count());
        let mut body = body.child(
            row()
                .gap(px(8.))
                .child(
                    button(("prior-day", index))
                        .size(px(23.))
                        .rounded_full()
                        .bg(rgba(0xffffff12))
                        .child(glyph("\u{e76b}").text_size(px(11.)))
                        .on_click(cx.listener(|b, _, _, cx| {
                            b.tools.planner.offset = (b.tools.planner.offset - 1).max(-29);
                            cx.notify()
                        })),
                )
                .child(
                    button(("today", index))
                        .h(px(23.))
                        .child(bold(today.strftime("%d %b").to_string(), 13., TEXT))
                        .on_click(cx.listener(|b, _, _, cx| {
                            b.tools.planner.offset = 0;
                            cx.notify()
                        })),
                )
                .child(
                    button(("next-day", index))
                        .size(px(23.))
                        .rounded_full()
                        .bg(rgba(0xffffff12))
                        .child(glyph("\u{e76c}").text_size(px(11.)))
                        .on_click(cx.listener(|b, _, _, cx| {
                            b.tools.planner.offset = (b.tools.planner.offset + 1).min(0);
                            cx.notify()
                        })),
                )
                .child(div().flex_1())
                .child(label(format!("{n} / 3"), 13., SEA))
                .children((0..3).map(move |i| {
                    div().w(px(22.)).h(px(5.)).rounded_full().bg(rgb(if i < n {
                        SEA
                    } else {
                        LINE
                    }))
                })),
        );
        for i in 0..3 {
            let item = entries.map(|v| &v[i]);
            let text = item.map_or("", |t| t.text.as_str());
            let empty = text.is_empty();
            let done = item.is_some_and(|t| t.done);
            let color = [SEA, SKY, IRIS][i];
            let id = index * 3 + i;
            body =
                body.child(
                    row()
                        .h(px(42.))
                        .gap(px(10.))
                        .px(px(9.))
                        .rounded(px(12.))
                        .bg(rgba(0x080c1a72))
                        .child(
                            button(("daily-check", id))
                                .size(px(25.))
                                .rounded_full()
                                .border_1()
                                .border_color(rgb(color))
                                .when(done, |d| d.bg(rgb(color)))
                                .child(
                                    glyph(if done {
                                        "\u{e73e}"
                                    } else if empty {
                                        "\u{e710}"
                                    } else {
                                        "\u{ecca}"
                                    })
                                    .text_size(px(12.))
                                    .text_color(rgb(if done { BG } else { color })),
                                )
                                .on_click(cx.listener(move |bar, _, _, cx| {
                                    if empty {
                                        bar.planner_edit(Item::Task(today, i), cx)
                                    } else {
                                        bar.change_planner(
                                            |p| {
                                                p.tasks.entry(today.to_string()).or_default()[i]
                                                    .done = !done
                                            },
                                            cx,
                                        )
                                    }
                                })),
                        )
                        .child(
                            button(("daily-task", id))
                                .h_full()
                                .flex_1()
                                .min_w_0()
                                .gap(px(9.))
                                .justify_start()
                                .child(label(format!("0{}", i + 1), 12., color))
                                .child(
                                    bold(
                                        if empty {
                                            self.tr("Add priority").into()
                                        } else {
                                            text.to_owned()
                                        },
                                        13.,
                                        if done || empty { DIM } else { TEXT },
                                    )
                                    .flex_1()
                                    .truncate(),
                                )
                                .child(glyph("\u{e70f}").text_size(px(12.)).text_color(rgb(DIM)))
                                .on_click(cx.listener(move |bar, _, _, cx| {
                                    bar.planner_edit(Item::Task(today, i), cx)
                                })),
                        ),
                )
        }
        body
    }

    pub(super) fn workday(&self, index: usize, cx: &mut Context<Self>) -> Div {
        let p = &self.prefs.planner;
        let (date, now) = self.tools.planner.time();
        let (status, elapsed, total) = p.progress(date, now);
        let percent = f32::from(elapsed) / f32::from(total.max(1));
        let mut rail = row().gap(px(3.)).w_full().h(px(26.));
        for i in 0..36 {
            let done = (i as f32) < percent * 36.;
            rail = rail.child(
                div()
                    .flex_1()
                    .rounded_full()
                    .h(px(if i % 6 == 0 { 24. } else { 15. }))
                    .bg(if done {
                        rgb(super::motion::blend(GOLD, SEA, i as f32 / 36.)).into()
                    } else {
                        Background::from(rgba(0xffffff34))
                    }),
            )
        }
        col()
            .relative()
            .flex_1()
            .rounded(px(18.))
            .overflow_hidden()
            .bg(rgb(BG))
            .child(self.panorama(1))
            .child(
                col()
                    .relative()
                    .size_full()
                    .p(px(15.))
                    .justify_between()
                    .child(
                        row()
                            .gap(px(9.))
                            .child(glyph("\u{e823}").text_color(rgb(GOLD)))
                            .child(bold(self.tr(status), 13., TEXT))
                            .child(div().flex_1())
                            .child(
                                button(("hours", index))
                                    .rounded_full()
                                    .bg(rgba(0x0b1021c9))
                                    .size(px(30.))
                                    .child(glyph("\u{e70f}"))
                                    .on_click(cx.listener(|bar, _, _, cx| {
                                        bar.planner_edit(Item::Hours, cx)
                                    })),
                            ),
                    )
                    .child(
                        row()
                            .gap(px(12.))
                            .child(bold(format!("{}%", (percent * 100.) as u16), 31., SEA))
                            .when(status == "In progress", |r| {
                                r.child(label(
                                    format!(
                                        "{}  {}",
                                        planner::hm(total - elapsed),
                                        self.tr("remaining")
                                    ),
                                    13.,
                                    TEXT,
                                ))
                            }),
                    )
                    .child(rail)
                    .child(
                        row()
                            .justify_between()
                            .child(bold(planner::hm(p.start), 12., TEXT))
                            .child(bold(planner::hm(now), 12., GOLD))
                            .child(bold(planner::hm(p.end), 12., TEXT)),
                    ),
            )
    }
    pub(super) fn bills(&self, body: Div, index: usize, cx: &mut Context<Self>) -> Div {
        let today = self.tools.planner.time().0;
        let all = self.tools.planner.all;
        let rows = self.prefs.planner.due(today, all);
        let mut list = col()
            .id(("bills", index))
            .flex_1()
            .min_h_0()
            .gap(px(5.))
            .overflow_y_scroll();
        if rows.is_empty() {
            list = list.child(
                label(self.tr("Nothing due in the next 30 days"), 13., DIM)
                    .mt(px(16.))
                    .truncate(),
            )
        }
        for (i, b) in rows {
            let Ok(d) = b.due.parse::<jiff::civil::Date>() else {
                continue;
            };
            let color = if b.paid {
                DIM
            } else if d < today {
                PINK
            } else if d == today {
                GOLD
            } else {
                SKY
            };
            let label_date = if b.paid {
                self.tr("Paid").into()
            } else if d == today {
                self.tr("Today").into()
            } else {
                d.strftime("%d %b").to_string()
            };
            let id = index * 100 + i;
            list = list.child(
                row()
                    .h(px(41.))
                    .flex_shrink_0()
                    .gap(px(8.))
                    .rounded(px(10.))
                    .px(px(6.))
                    .bg(rgba(0x070b183f))
                    .child(
                        button(("bill-edit", id))
                            .h_full()
                            .gap(px(9.))
                            .flex_1()
                            .min_w_0()
                            .justify_start()
                            .child(
                                row()
                                    .w(px(59.))
                                    .h(px(27.))
                                    .rounded(px(8.))
                                    .justify_center()
                                    .bg(rgba((color << 8) | 32))
                                    .child(bold(label_date, 12., color)),
                            )
                            .child(
                                col()
                                    .flex_1()
                                    .min_w_0()
                                    .child(bold(b.name.clone(), 13., TEXT).truncate())
                                    .child(
                                        label(
                                            self.tr(if !b.paid && d < today {
                                                "Overdue"
                                            } else {
                                                b.repeat.title()
                                            }),
                                            11.,
                                            color,
                                        )
                                        .truncate(),
                                    ),
                            )
                            .child(bold(b.amount.clone(), 13., TEXT).max_w(px(86.)).truncate())
                            .on_click(cx.listener(move |bar, _, _, cx| {
                                bar.planner_edit(Item::Bill(Some(i)), cx)
                            })),
                    )
                    .child(
                        button(("bill-paid", id))
                            .rounded_full()
                            .size(px(27.))
                            .bg(rgba(0x78edc620))
                            .child(
                                glyph(if b.paid { "\u{e7a7}" } else { "\u{e73e}" })
                                    .text_color(rgb(SEA)),
                            )
                            .on_click(cx.listener(move |bar, _, _, cx| bar.settle_bill(i, cx))),
                    ),
            )
        }
        body.child(list).child(
            row()
                .justify_between()
                .h(px(30.))
                .child(
                    button(("bill-filter", index))
                        .h_full()
                        .px(px(8.))
                        .gap(px(5.))
                        .child(glyph("\u{e71c}").text_size(px(12.)))
                        .child(label(
                            self.tr(if all {
                                "Show upcoming"
                            } else {
                                "30 days · View all"
                            }),
                            12.,
                            TEXT,
                        ))
                        .on_click(cx.listener(|bar, _, _, cx| {
                            bar.tools.planner.all = !bar.tools.planner.all;
                            cx.notify()
                        })),
                )
                .child(
                    button(("add-bill", index))
                        .rounded_full()
                        .px(px(12.))
                        .gap(px(5.))
                        .h_full()
                        .bg(rgba(0xffc28423))
                        .child(glyph("\u{e710}").text_size(px(11.)).text_color(rgb(GOLD)))
                        .child(bold(self.tr("Add bill"), 12., GOLD))
                        .on_click(
                            cx.listener(|bar, _, _, cx| bar.planner_edit(Item::Bill(None), cx)),
                        ),
                ),
        )
    }

    pub(super) fn planner_form(&self, d: &planner::Draft, cx: &mut Context<Self>) -> Div {
        let mut fields = col()
            .gap(px(12.))
            .p(px(20.))
            .flex_1()
            .min_w_0()
            .rounded(px(20.))
            .bg(gradient(0x1e253b, BG))
            .border_1()
            .border_color(rgba(0xffffff21));
        for (i, key) in d.labels().iter().enumerate() {
            let active = i == d.cursor;
            let text = if active {
                format!("{}│", d.values[i])
            } else {
                d.values[i].clone()
            };
            fields = fields.child(
                col()
                    .gap(px(5.))
                    .child(bold(self.tr(key), 12., if active { SEA } else { DIM }))
                    .child(
                        button(("planner-input", i))
                            .justify_start()
                            .h(px(42.))
                            .px(px(12.))
                            .bg(rgb(0x0b1020))
                            .border_1()
                            .border_color(rgb(if active { SEA } else { LINE }))
                            .child(label(text, 15., TEXT).truncate())
                            .on_click(cx.listener(move |bar, _, _, cx| {
                                if let Some(d) = &mut bar.tools.planner.draft {
                                    d.cursor = i;
                                    d.remove = false;
                                }
                                cx.notify()
                            })),
                    ),
            )
        }
        if matches!(d.item, Item::Bill(_)) {
            let mut choices = row().gap(px(7.));
            for (i, option) in [Repeat::Once, Repeat::Monthly, Repeat::Yearly]
                .into_iter()
                .enumerate()
            {
                let active = option == d.repeat;
                choices = choices.child(
                    button(("repeat", i))
                        .h(px(36.))
                        .flex_1()
                        .bg(rgb(if active { GOLD } else { LINE }))
                        .child(bold(
                            self.tr(option.title()),
                            13.,
                            if active { BG } else { TEXT },
                        ))
                        .on_click(cx.listener(move |bar, _, _, cx| {
                            if let Some(d) = &mut bar.tools.planner.draft {
                                d.repeat = option;
                                d.remove = false
                            }
                            cx.notify()
                        })),
                )
            }
            fields = fields.child(choices)
        }
        if matches!(d.item, Item::Hours) {
            let mut days = row().gap(px(5.));
            for (i, day) in DAYS.iter().enumerate() {
                let on = d.weekdays[i];
                days = days.child(
                    button(("weekday", i))
                        .flex_1()
                        .h(px(36.))
                        .bg(rgb(if on { SEA } else { LINE }))
                        .child(bold(self.tr(day), 12., if on { BG } else { DIM }))
                        .on_click(cx.listener(move |bar, _, _, cx| {
                            if let Some(d) = &mut bar.tools.planner.draft {
                                d.weekdays[i] = !d.weekdays[i]
                            }
                            cx.notify()
                        })),
                )
            }
            fields = fields.child(days)
        }
        let hint = match d.item {
            Item::Bill(_) => {
                "Check a bill to mark it paid or advance one renewal. No payment is sent."
            }
            Item::Hours => {
                "Choose the days your shift starts. An earlier end time means the next day."
            }
            Item::Habit(_) => {
                "Check any of the last seven days. A streak stays active until today ends."
            }
            Item::Task(..) => {
                "Pick three priorities for the day. Tomorrow starts with a fresh list."
            }
        };
        let side = col()
            .relative()
            .w(relative(0.38))
            .p(px(24.))
            .rounded(px(18.))
            .overflow_hidden()
            .bg(rgb(BG))
            .child(self.panorama(3))
            .child(
                col()
                    .relative()
                    .size_full()
                    .gap(px(13.))
                    .child(glyph("\u{e787}").text_size(px(32.)).text_color(rgb(SEA)))
                    .child(bold(self.tr("Daily Planner"), 14., SEA))
                    .child(bold(self.tr(d.title()), 24., TEXT).truncate())
                    .child(
                        div()
                            .text_size(px(14.))
                            .text_color(rgb(TEXT))
                            .child(self.tr(hint)),
                    )
                    .child(div().flex_1())
                    .child(label("Tab   /   Enter   /   Esc", 13., TEXT)),
            );
        fields = fields
            .child(div().flex_1())
            .when_some(d.error, |c, e| c.child(label(self.tr(e), 13., PINK)))
            .child(
                row()
                    .gap(px(7.))
                    .when(d.existing(), |r| {
                        r.child(
                            button("delete-entry")
                                .h(px(36.))
                                .px(px(8.))
                                .child(label(
                                    self.tr(if d.remove {
                                        "Confirm removal"
                                    } else {
                                        "Remove"
                                    }),
                                    12.,
                                    PINK,
                                ))
                                .on_click(cx.listener(|bar, _, _, cx| {
                                    if let Some(d) = &mut bar.tools.planner.draft {
                                        if d.remove {
                                            bar.commit_planner()
                                        } else {
                                            d.remove = true
                                        }
                                    }
                                    cx.notify()
                                })),
                        )
                    })
                    .child(div().flex_1())
                    .child(
                        button("cancel-planner")
                            .h(px(36.))
                            .px(px(11.))
                            .child(label(self.tr("Cancel"), 13., TEXT))
                            .on_click(cx.listener(|bar, _, _, cx| {
                                bar.tools.planner.draft = None;
                                cx.notify()
                            })),
                    )
                    .child(
                        button("save-planner")
                            .h(px(36.))
                            .px(px(20.))
                            .bg(rgb(SEA))
                            .child(bold(self.tr("Save"), 13., BG))
                            .on_click(cx.listener(|bar, _, _, cx| {
                                if let Some(d) = &mut bar.tools.planner.draft {
                                    d.remove = false
                                }
                                bar.commit_planner();
                                cx.notify()
                            })),
                    ),
            );
        row()
            .size_full()
            .items_stretch()
            .gap(px(14.))
            .child(side)
            .child(fields)
    }
}
