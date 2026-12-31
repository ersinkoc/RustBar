use super::*;

fn token_ring(input: u64, output: u64, a: u32, b: u32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let c = bounds.center();
            let total = input as f64 + output as f64;
            let share = if total > 0. {
                (input as f64 / total) as f32
            } else {
                0.
            };
            let radius = f32::from(bounds.size.width.min(bounds.size.height)) * 0.5;
            let pos = |n: f32, r: f32| {
                let (s, k) = (n * std::f32::consts::TAU).sin_cos();
                c + point(px(s * r * radius), px(-k * r * radius))
            };
            for i in 0..72 {
                let fraction = i as f32 / 72.;
                let ink = if total == 0. {
                    DIM
                } else if fraction < share {
                    a
                } else {
                    b
                };
                let mut tick = PathBuilder::stroke(px(2.4));
                tick.move_to(pos(fraction, 0.82));
                tick.line_to(pos(fraction, if i % 6 == 0 { 1. } else { 0.94 }));
                if let Ok(path) = tick.build() {
                    window.paint_path(path, rgb(ink))
                }
            }
            if total > 0. {
                for (from, to, ink) in [(0., share, a), (share, 1., b)] {
                    if to <= from {
                        continue;
                    }
                    for (width, alpha) in [(15., 28), (6., 255)] {
                        let mut arc = PathBuilder::stroke(px(width));
                        arc.move_to(pos(from, 0.72));
                        for j in 1..=90 {
                            arc.line_to(pos(from + (to - from) * j as f32 / 90., 0.72));
                        }
                        if let Ok(path) = arc.build() {
                            window.paint_path(path, rgba((ink << 8) | alpha))
                        }
                    }
                }
            }
        },
    )
    .absolute()
    .inset_0()
}
impl Bar {
    pub(super) fn usage_panel(&self) -> Div {
        let (a, b) = (0x85e8d1, 0xc0adff);
        let mut panel = col().flex_1().min_h_0().gap(px(10.));
        let Some(report) = self.tools.usage else {
            return panel.child(
                card()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .gap(px(12.))
                    .child(glyph("\u{e896}").text_size(px(32.)).text_color(rgb(a)))
                    .child(bold(
                        self.tr(if self.tools.reading_usage {
                            "Reading report"
                        } else {
                            "Drop a provider report here"
                        }),
                        21.,
                        TEXT,
                    ))
                    .child(label(
                        "Codex  ·  Claude  ·  Gemini     /     JSON, JSONL    ·    4 MiB",
                        13.,
                        DIM,
                    ))
                    .child(label(
                        self.tr("Terminal activity does not measure tokens or cost."),
                        13.,
                        DIM,
                    )),
            );
        };
        let unknown = self.tr("Unknown");
        let cost = report.usd.map_or_else(
            || unknown.to_owned(),
            |v| {
                if v > 0. && v < 0.0001 {
                    "< $0.0001".into()
                } else {
                    format!("USD {v:.4}")
                }
            },
        );
        let mut cards = col().flex_1().min_w_0().gap(px(9.));
        for pair in [
            [
                ("Input tokens", report.input.to_string(), a),
                ("Output tokens", report.output.to_string(), b),
            ],
            [
                (
                    "Cache reads",
                    report
                        .cached
                        .map_or_else(|| unknown.to_owned(), |v| v.to_string()),
                    0x96beff,
                ),
                ("Reported cost", cost, 0xffbb95),
            ],
        ] {
            let mut line = row().flex_1().gap(px(9.)).items_stretch();
            for (key, value, ink) in pair {
                let sz = if value.len() > 13 { 15. } else { 24. };
                line = line.child(
                    col()
                        .justify_center()
                        .flex_1()
                        .min_w_0()
                        .gap(px(7.))
                        .px(px(18.))
                        .rounded(px(18.))
                        .bg(gradient(super::motion::blend(CARD, ink, 0.14), CARD))
                        .child(
                            row()
                                .gap(px(8.))
                                .child(div().size(px(7.)).rounded_full().bg(rgb(ink)))
                                .child(label(self.tr(key), 13., TEXT)),
                        )
                        .child(bold(value, sz, ink).font_family("Cascadia Mono").truncate()),
                );
            }
            cards = cards.child(line);
        }
        panel = panel.child(
            row()
                .gap(px(12.))
                .flex_1()
                .items_stretch()
                .child(
                    col()
                        .w(px(229.))
                        .justify_center()
                        .items_center()
                        .rounded(px(20.))
                        .bg(gradient(0x182439, 0x151527))
                        .child(
                            row()
                                .relative()
                                .size(px(166.))
                                .justify_center()
                                .child(token_ring(report.input, report.output, a, b))
                                .child(
                                    col()
                                        .gap(px(4.))
                                        .items_center()
                                        .child(bold(report.provider, 19., TEXT))
                                        .child(label(format!("{} ×", report.records), 12., DIM)),
                                ),
                        ),
                )
                .child(cards),
        );
        panel.child(label(self.tr("Imported snapshot · Cache reads are shown separately. Costs are provider estimates."),12.,DIM).truncate())
    }
}
