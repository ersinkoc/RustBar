use super::*;
const MINT: u32 = 0x75edcb;
const BLUE: u32 = 0x85baff;
const PEACH: u32 = 0xffac86;

// A minute of luminous ticks around the live countdown.
fn dial(seconds: i64, ink: u32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, w, _| {
            let center = bounds.center();
            for i in 0..60 {
                let a = std::f32::consts::TAU * i as f32 / 60.;
                let radius = if i % 5 == 0 { 52. } else { 53. };
                let point_at = |r: f32| center + point(px(r * a.sin()), px(-r * a.cos()));
                let mut path = PathBuilder::stroke(px(if i % 5 == 0 { 3. } else { 1.7 }));
                path.move_to(point_at(if i % 5 == 0 { 46. } else { 50. }));
                path.line_to(point_at(radius + 2.));
                if let Ok(p) = path.build() {
                    w.paint_path(
                        p,
                        rgba(
                            (ink << 8)
                                | if seconds <= 0 || i <= seconds % 60 {
                                    245
                                } else {
                                    63
                                },
                        ),
                    );
                }
            }
        },
    )
    .absolute()
    .inset_0()
}
impl Bar {
    pub(super) fn meeting_chip(&self, text: String, cx: &mut Context<Self>) -> impl IntoElement {
        button("next-meeting")
            .h(px(32.))
            .w(px(88.))
            .flex_shrink_0()
            .gap(px(7.))
            .rounded_full()
            .bg(gradient(0x413150, 0x27253d))
            .child(glyph("\u{e787}").text_color(rgb(0xffd69a)))
            .child(bold(text, 13., TEXT).font_family("Cascadia Mono"))
            .on_click(cx.listener(|s, _, _, cx| {
                s.tools.schedule.selected = None;
                s.tools.island.pane = 6;
                s.open_activity(crate::dynamics::Activity::Live, true);
                cx.notify()
            }))
    }

