use super::*;
use crate::surfaces::{MESSENGERS, Match};

// A decorative paper plane follows the same curve as its dotted trail.
fn flight(motion: bool) -> AnyElement {
    let draw = move |phase: f32| {
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let at = |u: f32| {
                    bounds.origin
                        + point(
                            bounds.size.width * u,
                            bounds.size.height
                                * (0.62 - 0.31 * (u * 3.8).sin() + 0.12 * (u * 8.).sin()),
                        )
                };
                let t = 0.1 + 0.78 * phase;
                for i in 0..68 {
                    let u = i as f32 / 68.;
                    let mut line = PathBuilder::stroke(px(1.7));
                    line.move_to(at(u));
                    line.line_to(at(u + 0.007));
                    if let Ok(path) = line.build() {
                        window.paint_path(path, rgba(if u < t { 0xffe6c6d9 } else { 0xffffff4f }))
                    }
                }
                let c = at(t);
                let d = at(t + 0.001) - c;
                let angle = f32::from(d.y).atan2(f32::from(d.x));
                let p = |x: f32, y: f32| {
                    c + point(
                        px(x * angle.cos() - y * angle.sin()),
                        px(y * angle.cos() + x * angle.sin()),
                    )
                };
                for (r, ink) in [(31., 0xffca8c19), (23., 0xffdb962c)] {
                    window.paint_quad(
                        fill(
                            Bounds::new(c - point(px(r), px(r)), size(px(2. * r), px(2. * r))),
                            rgba(ink),
                        )
                        .corner_radii(px(r)),
                    );
                }
                for (a, b, ink) in [
                    ((-16., -14.), (-8., 0.), 0xfff5dc),
                    ((-8., 0.), (-16., 13.), 0xffb889),
                ] {
                    let mut wing = PathBuilder::fill();
                    wing.move_to(p(21., 0.));
                    wing.line_to(p(a.0, a.1));
                    wing.line_to(p(b.0, b.1));
                    wing.close();
                    if let Ok(path) = wing.build() {
                        window.paint_path(path, rgb(ink))
                    }
                }
            },
        )
        .size_full()
    };
    let layer = div()
        .absolute()
        .right(px(0.))
        .top(px(4.))
        .bottom(px(4.))
        .w(relative(0.52));
    if motion {
        layer
            .with_animation(
                "paper-plane",
                Animation::new(std::time::Duration::from_secs(12)).repeat(),
                move |r, t| r.opacity((t.min(1. - t) * 15.).min(1.)).child(draw(t)),
            )
            .into_any_element()
    } else {
        layer.child(draw(0.56)).into_any_element()
    }
}

