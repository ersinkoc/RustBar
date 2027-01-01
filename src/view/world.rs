use super::*;
use crate::{
    planner::{Item, hm},
    screen_time::shift,
    world,
};
const SEA: u32 = 0x77edcd;
const GOLD: u32 = 0xffc284;
const SKY: u32 = 0x91caff;
const COLORS: [u32; 6] = [SEA, SKY, GOLD, IRIS, 0xff9cbb, 0xb6df88];

fn face(minutes: u16, color: u32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let center = bounds.center();
            let pt = |turn: f32, radius: f32| {
                let a = turn * std::f32::consts::TAU;
                center + point(px(radius * a.sin()), px(-radius * a.cos()))
            };
            for i in 0..60 {
                let major = i % 5 == 0;
                let mut mark = PathBuilder::stroke(px(if major { 1.8 } else { 0.7 }));
                mark.move_to(pt(i as f32 / 60., if major { 28. } else { 31. }));
                mark.line_to(pt(i as f32 / 60., 33.));
                if let Ok(p) = mark.build() {
                    window.paint_path(p, rgba((color << 8) | if major { 210 } else { 97 }))
                }
            }
            for (turn, length, weight, ink) in [
                (minutes as f32 / 720., 16., 3., TEXT),
                (minutes as f32 / 60., 25., 2., color),
            ] {
                let mut hand = PathBuilder::stroke(px(weight));
                hand.move_to(pt(turn, -4.));
                hand.line_to(pt(turn, length));
                if let Ok(p) = hand.build() {
                    window.paint_path(p, rgb(ink))
                }
            }
            window.paint_quad(
                fill(
                    Bounds::new(center - point(px(3.), px(3.)), size(px(6.), px(6.))),
                    rgb(color),
                )
                .corner_radii(px(3.)),
            );
        },
    )
    .size_full()
}
fn days(day: i16, total: i16) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let width = f32::from(bounds.size.width) / 53.;
            for n in 0..total {
                let x = f32::from(n / 7) * width;
                let y = f32::from(n % 7) * 7.;
                let ink = if n + 1 == day {
                    rgb(GOLD).into()
                } else if n < day {
                    Background::from(rgb(super::motion::blend(
                        SKY,
                        SEA,
                        f32::from(n) / f32::from(day),
                    )))
                } else {
                    Background::from(rgba(0xffffff32))
                };
                window.paint_quad(
                    fill(
                        Bounds::new(
                            bounds.origin + point(px(x), px(y)),
                            size(px((width - 2.).max(1.)), px(5.)),
                        ),
                        ink,
                    )
                    .corner_radii(px(1.5)),
                );
            }
        },
    )
    .w_full()
    .h(px(48.))
}

