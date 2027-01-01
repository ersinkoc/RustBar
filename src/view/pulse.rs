use super::*;
const SEA: u32 = 0x75edcf;
const SKY: u32 = 0x88c8ff;
const GOLD: u32 = 0xffc284;
const ROSE: u32 = 0xff9bb4;
fn ram_size(bytes: u64) -> String {
    if bytes >= 1 << 30 {
        format!("{:.2} GiB", bytes as f64 / 1073741824.)
    } else {
        format!("{} MiB", bytes >> 20)
    }
}
fn line(values: &[Option<u32>]) -> impl IntoElement {
    let samples = values.to_vec();
    canvas(
        |_, _, _| (),
        move |bounds, _, w, _| {
            let width = f32::from(bounds.size.width);
            let height = f32::from(bounds.size.height);
            let max = samples.iter().flatten().copied().max().unwrap_or(1).max(1) as f32;
            let at = |x: f32, y: f32| bounds.origin + point(px(x), px(y));
            for i in 0..4 {
                w.paint_quad(fill(
                    Bounds::new(at(0., height * i as f32 / 4.), size(px(width), px(1.))),
                    rgba(0xffffff12),
                ));
            }
            let mut last = None;
            for (i, sample) in samples.iter().enumerate() {
                let x = 5. + (width - 10.) * i as f32 / 11.;
                let Some(ms) = sample else {
                    last = None;
                    w.paint_quad(fill(
                        Bounds::new(at(x - 2., height - 5.), size(px(4.), px(4.))),
                        rgb(ROSE),
                    ));
                    continue;
                };
                let y = height - 6. - (*ms as f32 / max) * (height - 12.);
                let color = super::motion::blend(SKY, SEA, i as f32 / 11.);
                if let Some((lx, ly)) = last {
                    let mut curve = PathBuilder::stroke(px(2.4));
                    curve.move_to(at(lx, ly));
                    for j in 1..=16 {
                        let f = j as f32 / 16.;
                        curve.line_to(at(lx + f * (x - lx), ly + (y - ly) * f * f * (3. - 2. * f)));
                    }
                    if let Ok(path) = curve.build() {
                        w.paint_path(path, rgb(color))
                    }
                }
                last = Some((x, y));
                w.paint_quad(fill(
                    Bounds::new(at(x - 1., y), size(px(2.), px(height - y))),
                    rgba((color << 8) | 42),
                ));
                for (r, alpha) in [(5., 50), (2.5, 255)] {
                    w.paint_quad(
                        fill(
                            Bounds::new(at(x - r, y - r), size(px(2. * r), px(2. * r))),
                            rgba((color << 8) | alpha),
                        )
                        .corner_radii(px(r)),
                    );
                }
            }
        },
    )
    .size_full()
}