impl Bar {
    pub(super) fn chat_report(&self, cx: &mut Context<Self>) -> Div {
        let busy = self.tools.scanning;
        let ready = self.tools.targets.len();
        let top = self
            .landscape()
            .h(px(155.))
            .flex_shrink_0()
            .child(flight(self.motion_allowed()))
            .child(
                col()
                    .relative()
                    .size_full()
                    .justify_center()
                    .px(px(24.))
                    .gap(px(7.))
                    .child(
                        row()
                            .gap(px(8.))
                            .child(glyph("\u{e72e}").text_color(rgb(0x9fe0ff)))
                            .child(bold(self.tr("Personal chats only"), 13., 0xc3ebff)),
                    )
                    .child(bold(self.tr("Reply check"), 31., TEXT))
                    .child(
                        row()
                            .gap(px(10.))
                            .child(bold(format!("{ready} / 2"), 16., 0xffd5aa))
                            .child(label(self.tr("Chats to review"), 13., TEXT))
                            .child(label(self.tools.checked_at.clone(), 12., TEXT)),
                    ),
            );
        let mut panels = row().items_stretch().gap(px(14.)).flex_1().min_h_0();
        for (i, app) in MESSENGERS.into_iter().enumerate() {
            let check = self.tools.checks[i];
            let (ink, bg, icon) = if i == 0 {
                (0x80eac3, 0x123634, "\u{e8bd}")
            } else {
                (0x89cfff, 0x142f52, "\u{e724}")
            };
            let dest = self
                .tools
                .targets
                .iter()
                .find(|t| t.matches_app(app))
                .cloned();
            let state = if busy {
                "Checking…"
            } else {
                match check.state {
                    Match::Unavailable => "Notification Center unavailable",
                    Match::NoCard => "No visible notification",
                    Match::NoMarker => "Test message not found",
                    Match::OtherChat => "Self-chat label not found",
                    Match::Ambiguous => "Multiple test messages",
                    Match::Candidate => "Check the recipient before sending the test reply",
                }
            };
            let mut steps = row().gap(px(7.));
            for (name, n) in [
                ("Notifications", check.cards),
                ("Exact matches", check.markers),
                ("Chats to review", usize::from(dest.is_some())),
            ] {
                steps = steps.child(
                    col()
                        .min_w_0()
                        .flex_1()
                        .gap(px(5.))
                        .child(
                            div()
                                .rounded_full()
                                .h(px(3.))
                                .w_full()
                                .bg(rgba((ink << 8) | if n > 0 { 232 } else { 45 })),
                        )
                        .child(bold(
                            if busy || check.state == Match::Unavailable {
                                "—".into()
                            } else {
                                n.to_string()
                            },
                            21.,
                            if n > 0 { ink } else { TEXT },
                        ))
                        .child(label(self.tr(name), 12., DIM).truncate()),
                );
            }
            panels = panels.child(
                card()
                    .relative()
                    .overflow_hidden()
                    .flex_1()
                    .min_w_0()
                    .justify_between()
                    .bg(gradient(bg, 0x101324))
                    .border_color(rgba((ink << 8) | 58))
                    .child(crate::art::contours(ink, i))
                    .child(
                        row()
                            .relative()
                            .gap(px(13.))
                            .child(
                                row()
                                    .size(px(44.))
                                    .rounded(px(15.))
                                    .justify_center()
                                    .bg(rgb(ink))
                                    .child(glyph(icon).text_size(px(23.)).text_color(rgb(BG))),
                            )
                            .child(
                                col()
                                    .flex_1()
                                    .min_w_0()
                                    .gap(px(3.))
                                    .child(bold(app, 19., TEXT))
                                    .child(label(self.tr(state), 13., ink).truncate()),
                            ),
                    )
                    .child(steps)
                    .child(
                        row()
                            .justify_between()
                            .child(label(self.tr("Windows notification history"), 12., DIM))
                            .child(bold(
                                if busy {
                                    "…".to_string()
                                } else {
                                    self.tools
                                        .stored_chats
                                        .as_ref()
                                        .map(|ids| ids[i].len().to_string())
                                        .unwrap_or_else(|| self.tr("Unavailable").to_owned())
                                },
                                12.,
                                ink,
                            )),
                    )
                    .child(if let Some(dest) = dest {
                        button(("review-chat", i))
                            .w_full()
                            .h(px(36.))
                            .bg(rgb(ink))
                            .gap(px(8.))
                            .child(bold(self.tr("Check reply field"), 13., BG))
                            .child(glyph("\u{e72a}").text_color(rgb(BG)))
                            .on_click(cx.listener(move |s, _, _, cx| {
                                if !s.tools.scanning && !s.tools.sending {
                                    s.prepare_reply(dest.clone(), cx)
                                }
                            }))
                            .into_any_element()
                    } else {
                        row()
                            .h(px(36.))
                            .rounded(px(10.))
                            .px(px(12.))
                            .bg(rgba(0x0000003a))
                            .gap(px(9.))
                            .child(glyph("\u{e823}").text_color(rgb(ink)))
                            .child(label(
                                self.tr("Waiting for a unique test message"),
                                13.,
                                DIM,
                            ))
                            .into_any_element()
                    }),
            );
        }
        let waiting = self.tools.watch_until.map(|end| {
            end.saturating_duration_since(std::time::Instant::now())
                .as_secs()
        });
        let bottom=row().gap(px(14.)).h(px(66.)).rounded(px(16.)).bg(rgb(CARD)).px(px(17.))
            .child(glyph("\u{e946}").text_color(rgb(0xffbf94)).text_size(px(20.)))
            .child(div().flex_1().text_size(px(13.)).text_color(rgb(TEXT)).child(self.tr("Keep a self-chat notification with the exact message RustBar test visible, then scan again. Nothing is sent automatically.")))
            .when(self.tools.stored_chats.is_some() && !busy,|r|r.child(
                button("watch-test-chats").h(px(36.)).gap(px(8.)).px(px(13.)).bg(rgb(ACTIVE))
                .child(glyph("\u{e823}")).child(bold(if let Some(sec)=waiting{format!("{} · {sec}s",self.tr("Cancel"))}else{self.tr("Wait 60 seconds").to_owned()},13.,TEXT))
                .on_click(cx.listener(|s,_,_,cx|s.watch_chats(cx)))
            ))
            .child(button("recheck-messages").px(px(15.)).gap(px(8.)).h(px(36.)).bg(rgb(self.colors().2))
                .child(glyph("\u{e72c}")).child(bold(self.tr("Check again"),13.,TEXT))
                .on_click(cx.listener(|s,_,_,cx|s.read_replies(true,cx))));
        col()
            .flex_1()
            .min_h_0()
            .gap(px(14.))
            .child(top)
            .child(panels)
            .when(self.tools.status == self.tr("No open reply fields"), |r| {
                r.child(label(self.tools.status.clone(), 13., 0xffbf94))
            })
            .child(bottom)
    }
}