impl Bar {
    pub(super) fn clocks(&self, body: Div, index: usize, cx: &mut Context<Self>) -> Div {
        let state = &self.tools.world;
        let now = state.now();
        let date = world::stamp(now, &state.home()).0;
        let mut line = row()
            .id(("clock-strip", index))
            .gap(px(7.))
            .items_stretch()
            .flex_1()
            .min_h_0()
            .overflow_x_scroll();
        for (i, p) in state.places.iter().enumerate() {
            let color = COLORS[i];
            let (day, minute) = world::stamp(now, &p.zone);
            let at = now.to_zoned_datetime(p.zone.clone());
            line = line.child(
                col()
                    .min_w(px(95.))
                    .flex_1()
                    .items_center()
                    .justify_between()
                    .py(px(6.))
                    .rounded(px(13.))
                    .bg(gradient(super::motion::blend(BG, color, 0.12), 0x0b1021))
                    .child(bold(p.name.clone(), 12., TEXT).max_w(px(90.)).truncate())
                    .child(
                        div()
                            .size(px(69.))
                            .rounded_full()
                            .bg(rgba(0x050c1aa1))
                            .child(face(minute, color)),
                    )
                    .child(bold(hm(minute), 17., color).font_family("Cascadia Mono"))
                    .child(label(
                        format!(
                            "{}{}",
                            at.strftime("%:z"),
                            if day > date {
                                " +1"
                            } else if day < date {
                                " −1"
                            } else {
                                ""
                            }
                        ),
                        11.,
                        DIM,
                    )),
            );
        }
        body.gap(px(6.)).child(line).child(
            row()
                .justify_between()
                .h(px(25.))
                .child(label(date.strftime("%a  %d %b").to_string(), 12., DIM))
                .child(
                    button(("change-cities", index))
                        .h_full()
                        .gap(px(6.))
                        .px(px(11.))
                        .rounded_full()
                        .bg(rgba(0xffffff12))
                        .child(glyph("\u{e774}").text_size(px(13.)).text_color(rgb(SEA)))
                        .child(bold(self.tr("Cities"), 12., SEA))
                        .on_click(cx.listener(|bar, _, _, cx| bar.show_zones(cx))),
                ),
        )
    }
    pub(super) fn year_card(&self) -> Div {
        let world = &self.tools.world;
        let (date, f) = world::year(world.now(), &world.home());
        let day = date.day_of_year();
        let total = date.days_in_year();
        col()
            .relative()
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .rounded(px(18.))
            .bg(rgb(BG))
            .child(self.panorama(0))
            .child(
                col()
                    .relative()
                    .size_full()
                    .p(px(14.))
                    .justify_between()
                    .child(
                        row()
                            .gap(px(8.))
                            .child(bold(date.year().to_string(), 20., TEXT))
                            .child(div().flex_1())
                            .child(bold(format!("{:.2}%", (f * 100.).min(99.99)), 26., SEA)),
                    )
                    .child(days(day, total))
                    .child(
                        row()
                            .justify_between()
                            .child(label(
                                format!("{} {day} / {total}", self.tr("Day")),
                                12.,
                                TEXT,
                            ))
                            .child(label(
                                format!("{} {}", total - day, self.tr("days left")),
                                12.,
                                GOLD,
                            )),
                    ),
            )
    }

