use super::*;
use crate::{downloads::bytes, dynamics::Activity};

const SKY: u32 = 0x8bcaff;
const MINT: u32 = 0x88f9ba;
const LILAC: u32 = 0xd7b5ff;
pub(super) fn duration(sec: u64) -> String {
    if sec >= 3600 {
        format!("{}:{:02}:{:02}", sec / 3600, sec / 60 % 60, sec % 60)
    } else {
        format!("{:02}:{:02}", sec / 60, sec % 60)
    }
}

// A relative throughput trace. Never infer completion from download speed.
fn throughput(samples: [f32; 24]) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let peak = samples.iter().copied().fold(1_f32, f32::max);
            let position = |i: usize| {
                bounds.origin
                    + point(
                        bounds.size.width * i as f32 / 23.,
                        bounds.size.height * (1. - samples[i] / peak),
                    )
            };
            let mut area = PathBuilder::fill();
            area.move_to(bounds.origin + point(px(0.), bounds.size.height));
            for i in 0..24 {
                area.line_to(position(i));
            }
            area.line_to(bounds.origin + point(bounds.size.width, bounds.size.height));
            area.close();
            if let Ok(mesh) = area.build() {
                window.paint_path(
                    mesh,
                    linear_gradient(
                        180.,
                        linear_color_stop(rgba(0x71ffd694), 0.),
                        linear_color_stop(rgba(0x5395ff08), 1.),
                    ),
                )
            }
            for (width, alpha) in [(5., 36), (1.6, 255)] {
                let mut path = PathBuilder::stroke(px(width));
                path.move_to(position(0));
                for i in 1..24 {
                    path.line_to(position(i));
                }
                if let Ok(mesh) = path.build() {
                    window.paint_path(mesh, rgba((MINT << 8) | alpha))
                }
            }
            for (r, alpha) in [(5., 55), (2.5, 255)] {
                window.paint_quad(
                    fill(
                        Bounds::new(
                            position(23) - point(px(r), px(r)),
                            size(px(r * 2.), px(r * 2.)),
                        ),
                        rgba((MINT << 8) | alpha),
                    )
                    .corner_radii(px(r)),
                )
            }
        },
    )
    .w(px(144.))
    .h(px(23.))
}

fn transfer_meter(percent: u32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let step = bounds.size.width / 48.;
            let fraction = percent.min(100) as f32 / 100.;
            for i in 0..48 {
                let u = i as f32 / 48.;
                let color = super::motion::blend(0x9195ff, 0x65ffe1, u);
                let segment = Bounds::new(
                    bounds.origin + point(step * i as f32, px(0.)),
                    size((step - px(2.)).max(px(1.)), bounds.size.height),
                );
                window.paint_quad(fill(segment, rgba(0xffffff21)).corner_radii(px(2.)));
                let portion = ((fraction - u) * 48.).clamp(0., 1.);
                if portion > 0. {
                    window.paint_quad(
                        fill(
                            Bounds::new(
                                segment.origin,
                                size(segment.size.width * portion, segment.size.height),
                            ),
                            rgb(color),
                        )
                        .corner_radii(px(2.)),
                    );
                }
            }
        },
    )
    .w_full()
    .h(px(8.))
}

