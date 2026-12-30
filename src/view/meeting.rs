use super::*;
use crate::meeting::{Action, Call};

fn beams(ink: u32, phase: f32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, w, _| {
            let center = bounds.center() + point(bounds.size.width * 0.275, px(0.));
            for n in 0..28 {
                let u = n as f32 / 28.;
                let theta = (phase + u) * std::f32::consts::TAU;
                let mut curve = PathBuilder::stroke(px(1.2));
                for i in 0..=96 {
                    let t = i as f32 / 96. * std::f32::consts::TAU;
                    let r = 47. + (t * 3. + theta).sin() * 9. + u * 18.;
                    let p = center
                        + point(
                            px(t.cos() * r * 1.35 + theta.cos() * 28.),
                            px(t.sin() * r * 0.83),
                        );
                    if i == 0 {
                        curve.move_to(p)
                    } else {
                        curve.line_to(p)
                    }
                }
                if let Ok(path) = curve.build() {
                    w.paint_path(path, rgba((ink << 8) | (35. + u * 89.) as u32))
                }
            }
        },
    )
    .absolute()
    .inset_0()
}
fn sharing(call: &Call) -> bool {
    call.buttons[2]
        .as_ref()
        .is_some_and(|c| c.action == Action::Stop)
}
impl Bar {
    pub(super) fn call_banner(&self, cx: &mut Context<Self>) -> Div {
        let m = &self.tools.meeting;
        let call = m.active();
        let live = call.is_some_and(sharing);
        let ink = if live { 0x74ffe0 } else { 0xbdadff };
        let scene = div().absolute().inset_0();
        let scene = if self.prefs.motion {
            scene
                .with_animation(
                    "call-waves",
                    Animation::new(std::time::Duration::from_secs(8)).repeat(),
                    move |d, t| d.child(beams(ink, t)),
                )
                .into_any_element()
        } else {
            scene.child(beams(ink, 0.)).into_any_element()
        };
        let title = if live {
            "Sharing screen"
        } else if call.is_some() {
            "Meeting controls"
        } else {
            "No call controls"
        };
        let hint = if let Some(c) = call {
            if live {
                "Use Stop sharing to end the presentation"
            } else if c.buttons[2].is_some() {
                "Choose the sharing source in your meeting app"
            } else {
                "Available actions follow your meeting toolbar"
            }
        } else {
            "Show the meeting toolbar in Teams, Zoom, Webex or Discord"
        };
        let mut identity = row()
            .h(px(26.))
            .gap(px(7.))
            .child(div().rounded_full().size(px(7.)).bg(rgb(ink)))
            .child(bold(call.map_or("RustBar", |c| c.host.name), 13., ink));
        if let Some(c) = call {
            let (id, pid) = (c.host.id, c.host.pid);
            identity = identity.child(
                button("meeting-focus")
                    .size(px(25.))
                    .rounded_full()
                    .bg(rgba(0xffffff15))
                    .child(glyph("\u{e8a7}").text_size(px(12.)))
                    .on_click(cx.listener(move |s, _, _, cx| s.focus_window(id, pid, cx))),
            );
        }
        let mut banner = row()
            .size_full()
            .relative()
            .overflow_hidden()
            .rounded(px(18.))
            .border_1()
            .border_color(rgba((ink << 8) | 62))
            .bg(gradient(if live { 0x113c43 } else { 0x302a55 }, 0x0b1021))
            .child(scene);
        banner = banner.child(
            col()
                .relative()
                .pl(px(21.))
                .gap(px(5.))
                .w(relative(0.64))
                .child(identity)
                .child(bold(self.tr(title), 25., TEXT).truncate())
                .child(label(self.tr(hint), 12., TEXT).truncate()),
        );
        banner.child(
            row()
                .absolute()
                .left(relative(0.775))
                .ml(px(-24.))
                .size(px(48.))
                .rounded_full()
                .justify_center()
                .border_1()
                .border_color(rgba((ink << 8) | 135))
                .bg(rgba(0x0c142bef))
                .child(
                    glyph(if live { "\u{e7f4}" } else { "\u{e716}" })
                        .text_size(px(22.))
                        .text_color(rgb(ink)),
                ),
        )
    }
    pub(super) fn call_tabs(&self, mut bar: Div, cx: &mut Context<Self>) -> Div {
        let m = &self.tools.meeting;
        if let Some((_, end)) = &m.pending {
            let left = end.saturating_duration_since(Instant::now()).as_secs() + 1;
            return bar
                .child(label(
                    format!("{} · {left}s", self.tr("Confirm on the same button")),
                    12.,
                    0xffca93,
                ))
                .child(
                    button("call-cancel")
                        .px(px(9.))
                        .h_full()
                        .child(label(self.tr("Cancel"), 12., TEXT))
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.tools.meeting.pending = None;
                            cx.notify()
                        })),
                );
        }
        if let Some(status) = m.status {
            bar = bar.child(label(self.tr(status), 12., DIM))
        }
        if let Some(c) = m.active() {
            bar = bar.child(
                button("meeting-switch")
                    .gap(px(7.))
                    .h_full()
                    .px(px(10.))
                    .rounded_full()
                    .bg(rgba(0xffffff12))
                    .child(bold(
                        format!("{}   {} / {}", c.host.name, m.selected + 1, m.calls.len()),
                        12.,
                        TEXT,
                    ))
                    .when(m.calls.len() > 1, |r| r.child(glyph("\u{e76c}")))
                    .on_click(cx.listener(|s, _, _, cx| {
                        let m = &mut s.tools.meeting;
                        m.selected = (m.selected + 1) % m.calls.len().max(1);
                        m.pending = None;
                        m.status = None;
                        cx.notify()
                    })),
            );
        }
        bar.child(
            button("call-refresh")
                .size(px(28.))
                .rounded_full()
                .child(glyph("\u{e72c}"))
                .on_click(cx.listener(|s, _, _, cx| {
                    s.tools.meeting.next = None;
                    s.poll_meeting(cx);
                    cx.notify()
                })),
        )
    }
    pub(super) fn call_tiles(&self, mut tiles: Div, cx: &mut Context<Self>) -> Div {
        let m = &self.tools.meeting;
        for (i, (key, symbol, color, base)) in [
            ("Microphone", "\u{e720}", 0x82eed8, 0x114443),
            ("Camera", "\u{e722}", 0xacbcff, 0x25396b),
            ("Screen sharing", "\u{e7f4}", 0xe2b5ff, 0x422c61),
            ("Call", "\u{e8bb}", 0xff9d9f, 0x582838),
        ]
        .into_iter()
        .enumerate()
        {
            let control = m.active().and_then(|c| c.buttons[i].as_ref());
            let action = control.map(|c| c.action);
            let confirm = control.is_some_and(|b| {
                m.pending
                    .as_ref()
                    .is_some_and(|(k, until)| k == b && *until > Instant::now())
            });
            let text = if confirm {
                "Confirm"
            } else {
                action.map_or("Unavailable", Action::label)
            };
            let symbol = match action {
                Some(Action::Unmute) => "\u{e74f}",
                Some(Action::Stop) => "\u{e71a}",
                _ => symbol,
            };
            let mut tile = button(("call-action", i))
                .relative()
                .overflow_hidden()
                .flex_col()
                .items_start()
                .justify_between()
                .p(px(13.))
                .min_w_0()
                .flex_1()
                .rounded(px(17.))
                .border_1()
                .border_color(rgba((color << 8) | if confirm { 255 } else { 68 }))
                .bg(gradient(if confirm { 0x744a25 } else { base }, 0x101324))
                .child(crate::art::contours(color, i + 2))
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .child(
                            row()
                                .size(px(36.))
                                .justify_center()
                                .rounded(px(12.))
                                .bg(rgba((color << 8) | 30))
                                .child(glyph(symbol).text_size(px(20.)).text_color(rgb(color))),
                        )
                        .child(label(self.tr(key), 11., color).truncate()),
                )
                .child(bold(self.tr(text), 14., TEXT).truncate())
                .child(
                    div()
                        .rounded_full()
                        .h(px(3.))
                        .w(relative(if confirm { 1. } else { 0.33 }))
                        .bg(rgb(color)),
                );
            if let (Some(call), Some(control)) = (m.active(), control) {
                let (call, control) = (call.clone(), control.clone());
                tile = tile
                    .hover(move |r| r.border_color(rgb(color)))
                    .on_click(cx.listener(move |s, _, _, cx| s.press_meeting(&call, &control, cx)));
            } else {
                tile = tile.opacity(0.54).cursor_default()
            }
            tiles = tiles.child(tile);
        }
        tiles
    }
}