impl Bar {
    pub(super) fn core_card(&self, body: Div, index: usize, cx: &mut Context<Self>) -> Div {
        let p = &self.tools.pulse;
        let count = p.cores.len();
        let pages = count.div_ceil(32).max(1);
        let start = p.page * 32;
        let valid = p.cores.iter().flatten().count();
        if valid == 0 {
            return body.justify_center().child(label(
                self.tr(if p.local_ready {
                    "Unavailable"
                } else {
                    "Reading counters"
                }),
                13.,
                DIM,
            ));
        }
        let avg = p
            .cores
            .iter()
            .flatten()
            .map(|n| usize::from(*n))
            .sum::<usize>()
            / valid;
        let mut heat = col().flex_1().gap(px(4.)).my(px(7.));
        for (r, chunk) in p.cores[start..count.min(start + 32)].chunks(8).enumerate() {
            let mut line = row().flex_1().gap(px(4.));
            for (c, n) in chunk.iter().enumerate() {
                let ink = match n {
                    Some(80..) => ROSE,
                    Some(60..) => GOLD,
                    Some(30..) => SEA,
                    _ => SKY,
                };
                let id = start + r * 8 + c;
                let v = *n;
                let intensity = v.map_or(0.08, |n| 0.15 + f32::from(n) * 0.008);
                line = line.child(
                    button(("cpu-cell", index * 65536 + id))
                        .rounded(px(5.))
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .bg(rgb(super::motion::blend(0x101a2c, ink, intensity)))
                        .child(bold(
                            v.map_or_else(|| "–".into(), |n| n.to_string()),
                            11.,
                            if intensity > 0.5 { BG } else { TEXT },
                        ))
                        .on_click(cx.listener(move |bar, _, _, cx| {
                            if let Some(v) = v {
                                bar.note(format!("CPU {id}   ·   {v}%"));
                                cx.notify()
                            }
                        })),
                );
            }
            heat = heat.child(line)
        }
        body.child(
            row()
                .gap(px(8.))
                .child(bold(format!("{avg}%"), 26., SEA))
                .child(label(self.tr("Average"), 12., DIM))
                .child(div().flex_1())
                .child(label(
                    format!("{count} {}", self.tr("logical CPUs")),
                    12.,
                    TEXT,
                ))
                .when(pages > 1, |r| {
                    r.child(
                        button(("core-page", index))
                            .gap(px(4.))
                            .h(px(24.))
                            .px(px(6.))
                            .bg(rgb(LINE))
                            .child(label(format!("{}/{pages}", p.page + 1), 12., SKY))
                            .child(glyph("\u{e76c}"))
                            .on_click(cx.listener(move |bar, _, _, cx| {
                                bar.tools.pulse.page = (bar.tools.pulse.page + 1) % pages;
                                cx.notify()
                            })),
                    )
                }),
        )
        .child(heat)
        .child(
            row()
                .justify_between()
                .child(label(
                    format!("CPU {start} – {}", count.min(start + 32) - 1),
                    11.,
                    DIM,
                ))
                .child(label(self.tr("Load per logical CPU (%)"), 11., DIM)),
        )
    }
    pub(super) fn memory_card(&self, mut body: Div) -> Div {
        let p = &self.tools.pulse;
        let Some((_, peak)) = p.memory.first() else {
            return body.justify_center().child(label(
                self.tr(if p.local_ready {
                    "Unavailable"
                } else {
                    "Reading counters"
                }),
                13.,
                DIM,
            ));
        };
        for (i, (name, n)) in p.memory.iter().enumerate() {
            let color = [SEA, SKY, IRIS, GOLD][i];
            body = body.child(
                row()
                    .gap(px(10.))
                    .child(
                        row()
                            .justify_center()
                            .rounded(px(9.))
                            .size(px(29.))
                            .bg(rgba((color << 8) | 32))
                            .child(bold(
                                name.chars().take(1).collect::<String>().to_uppercase(),
                                13.,
                                color,
                            )),
                    )
                    .child(
                        col()
                            .gap(px(4.))
                            .flex_1()
                            .min_w_0()
                            .child(
                                row()
                                    .gap(px(7.))
                                    .child(bold(name.clone(), 13., TEXT).flex_1().truncate())
                                    .child(label(ram_size(*n), 12., color)),
                            )
                            .child(
                                div()
                                    .h(px(4.))
                                    .w_full()
                                    .rounded_full()
                                    .bg(rgba(0xffffff16))
                                    .child(
                                        div()
                                            .rounded_full()
                                            .h_full()
                                            .w(relative(*n as f32 / (*peak).max(1) as f32))
                                            .bg(gradient(
                                                color,
                                                super::motion::blend(color, BG, 0.42),
                                            )),
                                    ),
                            ),
                    ),
            )
        }
        body.child(
            label(
                self.tr("Working set by app · shared pages may repeat"),
                11.,
                DIM,
            )
            .truncate(),
        )
    }