    pub(super) fn overlap(&self, body: Div, index: usize, cx: &mut Context<Self>) -> Div {
        let w = &self.tools.world;
        let Some(chart) = &w.chart else {
            return body.justify_center().child(label(
                self.tr(if w.loading { "Checking" } else { "Unavailable" }),
                14.,
                DIM,
            ));
        };
        let today = world::stamp(w.now(), &w.home()).0;
        let day = shift(today, w.offset);
        let mut head = row().h(px(28.)).gap(px(7.)).flex_shrink_0();
        for step in [-1, 0, 1] {
            head = head.child(
                button(("overlap-nav", index * 3 + (step + 1) as usize))
                    .rounded_full()
                    .h_full()
                    .px(px(7.))
                    .bg(rgba(0xffffff12))
                    .when(step == 0, |r| {
                        r.child(bold(day.strftime("%a  %d %b").to_string(), 12., TEXT))
                    })
                    .when(step != 0, |r| {
                        r.child(
                            glyph(if step < 0 { "\u{e76b}" } else { "\u{e76c}" })
                                .text_size(px(11.)),
                        )
                    })
                    .on_click(cx.listener(move |bar, _, _, cx| {
                        let w = &mut bar.tools.world;
                        w.offset = if step == 0 {
                            0
                        } else {
                            (w.offset + step).clamp(-7, 14)
                        };
                        bar.world_tick(cx);
                        cx.notify()
                    })),
            )
        }
        let count = chart.common.len();
        let selected = chart.common.get(w.slot).copied();
        let label_text = if let Some((a, b)) = selected {
            format!(
                "{}  ·  {} min",
                chart.range((a, b), &w.home()),
                (b - a) / 60
            )
        } else {
            self.tr("No shared hours").into()
        };
        head = head
            .child(div().flex_1())
            .child(
                button(("slot", index))
                    .px(px(10.))
                    .h_full()
                    .rounded_full()
                    .bg(rgba(0x76f2cb1f))
                    .child(
                        bold(label_text, 12., if selected.is_some() { SEA } else { GOLD })
                            .truncate(),
                    )
                    .when(count > 1, |r| {
                        r.child(label(format!("  {}/{count} ›", w.slot + 1), 12., TEXT))
                    })
                    .on_click(cx.listener(move |bar, _, _, cx| {
                        bar.tools.world.slot = (bar.tools.world.slot + 1) % count.max(1);
                        cx.notify()
                    })),
            )
            .child(
                button(("shift-settings", index))
                    .size(px(27.))
                    .bg(rgb(LINE))
                    .child(glyph("\u{e70f}"))
                    .on_click(cx.listener(|bar, _, _, cx| bar.planner_edit(Item::Hours, cx))),
            )
            .child(
                button(("overlap-zones", index))
                    .size(px(27.))
                    .bg(rgb(LINE))
                    .child(glyph("\u{e774}"))
                    .on_click(cx.listener(|bar, _, _, cx| bar.show_zones(cx))),
            );
        let mut rows = col()
            .id(("overlap-strip", index))
            .flex_1()
            .min_h_0()
            .gap(px(3.))
            .overflow_y_scroll();
        let scale = |v: i64| (v - chart.start) as f32 / (chart.end - chart.start) as f32;
        let now = w.now().as_second();
        for (i, p) in w.places.iter().enumerate() {
            let color = COLORS[i];
            let mut track = div()
                .flex_1()
                .h(px(17.))
                .relative()
                .rounded(px(5.))
                .bg(rgba(0x080d208f))
                .overflow_hidden();
            for j in 1..24 {
                track = track.child(
                    div()
                        .absolute()
                        .left(relative(j as f32 / 24.))
                        .h_full()
                        .w(px(1.))
                        .bg(rgba(if j % 6 == 0 { 0xffffff38 } else { 0xffffff10 })),
                )
            }
            for &(a, b) in &chart.rows[i] {
                track = track.child(
                    div()
                        .absolute()
                        .left(relative(scale(a)))
                        .w(relative(scale(b) - scale(a)))
                        .h_full()
                        .rounded(px(5.))
                        .bg(rgba((color << 8) | 115)),
                )
            }
            if let Some((a, b)) = selected {
                track = track.child(
                    div()
                        .absolute()
                        .left(relative(scale(a)))
                        .w(relative(scale(b) - scale(a)))
                        .h_full()
                        .rounded(px(3.))
                        .bg(gradient(SEA, SKY)),
                );
            }
            if (chart.start..chart.end).contains(&now) {
                track = track.child(
                    div()
                        .absolute()
                        .left(relative(scale(now)))
                        .h_full()
                        .w(px(2.))
                        .bg(rgb(0xffffff)),
                );
            }
            let detail = selected.map_or_else(|| "—".into(), |pair| chart.range(pair, &p.zone));
            rows = rows.child(
                row()
                    .gap(px(8.))
                    .h(px(24.))
                    .flex_shrink_0()
                    .child(div().rounded_full().size(px(6.)).bg(rgb(color)))
                    .child(bold(p.name.clone(), 12., TEXT).w(px(90.)).truncate())
                    .child(track)
                    .child(label(detail, 12., color).w(px(115.)).text_right()),
            )
        }
        body.gap(px(6.)).child(head).child(rows).child(
            row()
                .gap(px(7.))
                .child(div().size(px(8.)).rounded(px(2.)).bg(rgb(SEA)))
                .child(label(self.tr("Shared window"), 11., SEA))
                .child(div().flex_1())
                .child(
                    label(
                        format!(
                            "{}–{}  ·  {}",
                            hm(self.prefs.planner.start),
                            hm(self.prefs.planner.end),
                            self.tr("Local hours in each city")
                        ),
                        11.,
                        DIM,
                    )
                    .truncate(),
                ),
        )
    }
    pub(super) fn zone_picker(&self, cx: &mut Context<Self>) -> Div {
        let w = &self.tools.world;
        let now = w.now();
        let query = w.search.trim().to_lowercase();
        let home = w.home();
        let mut list = col()
            .id("world-zones")
            .min_h_0()
            .flex_1()
            .overflow_y_scroll()
            .gap(px(6.));
        let mut found = 0;
        for (i, id) in world::ZONES
            .iter()
            .enumerate()
            .filter(|(_, name)| name.to_lowercase().replace('_', " ").contains(&query))
            .take(60)
        {
            let Ok(zone) = jiff::tz::TimeZone::get(id) else {
                continue;
            };
            if zone == home {
                continue;
            }
            found += 1;
            let selected = self.prefs.zones.contains(id);
            let at = now.to_zoned_datetime(zone);
            let target = id.clone();
            list = list.child(
                button(("zone", i))
                    .px(px(14.))
                    .gap(px(12.))
                    .rounded(px(12.))
                    .h(px(49.))
                    .flex_shrink_0()
                    .bg(rgba(if selected { 0x74efd125 } else { 0xffffff0d }))
                    .child(
                        glyph(if selected { "\u{e73e}" } else { "\u{e710}" })
                            .text_color(rgb(if selected { SEA } else { DIM })),
                    )
                    .child(bold(world::city(id), 14., TEXT).flex_1().truncate())
                    .child(label(id.clone(), 12., DIM).max_w(px(220.)).truncate())
                    .child(bold(at.strftime("%H:%M   %:z").to_string(), 13., SKY))
                    .on_click(cx.listener(move |bar, _, _, cx| bar.zone_choice(&target, cx))),
            )
        }
        if found == 0 {
            list = list.child(label(self.tr("No matching time zones"), 14., DIM))
        }
        let mut rail = col()
            .relative()
            .size_full()
            .gap(px(11.))
            .p(px(19.))
            .child(glyph("\u{e774}").text_size(px(30.)).text_color(rgb(SEA)))
            .child(bold(self.tr("World clocks"), 23., TEXT))
            .child(label(
                format!("{} / {}", self.prefs.zones.len(), world::LIMIT),
                13.,
                SEA,
            ));
        for (i, id) in self.prefs.zones.iter().enumerate() {
            let target = id.clone();
            rail = rail.child(
                button(("remove-zone", i))
                    .h(px(41.))
                    .rounded(px(11.))
                    .px(px(10.))
                    .bg(rgba(0x0c1323ce))
                    .child(bold(world::city(id), 14., TEXT).flex_1().truncate())
                    .child(glyph("\u{e711}").text_size(px(12.)).text_color(rgb(GOLD)))
                    .on_click(cx.listener(move |bar, _, _, cx| bar.zone_choice(&target, cx))),
            )
        }
        rail = rail.child(div().flex_1()).child(
            button("zone-done")
                .rounded_full()
                .h(px(38.))
                .bg(gradient(SEA, SKY))
                .child(bold(self.tr("Done"), 14., BG))
                .on_click(cx.listener(|bar, _, _, cx| {
                    bar.tools.world.close();
                    bar.world_tick(cx);
                    cx.notify()
                })),
        );
        row()
            .size_full()
            .items_stretch()
            .gap(px(16.))
            .child(
                col()
                    .relative()
                    .w(relative(0.31))
                    .rounded(px(18.))
                    .overflow_hidden()
                    .bg(rgb(CARD))
                    .child(self.panorama(3))
                    .child(rail),
            )
            .child(
                col()
                    .flex_1()
                    .min_w_0()
                    .gap(px(12.))
                    .child(
                        row()
                            .h(px(47.))
                            .gap(px(12.))
                            .px(px(14.))
                            .rounded(px(13.))
                            .border_1()
                            .border_color(rgb(SEA))
                            .bg(rgb(CARD))
                            .child(glyph("\u{e721}"))
                            .child(
                                bold(
                                    if w.search.is_empty() {
                                        self.tr("Type a city or time zone").into()
                                    } else {
                                        format!("{}│", w.search)
                                    },
                                    15.,
                                    TEXT,
                                )
                                .flex_1()
                                .truncate(),
                            )
                            .child(
                                button("clear-zone")
                                    .size(px(28.))
                                    .child(glyph("\u{e711}"))
                                    .on_click(cx.listener(|bar, _, _, cx| {
                                        bar.tools.world.search.clear();
                                        cx.notify()
                                    })),
                            ),
                    )
                    .child(list),
            )
    }
}
