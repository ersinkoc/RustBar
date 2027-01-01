use super::*;

fn radar(visible: usize, mapped: usize, motion: bool) -> AnyElement {
    let paint = move |t: f32| {
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let c = bounds.center();
                let at = |turn: f32, r: f32| {
                    let v = turn * std::f32::consts::TAU;
                    c + point(px(v.sin() * r), px(-v.cos() * r))
                };
                let disk = |pos: Point<Pixels>, r: f32, ink: u32| {
                    fill(
                        Bounds::new(pos - point(px(r), px(r)), size(px(r * 2.), px(r * 2.))),
                        rgba(ink),
                    )
                    .corner_radii(px(r))
                };
                for (r, ink) in [
                    (103., 0x6ee5e71c),
                    (102., 0x0b172bff),
                    (86., 0x70e2ff20),
                    (85., 0x0c1e30ff),
                    (69., 0x64deb733),
                    (68., 0x092132ff),
                ] {
                    window.paint_quad(disk(c, r, ink))
                }
                for n in 0..96 {
                    let turn = n as f32 / 96.;
                    let mut path = PathBuilder::stroke(px(if n % 8 == 0 { 2. } else { 1. }));
                    path.move_to(at(turn, if n % 8 == 0 { 91. } else { 95. }));
                    path.line_to(at(turn, 99.));
                    if let Ok(p) = path.build() {
                        window.paint_path(p, rgba(0x9aefff66))
                    }
                }
                if motion {
                    for i in 0..42 {
                        let turn = t - i as f32 * 0.004;
                        let mut line = PathBuilder::stroke(px(2.5));
                        line.move_to(at(turn, 52.));
                        line.line_to(at(turn, 92.));
                        if let Ok(p) = line.build() {
                            window.paint_path(p, rgba(0x61ffdc00 | ((42 - i) as u32 * 2)))
                        }
                    }
                }
                for i in 0..visible.min(96) {
                    let turn = i as f32 / visible.min(96) as f32;
                    let pos = at(turn, 77.);
                    let color = if i < mapped { 0x71ffd6 } else { 0xffb779 };
                    let pulse = if motion {
                        (1. - (t - turn).rem_euclid(1.)).powi(8)
                    } else {
                        0.
                    };
                    window.paint_quad(disk(pos, 7. + 4. * pulse, (color << 8) | 46));
                    window.paint_quad(disk(pos, 3. + pulse, (color << 8) | 255));
                }
                window.paint_quad(disk(c, 56., 0x061325ff));
            },
        )
        .size_full()
    };
    let layer = div().absolute().inset_0();
    if motion {
        layer
            .with_animation(
                "verification-sweep",
                Animation::new(std::time::Duration::from_secs(8)).repeat(),
                move |r, t| r.child(paint(t)),
            )
            .into_any_element()
    } else {
        layer.child(paint(0.)).into_any_element()
    }
}
impl Bar {
    pub(super) fn tray_inspector(&self, cx: &mut Context<Self>) -> Div {
        let (a, b, tint) = self.colors();
        let data = self.tools.inspection.as_ref();
        let busy = self.tools.inspecting;
        let (shown, mapped, total) = data
            .map(|r| (r.visible, r.mapped, r.entries.len()))
            .unwrap_or_default();
        let unmatched = total - mapped;
        let top = self.landscape().h(px(103.)).flex_shrink_0().child(
            row()
                .relative()
                .size_full()
                .px(px(20.))
                .gap(px(14.))
                .child(
                    button("verify-back")
                        .size(px(38.))
                        .rounded_full()
                        .bg(rgba(0x080c19d9))
                        .child(glyph("\u{e72b}"))
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.tools.audit_visible = false;
                            cx.notify()
                        })),
                )
                .child(
                    col()
                        .gap(px(4.))
                        .child(bold(self.tr("Tray inspector"), 26., TEXT))
                        .child(label(self.tr("Windows notification area"), 13., TEXT)),
                )
                .child(div().flex_1())
                .child(
                    button("verify-refresh")
                        .h(px(38.))
                        .px(px(15.))
                        .gap(px(8.))
                        .rounded_full()
                        .bg(rgba(0x070b17ef))
                        .child(glyph("\u{e72c}").text_color(rgb(a)))
                        .child(bold(
                            self.tr(if busy { "Checking…" } else { "Check again" }),
                            13.,
                            TEXT,
                        ))
                        .on_click(cx.listener(|s, _, _, cx| s.inspect_hidden(cx))),
                ),
        );
        let mut left = col()
            .w(relative(0.35))
            .bg(gradient(0x132d40, 0x0a101e))
            .border_1()
            .border_color(rgb(0x234556))
            .rounded(px(20.))
            .p(px(16.))
            .justify_between()
            .child(
                row()
                    .justify_between()
                    .child(bold(self.tr("Overflow coverage"), 15., TEXT))
                    .child(
                        label(self.tools.inspected_at.clone(), 12., DIM)
                            .font_family("Cascadia Mono"),
                    ),
            )
            .child(
                row()
                    .relative()
                    .justify_center()
                    .h(px(212.))
                    .child(radar(shown, mapped, self.motion_allowed()))
                    .child(
                        col()
                            .relative()
                            .items_center()
                            .child(bold(
                                if data.is_some() {
                                    format!("{mapped}/{shown}")
                                } else {
                                    "—".to_owned()
                                },
                                27.,
                                0x84f6d5,
                            ))
                            .child(label(self.tr("Matched"), 12., DIM)),
                    ),
            )
            .child(
                row()
                    .justify_between()
                    .child(label(self.tr("Visible in overflow"), 13., TEXT))
                    .child(bold(shown.to_string(), 15., 0x84f6d5)),
            )
            .child(
                row()
                    .justify_between()
                    .child(label(self.tr("Unmatched records"), 13., TEXT))
                    .child(bold(unmatched.to_string(), 15., a)),
            );
        left = left.child(
            div()
                .text_size(px(12.))
                .line_height(px(17.))
                .text_color(rgb(DIM))
                .child(
                    self.tr("Matching checks the icon location. Explorer keeps the registration."),
                ),
        );
        let mut tabs = row().h(px(36.)).gap(px(8.));
        for (i, key, count) in [(0usize, "Unmatched", unmatched), (1, "Matched", mapped)] {
            let active = self.tools.checked_only == (i == 1);
            tabs = tabs.child(
                button(("inspect-tab", i))
                    .px(px(15.))
                    .h_full()
                    .gap(px(10.))
                    .rounded_full()
                    .bg(rgb(if active { tint } else { CARD }))
                    .child(bold(self.tr(key), 13., if active { a } else { TEXT }))
                    .child(label(count.to_string(), 12., if active { a } else { DIM }))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.tools.checked_only = i == 1;
                        cx.notify()
                    })),
            )
        }
        let mut list = col()
            .id(("inspected", usize::from(self.tools.checked_only)))
            .overflow_y_scroll()
            .flex_1()
            .min_h_0()
            .gap(px(6.));
        if let Some(report) = data {
            for entry in report
                .entries
                .iter()
                .filter(|v| v.mapped == self.tools.checked_only)
            {
                let color = if entry.mapped { 0x7ceacf } else { 0xffc395 };
                let mut symbol = row()
                    .justify_center()
                    .rounded(px(11.))
                    .size(px(36.))
                    .bg(rgba(0xffffff0f));
                if let Some(picture) = &entry.picture {
                    symbol = symbol.child(img(picture.clone()).size(px(23.)))
                }
                list = list.child(
                    row()
                        .h(px(49.))
                        .flex_shrink_0()
                        .rounded(px(14.))
                        .bg(gradient(0x1e2034, 0x161926))
                        .gap(px(10.))
                        .px(px(11.))
                        .child(symbol)
                        .child(
                            bold(entry.title.clone(), 13., TEXT)
                                .flex_1()
                                .min_w_0()
                                .truncate(),
                        )
                        .child(
                            label(if entry.guid { "GUID" } else { "UID" }, 11., DIM)
                                .font_family("Cascadia Mono"),
                        )
                        .child(
                            row()
                                .rounded_full()
                                .gap(px(6.))
                                .bg(rgba((color << 8) | 16))
                                .h(px(26.))
                                .px(px(10.))
                                .child(div().size(px(6.)).rounded_full().bg(rgb(color)))
                                .child(label(self.tr(entry.status), 12., color)),
                        ),
                );
            }
            if (if self.tools.checked_only {
                mapped
            } else {
                unmatched
            }) == 0
            {
                list = list.child(label(self.tr("No entries in this group"), 14., DIM))
            }
        } else {
            list = list.child(
                card()
                    .gap(px(12.))
                    .child(glyph("\u{e946}").text_color(rgb(b)))
                    .child(div().text_color(rgb(TEXT)).child(self.tr(if busy {
                        "Waiting for Windows to display hidden icons."
                    } else {
                        "Overflow unavailable. Open the Windows overflow and try again."
                    }))),
            )
        }
        let right = col()
            .min_w_0()
            .flex_1()
            .gap(px(10.))
            .child(tabs)
            .child(list)
            .child(div().text_size(px(12.)).text_color(rgb(DIM)).child(
                self.tr("A cached image can outlast the application icon. No icon was clicked."),
            ));
        col().size_full().gap(px(14.)).child(top).child(
            row()
                .flex_1()
                .min_h_0()
                .items_stretch()
                .gap(px(15.))
                .child(left)
                .child(right),
        )
    }
}
