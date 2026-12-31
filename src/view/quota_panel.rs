use super::*;
use crate::{
    dynamics::Activity,
    quota::{self, NAMES},
};
const TONES: [u32; 3] = [0x76efd3, 0xffac86, 0x90bcff];

fn gauge(used: f32, ink: u32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, w, _| {
            let center = bounds.center() + point(px(0.), px(7.));
            for k in 0..56 {
                let active = (k as f32 + 0.5) / 56. <= used;
                let angle = std::f32::consts::PI * (0.78 + 1.44 * k as f32 / 55.);
                let at = |r: f32| center + point(px(angle.cos() * r), px(angle.sin() * r));
                let mut p = PathBuilder::stroke(px(2.7));
                p.move_to(at(50.));
                p.line_to(at(if k % 5 == 0 { 38. } else { 42. }));
                if let Ok(path) = p.build() {
                    w.paint_path(
                        path,
                        rgb(if active {
                            motion::blend(ink, 0xffffff, k as f32 / 160.)
                        } else {
                            0x383c55
                        }),
                    )
                }
            }
        },
    )
    .absolute()
    .inset_0()
}
impl Bar {
    pub(super) fn show_quota(&mut self, cx: &mut Context<Self>) {
        if self.expanded {
            self.toggle()
        }
        self.open_activity(Activity::Agents, true);
        self.tools.island.quotas = true;
        cx.notify()
    }
    pub(super) fn quota_chip(
        &self,
        i: usize,
        l: &quota::Limit,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let ink = if l.used >= 95. { 0xff839c } else { TONES[i] };
        button("quota-chip")
            .h(px(36.))
            .w(px(144.))
            .flex_shrink_0()
            .gap(px(7.))
            .rounded_full()
            .border_1()
            .border_color(rgba((ink << 8) | 82))
            .bg(gradient(motion::blend(BG, ink, 0.17), BG))
            .child(
                row()
                    .relative()
                    .size(px(26.))
                    .justify_center()
                    .child(prism::orbit(1. - l.used as f32 / 100., ink))
                    .child(glyph("\u{e756}").text_size(px(12.)).text_color(rgb(ink))),
            )
            .child(
                col()
                    .child(bold(format!("{}  {}", NAMES[i], l.remaining()), 12., ink))
                    .child(
                        label(l.countdown(quota::now()), 10., TEXT).font_family("Cascadia Mono"),
                    ),
            )
            .on_click(cx.listener(|s, _, _, cx| s.show_quota(cx)))
    }
    pub(super) fn quota_panel(&self, cx: &mut Context<Self>) -> Div {
        let t = quota::now();
        let m = &self.tools.quota;
        let mut cards = row().size_full().gap(px(10.)).items_stretch();
        for i in 0..3 {
            let tone = TONES[i];
            let snapshot = m.rows[i].as_ref();
            let enabled = m.enabled[i];
            let status = if !enabled {
                "Off"
            } else if m.busy[i] {
                "Checking"
            } else if m.failed[i] || snapshot.is_none() {
                "Unavailable"
            } else if snapshot.is_some_and(|s| !s.limits.iter().any(|l| s.fresh(l, t))) {
                "Stale"
            } else if i == 0 {
                "Live"
            } else {
                "Snapshot"
            };
            let mut card = col()
                .relative()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .rounded(px(20.))
                .border_1()
                .border_color(rgba((tone << 8) | 85))
                .bg(gradient(motion::blend(0x101324, tone, 0.17), 0x0b1020))
                .p(px(13.))
                .gap(px(7.))
                .child(crate::art::contours(tone, i + 1))
                .child(
                    row()
                        .relative()
                        .gap(px(7.))
                        .child(div().rounded_full().size(px(7.)).bg(rgb(tone)))
                        .child(bold(NAMES[i], 17., TEXT).flex_1())
                        .child(label(self.tr(status), 11., tone)),
                );
            if let Some(s) = snapshot {
                let idx = m.index[i].min(s.limits.len() - 1);
                let l = &s.limits[idx];
                let current = s.fresh(l, t) && !m.failed[i];
                let ink = if !current {
                    DIM
                } else if l.used >= 95. {
                    0xff839c
                } else {
                    tone
                };
                let dial = row()
                    .relative()
                    .w(px(108.))
                    .h(px(91.))
                    .justify_center()
                    .child(gauge(
                        if current {
                            1. - l.used as f32 / 100.
                        } else {
                            0.
                        },
                        ink,
                    ))
                    .child(
                        col()
                            .relative()
                            .top(px(9.))
                            .items_center()
                            .child(bold(
                                if current { l.remaining() } else { "—".into() },
                                23.,
                                TEXT,
                            ))
                            .child(label(self.tr("Left"), 11., ink)),
                    );
                card = card.child(
                    row()
                        .relative()
                        .justify_center()
                        .gap(px(5.))
                        .child(dial)
                        .child(
                            col()
                                .flex_1()
                                .min_w_0()
                                .gap(px(3.))
                                .child(bold(l.name.clone(), 13., ink).truncate())
                                .child(label(self.tr("Resets in"), 11., DIM))
                                .child(
                                    bold(
                                        if current {
                                            l.countdown(t)
                                        } else {
                                            self.tr("Unknown").into()
                                        },
                                        13.,
                                        TEXT,
                                    )
                                    .font_family("Cascadia Mono")
                                    .truncate(),
                                ),
                        ),
                );
                card = card.child(
                    row()
                        .relative()
                        .justify_between()
                        .px(px(4.))
                        .child(label(self.tr("Window"), 11., DIM))
                        .child(label(
                            format!("{}    {}", self.tr("Resets in"), self.tr("Used")),
                            11.,
                            DIM,
                        )),
                );
                for k in 0..2 {
                    if let Some(l) = s
                        .limits
                        .get((idx + k) % s.limits.len())
                        .filter(|_| k < s.limits.len())
                    {
                        let active = s.fresh(l, t) && !m.failed[i];
                        let c = if !active {
                            DIM
                        } else if l.used >= 95. {
                            0xff839c
                        } else {
                            tone
                        };
                        card = card.child(
                            button(("quota-window", i * 2 + k))
                                .relative()
                                .w_full()
                                .h(px(47.))
                                .flex_shrink_0()
                                .rounded(px(10.))
                                .bg(rgba(0x070b16ae))
                                .px(px(9.))
                                .child(
                                    col()
                                        .w_full()
                                        .gap(px(4.))
                                        .child(
                                            row()
                                                .gap(px(5.))
                                                .child(
                                                    bold(l.name.clone(), 11., TEXT)
                                                        .min_w_0()
                                                        .flex_1()
                                                        .truncate(),
                                                )
                                                .child(label(
                                                    if active {
                                                        l.countdown(t)
                                                    } else {
                                                        self.tr("Stale").into()
                                                    },
                                                    11.,
                                                    DIM,
                                                ))
                                                .child(bold(
                                                    if active {
                                                        format!("{:.0}%", l.used)
                                                    } else {
                                                        "—".into()
                                                    },
                                                    12.,
                                                    c,
                                                )),
                                        )
                                        .child(
                                            div()
                                                .w_full()
                                                .h(px(4.))
                                                .rounded_full()
                                                .bg(rgb(0x303447))
                                                .when(active, |d| {
                                                    d.child(
                                                        div()
                                                            .rounded_full()
                                                            .h_full()
                                                            .w(relative(l.used as f32 / 100.))
                                                            .bg(gradient(
                                                                motion::blend(c, BG, 0.4),
                                                                c,
                                                            )),
                                                    )
                                                }),
                                        ),
                                )
                                .on_click(cx.listener(move |bar, _, _, cx| {
                                    if let Some(s) = &bar.tools.quota.rows[i] {
                                        bar.tools.quota.index[i] = (idx + k) % s.limits.len()
                                    }
                                    cx.notify()
                                })),
                        );
                    }
                }
            } else {
                card = card.child(
                    col()
                        .relative()
                        .flex_1()
                        .justify_center()
                        .items_center()
                        .gap(px(12.))
                        .child(
                            row()
                                .size(px(58.))
                                .rounded_full()
                                .justify_center()
                                .bg(rgba((tone << 8) | 29))
                                .child(glyph("\u{e9d9}").text_size(px(30.)).text_color(rgb(tone))),
                        )
                        .child(bold(self.tr("No quota data"), 16., TEXT))
                        .child(label(
                            self.tr([
                                "Codex app server",
                                "Claude status line",
                                "Gemini quota export",
                            ][i]),
                            12.,
                            tone,
                        ))
                        .child(
                            label(
                                [
                                    "account/rateLimits/read",
                                    "--quota-claude",
                                    "--quota-gemini",
                                ][i],
                                11.,
                                DIM,
                            )
                            .font_family("Cascadia Mono"),
                        ),
                );
            }
            cards = cards.child(
                card.when(snapshot.is_some(), |d| d.child(div().flex_1()))
                    .child(
                        row()
                            .relative()
                            .gap(px(6.))
                            .child(
                                label(
                                    if let Some(s) = snapshot {
                                        format!("{} · {}m", self.tr("Age"), (t - s.at).max(0) / 60)
                                    } else {
                                        self.tr("Session only").into()
                                    },
                                    11.,
                                    DIM,
                                )
                                .flex_1()
                                .truncate(),
                            )
                            .child(
                                button(("quota-on", i))
                                    .px(px(12.))
                                    .h(px(30.))
                                    .rounded_full()
                                    .bg(if enabled {
                                        rgba(0xffffff16)
                                    } else {
                                        rgba((tone << 8) | 255)
                                    })
                                    .child(bold(
                                        self.tr(if enabled {
                                            "Disconnect"
                                        } else if i == 0 {
                                            "Connect"
                                        } else {
                                            "Read file"
                                        }),
                                        12.,
                                        if enabled { TEXT } else { BG },
                                    ))
                                    .on_click(
                                        cx.listener(move |s, _, _, cx| s.quota_toggle(i, cx)),
                                    ),
                            ),
                    ),
            );
        }
        cards
    }
}
