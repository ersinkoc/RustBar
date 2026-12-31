use super::*;
use crate::{controls::Change, quick::Action};
const SEA: u32 = 0x70efd3;
const SKY: u32 = 0x8bc4ff;
const SUN: u32 = 0xffcb85;
fn settings(uri: &'static str, cx: &mut Context<Bar>) {
    cx.open_url(uri)
}

impl Bar {
    fn output_mixer(&self, cx: &mut Context<Self>) -> Div {
        let p = &self.tools.quick;
        let mut list = col()
            .id("playback-outputs")
            .size_full()
            .gap(px(8.))
            .overflow_y_scroll();
        for (i, item) in p.outputs.iter().enumerate() {
            let color = if item.default { SEA } else { SKY };
            let mut line = row()
                .gap(px(6.))
                .child(div().flex_1().child(meter(u32::from(item.level), color)))
                .child(bold(
                    if item.muted {
                        self.tr("Muted").into()
                    } else {
                        format!("{}%", item.level)
                    },
                    12.,
                    color,
                ));
            for (j, step) in [-5i8, 0, 5].into_iter().enumerate() {
                let id = item.id.clone();
                let icon = match step {
                    -5 => "\u{e738}",
                    0 if item.muted => "\u{e74f}",
                    0 => "\u{e767}",
                    _ => "\u{e710}",
                };
                line = line.child(
                    button(("speaker", i * 3 + j))
                        .rounded_full()
                        .size(px(31.))
                        .bg(rgba(0xffffff12))
                        .child(glyph(icon))
                        .on_click(cx.listener(move |bar, _, _, cx| {
                            bar.read_outputs(Some((id.clone(), step)), cx)
                        })),
                )
            }
            list = list.child(
                col()
                    .p(px(13.))
                    .gap(px(7.))
                    .flex_shrink_0()
                    .rounded(px(15.))
                    .bg(gradient(super::motion::blend(BG, color, 0.15), 0x111524))
                    .child(
                        row()
                            .gap(px(8.))
                            .child(
                                glyph(if item.default { "\u{e73e}" } else { "\u{e7f6}" })
                                    .text_color(rgb(color)),
                            )
                            .child(bold(item.title.clone(), 14., TEXT).flex_1().truncate()),
                    )
                    .child(line),
            )
        }
        if p.outputs.is_empty() {
            list = list.child(label(
                self.tr(if p.mixing {
                    "Checking"
                } else {
                    "Audio unavailable"
                }),
                14.,
                DIM,
            ))
        }
        col()
            .gap(px(10.))
            .h(px(332.))
            .child(
                row()
                    .gap(px(6.))
                    .child(bold(self.tr("Audio output"), 15., TEXT).flex_1())
                    .child(
                        button("mixer-refresh")
                            .size(px(30.))
                            .child(glyph("\u{e72c}"))
                            .on_click(cx.listener(|bar, _, _, cx| bar.read_outputs(None, cx))),
                    )
                    .child(
                        button("choose-output")
                            .px(px(10.))
                            .h(px(30.))
                            .gap(px(7.))
                            .bg(rgba(0xffffff0f))
                            .child(label(self.tr("Choose default"), 13., SKY))
                            .child(glyph("\u{e8a7}"))
                            .on_click(cx.listener(|_, _, _, cx| settings("ms-settings:sound", cx))),
                    ),
            )
            .child(div().flex_1().min_h_0().child(list))
    }