    pub(super) fn schedule_banner(&self, cx: &mut Context<Self>) -> Div {
        let state = &self.tools.schedule;
        let now = state.time();
        let base = row()
            .relative()
            .size_full()
            .px(px(20.))
            .gap(px(20.))
            .rounded(px(18.))
            .overflow_hidden()
            .bg(gradient(0x151736, 0x151e34))
            .child(self.panorama(1));
        let Some(slot) = state.focus(now) else {
            let title = if state.busy {
                "Checking"
            } else if state.failed {
                "Cannot read calendar"
            } else if self.prefs.calendar_file.is_some() {
                "No upcoming meetings"
            } else {
                "Connect your calendar"
            };
            return base
                .child(
                    glyph("\u{e787}")
                        .relative()
                        .text_color(rgb(MINT))
                        .text_size(px(44.)),
                )
                .child(
                    col()
                        .relative()
                        .gap(px(7.))
                        .child(bold(self.tr(title), 23., TEXT))
                        .child(label(self.tr("Drop one .ics file"), 15., MINT))
                        .child(label(
                            self.tr("Local calendar · 2 MB maximum · Refreshes every 30 seconds"),
                            12.,
                            TEXT,
                        )),
                );
        };
        let left = slot.start - now;
        let ink = if left <= 0 { MINT } else { 0xffd69a };
        let timer = if left <= 0 {
            self.tr("Live").to_string()
        } else {
            slot.countdown(now)
        };
        let join = slot.clone();
        base.child(
            row()
                .relative()
                .size(px(122.))
                .flex_shrink_0()
                .rounded_full()
                .bg(rgba(0x11162aeb))
                .justify_center()
                .child(dial(left, ink))
                .child(
                    col()
                        .items_center()
                        .gap(px(3.))
                        .child(bold(
                            self.tr(if left > 0 { "Starts in" } else { "In progress" }),
                            11.,
                            ink,
                        ))
                        .child(
                            bold(timer.clone(), if timer.len() > 6 { 16. } else { 23. }, TEXT)
                                .font_family("Cascadia Mono"),
                        ),
                ),
        )
        .child(
            col()
                .relative()
                .gap(px(8.))
                .min_w_0()
                .flex_1()
                .child(
                    row()
                        .gap(px(8.))
                        .child(glyph("\u{e787}").text_color(rgb(ink)))
                        .child(bold(slot.local.clone(), 14., ink))
                        .child(label(
                            format!("·   {} min", (slot.end - slot.start) / 60),
                            13.,
                            TEXT,
                        )),
                )
                .child(
                    bold(
                        if slot.title.is_empty() {
                            self.tr("Meeting").to_owned()
                        } else {
                            slot.title.clone()
                        },
                        25.,
                        TEXT,
                    )
                    .truncate(),
                )
                .child(
                    row()
                        .gap(px(8.))
                        .child(div().size(px(7.)).rounded_full().bg(rgb(MINT)))
                        .child(bold(
                            slot.service.unwrap_or(self.tr("No supported link")),
                            13.,
                            TEXT,
                        )),
                ),
        )
        .when(slot.service.is_some(), |b| {
            b.child(
                button("join-calendar")
                    .relative()
                    .rounded_full()
                    .gap(px(10.))
                    .h(px(46.))
                    .px(px(22.))
                    .bg(gradient(MINT, 0x89cafa))
                    .hover(|d| d.bg(rgb(0xbaffed)))
                    .child(glyph("\u{e714}").text_color(rgb(BG)).text_size(px(19.)))
                    .child(bold(self.tr("Join"), 15., BG))
                    .on_click(
                        cx.listener(move |bar, _, _, cx| bar.join_calendar(join.clone(), cx)),
                    ),
            )
        })
    }
    pub(super) fn schedule_tiles(&self, tiles: Div, cx: &mut Context<Self>) -> Div {
        let state = &self.tools.schedule;
        let now = state.time();
        let focus = state.focus(now);
        let mut list = row()
            .id("agenda-cards")
            .size_full()
            .items_stretch()
            .gap(px(10.))
            .overflow_x_scroll();
        for (i, s) in state.current(now).take(24).enumerate() {
            let color = match s.service {
                Some("Google Meet") => MINT,
                Some("Microsoft Teams") => IRIS,
                Some("Zoom") => BLUE,
                _ => PEACH,
            };
            let selected = focus == Some(s);
            let item = s.clone();
            list = list.child(
                button(("meeting-slot", i))
                    .w(px(253.))
                    .flex_shrink_0()
                    .flex_col()
                    .items_stretch()
                    .justify_between()
                    .p(px(15.))
                    .rounded(px(17.))
                    .border_1()
                    .border_color(rgba((color << 8) | if selected { 200 } else { 55 }))
                    .bg(gradient(
                        super::motion::blend(BG, color, if selected { 0.21 } else { 0.11 }),
                        0x0c1120,
                    ))
                    .child(
                        row()
                            .gap(px(7.))
                            .child(
                                glyph(if selected { "\u{e73e}" } else { "\u{e823}" })
                                    .text_color(rgb(color)),
                            )
                            .child(bold(s.local.clone(), 14., color)),
                    )
                    .child(
                        bold(
                            if s.title.is_empty() {
                                self.tr("Meeting").to_owned()
                            } else {
                                s.title.clone()
                            },
                            16.,
                            TEXT,
                        )
                        .truncate(),
                    )
                    .child(
                        row()
                            .justify_between()
                            .child(label(
                                s.service.unwrap_or(self.tr("No supported link")),
                                12.,
                                DIM,
                            ))
                            .child(bold(format!("{} min", (s.end - s.start) / 60), 12., color)),
                    )
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.select_live_activity(crate::dynamics::Activity::Live);
                        s.tools.schedule.selected = if i == 0 { None } else { Some(item.clone()) };
                        cx.notify()
                    })),
            );
        }
        if focus.is_none() {
            return tiles.justify_center().items_center().child(label(
                "Google Meet    /    Microsoft Teams    /    Zoom    /    Webex",
                14.,
                IRIS,
            ));
        }
        tiles.child(list)
    }
}
