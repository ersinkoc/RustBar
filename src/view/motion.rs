use super::*;
use crate::meter::{BINS, Peaks};
use gpui::ObjectFit;

pub(super) fn blend(a: u32, b: u32, v: f32) -> u32 {
    [0u32, 8, 16].into_iter().fold(0, |c, s| {
        let p = ((a >> s) & 255) as f32;
        let q = ((b >> s) & 255) as f32;
        c | (((p + (q - p) * v).round() as u32) << s)
    })
}
pub(super) fn spectrum(peaks: Peaks, first: u32, last: u32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let w = f32::from(bounds.size.width) / BINS as f32;
            let mid = bounds.center().y;
            for (i, p) in peaks.0.into_iter().enumerate() {
                let color = blend(first, last, i as f32 / (BINS - 1) as f32);
                let x = bounds.origin.x + px(w * (i as f32 + 0.5));
                let h = 2. + p * (f32::from(bounds.size.height) - 2.).max(0.);
                for (factor, alpha) in [(1.0, 28), (0.52, 224)] {
                    let r = (w * factor).max(0.7);
                    window.paint_quad(
                        fill(
                            Bounds::new(
                                point(x - px(r * 0.5), mid - px(h / 2.)),
                                size(px(r), px(h)),
                            ),
                            rgba((color << 8) | alpha),
                        )
                        .corner_radii(px(r / 2.)),
                    );
                }
            }
        },
    )
    .size_full()
}
fn halo(peaks: Peaks, a: u32, b: u32, progress: f32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let c = bounds.center();
            let polar = |t: f32, r: f32| {
                let v = std::f32::consts::TAU * t;
                c + point(px(v.sin() * r), px(-v.cos() * r))
            };
            for r in (1..=16).rev() {
                let radius = 77. + r as f32 * 2.7;
                window.paint_quad(
                    fill(
                        Bounds::new(
                            c - point(px(radius), px(radius)),
                            size(px(2. * radius), px(2. * radius)),
                        ),
                        rgba((a << 8) | 6),
                    )
                    .corner_radii(px(radius)),
                );
            }
            for i in 0..96 {
                let turn = i as f32 / 96.;
                let strength = peaks.0[if i < 48 { i } else { 95 - i }];
                let color = blend(a, b, (turn * std::f32::consts::PI).sin());
                let mut line = PathBuilder::stroke(px(2.4));
                line.move_to(polar(turn, 86.));
                line.line_to(polar(turn, 89. + strength * 27.));
                if let Ok(p) = line.build() {
                    window.paint_path(
                        p,
                        rgba((color << 8) | if turn <= progress { 255 } else { 117 }),
                    )
                }
            }
            let mut ring = PathBuilder::stroke(px(2.));
            for n in 0..=120 {
                let pos = polar(progress * n as f32 / 120., 80.);
                if n == 0 {
                    ring.move_to(pos)
                } else {
                    ring.line_to(pos)
                }
            }
            if progress > 0.
                && let Ok(path) = ring.build()
            {
                window.paint_path(path, rgb(a))
            }
            let pos = polar(progress, 80.);
            window.paint_quad(
                fill(
                    Bounds::new(pos - point(px(4.), px(4.)), size(px(8.), px(8.))),
                    rgb(TEXT),
                )
                .corner_radii(px(4.)),
            )
        },
    )
    .absolute()
    .inset_0()
}
fn clock(t: u64) -> String {
    format!("{}:{:02}", t / 60, t % 60)
}
impl Bar {
    pub(super) fn music_panel(&self, cx: &mut Context<Self>) -> Div {
        let (a, b, tint) = self.colors();
        let track = &self.track;
        let active = !track.title.is_empty();
        let color = track.accent.map(|v| blend(v, 0xffffff, 0.54)).unwrap_or(a);
        let shade = track.accent.map(|v| blend(v, BG, 0.5)).unwrap_or(tint);
        let elapsed = track.elapsed.min(track.duration);
        let progress = elapsed as f32 / track.duration.max(1) as f32;
        let levels = self.levels();
        let mut disc = div()
            .size(px(148.))
            .relative()
            .rounded_full()
            .overflow_hidden()
            .bg(rgb(shade));
        if let Some(pic) = track.art.as_ref().or(self.tools.hero.as_ref()) {
            disc = disc.child(
                img(pic.clone())
                    .size_full()
                    .object_fit(ObjectFit::Cover)
                    .rounded_full(),
            );
        }
        let mut controls = row().justify_center().gap(px(14.)).h(px(60.));
        for (id, icon) in [
            (4, "\u{e72a}"),
            (1, "\u{e892}"),
            (
                2,
                if track.playing {
                    "\u{e769}"
                } else {
                    "\u{e768}"
                },
            ),
            (3, "\u{e893}"),
            (5, "\u{e72b}"),
        ] {
            controls = controls.child(
                button(("music-command", id as usize))
                    .rounded_full()
                    .size(px(if id == 2 { 58. } else { 42. }))
                    .when(id == 2, |d| d.bg(rgb(color)))
                    .opacity(if active && (id <= 3 || track.duration > 0) {
                        1.
                    } else {
                        0.35
                    })
                    .child(if id > 3 {
                        label(if id == 4 { "−10" } else { "+10" }, 13., DIM)
                    } else {
                        glyph(icon).text_size(px(20.)).text_color(rgb(if id == 2 {
                            BG
                        } else {
                            TEXT
                        }))
                    })
                    .on_click(cx.listener(move |s, _, _, cx| {
                        if !s.track.title.is_empty()
                            && (id <= 3 || s.track.duration > 0)
                            && s.media.send(crate::media::Command::Transport(id)).is_err()
                        {
                            s.note(s.tr("Media control unavailable").into());
                            cx.notify()
                        }
                    })),
            );
        }
        let heading = self.tr(if track.playing {
            "Now playing"
        } else if active {
            "Paused"
        } else {
            "Media"
        });
        let header = row()
            .justify_between()
            .h(px(40.))
            .child(
                button("music-back")
                    .size(px(36.))
                    .rounded_full()
                    .bg(rgba(0xffffff12))
                    .child(glyph("\u{e72b}"))
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.tools.music = false;
                        cx.notify()
                    })),
            )
            .child(
                row()
                    .rounded_full()
                    .px(px(13.))
                    .h(px(28.))
                    .gap(px(8.))
                    .bg(rgba(0x080c1988))
                    .child(div().rounded_full().size(px(6.)).bg(rgb(if track.playing {
                        0x85e2ca
                    } else {
                        color
                    })))
                    .child(bold(heading.to_uppercase(), 12., color).font_family("Cascadia Mono")),
            )
            .child(
                button("music-close")
                    .size(px(36.))
                    .rounded_full()
                    .bg(rgba(0xffffff12))
                    .child(glyph("\u{e711}"))
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.toggle();
                        cx.notify()
                    })),
            );
        let title = if active {
            track.title.clone()
        } else {
            self.tr("No active media").into()
        };
        let artist = if active {
            track.artist.clone()
        } else {
            self.tr("Open a media player").into()
        };
        let mut labels = col()
            .items_center()
            .gap(px(5.))
            .w_full()
            .child(bold(title, 23., TEXT).max_w_full().truncate())
            .child(label(artist, 14., color).max_w_full().truncate());
        if self.motion_allowed() {
            labels = col().child(labels.with_animation(
                ("track-label", self.tools.track_id),
                Animation::new(std::time::Duration::from_millis(330)).with_easing(ease_in_out),
                |d, t| d.relative().top(px(7. * (1. - t))).opacity(t),
            ))
        }
        let mut switch = row()
            .p(px(3.))
            .gap(px(4.))
            .rounded(px(11.))
            .bg(rgba(0x04071377));
        let skin = if self.prefs.horizon_player {
            2
        } else {
            usize::from(self.prefs.radial_player)
        };
        for (i, key) in ["Vinyl", "Halo", "Horizon"].into_iter().enumerate() {
            let selected = skin == i;
            switch = switch.child(
                button(("music-skin", i))
                    .px(px(15.))
                    .h(px(26.))
                    .when(selected, |d| d.bg(rgb(color)))
                    .child(bold(self.tr(key), 12., if selected { BG } else { TEXT }))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.prefs.radial_player = i == 1;
                        s.prefs.horizon_player = i == 2;
                        s.save();
                        cx.notify()
                    })),
            );
        }
        let stage = if skin == 2 {
            self.horizon_player(levels, color, b, progress)
        } else if skin == 1 {
            row()
                .relative()
                .h(px(230.))
                .justify_center()
                .child(halo(levels, color, b, progress))
                .child(disc)
        } else {
            self.turntable(levels, color)
        };
        let stage = if self.motion_allowed() {
            stage
                .with_animation(
                    (
                        "player-stage",
                        self.tools.track_id.wrapping_mul(3).wrapping_add(skin),
                    ),
                    Animation::new(std::time::Duration::from_millis(440)),
                    |d, t| {
                        d.relative()
                            .left(px(35. * (1. - t).powi(3)))
                            .opacity(1. - (1. - t).powi(3))
                    },
                )
                .into_any_element()
        } else {
            stage.into_any_element()
        };
        col().size_full().child(
            col()
                .id("now-playing-scroll")
                .size_full()
                .overflow_y_scroll()
                .bg(linear_gradient(
                    165.,
                    linear_color_stop(rgb(shade), 0.),
                    linear_color_stop(rgb(0x080a13), 0.84),
                ))
                .child(
                    col()
                        .p(px(18.))
                        .gap(px(8.))
                        .flex_shrink_0()
                        .child(header)
                        .child(stage)
                        .child(labels)
                        .child(
                            div()
                                .h(px(35.))
                                .rounded(px(11.))
                                .px(px(7.))
                                .py(px(3.))
                                .bg(rgba(0x080b16a0))
                                .child(spectrum(levels, color, b)),
                        )
                        .child(
                            col()
                                .gap(px(6.))
                                .child(self.timeline(progress, color, cx))
                                .child(
                                    row()
                                        .justify_between()
                                        .child(label(clock(elapsed), 12., TEXT))
                                        .child(label(
                                            if track.duration > 0 {
                                                clock(track.duration)
                                            } else {
                                                "—".to_owned()
                                            },
                                            12.,
                                            DIM,
                                        )),
                                ),
                        )
                        .child(controls)
                        .child(row().justify_center().child(switch)),
                ),
        )
    }
    pub(super) fn notice_banner(&self, cx: &mut Context<Self>) -> AnyElement {
        let (a, b, tint) = self.colors();
        let text = self
            .notifications
            .first()
            .map(|n| n.1.clone())
            .unwrap_or_default();
        let content = row()
            .relative()
            .h(px(60.))
            .w(px(344.))
            .px(px(11.))
            .gap(px(9.))
            .rounded(px(20.))
            .border_1()
            .border_color(rgba((a << 8) | 120))
            .bg(gradient(tint, 0x101421))
            .child(
                button("notice-open")
                    .h_full()
                    .flex_1()
                    .min_w_0()
                    .gap(px(11.))
                    .justify_start()
                    .child(
                        row()
                            .size(px(34.))
                            .justify_center()
                            .rounded_full()
                            .bg(rgb(a))
                            .child(glyph("\u{e715}").text_color(rgb(BG))),
                    )
                    .child(
                        col()
                            .flex_1()
                            .min_w_0()
                            .child(bold(self.tr("Activity"), 11., a))
                            .child(bold(text, 14., TEXT).truncate()),
                    )
                    .on_click(cx.listener(|s, _, _, cx| s.navigate(1, cx))),
            )
            .child(
                button("notice-dismiss")
                    .size(px(29.))
                    .rounded_full()
                    .child(glyph("\u{e711}"))
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.last_notice = None;
                        cx.notify()
                    })),
            );
        if !self.motion_allowed() {
            return content.into_any_element();
        }
        content
            .with_animation(
                ("notice", self.tools.notice_id),
                Animation::new(std::time::Duration::from_secs(5)),
                move |d, t| {
                    let enter = (t / 0.065).min(1.);
                    let exit = ((1. - t) / 0.05).clamp(0., 1.);
                    let f = crate::dynamics::entrance(enter) * (1. - (1. - exit).powi(3));
                    d.left(px(32. * (1. - f))).opacity(f.clamp(0., 1.)).child(
                        div()
                            .absolute()
                            .bottom(px(3.))
                            .left(px(19.))
                            .h(px(2.))
                            .rounded_full()
                            .w(px(306. * (1. - t)))
                            .bg(rgb(b)),
                    )
                },
            )
            .into_any_element()
    }
}