    pub(super) fn quick_center(&self, cx: &mut Context<Self>) -> Div {
        let p = &self.tools.quick;
        let s = &p.status;
        let audio = if p.sample {
            Some((64, false))
        } else {
            self.tools.controls.audio
        };
        let header = row()
            .gap(px(8.))
            .h(px(36.))
            .child(
                bold(self.tr("Quick controls"), 22., TEXT)
                    .flex_1()
                    .truncate(),
            )
            .child(
                button("quick-tray")
                    .rounded_full()
                    .px(px(11.))
                    .gap(px(6.))
                    .h(px(32.))
                    .bg(rgba(0xffffff12))
                    .child(glyph("\u{e74c}"))
                    .child(label(self.tr("System tray"), 12., TEXT))
                    .on_click(cx.listener(|bar, _, _, cx| bar.navigate(12, cx))),
            )
            .child(
                button("quick-close")
                    .rounded_full()
                    .size(px(32.))
                    .bg(rgba(0xffffff12))
                    .child(glyph("\u{e711}"))
                    .on_click(cx.listener(|bar, _, _, cx| {
                        bar.toggle();
                        cx.notify()
                    })),
            );
        let playing = p.sample || self.track.playing;
        let title = if p.sample {
            "Northern Lights".to_owned()
        } else if self.track.title.is_empty() {
            self.tr("No active media").to_owned()
        } else {
            self.track.title.clone()
        };
        let artist = if p.sample {
            "Studio session".to_owned()
        } else if self.track.artist.is_empty() {
            self.tr("Media").into()
        } else {
            self.track.artist.clone()
        };
        let mut transport = row()
            .gap(px(3.))
            .rounded_full()
            .px(px(6.))
            .h(px(49.))
            .bg(rgba(0x080c1dbd));
        for (i, key) in [
            "\u{e892}",
            if playing { "\u{e769}" } else { "\u{e768}" },
            "\u{e893}",
        ]
        .into_iter()
        .enumerate()
        {
            transport = transport.child(
                button(("quick-track", i))
                    .size(px(if i == 1 { 37. } else { 30. }))
                    .rounded_full()
                    .when(i == 1, |b| b.bg(rgb(SEA)))
                    .child(glyph(key).text_color(rgb(if i == 1 { BG } else { TEXT })))
                    .on_click(cx.listener(move |bar, _, _, cx| {
                        if !bar.tools.quick.sample
                            && bar
                                .media
                                .send(crate::media::Command::Transport(i as u8 + 1))
                                .is_err()
                        {
                            bar.note(bar.tr("Media control unavailable").into());
                            cx.notify()
                        }
                    })),
            )
        }
        let banner = row()
            .relative()
            .h(px(106.))
            .gap(px(12.))
            .px(px(16.))
            .rounded(px(18.))
            .bg(rgb(0x16243c))
            .overflow_hidden()
            .child(self.panorama(3))
            .when_some(self.track.art.as_ref().filter(|_| !p.sample), |b, pic| {
                b.child(
                    img(pic.clone())
                        .relative()
                        .rounded(px(13.))
                        .size(px(59.))
                        .object_fit(ObjectFit::Cover),
                )
            })
            .child(
                col()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .gap(px(3.))
                    .child(
                        row()
                            .gap(px(6.))
                            .child(glyph("\u{e8d6}").text_size(px(12.)).text_color(rgb(SEA)))
                            .child(label(artist, 12., SEA).truncate()),
                    )
                    .child(bold(title, 18., TEXT).truncate())
                    .child(div().mt(px(4.)).h(px(18.)).child(super::motion::spectrum(
                        self.levels(),
                        SEA,
                        IRIS,
                    ))),
            )
            .child(transport.relative());
        let mut grid = col().gap(px(8.));
        for pair in [
            [
                (
                    "Wi-Fi",
                    "\u{e701}",
                    s.wifi,
                    Action::Wifi(s.wifi != Some(true)),
                    SKY,
                    "ms-settings:network-wifi",
                ),
                (
                    "Bluetooth",
                    "\u{e702}",
                    s.bluetooth,
                    Action::Bluetooth(s.bluetooth != Some(true)),
                    IRIS,
                    "ms-settings:bluetooth",
                ),
            ],
            [
                (
                    "Dark apps",
                    "\u{e708}",
                    s.dark,
                    Action::Dark(s.dark != Some(true)),
                    0xffb7d4,
                    "ms-settings:colors",
                ),
                (
                    "Microphone",
                    if s.mic_muted == Some(true) {
                        "\u{ec54}"
                    } else {
                        "\u{e720}"
                    },
                    s.mic_muted,
                    Action::Mic(s.mic_muted != Some(true)),
                    SEA,
                    "ms-settings:sound",
                ),
            ],
        ] {
            let mut line = row().gap(px(8.)).h(px(66.));
            for (title, icon, value, action, c, uri) in pair {
                let pending = p
                    .pending
                    .is_some_and(|(a, t)| a == action && t > Instant::now());
                let color = if pending {
                    SUN
                } else if value == Some(true) {
                    c
                } else {
                    DIM
                };
                let text = if pending {
                    "Tap to turn off"
                } else if value.is_none() {
                    "Settings"
                } else if matches!(action, Action::Mic(_)) {
                    if value == Some(true) {
                        "Muted"
                    } else {
                        "Unmuted"
                    }
                } else if value == Some(true) {
                    "On"
                } else {
                    "Off"
                };
                line = line.child(
                    row()
                        .h_full()
                        .flex_1()
                        .min_w_0()
                        .px(px(8.))
                        .rounded(px(17.))
                        .border_1()
                        .border_color(rgba((color << 8) | 52))
                        .bg(gradient(super::motion::blend(BG, color, 0.19), 0x111526))
                        .child(
                            button(title)
                                .flex_1()
                                .min_w_0()
                                .justify_start()
                                .gap(px(10.))
                                .h(px(53.))
                                .child(
                                    row()
                                        .size(px(36.))
                                        .rounded_full()
                                        .justify_center()
                                        .bg(rgba((color << 8) | 36))
                                        .child(
                                            glyph(icon).text_size(px(18.)).text_color(rgb(color)),
                                        ),
                                )
                                .child(
                                    col()
                                        .min_w_0()
                                        .flex_1()
                                        .gap(px(2.))
                                        .child(bold(self.tr(title), 14., TEXT).truncate())
                                        .child(label(self.tr(text), 12., color).truncate()),
                                )
                                .on_click(cx.listener(move |bar, _, _, cx| {
                                    if value.is_some() {
                                        bar.quick_action(action, cx)
                                    } else {
                                        settings(uri, cx)
                                    }
                                })),
                        )
                        .child(
                            button(uri)
                                .size(px(25.))
                                .rounded_full()
                                .child(glyph("\u{e76c}").text_size(px(11.)).text_color(rgb(DIM)))
                                .on_click(cx.listener(move |_, _, _, cx| settings(uri, cx))),
                        ),
                )
            }
            grid = grid.child(line);
        }

        let mut sliders = col()
            .rounded(px(18.))
            .px(px(11.))
            .py(px(6.))
            .bg(rgba(0xffffff0d))
            .border_1()
            .border_color(rgba(0xffffff12));
        for (i, key, icon, level, color) in [
            (0usize, "Brightness", "\u{e706}", s.light, SUN),
            (
                1,
                "Volume",
                if audio.is_some_and(|(_, muted)| muted) {
                    "\u{e74f}"
                } else {
                    "\u{e767}"
                },
                audio.map(|v| v.0),
                SEA,
            ),
        ] {
            let uri = if i == 0 {
                "ms-settings:display"
            } else {
                "ms-settings:sound"
            };
            let mut line = row()
                .gap(px(7.))
                .h(px(45.))
                .child(
                    button(("quick-mute", i))
                        .size(px(30.))
                        .rounded_full()
                        .child(glyph(icon).text_size(px(17.)).text_color(rgb(color)))
                        .on_click(cx.listener(move |bar, _, _, cx| {
                            if i == 1 && level.is_some() {
                                bar.controls(Change::Mute, cx)
                            } else {
                                settings(uri, cx)
                            }
                        })),
                )
                .child(
                    col()
                        .w(px(79.))
                        .child(label(self.tr(key), 11., DIM).truncate())
                        .child(bold(
                            if i == 1 && audio.is_some_and(|v| v.1) {
                                self.tr("Muted").into()
                            } else {
                                level.map_or_else(|| "—".into(), |v| format!("{v}%"))
                            },
                            14.,
                            TEXT,
                        )),
                );
            if let Some(percent) = level {
                for (n, step) in [-5i8, 5].into_iter().enumerate() {
                    if n == 1 {
                        let mut segments = row().gap(px(2.)).flex_1();
                        for x in 0..28 {
                            let lit = x * 100 < usize::from(percent) * 28;
                            let ink = super::motion::blend(color, 0xffffff, x as f32 / 78.);
                            segments = segments.child(
                                div()
                                    .flex_1()
                                    .h(px(if x % 7 == 0 { 16. } else { 12. }))
                                    .rounded(px(2.))
                                    .bg(if lit {
                                        rgb(ink).into()
                                    } else {
                                        Background::from(rgba(0xffffff1c))
                                    }),
                            );
                        }
                        line = line.child(segments)
                    }
                    line = line.child(
                        button(("quick-step", i * 2 + n))
                            .size(px(28.))
                            .rounded_full()
                            .bg(rgba(0xffffff10))
                            .child(
                                glyph(if n == 0 { "\u{e738}" } else { "\u{e710}" })
                                    .text_size(px(12.)),
                            )
                            .on_click(cx.listener(move |bar, _, _, cx| {
                                if i == 0 {
                                    bar.quick_action(Action::Light(step), cx)
                                } else {
                                    bar.controls(Change::Adjust(f32::from(step) / 100.), cx)
                                }
                            })),
                    );
                }
            } else {
                line = line.child(div().flex_1()).child(
                    button(("quick-fallback", i))
                        .gap(px(6.))
                        .h(px(28.))
                        .px(px(10.))
                        .rounded_full()
                        .bg(rgba(0xffffff0e))
                        .child(label(self.tr("Open settings"), 12., TEXT))
                        .child(glyph("\u{e8a7}").text_size(px(11.)))
                        .on_click(cx.listener(move |_, _, _, cx| settings(uri, cx))),
                )
            }
            sliders = sliders.child(line)
        }
        let mut power = row().h(px(37.)).gap(px(5.));
        for (i, key) in ["Efficiency", "Balanced", "Performance"]
            .into_iter()
            .enumerate()
        {
            let on = s.mode == Some(i);
            power = power.child(
                button(("mode", i))
                    .rounded(px(12.))
                    .flex_1()
                    .h_full()
                    .bg(if on {
                        gradient(SEA, SKY)
                    } else {
                        Background::from(rgba(0xffffff0d))
                    })
                    .child(bold(self.tr(key), 12., if on { BG } else { TEXT }))
                    .on_click(cx.listener(move |bar, _, _, cx| {
                        if bar.tools.quick.status.mode.is_some() {
                            bar.quick_action(Action::Power(i), cx)
                        } else {
                            settings("ms-settings:powersleep", cx)
                        }
                    })),
            );
        }
        let power = col()
            .gap(px(6.))
            .child(
                row()
                    .gap(px(7.))
                    .child(glyph("\u{e945}").text_color(rgb(SEA)))
                    .child(bold(self.tr("Power mode"), 13., TEXT))
                    .child(div().flex_1())
                    .child(label(
                        self.tr(if p.sample {
                            "Plugged in"
                        } else if s.mode.is_none() {
                            "Open settings"
                        } else {
                            self.tools.controls.power_label()
                        }),
                        12.,
                        DIM,
                    )),
            )
            .child(power);
        let output = button("output-picker")
            .rounded(px(14.))
            .bg(rgba(0xffffff10))
            .gap(px(10.))
            .h(px(47.))
            .px(px(14.))
            .child(glyph("\u{e7f6}").text_color(rgb(SKY)))
            .child(label(self.tr("Audio output"), 12., DIM))
            .child(
                bold(
                    s.output
                        .clone()
                        .unwrap_or_else(|| self.tr("Open settings").to_owned()),
                    13.,
                    TEXT,
                )
                .flex_1()
                .truncate(),
            )
            .child(glyph(if p.mixer { "\u{e70d}" } else { "\u{e70e}" }).text_size(px(12.)))
            .on_click(cx.listener(|bar, _, _, cx| {
                if bar.levels.is_none() {
                    settings("ms-settings:sound", cx);
                    return;
                }
                bar.tools.quick.mixer = !bar.tools.quick.mixer;
                bar.read_outputs(None, cx);
                cx.notify()
            }));
        div()
            .size_full()
            .rounded(px(20.))
            .overflow_hidden()
            .bg(gradient(0x1e2340, 0x080f1c))
            .child(
                col()
                    .id("quick-scroll")
                    .size_full()
                    .overflow_y_scroll()
                    .child(
                        col()
                            .flex_shrink_0()
                            .p(px(16.))
                            .gap(px(10.))
                            .child(header)
                            .child(banner)
                            .when(!p.mixer, |c| c.child(grid).child(sliders).child(power))
                            .when(p.mixer, |c| c.child(self.output_mixer(cx)))
                            .child(output),
                    ),
            )
    }
}
