use super::*;
use crate::dynamics::{Activity, entrance};

// Two continuous ribbons and their moving highlights share the Island clock.
fn veil(ink: u32, light: u32, phase: f32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let tau = std::f32::consts::TAU;
            for (layer, color) in [ink, light].into_iter().enumerate() {
                let l = layer as f32;
                // All four strokes share a centerline. Compute its trigonometry
                // once per sample, including the spacing between the strokes.
                let at = |u: f32| {
                    let angle = tau * (u + phase + l * 0.42);
                    let (sin, cos) = angle.sin_cos();
                    let y = 0.63 + 0.12 * l + 0.135 * sin + 0.065 * (angle * 2. + u).cos();
                    (
                        bounds.origin + point(bounds.size.width * u, bounds.size.height * y),
                        bounds.size.height * (0.018 * (0.6 + 0.4 * cos)),
                    )
                };
                let samples: [_; 33] = std::array::from_fn(|j| at(j as f32 / 32.));
                // Fade the ribbon towards the glass below each crest.
                let mut glow = PathBuilder::stroke(px(8.));
                for (i, (center, spacing)) in samples.iter().enumerate() {
                    let p = *center + point(px(0.), *spacing * 1.5);
                    if i == 0 {
                        glow.move_to(p)
                    } else {
                        glow.line_to(p)
                    }
                }
                if let Ok(p) = glow.build() {
                    window.paint_path(p, rgba((color << 8) | 13))
                }
                let mut curve = PathBuilder::stroke(px(1.));
                for k in 0..4 {
                    for (i, (center, spacing)) in samples.iter().enumerate() {
                        let p = *center + point(px(0.), *spacing * k as f32);
                        if i == 0 {
                            curve.move_to(p)
                        } else {
                            curve.line_to(p)
                        }
                    }
                }
                if let Ok(p) = curve.build() {
                    window.paint_path(p, rgba((color << 8) | 34))
                }
                // Keep the glints on the same curves as the ribbon, including
                // the trailing beads when the head wraps at an edge.
                let progress = (phase + 0.31 + l * 0.44).fract();
                for n in 1..=9 {
                    let t = n as f32 / 10.;
                    let pos = at((progress - t * t * 0.14).rem_euclid(1.)).0;
                    let r = px(1.75 - t);
                    window.paint_quad(
                        fill(
                            Bounds::new(pos - point(r, r), size(r * 2., r * 2.)),
                            rgba((color << 8) | ((1. - t) * 166.) as u32),
                        )
                        .corner_radii(r),
                    );
                }
                let head = at(progress).0;
                for (r, alpha) in [(12., 13), (6., 48), (2., 220)] {
                    let r = px(r);
                    window.paint_quad(
                        fill(
                            Bounds::new(head - point(r, r), size(r * 2., r * 2.)),
                            rgba((color << 8) | alpha),
                        )
                        .corner_radii(r),
                    );
                }
            }
        },
    )
    .size_full()
}