fn gauge(value: Option<u32>, ink: u32, motion: bool, charging: bool) -> AnyElement {
    let draw = move |t: f32| {
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let c = bounds.center();
                let r = f32::from(bounds.size.height.min(bounds.size.width)) * 0.5;
                let polar = |p: f32, radius: f32| {
                    let angle = p * std::f32::consts::TAU;
                    c + point(px(angle.sin() * radius * r), px(-angle.cos() * radius * r))
                };
                let dot = |p: Point<Pixels>, radius: f32, color: u32| {
                    fill(
                        Bounds::new(
                            p - point(px(radius), px(radius)),
                            size(px(radius * 2.), px(radius * 2.)),
                        ),
                        rgba(color),
                    )
                    .corner_radii(px(radius))
                };
                for n in 0..5 {
                    window.paint_quad(dot(c, r * (0.66 + n as f32 * 0.08), (ink << 8) | 7));
                }
                let fraction = value.unwrap_or(0) as f32 / 100.;
                let mut lit = PathBuilder::stroke(px(2.));
                let mut dim = PathBuilder::stroke(px(1.4));
                for n in 0..72 {
                    let u = n as f32 / 72.;
                    let on = u < fraction;
                    let pulse = if motion {
                        (1. - (t - u).rem_euclid(1.)).powi(8)
                    } else {
                        0.
                    };
                    let tick = if on { &mut lit } else { &mut dim };
                    tick.move_to(polar(u, if n % 6 == 0 { 0.79 } else { 0.835 }));
                    tick.line_to(polar(u, 0.93 + 0.06 * pulse));
                }
                for (ticks, alpha) in [(lit, 225), (dim, 65)] {
                    if let Ok(path) = ticks.build() {
                        window.paint_path(path, rgba((ink << 8) | alpha))
                    }
                }
                if fraction > 0. {
                    let mut line = PathBuilder::stroke(px(4.));
                    for i in 0..=96 {
                        let p = polar(i as f32 * fraction / 96., 0.70);
                        if i == 0 {
                            line.move_to(p)
                        } else {
                            line.line_to(p)
                        }
                    }
                    if let Ok(path) = line.build() {
                        window.paint_path(path, rgb(ink))
                    }
                    let p = polar(fraction, 0.70);
                    window.paint_quad(dot(p, 7., (ink << 8) | 68));
                    window.paint_quad(dot(p, 3., 0xffffffff));
                }
                if charging && motion {
                    for i in 0..10 {
                        let u = (t + i as f32 * 0.1).fract();
                        let p = polar(i as f32 * 0.381 + u * 0.09, 0.97 - 0.42 * u);
                        window.paint_quad(dot(
                            p,
                            1.8,
                            (ink << 8) | ((std::f32::consts::PI * u).sin() * 220.) as u32,
                        ))
                    }
                }
            },
        )
        .size_full()
    };
    let layer = div().absolute().inset_0();
    if motion {
        layer
            .with_animation(
                "live-gauge",
                Animation::new(std::time::Duration::from_millis(if charging {
                    1800
                } else {
                    3200
                }))
                .repeat(),
                move |d, t| d.child(draw(t)),
            )
            .into_any_element()
    } else {
        layer.child(draw(0.)).into_any_element()
    }
}
fn battery_cells(pct: Option<u8>, charging: bool, motion: bool, color: u32) -> AnyElement {
    let draw = move |t: f32| {
        // A single canvas avoids two layout nodes per battery segment.
        canvas(
            |_, _, _| (),
            move |b, _, window, _| {
                let pitch = b.size.width / 24.;
                let width = (pitch - px(1.5)).max(px(1.));
                for i in 0..24 {
                    let u = i as f32 / 24.;
                    let level = (pct.unwrap_or(0) as f32 * 0.24 - i as f32).clamp(0., 1.);
                    let wave = if charging && motion {
                        (1. - (t - u).rem_euclid(1.)).powi(5)
                    } else {
                        0.
                    };
                    let start = b.origin + point(pitch * i as f32, px(0.));
                    let cell = |w| Bounds::new(start, size(w, b.size.height));
                    window.paint_quad(fill(cell(width), rgba(0xffffff16)).corner_radii(px(3.)));
                    if level > 0. {
                        let tint = super::motion::blend(
                            if charging { 0x4ab8d9 } else { color },
                            color,
                            (u * 1.6).min(1.),
                        );
                        let alpha = if charging && motion {
                            155. + 100. * wave
                        } else {
                            213.
                        };
                        window.paint_quad(
                            fill(cell(width * level), rgba((tint << 8) | alpha as u32))
                                .corner_radii(px(3.)),
                        );
                    }
                }
            },
        )
        .size_full()
    };
    let layer = div().h(px(23.)).w_full();
    if charging && motion {
        layer
            .with_animation(
                "charging-cells",
                Animation::new(std::time::Duration::from_millis(1700)).repeat(),
                move |d, t| d.child(draw(t)),
            )
            .into_any_element()
    } else {
        layer.child(draw(0.)).into_any_element()
    }
}
fn stream_bars(samples: [u8; 24], ink: u32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let step = bounds.size.width / 24.;
            let w = (step - px(1.5)).max(px(1.));
            let h = bounds.size.height;
            for (i, sample) in samples.iter().enumerate() {
                let x = bounds.origin.x + step * i as f32;
                let height = px(2.) + (h - px(3.)) * (*sample).min(100) as f32 / 100.;
                let color = super::motion::blend(ink, MINT, i as f32 / 23.);
                let origin = point(x, bounds.origin.y + h - height);
                window.paint_quad(
                    fill(
                        Bounds::new(origin, size(w, height)),
                        linear_gradient(
                            180.,
                            linear_color_stop(rgba((color << 8) | 235), 0.),
                            linear_color_stop(rgba((color << 8) | 36), 1.),
                        ),
                    )
                    .corner_radii(px(2.)),
                );
                if *sample > 0 {
                    window.paint_quad(
                        fill(Bounds::new(origin, size(w, px(2.))), rgb(color)).corner_radii(px(1.)),
                    )
                }
            }
        },
    )
    .w_full()
    .h(px(36.))
}
fn number(n: Option<u32>) -> String {
    n.map(|p| format!("{p}%"))
        .unwrap_or_else(|| "—".to_string())
}
fn power_color(p: Option<u8>, charging: bool) -> u32 {
    if charging {
        MINT
    } else {
        match p {
            Some(0..=10) => 0xff8595,
            Some(11..=20) => 0xffc475,
            _ => MINT,
        }
    }
}
impl Bar {
    pub(crate) fn select_live_activity(&mut self, page: Activity) {
        self.tools.island.select(page);
        if page == Activity::Downloads {
            self.tools.island.transfer = self
                .tools
                .downloads
                .items
                .iter()
                .position(|t| t.active())
                .unwrap_or_default();
        } else if page == Activity::Agents {
            self.tools.island.agent = self
                .tools
                .agents
                .iter()
                .position(|a| !a.ended)
                .unwrap_or_default();
        }
    }
    pub(super) fn activity_running(&self, page: Activity) -> bool {
        match page {
            Activity::Live | Activity::System => false,
            Activity::Downloads => {
                self.tools.downloads.items.iter().any(|d| d.active())
                    || self
                        .tools
                        .drop_link
                        .view
                        .items
                        .iter()
                        .any(|i| i.state == "Transferring")
            }
            Activity::Agents => self.tools.agents.iter().any(|a| !a.ended),
            Activity::Power => {
                self.tools.controls.charging || self.tools.controls.battery.is_some_and(|v| v <= 20)
            }
            Activity::Media => self.track.playing,
            Activity::Focus => matches!(self.focus, Focus::Running(_)),
            Activity::Alerts => self.unread,
        }
    }
    pub(super) fn live_count_island(&self) -> usize {
        [
            Activity::Power,
            Activity::Media,
            Activity::Focus,
            Activity::Alerts,
        ]
        .into_iter()
        .filter(|a| self.activity_running(*a))
        .count()
            + self.tools.operations.rows.len()
            + usize::from(self.tools.signals.privacy())
            + self.tools.agents.iter().filter(|a| !a.ended).count()
            + self
                .tools
                .downloads
                .items
                .iter()
                .filter(|t| t.active())
                .count()
    }
    pub(super) fn open_agent(&mut self, cx: &mut Context<Self>) {
        if let Some(agent) = self.tools.agents.get(
            self.tools
                .island
                .agent
                .min(self.tools.agents.len().saturating_sub(1)),
        ) && self
            .tools
            .sessions
            .get(agent.slot)
            .is_some_and(|s| s.title.eq_ignore_ascii_case(&format!("{}.exe", agent.name)))
        {
            self.tools.active = agent.slot;
            self.navigate(8, cx);
        } else {
            self.navigate(7, cx)
        }
    }
    pub(super) fn transfer_panel(&self, cx: &mut Context<Self>) -> Div {
        if self.tools.drop_link.running()
            && !self.tools.drop_link.view.items.is_empty()
            && !self.tools.downloads.items.iter().any(|d| d.active())
        {
            return self.drop_summary(cx);
        }
        let data = &self.tools.downloads;
        let n = data.items.len();
        let i = self.tools.island.transfer.min(n.saturating_sub(1));
        let current = data.items.get(i);
        let percent = current.and_then(|t| t.percent());
        let ring = row()
            .relative()
            .size(px(133.))
            .justify_center()
            .flex_shrink_0()
            .child(gauge(
                percent,
                SKY,
                self.motion_allowed() && current.is_some_and(|d| d.active()),
                false,
            ))
            .child(
                col()
                    .items_center()
                    .gap(px(3.))
                    .child(glyph("\u{e896}").text_color(rgb(SKY)).text_size(px(20.)))
                    .child(bold(number(percent), 20., TEXT)),
            );
        let mut panel = row().size_full().gap(px(18.)).child(ring);
        if let Some(t) = current {
            let progress = if let Some(total) = t.total {
                format!("{} / {}", bytes(t.bytes), bytes(total))
            } else {
                format!("{} · {}", bytes(t.bytes), self.tr("Unknown size"))
            };
            let mut details = col()
                .min_w_0()
                .flex_1()
                .gap(px(7.))
                .child(
                    row()
                        .gap(px(8.))
                        .child(div().size(px(7.)).rounded_full().bg(rgb(SKY)))
                        .child(bold(
                            if t.bits { "BITS" } else { self.tr("Downloads") },
                            12.,
                            SKY,
                        ))
                        .child(label(self.tr(t.state), 12., DIM))
                        .child(div().flex_1())
                        .child(label(format!("{} / {n}", i + 1), 12., TEXT)),
                )
                .child(
                    row()
                        .gap(px(14.))
                        .child(
                            bold(t.name.clone(), 20., TEXT)
                                .flex_1()
                                .min_w_0()
                                .truncate(),
                        )
                        .when(t.history.iter().any(|v| *v > 0.), |r| {
                            r.child(
                                row()
                                    .flex_shrink_0()
                                    .px(px(12.))
                                    .h(px(32.))
                                    .rounded(px(9.))
                                    .bg(rgba(0x071126c8))
                                    .child(throughput(t.history)),
                            )
                        }),
                )
                .child(label(progress, 13., TEXT).truncate());
            if let Some(v) = percent {
                details = details.child(transfer_meter(v))
            }
            details = details.child(
                row()
                    .gap(px(9.))
                    .child(bold(
                        if t.rate > 0. {
                            format!("{}/s", bytes(t.rate as u64))
                        } else {
                            "—".to_string()
                        },
                        14.,
                        SKY,
                    ))
                    .when_some(t.eta(), |r, eta| {
                        r.child(label(
                            format!("·  {} {}", duration(eta), self.tr("remaining")),
                            12.,
                            DIM,
                        ))
                    }),
            );
            panel = panel.child(details).when(n > 1, |r| {
                r.child(
                    button("cycle-transfer")
                        .size(px(34.))
                        .rounded_full()
                        .bg(rgba(0xffffff12))
                        .child(glyph("\u{e76c}"))
                        .on_click(cx.listener(move |s, _, _, cx| {
                            s.tools.island.transfer = (i + 1) % n;
                            cx.notify()
                        })),
                )
            });
        } else {
            panel = panel.child(
                col()
                    .gap(px(7.))
                    .child(bold(self.tr("No downloads detected"), 19., TEXT))
                    .child(label(
                        self.tr(if std::env::args().any(|a| a == "--no-downloads") {
                            "Download monitoring off"
                        } else if data.bits_available && data.folder_available {
                            "BITS and Downloads folder"
                        } else {
                            "Limited download sources"
                        }),
                        13.,
                        SKY,
                    )),
            );
        }
        panel
    }
    pub(super) fn power_panel(&self) -> Div {
        let p = &self.tools.controls;
        let color = power_color(p.battery, p.charging);
        let info = if let Some(left) = p.remaining {
            format!("{} {}", duration(left.into()), self.tr("remaining"))
        } else {
            self.tr(p.power.unwrap_or("Unavailable")).into()
        };
        row()
            .size_full()
            .gap(px(20.))
            .child(
                row()
                    .size(px(138.))
                    .relative()
                    .justify_center()
                    .child(gauge(
                        p.battery.map(u32::from),
                        color,
                        p.charging && self.motion_allowed(),
                        true,
                    ))
                    .child(
                        col()
                            .items_center()
                            .gap(px(4.))
                            .child(
                                glyph(if p.charging { "\u{e945}" } else { "\u{e83e}" })
                                    .text_size(px(21.))
                                    .text_color(rgb(color)),
                            )
                            .child(bold(number(p.battery.map(u32::from)), 22., TEXT)),
                    ),
            )
            .child(
                col()
                    .min_w_0()
                    .flex_1()
                    .gap(px(14.))
                    .child(
                        row()
                            .gap(px(9.))
                            .child(div().rounded_full().size(px(8.)).bg(rgb(color)))
                            .child(bold(self.tr(p.power_label()), 23., TEXT)),
                    )
                    .when(p.battery.is_some(), |d| {
                        d.child(battery_cells(
                            p.battery,
                            p.charging,
                            self.motion_allowed(),
                            color,
                        ))
                    })
                    .child(
                        row()
                            .justify_between()
                            .child(label(info, 13., color))
                            .when(p.saver, |r| {
                                r.child(label(self.tr("Battery saver"), 12., DIM))
                            }),
                    ),
            )
    }
    pub(super) fn agent_panel(&self, cx: &mut Context<Self>) -> Div {
        let n = self.tools.agents.len();
        let i = self.tools.island.agent.min(n.saturating_sub(1));
        let mut panel = row().size_full().gap(px(16.));
        let Some(agent) = self.tools.agents.get(i) else {
            return panel
                .child(glyph("\u{e756}").text_size(px(48.)).text_color(rgb(LILAC)))
                .child(bold(self.tr("No agent sessions"), 18., TEXT).flex_1())
                .child(
                    button("open-developer")
                        .h(px(36.))
                        .px(px(15.))
                        .bg(rgb(ACTIVE))
                        .child(bold(self.tr("Developer"), 13., TEXT))
                        .on_click(cx.listener(|s, _, _, cx| s.navigate(7, cx))),
                );
        };
        let mut tabs = col().gap(px(4.)).w(px(150.));
        for (j, a) in self.tools.agents.iter().enumerate() {
            tabs = tabs.child(
                button(("agent-tab", j))
                    .justify_start()
                    .gap(px(9.))
                    .px(px(11.))
                    .h(px(30.))
                    .rounded_full()
                    .border_1()
                    .border_color(rgba(if i == j { 0xd7b5ff84 } else { 0xffffff11 }))
                    .bg(if i == j {
                        rgba(0xd7b5ff39)
                    } else {
                        rgba(0x0000003c)
                    })
                    .child(div().rounded_full().size(px(6.)).bg(rgb(if a.ended {
                        DIM
                    } else if a.output {
                        MINT
                    } else {
                        LILAC
                    })))
                    .child(bold(format!("{}  ·  {}", a.name, a.slot + 1), 13., TEXT))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.tools.island.agent = j;
                        cx.notify()
                    })),
            );
        }
        panel = panel.child(tabs).child(
            col()
                .flex_1()
                .gap(px(9.))
                .child(
                    row()
                        .justify_between()
                        .child(bold(agent.name, 21., TEXT))
                        .when(self.tools.island.wide, |r| {
                            r.child(
                                row()
                                    .h(px(24.))
                                    .rounded_full()
                                    .px(px(11.))
                                    .gap(px(7.))
                                    .bg(rgba(0x74efd623))
                                    .child(div().size(px(6.)).rounded_full().bg(rgb(MINT)))
                                    .child(bold(
                                        format!("PTY  ·  {}", bytes(agent.sample_bytes)),
                                        12.,
                                        MINT,
                                    )),
                            )
                        })
                        .child(
                            bold(duration(agent.elapsed), 16., LILAC).font_family("Cascadia Mono"),
                        ),
                )
                .child(
                    div()
                        .rounded(px(11.))
                        .bg(rgba(0x04081aa8))
                        .px(px(9.))
                        .py(px(6.))
                        .child(stream_bars(agent.history, LILAC)),
                )
                .child(
                    row()
                        .justify_between()
                        .child(label(
                            self.tr(if agent.ended {
                                "Exited"
                            } else if agent.output {
                                "Recent output"
                            } else {
                                "Session open"
                            }),
                            13.,
                            LILAC,
                        ))
                        .child(
                            button("goto-agent")
                                .px(px(10.))
                                .h(px(31.))
                                .gap(px(6.))
                                .bg(rgb(ACTIVE))
                                .child(glyph("\u{e756}"))
                                .child(bold(self.tr("Terminal"), 12., TEXT))
                                .on_click(cx.listener(|s, _, _, cx| s.open_agent(cx))),
                        ),
                ),
        );
        panel
    }

    pub(super) fn live_panel(&self, cx: &mut Context<Self>) -> Div {
        let power = &self.tools.controls;
        let downloads = &self.tools.downloads.items;
        let transfer = downloads
            .iter()
            .find(|t| t.active())
            .or_else(|| downloads.first());
        let agent = self
            .tools
            .agents
            .iter()
            .find(|s| !s.ended)
            .or_else(|| self.tools.agents.first());
        let mut cards = row().gap(px(9.)).items_stretch().flex_1().min_h_0();
        for (slot, (page, key, code, color)) in [
            (Activity::Downloads, "Downloads", "\u{e896}", SKY),
            (
                Activity::Power,
                "Power",
                "\u{e945}",
                power_color(power.battery, power.charging),
            ),
            (Activity::Agents, "Agents", "\u{e756}", LILAC),
        ]
        .into_iter()
        .enumerate()
        {
            let mut tile = button(("live-card", page as usize))
                .flex_col()
                .items_start()
                .justify_between()
                .min_w_0()
                .flex_1()
                .relative()
                .rounded(px(16.))
                .overflow_hidden()
                .p(px(12.))
                .border_1()
                .border_color(rgba((color << 8) | 60))
                .bg(linear_gradient(
                    130.,
                    linear_color_stop(rgba((color << 8) | 42), 0.),
                    linear_color_stop(rgba(0x0b1021d9), 1.),
                ))
                .hover(move |r| {
                    r.border_color(rgb(color))
                        .bg(gradient(super::motion::blend(BG, color, 0.28), BG))
                })
                .when(
                    !self.motion_allowed()
                        || !self.tools.island.wide
                        || slot < self.tools.island.artwork_ready,
                    |d| d.child(self.landscape_tile(page as usize, color)),
                )
                .child(
                    row()
                        .w_full()
                        .gap(px(7.))
                        .child(glyph(code).text_color(rgb(color)))
                        .child(bold(self.tr(key), 12., color))
                        .child(div().flex_1())
                        .child(glyph("\u{e76c}").text_size(px(10.)).text_color(rgb(color))),
                )
                .on_click(cx.listener(move |s, _, _, cx| {
                    s.select_live_activity(page);
                    cx.notify()
                }));
            tile = match page {
                Activity::Downloads
                    if self.tools.drop_link.running()
                        && !self.tools.drop_link.view.items.is_empty()
                        && !downloads.iter().any(|d| d.active()) =>
                {
                    let view = &self.tools.drop_link.view;
                    let (done, total) = view.progress();
                    let percent = (done * 100 / total.max(1)) as u32;
                    tile.child(bold(format!("{percent}%"), 21., TEXT))
                        .child(label("RustBar Drop", 11., MINT).truncate())
                        .child(meter(percent, SKY))
                }
                Activity::Downloads => tile
                    .child(
                        row()
                            .w_full()
                            .justify_between()
                            .child(bold(
                                transfer
                                    .map(|t| {
                                        t.percent()
                                            .map(|n| format!("{n}%"))
                                            .unwrap_or_else(|| bytes(t.bytes))
                                    })
                                    .unwrap_or_else(|| "—".into()),
                                21.,
                                TEXT,
                            ))
                            .when_some(transfer.filter(|t| t.rate > 0.), |r, t| {
                                r.child(
                                    label(format!("{}/s", bytes(t.rate as u64)), 11., color)
                                        .truncate(),
                                )
                            }),
                    )
                    .child(
                        label(
                            transfer
                                .map(|d| d.name.clone())
                                .unwrap_or_else(|| self.tr("No downloads detected").into()),
                            11.,
                            DIM,
                        )
                        .w_full()
                        .truncate(),
                    )
                    .when_some(transfer.and_then(|d| d.percent()), |r, v| {
                        r.child(meter(v, color))
                    }),
                Activity::Power => tile
                    .child(
                        row()
                            .w_full()
                            .justify_between()
                            .child(bold(number(power.battery.map(u32::from)), 21., TEXT))
                            .when(power.battery.is_some(), |r| {
                                r.child(div().w(px(74.)).child(battery_cells(
                                    power.battery,
                                    power.charging,
                                    self.motion_allowed(),
                                    color,
                                )))
                            }),
                    )
                    .child(label(self.tr(power.power_label()), 12., color))
                    .when(power.battery.is_some(), |r| {
                        r.child(meter(power.battery.unwrap_or(0).into(), color))
                    }),
                _ => tile
                    .child(
                        row()
                            .w_full()
                            .justify_between()
                            .child(bold(agent.map_or("—", |a| a.name), 18., TEXT))
                            .when_some(agent, |r, a| {
                                r.child(div().w(px(75.)).child(stream_bars(a.history, color)))
                            }),
                    )
                    .child(label(
                        format!(
                            "{}  ·  {}",
                            self.tools.agents.iter().filter(|a| !a.ended).count(),
                            self.tr("Open sessions")
                        ),
                        11.,
                        DIM,
                    ))
                    .child(div().rounded_full().h(px(3.)).w_full().bg(rgba(
                        (color << 8)
                            | if agent.is_some_and(|a| a.output) {
                                225
                            } else {
                                44
                            },
                    ))),
            };
            cards = cards.child(tile);
        }
        let mut footer = row().gap(px(10.)).h(px(30.)).flex_shrink_0();
        for (p, g, title) in [
            (
                Activity::Media,
                "\u{e8d6}",
                if self.track.title.is_empty() {
                    self.tr("Media").to_owned()
                } else {
                    self.track.title.clone()
                },
            ),
            (Activity::Focus, "\u{e916}", self.timer()),
            (
                Activity::Alerts,
                "\u{e715}",
                self.notifications.len().to_string(),
            ),
        ] {
            footer = footer.child(
                button(("live-jump", p as usize))
                    .h_full()
                    .gap(px(7.))
                    .px(px(10.))
                    .rounded_full()
                    .bg(rgba(0xffffff11))
                    .when(p == Activity::Media, |r| {
                        r.min_w_0().flex_1().justify_start()
                    })
                    .child(glyph(g).text_color(rgb(if self.activity_running(p) {
                        MINT
                    } else {
                        DIM
                    })))
                    .child(label(title, 12., TEXT).truncate().min_w_0())
                    .when(
                        p == Activity::Media && self.track.playing && self.tools.island.wide,
                        |d| {
                            d.child(div().flex_1()).child(
                                div()
                                    .w(px(144.))
                                    .flex_shrink_0()
                                    .h(px(23.))
                                    .child(super::motion::spectrum(self.levels(), MINT, LILAC)),
                            )
                        },
                    )
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.select_live_activity(p);
                        cx.notify()
                    })),
            );
        }
        col().size_full().gap(px(9.)).child(cards).child(footer)
    }
}
