use super::*;
const MINT: u32 = 0x75edcf;
const SKY: u32 = 0x8bc4ff;
const LILAC: u32 = 0xcab5ff;
fn stream() -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, w, _| {
            let width = f32::from(bounds.size.width);
            let height = f32::from(bounds.size.height);
            for n in 0..34 {
                let layer = n as f32 / 34.;
                let mut line = PathBuilder::stroke(px(1.3));
                for i in 0..=160 {
                    let t = i as f32 / 160.;
                    let wave =
                        (t * 12. + layer * 2.).sin() * (t * 3.1).sin() * (0.14 + layer * 0.17);
                    let pt = bounds.origin
                        + point(px(t * width), px((0.3 + layer * 0.4 + wave) * height));
                    if i == 0 {
                        line.move_to(pt)
                    } else {
                        line.line_to(pt)
                    }
                }
                if let Ok(path) = line.build() {
                    let ink = motion::blend(MINT, LILAC, layer);
                    w.paint_path(path, rgba((ink << 8) | 155))
                }
            }
        },
    )
    .absolute()
    .right_0()
    .top_0()
    .h_full()
    .w(relative(0.52))
}

impl Bar {
    fn performance_detail(&self, kind: usize, on: bool, ink: u32) -> Div {
        let color = if on { ink } else { DIM };
        let mut body = row()
            .h(px(54.))
            .gap(px(5.))
            .rounded(px(11.))
            .px(px(10.))
            .bg(rgba(0x080e2066));
        match kind {
            0 => {
                for (index, screen) in self.screens.iter().take(4).enumerate() {
                    let primary = self.dock_screen() == index;
                    body = body.child(
                        col()
                            .flex_1()
                            .min_w_0()
                            .items_center()
                            .gap(px(3.))
                            .child(
                                row()
                                    .w_full()
                                    .h(px(26.))
                                    .rounded(px(5.))
                                    .border_1()
                                    .border_color(rgb(if primary { color } else { LINE }))
                                    .justify_center()
                                    .bg(rgba((color << 8) | 16))
                                    .child(
                                        bold(
                                            format!(
                                                "{}  ·  {:.0}%",
                                                index + 1,
                                                screen.scale * 100.
                                            ),
                                            11.,
                                            if primary { color } else { DIM },
                                        )
                                        .truncate(),
                                    ),
                            )
                            .child(
                                div()
                                    .w(px(23.))
                                    .h(px(3.))
                                    .rounded_full()
                                    .bg(rgb(if primary { color } else { LINE })),
                            ),
                    )
                }
            }
            1 => {
                for i in 0..25 {
                    let active = !on || i < 10 || i % 5 == 0;
                    body = body.child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .h(px(if active { 23. } else { 5. }))
                            .rounded_full()
                            .bg(rgb(if !active {
                                LINE
                            } else if i < 10 {
                                SKY
                            } else {
                                color
                            })),
                    )
                }
            }
            _ => {
                body = body
                    .child(glyph("\u{e945}").text_size(px(20.)).text_color(rgb(color)))
                    .child(
                        bold(
                            self.tools
                                .controls
                                .battery
                                .filter(|_| !self.tools.controls.absent)
                                .map(|p| format!("{p}%"))
                                .unwrap_or_else(|| {
                                    self.tr(self.tools.controls.power.unwrap_or("Unavailable"))
                                        .into()
                                }),
                            14.,
                            color,
                        )
                        .truncate(),
                    );
                if let Some(percent) = self
                    .tools
                    .controls
                    .battery
                    .filter(|_| !self.tools.controls.absent)
                {
                    for i in 0..10 {
                        body = body.child(
                            div()
                                .flex_1()
                                .h(px(20.))
                                .rounded(px(3.))
                                .bg(rgb(if i * 10 < percent { color } else { LINE })),
                        )
                    }
                }
            }
        }
        body
    }

    pub(super) fn performance(&self, cx: &mut Context<Self>) -> Div {
        let policy = self.prefs.smart;
        let saver = self.tools.controls.saver;
        let state = if self.tools.smart.reduced || !self.prefs.motion {
            "Reduced motion"
        } else if policy.battery && saver {
            "Battery saver"
        } else {
            "Responsive"
        };
        let head = self
            .landscape()
            .h(px(147.))
            .flex_shrink_0()
            .child(div().absolute().inset_0().bg(gradient(0x102c38, 0x211d43)))
            .child(stream())
            .child(
                col()
                    .relative()
                    .justify_center()
                    .h_full()
                    .px(px(23.))
                    .gap(px(9.))
                    .child(
                        row()
                            .gap(px(7.))
                            .child(div().size(px(8.)).rounded_full().bg(rgb(MINT)))
                            .child(bold(self.tr(state), 13., MINT)),
                    )
                    .child(bold(self.tr("Smart performance"), 29., TEXT))
                    .child(label(
                        self.tr("Adapt the dock to what you are doing."),
                        14.,
                        0xc3cfdf,
                    )),
            );
        let mut list = row().items_stretch().gap(px(11.)).flex_1().min_h_0();
        let cards = [
            (
                "Fullscreen pause",
                "Hide the dock and task strips on covered displays. Resume without taking focus.",
                "\u{e740}",
                SKY,
                policy.fullscreen,
                "Per display",
            ),
            (
                "Idle refresh",
                "Slow routine dock updates to once every five seconds. Input restores normal motion.",
                "\u{e823}",
                MINT,
                policy.idle,
                "Idle after",
            ),
            (
                "Battery saver",
                "Pause decorative motion and audio meters while Windows saves power.",
                "\u{e945}",
                LILAC,
                policy.battery,
                if saver {
                    "Saver active"
                } else {
                    "Saver inactive"
                },
            ),
        ];
        for (i, (title, description, glyph_id, ink, on, foot)) in cards.into_iter().enumerate() {
            let mut footer = row().gap(px(5.));
            if i == 1 {
                for seconds in [15, 30, 60] {
                    let active = policy.seconds == seconds;
                    footer = footer.child(
                        button(("smart-delay", seconds as usize))
                            .flex_1()
                            .h(px(31.))
                            .rounded(px(9.))
                            .bg(if active { rgb(ink) } else { rgb(LINE) })
                            .child(bold(
                                format!("{seconds} s"),
                                13.,
                                if active { BG } else { TEXT },
                            ))
                            .on_click(cx.listener(move |bar, _, _, cx| {
                                bar.prefs.smart.seconds = seconds;
                                bar.save();
                                cx.notify()
                            })),
                    )
                }
            } else {
                footer = footer.child(
                    bold(
                        if i == 0 {
                            format!("{}  ·  {}", self.screens.len(), self.tr("Displays"))
                        } else {
                            self.tr(self.tools.controls.power_label()).to_owned()
                        },
                        15.,
                        ink,
                    )
                    .truncate(),
                )
            }
            list = list.child(
                card()
                    .flex_1()
                    .min_w_0()
                    .gap(px(10.))
                    .bg(gradient(motion::blend(BG, ink, 0.16), 0x111627))
                    .border_color(rgba((ink << 8) | 62))
                    .child(
                        row()
                            .justify_between()
                            .child(
                                row()
                                    .size(px(40.))
                                    .rounded(px(13.))
                                    .justify_center()
                                    .bg(rgba((ink << 8) | 30))
                                    .child(glyph(glyph_id).text_size(px(23.)).text_color(rgb(ink))),
                            )
                            .child(
                                button(("smart-toggle", i))
                                    .rounded_full()
                                    .px(px(12.))
                                    .h(px(30.))
                                    .gap(px(6.))
                                    .bg(rgb(if on { ink } else { LINE }))
                                    .child(div().rounded_full().size(px(9.)).bg(rgb(if on {
                                        BG
                                    } else {
                                        DIM
                                    })))
                                    .child(bold(
                                        self.tr(if on { "On" } else { "Off" }),
                                        12.,
                                        if on { BG } else { TEXT },
                                    ))
                                    .on_click(cx.listener(move |bar, _, _, cx| {
                                        let p = &mut bar.prefs.smart;
                                        match i {
                                            0 => p.fullscreen = !on,
                                            1 => p.idle = !on,
                                            _ => p.battery = !on,
                                        }
                                        bar.save();
                                        bar.update_visibility(cx);
                                        bar.sync_displays(cx);
                                        cx.notify()
                                    })),
                            ),
                    )
                    .child(bold(self.tr(title), 19., TEXT).truncate())
                    .child(
                        div()
                            .text_size(px(14.))
                            .text_color(rgb(0xc4cede))
                            .child(self.tr(description)),
                    )
                    .child(div().flex_1())
                    .child(self.performance_detail(i, on, ink))
                    .child(label(self.tr(foot), 12., DIM))
                    .child(footer.h(px(32.))),
            )
        }
        let mut bottom = row()
            .gap(px(10.))
            .h(px(49.))
            .px(px(14.))
            .rounded(px(13.))
            .bg(rgb(CARD))
            .child(glyph("\u{e72e}").text_color(rgb(MINT)))
            .child(
                label(
                    self.tr("Lock pauses visuals. Unlock skips old alerts."),
                    13.,
                    TEXT,
                )
                .flex_1()
                .truncate(),
            );
        if let Some(us) = self.tools.smart.last_wake {
            bottom = bottom.child(label(
                format!("{}  {:.1} ms", self.tr("Wake to render"), us as f64 / 1000.),
                12.,
                SKY,
            ))
        }
        col()
            .size_full()
            .gap(px(12.))
            .child(head)
            .child(list)
            .child(bottom)
    }
}