impl Bar {
    pub(super) fn landscape_tile(&self, index: usize, accent: u32) -> Div {
        let scene = div()
            .absolute()
            .inset_0()
            .rounded(px(16.))
            .overflow_hidden();
        let Some(pic) = self.tools.scenes.get(index % 4) else {
            return scene;
        };
        scene
            .child(
                img(pic.clone())
                    .absolute()
                    .inset_0()
                    .size_full()
                    .rounded(px(16.))
                    .object_fit(ObjectFit::Cover),
            )
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(16.))
                    .bg(linear_gradient(
                        180.,
                        linear_color_stop(rgba((accent << 8) | 16), 0.),
                        linear_color_stop(rgba(0x040818f8), 0.86),
                    )),
            )
    }
    pub(super) fn panorama(&self, index: usize) -> Div {
        div()
            .absolute()
            .inset_0()
            .rounded(px(18.))
            .overflow_hidden()
            .when_some(self.tools.scenes.get(index), |layer, pic| {
                layer
                    .child(
                        img(pic.clone())
                            .absolute()
                            .size_full()
                            .inset_0()
                            .rounded(px(18.))
                            .object_fit(ObjectFit::Cover),
                    )
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .rounded(px(18.))
                            .bg(linear_gradient(
                                90.,
                                linear_color_stop(rgba(0x070d20f7), 0.23),
                                linear_color_stop(rgba(0x0b162242), 1.),
                            )),
                    )
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .rounded(px(18.))
                            .bg(linear_gradient(
                                180.,
                                linear_color_stop(rgba(0x05091711), 0.25),
                                linear_color_stop(rgba(0x050917d6), 1.),
                            )),
                    )
            })
    }
    pub(crate) fn close_island(&mut self) {
        self.tools.meeting.close();
        self.tools.island = Default::default();
        self.place()
    }
    pub(crate) fn toggle_island(&mut self) {
        if self.tools.island.page.is_some() {
            self.close_island();
            return;
        }
        let page = Activity::preferred(
            self.unread && self.last_notice.is_some_and(|t| t.elapsed().as_secs() < 8),
            !matches!(self.focus, Focus::Ready),
            !self.track.title.is_empty(),
        );
        let page = if self.live_count_island() > 1 {
            Activity::Live
        } else if self.tools.downloads.items.iter().any(|t| t.active()) {
            Activity::Downloads
        } else if self.tools.agents.iter().any(|a| !a.ended) {
            Activity::Agents
        } else if self.activity_running(Activity::Power) {
            Activity::Power
        } else {
            page
        };
        self.open_activity(page, self.tools.island.wide)
    }
    pub(crate) fn open_activity(&mut self, page: Activity, wide: bool) {
        self.tools.tucked = false;
        self.select_live_activity(page);
        self.tools.island.resize(wide);
        self.place()
    }
    pub(super) fn activity_island(&self, page: Activity, cx: &mut Context<Self>) -> AnyElement {
        let (mut ink, mut shade) = match page {
            Activity::Media => (0xffb5c8, 0x401e39),
            Activity::Focus => (0xffc28c, 0x412432),
            Activity::System => (0x77edca, 0x123644),
            Activity::Alerts => (0xbdb3ff, 0x2d2553),
            Activity::Live => (0x89f1e2, 0x182b48),
            Activity::Downloads => (0x8bcaff, 0x112f58),
            Activity::Power => (0x88f9ba, 0x103936),
            Activity::Agents => (0xd7b5ff, 0x352052),
        };
        if page == Activity::Media
            && let Some(color) = self.track.accent
        {
            ink = super::motion::blend(color, 0xffffff, 0.64);
            shade = super::motion::blend(color, BG, 0.46)
        }
        let wide = self.tools.island.wide;
        if wide && self.tools.island.pane == 6 && page == Activity::Live {
            ink = 0xffd69a;
            shade = 0x362352;
        }
        let quotas = wide && page == Activity::Agents && self.tools.island.quotas;
        let count = self.live_count_island();
        let mut tabs = row().gap(px(5.)).h(px(32.)).flex_shrink_0();
        for p in Activity::ALL {
            let i = p as usize;
            let selected = p == page;
            tabs = tabs.child(
                button(("island-page", i))
                    .px(px(if selected { 10. } else { 8. }))
                    .gap(px(6.))
                    .h_full()
                    .rounded_full()
                    .when(selected, |s| {
                        s.bg(gradient(ink, super::motion::blend(ink, 0xffffff, 0.32)))
                    })
                    .when(!selected && self.activity_running(p), |s| {
                        s.bg(rgba((ink << 8) | 22))
                    })
                    .child(
                        glyph(
                            [
                                "\u{e8d6}", "\u{e916}", "\u{e9d9}", "\u{e715}", "\u{e896}",
                                "\u{e945}", "\u{e756}", "\u{e8a9}",
                            ][i],
                        )
                        .text_color(rgb(if selected { BG } else { TEXT })),
                    )
                    .when(selected, |s| {
                        s.child(bold(
                            self.tr([
                                "Media",
                                "Focus",
                                "System",
                                "Activity",
                                "Downloads",
                                "Power",
                                "Agents",
                                "Live",
                            ][i]),
                            12.,
                            BG,
                        ))
                    })
                    .when(!selected && self.activity_running(p), |s| {
                        s.child(div().size(px(5.)).rounded_full().bg(rgb(ink)))
                    })
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.select_live_activity(p);
                        cx.notify()
                    })),
            );
        }
        let tabs = tabs
            .child(div().flex_1())
            .when(page == Activity::Agents, |r| {
                r.child(
                    button("island-quotas")
                        .rounded_full()
                        .h(px(28.))
                        .gap(px(5.))
                        .px(px(8.))
                        .bg(rgba(0x82eed32b))
                        .child(glyph("\u{e9d9}").text_color(rgb(0x82eed3)))
                        .when(wide, |r| {
                            r.child(bold(
                                self.tr(if quotas { "Sessions" } else { "Quotas" }),
                                12.,
                                TEXT,
                            ))
                        })
                        .on_click(cx.listener(move |bar, _, _, cx| {
                            if quotas {
                                bar.tools.island.quotas = false;
                                cx.notify()
                            } else {
                                bar.show_quota(cx)
                            }
                        })),
                )
            })
            .when(wide && page == Activity::System, |r| {
                r.child(
                    button("frame-meter")
                        .h(px(27.))
                        .rounded_full()
                        .px(px(11.))
                        .gap(px(6.))
                        .bg(rgba(if self.tools.island.meter.is_some() {
                            0x73efd43d
                        } else {
                            0x73efd425
                        }))
                        .child(
                            glyph(if self.tools.island.meter.is_some() {
                                "\u{e76b}"
                            } else {
                                "\u{e9d9}"
                            })
                            .text_color(rgb(ink)),
                        )
                        .child(bold(self.tr("Frame timing"), 12., ink))
                        .on_click(cx.listener(|s, _, _, cx| {
                            let island = &mut s.tools.island;
                            island.transient = None;
                            if island.meter.take().is_none() {
                                island.meter = Some(crate::frame_meter::Meter::on_display(s.id));
                            }
                            cx.notify()
                        })),
                )
            })
            .when(page == Activity::Live && count > 0, |r| {
                r.child(
                    row()
                        .gap(px(6.))
                        .px(px(9.))
                        .h(px(23.))
                        .rounded_full()
                        .bg(rgba(0x78edc621))
                        .child(div().size(px(6.)).rounded_full().bg(rgb(ink)))
                        .child(bold(count.to_string(), 12., ink)),
                )
            })
            .when(
                self.tools.signals.privacy() || !self.tools.operations.rows.is_empty(),
                |r| {
                    let signal = &self.tools.signals;
                    r.child(
                        button("privacy")
                            .h(px(27.))
                            .rounded_full()
                            .px(px(6.))
                            .gap(px(4.))
                            .bg(rgba(0xffffff17))
                            .when(signal.mic == Some(true), |d| {
                                d.child(glyph("\u{e720}").text_color(rgb(0xffcb8b)))
                            })
                            .when(signal.camera == Some(true), |d| {
                                d.child(glyph("\u{e722}").text_color(rgb(0xfaafcb)))
                            })
                            .when_some(self.tools.operations.primary(), |d, p| {
                                d.child(glyph("\u{e8c8}").text_size(px(11.)).text_color(rgb(ink)))
                                    .child(label(format!("{p}%"), 11., ink))
                            })
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.tools.island.pane = if s.tools.operations.rows.is_empty()
                                    || s.tools.signals.privacy()
                                {
                                    2
                                } else {
                                    4
                                };
                                s.size_island(true);
                                cx.notify()
                            })),
                    )
                },
            )
            .child(
                button("island-size")
                    .size(px(32.))
                    .rounded_full()
                    .bg(rgba((ink << 8) | 30))
                    .child(glyph(if wide { "\u{e73f}" } else { "\u{e740}" }).text_color(rgb(ink)))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.size_island(!wide);
                        cx.notify()
                    })),
            )
            .child(
                button("island-open")
                    .size(px(32.))
                    .rounded_full()
                    .child(glyph("\u{e8a7}"))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        if page == Activity::Downloads {
                            if let Some(path) = &s.tools.downloads.directory {
                                crate::integrations::open(path);
                            }
                            return;
                        }
                        if page == Activity::Power {
                            crate::integrations::open(std::path::Path::new(
                                "ms-settings:powersleep",
                            ));
                            return;
                        }
                        if page == Activity::Agents {
                            s.open_agent(cx);
                            return;
                        }
                        if page == Activity::Media {
                            s.tools.music = true;
                            s.tools.agenda = false
                        }
                        s.navigate(
                            match page {
                                Activity::Media => 11,
                                Activity::Alerts => 1,
                                Activity::Live => 5,
                                _ => 0,
                            },
                            cx,
                        )
                    })),
            )
            .child(
                button("island-close")
                    .size(px(32.))
                    .rounded_full()
                    .bg(rgba(0xffffff12))
                    .child(glyph("\u{e711}"))
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.close_island();
                        cx.notify()
                    })),
            );
        let mut body = row().relative().size_full().gap(px(15.));
        if !quotas
            && matches!(
                page,
                Activity::Downloads | Activity::Power | Activity::Agents | Activity::Focus
            )
        {
            let index = match page {
                Activity::Downloads => 2,
                Activity::Power => 3,
                Activity::Focus => 1,
                _ => 0,
            };
            body = body
                .px(px(14.))
                .rounded(px(18.))
                .border_1()
                .border_color(rgba((ink << 8) | 83))
                .child(self.panorama(index));
        }
        match page {
            Activity::Downloads => body = body.child(self.transfer_panel(cx)),
            Activity::Agents if quotas => body = body.child(self.quota_panel(cx)),
            Activity::Agents => body = body.child(self.agent_panel(cx)),
            Activity::Power => body = body.child(self.power_panel()),
            Activity::Live if wide && self.tools.island.pane == 6 => {
                body = body.child(self.schedule_banner(cx))
            }
            Activity::Live if wide && self.tools.island.pane == 3 => {
                body = body.child(self.call_banner(cx))
            }
            Activity::Live => body = body.child(self.live_panel(cx)),
            Activity::Media => {
                let t = &self.track;
                let present = !t.title.is_empty();
                let title = if present {
                    t.title.clone()
                } else {
                    self.tr("No active media").to_owned()
                };
                let artist = if present {
                    t.artist.clone()
                } else {
                    self.tr("Open a media player").to_owned()
                };
                let mut cover = div()
                    .relative()
                    .size(px(126.))
                    .rounded(px(18.))
                    .bg(rgb(CARD))
                    .flex_shrink_0()
                    .shadow_lg();
                if let Some(pic) = t.art.as_ref().or(self.tools.hero.as_ref()) {
                    cover = cover.child(
                        img(pic.clone())
                            .size_full()
                            .rounded(px(18.))
                            .object_fit(ObjectFit::Cover),
                    )
                }
                if t.duration > 0 {
                    cover = cover.child(
                        div()
                            .absolute()
                            .bottom(px(7.))
                            .left(px(13.))
                            .right(px(13.))
                            .child(meter(
                                (100. * (t.elapsed.min(t.duration) as f32 / t.duration as f32))
                                    as u32,
                                ink,
                            )),
                    );
                }
                let mut controls = row().gap(px(4.)).h(px(38.)).child(
                    div()
                        .h(px(29.))
                        .flex_1()
                        .mr(px(9.))
                        .child(super::motion::spectrum(self.levels(), ink, 0xb396ff)),
                );
                for i in 1usize..=3 {
                    controls =
                        controls.child(
                            button(("island-media", i))
                                .rounded_full()
                                .size(px(36.))
                                .opacity(if present { 1. } else { 0.4 })
                                .when(i == 2, |d| d.bg(rgb(ink)))
                                .child(
                                    glyph(match i {
                                        1 => "\u{e892}",
                                        2 if t.playing => "\u{e769}",
                                        2 => "\u{e768}",
                                        _ => "\u{e893}",
                                    })
                                    .text_color(rgb(if i == 2 { BG } else { TEXT })),
                                )
                                .on_click(cx.listener(move |s, _, _, cx| {
                                    if !s.track.title.is_empty()
                                        && s.media
                                            .send(crate::media::Command::Transport(i as u8))
                                            .is_err()
                                    {
                                        s.note(s.tr("Media control unavailable").into());
                                        cx.notify()
                                    }
                                })),
                        );
                }
                body = body.child(cover).child(
                    col()
                        .min_w_0()
                        .flex_1()
                        .gap(px(4.))
                        .child(
                            row()
                                .gap(px(9.))
                                .child(bold(title, 20., TEXT).flex_1().truncate())
                                .when(t.duration > 0, |r| {
                                    let clock = |s: u64| format!("{}:{:02}", s / 60, s % 60);
                                    r.child(
                                        label(
                                            format!(
                                                "{} / {}",
                                                clock(t.elapsed.min(t.duration)),
                                                clock(t.duration)
                                            ),
                                            11.,
                                            ink,
                                        )
                                        .font_family("Cascadia Mono"),
                                    )
                                }),
                        )
                        .child(label(artist, 13., ink).truncate())
                        .child(controls),
                );
            }
            Activity::Focus => {
                let running = matches!(self.focus, Focus::Running(_));
                let progress = 1.
                    - self
                        .focus
                        .remaining(Instant::now(), self.minutes)
                        .as_secs_f32()
                        / (self.minutes * 60) as f32;
                body = body
                    .child(
                        row()
                            .relative()
                            .size(px(92.))
                            .justify_center()
                            .child(crate::art::dial(progress, ink))
                            .child(bold(format!("{:.0}%", progress * 100.), 14., ink)),
                    )
                    .child(
                        col()
                            .flex_1()
                            .gap(px(5.))
                            .child(bold(self.timer(), 39., TEXT).font_family("Cascadia Mono"))
                            .child(
                                div()
                                    .w(px(150.))
                                    .h(px(3.))
                                    .rounded_full()
                                    .bg(rgba(0xffffff29))
                                    .child(
                                        div()
                                            .h_full()
                                            .rounded_full()
                                            .w(relative(progress.clamp(0., 1.)))
                                            .bg(gradient(ink, 0xff89ac)),
                                    ),
                            )
                            .child(label(
                                format!(
                                    "{} min   ·   {}",
                                    self.minutes,
                                    self.tr(match self.focus {
                                        Focus::Ready => "Ready",
                                        Focus::Paused(_) => "Paused",
                                        Focus::Running(_) => "Focus",
                                        Focus::Done => "Focus complete",
                                    })
                                ),
                                13.,
                                ink,
                            )),
                    )
                    .child(
                        button("island-focus-reset")
                            .size(px(36.))
                            .rounded_full()
                            .bg(rgba(0x0b1021ca))
                            .child(glyph("\u{e777}"))
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.focus = Focus::Ready;
                                cx.notify()
                            })),
                    )
                    .child(
                        button("island-focus")
                            .size(px(50.))
                            .rounded_full()
                            .bg(rgb(ink))
                            .child(
                                glyph(if running { "\u{e769}" } else { "\u{e768}" })
                                    .text_size(px(19.))
                                    .text_color(rgb(BG)),
                            )
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.focus.toggle(Instant::now(), s.minutes);
                                cx.notify()
                            })),
                    );
            }
            Activity::System if self.tools.island.meter.is_some() => {
                if let Some(m) = self.tools.island.meter.as_ref() {
                    body = body.child(self.pacing_panel(m, cx));
                }
            }
            Activity::System => {
                for (key, n, h, c, icon) in [
                    (
                        "CPU",
                        self.state.usage.map(u32::from),
                        self.history,
                        ink,
                        "\u{e9d9}",
                    ),
                    (
                        "Memory",
                        Some(self.state.ram),
                        self.ram_history,
                        0x93bdff,
                        "\u{e950}",
                    ),
                ] {
                    let samples = &h[40 - self.sample_count.min(40)..];
                    let summary = if samples.is_empty() {
                        self.tr("Collecting samples").to_owned()
                    } else {
                        let avg = samples.iter().map(|&v| u32::from(v)).sum::<u32>() as f32
                            / samples.len() as f32;
                        format!(
                            "{}  {:.0}%     {}  {}%",
                            self.tr("Avg"),
                            avg,
                            self.tr("Peak"),
                            samples.iter().max().unwrap()
                        )
                    };
                    body = body.child(
                        col()
                            .relative()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .overflow_hidden()
                            .justify_between()
                            .rounded(px(18.))
                            .border_1()
                            .border_color(rgba((c << 8) | 62))
                            .bg(gradient(super::motion::blend(0x0b1021, c, 0.13), 0x080c19))
                            .px(px(15.))
                            .py(px(11.))
                            .child(
                                row()
                                    .gap(px(9.))
                                    .child(
                                        row()
                                            .relative()
                                            .size(px(45.))
                                            .justify_center()
                                            .when_some(n, |r, v| {
                                                r.child(crate::art::utilization(v, c))
                                            })
                                            .child(glyph(icon).text_color(rgb(c))),
                                    )
                                    .child(bold(self.tr(key), 14., TEXT))
                                    .child(div().flex_1())
                                    .when(wide && samples.len() >= 2, |r| {
                                        let change = i16::from(samples[samples.len() - 1])
                                            - i16::from(samples[samples.len() - 2]);
                                        r.child(
                                            row()
                                                .h(px(23.))
                                                .rounded_full()
                                                .px(px(8.))
                                                .bg(rgba((c << 8) | 26))
                                                .child(bold(
                                                    format!("{change:+} {}", self.tr("pp")),
                                                    11.,
                                                    c,
                                                )),
                                        )
                                    })
                                    .child(bold(
                                        n.map(|v| format!("{v}%")).unwrap_or_else(|| "—".into()),
                                        24.,
                                        c,
                                    )),
                            )
                            .child(crate::art::trace(h, self.sample_count, c))
                            .child(
                                row()
                                    .justify_between()
                                    .child(
                                        label(summary, 11., DIM)
                                            .font_family("Cascadia Mono")
                                            .truncate(),
                                    )
                                    .when(wide, |r| {
                                        r.child(label(format!("{}/40", samples.len()), 11., c))
                                    }),
                            ),
                    );
                }
            }
            Activity::Alerts => {
                let n = self.notifications.len();
                let idx = self.tools.island.notice.min(n.saturating_sub(1));
                let (time, message) =
                    self.notifications.get(idx).cloned().unwrap_or_else(|| {
                        (self.state.time.clone(), self.tr("All caught up").into())
                    });
                body = body
                    .child(
                        row()
                            .size(px(56.))
                            .rounded_full()
                            .justify_center()
                            .bg(rgb(ink))
                            .child(glyph("\u{e715}").text_size(px(24.)).text_color(rgb(BG))),
                    )
                    .child(
                        col()
                            .min_w_0()
                            .flex_1()
                            .gap(px(7.))
                            .child(label(
                                format!("{time}   ·   {} / {n}", (idx + 1).min(n)),
                                12.,
                                ink,
                            ))
                            .child(bold(message, 16., TEXT).truncate()),
                    )
                    .when(n > 1, |r| {
                        r.child(
                            button("island-next")
                                .size(px(38.))
                                .rounded_full()
                                .bg(rgba(0xffffff15))
                                .child(glyph("\u{e76c}"))
                                .on_click(cx.listener(move |s, _, _, cx| {
                                    s.tools.island.transient = None;
                                    s.tools.island.notice = (idx + 1) % n;
                                    cx.notify()
                                })),
                        )
                    });
            }
        }
        let moving = self.motion_allowed();
        let x = self.tools.light.x();
        let light = self.colors().1;
        let art = div().absolute().inset_0();
        let art = if moving {
            art.with_animation(
                "island-light",
                Animation::new(std::time::Duration::from_secs(12)).repeat(),
                move |d, t| {
                    d.child(super::prism::glass(ink, light, t, x))
                        .child(veil(ink, light, t))
                },
            )
            .into_any_element()
        } else {
            art.child(veil(ink, light, 0.)).into_any_element()
        };
        let content = if moving {
            body.with_animation(
                ("island-switch", page as usize),
                Animation::new(std::time::Duration::from_millis(460)),
                |d, t| {
                    let f = entrance(t);
                    d.left(px((1. - f) * 24.)).opacity(f.clamp(0., 1.))
                },
            )
            .into_any_element()
        } else {
            body.into_any_element()
        };
        let top = self.top;
        let panel = col()
            .relative()
            .size_full()
            .overflow_hidden()
            .rounded(px(27.))
            .p(px(16.))
            .gap(px(9.))
            .border_1()
            .border_color(rgba((ink << 8) | 89))
            .bg(gradient(shade, 0x080a15))
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(27.))
                    .bg(linear_gradient(
                        180.,
                        linear_color_stop(rgba((ink << 8) | 32), 0.),
                        linear_color_stop(rgba(0x0406105a), 1.),
                    )),
            )
            .on_mouse_move(cx.listener(|s, _, _, _| {
                if s.tools.island.transient.is_some() && s.tools.island.group.is_some() {
                    s.tools.island.transient =
                        Some(Instant::now() + std::time::Duration::from_secs(5))
                }
            }))
            .child(art)
            .child(tabs.on_scroll(cx.listener(|s, e: &ScrollEvent, _, cx| s.dock_scroll(e, cx))))
            .child(div().flex_1().min_h_0().child(content))
            .when(wide && !quotas, |d| d.child(self.deck(ink, cx)))
            .child(
                div()
                    .absolute()
                    .left(relative(0.39))
                    .w(relative(0.22))
                    .h(px(16.))
                    .when(top, |d| d.bottom_0())
                    .when(!top, |d| d.top_0())
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_ns_resize()
                    .child(
                        div()
                            .w(px(if wide { 78. } else { 48. }))
                            .h(px(4.))
                            .rounded_full()
                            .bg(rgba((ink << 8) | 140)),
                    )
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|s, _, w, cx| s.start_pull(w.scale_factor(), cx)),
                    ),
            )
            .when(self.tools.island.transient.is_some(), |d| {
                d.child(
                    div()
                        .absolute()
                        .left(px(24.))
                        .bottom(px(7.))
                        .h(px(2.))
                        .rounded_full()
                        .w(relative(
                            0.9 * self
                                .tools
                                .island
                                .transient
                                .unwrap()
                                .saturating_duration_since(Instant::now())
                                .as_secs_f32()
                                / 6.,
                        ))
                        .bg(rgb(ink)),
                )
            });
        let panel = if moving {
            panel
                .with_animation(
                    ("island-rise", wide as usize),
                    Animation::new(std::time::Duration::from_millis(460)),
                    move |d, t| {
                        let f = entrance(t);
                        d.top(px((1. - f) * if top { -44. } else { 44. }))
                            .opacity(f.clamp(0., 1.))
                    },
                )
                .into_any_element()
        } else {
            panel.into_any_element()
        };
        row()
            .justify_center()
            .w_full()
            .h(px(crate::desktop::island_height()))
            .flex_shrink_0()
            .when(top, |r| r.pt(px(8.)))
            .when(!top, |r| r.pb(px(8.)))
            .child(
                div()
                    .w(px(crate::desktop::island_width()))
                    .max_w_full()
                    .h_full()
                    .child(panel),
            )
            .into_any_element()
    }
}