    pub(super) fn latency_card(&self, body: Div, index: usize, cx: &mut Context<Self>) -> Div {
        let p = &self.tools.pulse;
        let seen = p.latency.len();
        let active = p.remaining > 0;
        let failed = p.latency.iter().filter(|v| v.is_none()).count();
        let value = p
            .average()
            .map_or_else(|| "—".into(), |n| format!("{n} ms"));
        body.child(
            row()
                .gap(px(8.))
                .child(bold(value, 26., SKY))
                .child(label(self.tr("Average"), 12., DIM))
                .child(div().flex_1())
                .child(
                    button(("pulse-test", index))
                        .rounded_full()
                        .px(px(12.))
                        .h(px(30.))
                        .gap(px(6.))
                        .bg(rgb(if active { ROSE } else { SKY }))
                        .child(
                            glyph(if active { "\u{e71a}" } else { "\u{e768}" })
                                .text_size(px(12.))
                                .text_color(rgb(BG)),
                        )
                        .child(bold(
                            self.tr(if active { "Stop" } else { "Run 12 checks" }),
                            12.,
                            BG,
                        ))
                        .on_click(cx.listener(|bar, _, _, cx| bar.run_latency(cx))),
                ),
        )
        .child(div().h(px(74.)).w_full().child(line(&p.latency)))
        .child(
            row()
                .justify_between()
                .child(label("HTTPS   ·   www.gstatic.com", 11., DIM))
                .child(label(
                    format!("{seen}/12   ·   {failed} {}", self.tr("failed")),
                    11.,
                    if failed > 0 { ROSE } else { DIM },
                )),
        )
    }
    pub(super) fn ip_card(&self, index: usize, cx: &mut Context<Self>) -> Div {
        let p = &self.tools.pulse;
        let ip = p.address;
        let shown = ip.is_some() && p.reveal;
        let title = if shown {
            ip.unwrap().to_string()
        } else if ip.is_some() {
            "••• . ••• . ••• . •••".into()
        } else {
            self.tr(if p.looking {
                "Checking"
            } else if p.failed {
                "Unavailable"
            } else {
                "Not requested"
            })
            .to_owned()
        };
        let width = title.len();
        col()
            .relative()
            .flex_1()
            .min_h_0()
            .rounded(px(18.))
            .overflow_hidden()
            .bg(rgb(BG))
            .child(self.panorama(2))
            .child(
                col()
                    .relative()
                    .size_full()
                    .p(px(14.))
                    .justify_between()
                    .child(
                        row()
                            .gap(px(7.))
                            .child(glyph("\u{e774}").text_color(rgb(SEA)))
                            .child(bold(
                                if ip.is_some_and(|v| v.is_ipv6()) {
                                    "IPv6"
                                } else if ip.is_some() {
                                    "IPv4"
                                } else {
                                    "IPv4 / IPv6"
                                },
                                12.,
                                SEA,
                            ))
                            .child(div().flex_1())
                            .when_some(p.expires, |r, until| {
                                r.child(label(
                                    format!(
                                        "{}s",
                                        until.saturating_duration_since(Instant::now()).as_secs()
                                    ),
                                    12.,
                                    TEXT,
                                ))
                            }),
                    )
                    .child(
                        div()
                            .text_size(px(if width > 24 {
                                13.
                            } else if width > 16 {
                                17.
                            } else {
                                22.
                            }))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(TEXT))
                            .child(title),
                    )
                    .child(
                        row()
                            .gap(px(7.))
                            .child(
                                button(("pulse-ip", index))
                                    .rounded_full()
                                    .px(px(12.))
                                    .h(px(28.))
                                    .bg(rgb(SEA))
                                    .child(bold(
                                        self.tr(if ip.is_none() {
                                            "Look up IP"
                                        } else if shown {
                                            "Hide"
                                        } else {
                                            "Reveal"
                                        }),
                                        12.,
                                        BG,
                                    ))
                                    .on_click(cx.listener(|bar, _, _, cx| {
                                        let p = &mut bar.tools.pulse;
                                        if p.address.is_none() {
                                            bar.request_ip(cx)
                                        } else {
                                            p.reveal = !p.reveal;
                                            cx.notify()
                                        }
                                    })),
                            )
                            .when(ip.is_some(), |r| {
                                r.child(
                                    button(("ip-clear", index))
                                        .rounded_full()
                                        .h(px(28.))
                                        .px(px(9.))
                                        .bg(rgba(0xffffff26))
                                        .child(label(self.tr("Clear"), 12., TEXT))
                                        .on_click(cx.listener(|bar, _, _, cx| {
                                            let p = &mut bar.tools.pulse;
                                            p.address = None;
                                            p.expires = None;
                                            p.reveal = false;
                                            cx.notify()
                                        })),
                                )
                            }),
                    )
                    .child(label("api64.ipify.org   ·   HTTPS", 11., TEXT)),
            )
    }
}
