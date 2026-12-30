use super::*;
use gpui::ObjectFit;

impl Bar {
    pub(super) fn glance(&self, cx: &mut Context<Self>) -> Div {
        let (a, b, tint) = self.colors();
        let now = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
        let greeting = self.tr(match now.wHour {
            5..=11 => "Good morning",
            12..=17 => "Good afternoon",
            _ => "Good evening",
        });
        let day = self.tr([
            "Sunday",
            "Monday",
            "Tuesday",
            "Wednesday",
            "Thursday",
            "Friday",
            "Saturday",
        ][now.wDayOfWeek as usize]);
        let month = self.tr([
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ][now.wMonth as usize - 1]);
        let mut hero = div()
            .absolute()
            .top_0()
            .left_0()
            .w_full()
            .h(px(310.))
            .overflow_hidden();
        if let Some(pic) = &self.tools.hero {
            hero = hero.child(img(pic.clone()).size_full().object_fit(ObjectFit::Cover))
        }
        hero = hero.child(div().absolute().inset_0().bg(linear_gradient(
            180.,
            linear_color_stop(rgba(0x080d1948), 0.),
            linear_color_stop(rgba(0x0b0e18ff), 1.),
        )));
        let head = row()
            .h(px(68.))
            .gap(px(12.))
            .child(
                col()
                    .flex_1()
                    .gap(px(2.))
                    .child(bold(greeting, 23., TEXT))
                    .child(label(
                        format!("{day}   ·   {} {month}", now.wDay),
                        13.,
                        TEXT,
                    )),
            )
            .child(bold(
                format!("{:02}:{:02}", now.wHour, now.wMinute),
                32.,
                TEXT,
            ))
            .child(
                button("close-glance")
                    .rounded_full()
                    .size(px(30.))
                    .bg(rgba(0x070c18aa))
                    .child(glyph("\u{e711}"))
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.toggle();
                        cx.notify()
                    })),
            );
        let track = &self.track;
        let playing = !self.tools.agenda && !track.title.is_empty();
        let color = a;
        let mut transport = row().gap(px(3.));
        for (i, key) in [
            "\u{e892}",
            if track.playing {
                "\u{e769}"
            } else {
                "\u{e768}"
            },
            "\u{e893}",
        ]
        .into_iter()
        .enumerate()
        {
            transport = transport.child(
                button(("glance-media", i))
                    .size(px(if i == 1 { 39. } else { 29. }))
                    .rounded_full()
                    .when(i == 1, |r| r.bg(rgb(0xf1f6ff)))
                    .child(glyph(key).text_color(rgb(if i == 1 { BG } else { TEXT })))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        if s.media
                            .send(crate::media::Command::Transport(i as u8 + 1))
                            .is_err()
                        {
                            s.note(s.tr("Media control unavailable").into())
                        }
                        cx.notify()
                    })),
            );
        }
        let mut control = row()
            .gap(px(12.))
            .h(px(84.))
            .px(px(13.))
            .rounded(px(20.))
            .bg(rgba(0x080f20d9))
            .border_1()
            .border_color(rgba(0xffffff29));
        if playing {
            let art = if let Some(pic) = &track.art {
                img(pic.clone())
                    .object_fit(ObjectFit::Cover)
                    .size(px(52.))
                    .rounded(px(14.))
                    .into_any_element()
            } else {
                glyph("\u{e8d6}").text_color(rgb(color)).into_any_element()
            };
            control = control
                .child(
                    button("open-player")
                        .size(px(52.))
                        .child(art)
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.tools.music = true;
                            cx.notify()
                        })),
                )
                .child(
                    col()
                        .flex_1()
                        .min_w_0()
                        .gap(px(4.))
                        .child(bold(track.title.clone(), 15., TEXT).truncate())
                        .child(
                            label(
                                if track.artist.is_empty() {
                                    self.tr(if track.playing { "Playing" } else { "Paused" })
                                        .to_owned()
                                } else {
                                    track.artist.clone()
                                },
                                12.,
                                DIM,
                            )
                            .truncate(),
                        )
                        .child(div().h(px(16.)).child(super::motion::spectrum(
                            self.levels(),
                            a,
                            b,
                        ))),
                )
                .child(transport);
        } else {
            let running = matches!(self.focus, Focus::Running(_));
            control = control
                .child(
                    row()
                        .size(px(48.))
                        .rounded_full()
                        .bg(rgb(tint))
                        .justify_center()
                        .child(glyph("\u{e916}").text_size(px(23.)).text_color(rgb(a))),
                )
                .child(
                    col()
                        .flex_1()
                        .child(label(self.tr("Focus"), 13., a))
                        .child(bold(self.timer(), 25., TEXT)),
                )
                .child(
                    button("glance-reset")
                        .size(px(34.))
                        .rounded_full()
                        .child(glyph("\u{e72c}"))
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.focus = Focus::Ready;
                            cx.notify()
                        })),
                )
                .child(
                    button("glance-start")
                        .size(px(43.))
                        .rounded_full()
                        .bg(rgb(a))
                        .child(
                            glyph(if running { "\u{e769}" } else { "\u{e768}" })
                                .text_color(rgb(BG)),
                        )
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.focus.toggle(Instant::now(), s.minutes);
                            cx.notify()
                        })),
                );
        }
        let mut metrics = row().gap(px(10.)).h(px(74.));
        for (i, title, value, color) in [
            (0, "CPU", self.state.usage.unwrap_or(0) as u32, 0x70edce),
            (1, "Memory", self.state.ram, b),
        ] {
            let history = if i == 0 {
                self.history
            } else {
                self.ram_history
            };
            let text = if i == 0 && self.state.usage.is_none() {
                "—".to_owned()
            } else {
                format!("{value}%")
            };
            metrics = metrics.child(
                button(("glance-metric", i as usize))
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .gap(px(11.))
                    .rounded(px(18.))
                    .border_1()
                    .border_color(rgba((color << 8) | 43))
                    .px(px(12.))
                    .bg(gradient(if i == 0 { 0x13343b } else { 0x352331 }, 0x111726))
                    .child(
                        row()
                            .relative()
                            .justify_center()
                            .size(px(48.))
                            .child(crate::art::utilization(value, color))
                            .child(
                                glyph(if i == 0 { "\u{e9d9}" } else { "\u{e950}" })
                                    .text_color(rgb(color)),
                            ),
                    )
                    .child(
                        col()
                            .flex_1()
                            .min_w_0()
                            .gap(px(2.))
                            .child(
                                row()
                                    .justify_between()
                                    .child(label(self.tr(title), 12., TEXT))
                                    .child(bold(text, 17., color)),
                            )
                            .child(crate::art::telemetry(history, self.sample_count, color)),
                    )
                    .on_click(cx.listener(|s, _, _, cx| s.navigate(0, cx))),
            );
        }
        let mut grid = col().gap(px(8.));
        let entries = [
            (
                1,
                "Activity",
                "\u{e715}",
                self.notifications.len(),
                0xffb391,
            ),
            (12, "System tray", "\u{e74c}", self.live_count(), 0x76ebdd),
            (0, "Windows", "\u{e737}", self.state.tasks.len(), a),
            (4, "Tasks", "\u{e9d5}", self.prefs.tasks.len(), 0xd3beff),
            (6, "Shelf", "\u{e8b7}", self.prefs.shelf.len(), 0xffce86),
            (
                8,
                "Terminal",
                "\u{e756}",
                self.tools.sessions.len(),
                0xffa6c7,
            ),
        ];
        for pair in entries.chunks(2) {
            let mut line = row().gap(px(10.)).h(px(54.));
            for &(i, name, code, count, color) in pair {
                line = line.child(
                    button(("quick-link", i))
                        .h_full()
                        .flex_1()
                        .min_w_0()
                        .rounded(px(15.))
                        .gap(px(9.))
                        .px(px(11.))
                        .bg(rgb(0x171c29))
                        .child(
                            row()
                                .rounded(px(10.))
                                .size(px(30.))
                                .justify_center()
                                .bg(rgba((color << 8) | 24))
                                .child(glyph(code).text_color(rgb(color))),
                        )
                        .child(bold(self.tr(name), 13., TEXT).truncate().flex_1())
                        .child(bold(count.to_string(), 14., color))
                        .on_click(cx.listener(move |s, _, _, cx| s.navigate(i, cx))),
                );
            }
            grid = grid.child(line)
        }
        let (volume, muted) = self.tools.controls.audio.unwrap_or((0, false));
        let sound = row()
            .gap(px(10.))
            .h(px(43.))
            .px(px(9.))
            .rounded_full()
            .bg(rgb(0x161b29))
            .child(
                button("glance-mute")
                    .size(px(32.))
                    .child(glyph(if muted { "\u{e74f}" } else { "\u{e767}" }))
                    .on_click(
                        cx.listener(|s, _, _, cx| s.controls(crate::controls::Change::Mute, cx)),
                    ),
            )
            .child(
                button("minus")
                    .size(px(28.))
                    .child(glyph("\u{e949}"))
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.controls(crate::controls::Change::Adjust(-0.05), cx)
                    })),
            )
            .child(
                div()
                    .flex_1()
                    .child(meter(if muted { 0 } else { volume as u32 }, a)),
            )
            .child(label(
                if self.tools.controls.audio.is_none() {
                    "—".into()
                } else {
                    format!("{volume}%")
                },
                12.,
                TEXT,
            ))
            .child(
                button("plus")
                    .size(px(28.))
                    .child(glyph("\u{e948}"))
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.controls(crate::controls::Change::Adjust(0.05), cx)
                    })),
            );
        if self.tools.agenda {
            use crate::boards::days_in_month;
            let back = (now.wDayOfWeek + 6) % 7;
            let previous = if now.wMonth == 1 {
                31
            } else {
                days_in_month(now.wYear, now.wMonth - 1)
            };
            let days = days_in_month(now.wYear, now.wMonth);
            metrics = row()
                .h(px(74.))
                .gap(px(4.))
                .p(px(6.))
                .rounded(px(18.))
                .bg(rgba(0x171e30eb));
            for (i, key) in ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
                .into_iter()
                .enumerate()
            {
                let ix = now.wDay + i as u16;
                let date = if ix <= back {
                    previous + ix - back
                } else if ix - back > days {
                    ix - back - days
                } else {
                    ix - back
                };
                let active = i as u16 == back;
                let ink = if active { BG } else { TEXT };
                metrics = metrics.child(
                    col()
                        .h_full()
                        .flex_1()
                        .items_center()
                        .justify_center()
                        .gap(px(4.))
                        .rounded(px(13.))
                        .when(active, |c| c.bg(rgb(a)))
                        .child(label(self.tr(key), 11., if active { BG } else { DIM }))
                        .child(bold(date.to_string(), 17., ink)),
                );
            }
            grid = col()
                .h(px(178.))
                .rounded(px(18.))
                .bg(rgb(CARD))
                .p(px(14.))
                .gap(px(4.))
                .child(
                    row()
                        .justify_between()
                        .child(bold(self.tr("Tasks"), 15., TEXT))
                        .child(
                            button("glance-add")
                                .px(px(11.))
                                .h(px(28.))
                                .bg(rgb(tint))
                                .child(bold(self.tr("Add task"), 12., a))
                                .on_click(cx.listener(|s, _, _, cx| {
                                    s.open_tab(4);
                                    s.workspace.edit = Some(crate::boards::Edit::Task);
                                    cx.notify()
                                })),
                        ),
                );
            let mut list = col().id("glance-tasks").flex_1().overflow_y_scroll();
            if self.prefs.tasks.is_empty() {
                list = list.child(label(self.tr("No tasks yet"), 13., DIM))
            }
            for (i, task) in self.prefs.tasks.iter().enumerate() {
                let title = task.clone();
                list = list.child(
                    button(("glance-complete", i))
                        .flex_shrink_0()
                        .h(px(29.))
                        .justify_start()
                        .gap(px(11.))
                        .px(px(4.))
                        .child(
                            div()
                                .rounded_full()
                                .border_1()
                                .border_color(rgb(b))
                                .size(px(14.)),
                        )
                        .child(label(task.clone(), 13., TEXT).truncate())
                        .on_click(cx.listener(move |s, _, _, cx| {
                            if s.prefs.tasks.get(i) == Some(&title) {
                                s.prefs.tasks.remove(i);
                                s.save();
                                cx.notify()
                            }
                        })),
                );
            }
            grid = grid.child(list);
        }
        let mut nav = row().gap(px(6.)).h(px(42.));
        for (i, code) in [
            (5, "\u{e80f}"),
            (3, "\u{e721}"),
            (
                11,
                if self.tools.agenda {
                    "\u{e80a}"
                } else {
                    "\u{e787}"
                },
            ),
            (12, "\u{e8d6}"),
            (10, "\u{e790}"),
            (2, "\u{e713}"),
        ] {
            nav = nav.child(
                button(("quick-nav", i))
                    .h_full()
                    .flex_1()
                    .rounded_full()
                    .gap(px(8.))
                    .when(i == 5, |d| {
                        d.bg(rgb(tint))
                            .min_w(px(112.))
                            .child(bold(self.tr("Home"), 13., TEXT))
                    })
                    .when(i == 11 && self.tools.agenda, |r| r.bg(rgb(tint)))
                    .child(glyph(code))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        if i == 12 {
                            s.tools.music = true;
                            cx.notify()
                        } else if i == 11 {
                            s.tools.agenda = !s.tools.agenda;
                            cx.notify()
                        } else {
                            s.navigate(i, cx)
                        }
                    })),
            );
        }
        div()
            .relative()
            .size_full()
            .bg(rgb(0x0b0e18))
            .child(hero)
            .child(
                col()
                    .relative()
                    .id("glance-scroll")
                    .size_full()
                    .overflow_y_scroll()
                    .child(
                        col()
                            .flex_shrink_0()
                            .p(px(18.))
                            .gap(px(13.))
                            .child(head)
                            .child(control)
                            .child(metrics)
                            .child(grid)
                            .child(sound)
                            .child(nav),
                    ),
            )
    }
}
