use super::*;

// Three faces share the same vertices so the mark scales cleanly at fractional DPI.
fn cube(ink: u32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, w, _| {
            let p = |x: f32, y: f32| {
                bounds.origin + point(bounds.size.width * x, bounds.size.height * y)
            };
            let top = p(0.5, 0.02);
            let left = p(0.05, 0.26);
            let right = p(0.95, 0.26);
            let center = p(0.5, 0.49);
            let bottom = p(0.5, 0.98);
            for (face, alpha) in [
                ([top, right, center, left], 225),
                ([left, center, bottom, p(0.05, 0.73)], 145),
                ([center, right, p(0.95, 0.73), bottom], 75),
            ] {
                let mut path = PathBuilder::fill();
                path.move_to(face[0]);
                for v in &face[1..] {
                    path.line_to(*v)
                }
                path.close();
                if let Ok(mesh) = path.build() {
                    w.paint_path(mesh, rgba((ink << 8) | alpha))
                }
            }
        },
    )
    .size(px(24.))
}
impl Bar {
    pub(super) fn containers(&self) -> Div {
        let d = &self.tools.docker;
        let (a, b, _) = self.colors();
        let running = d.items.iter().filter(|v| v.state == "running").count();
        let mut list = col()
            .id("container-list")
            .flex_1()
            .min_h_0()
            .gap(px(7.))
            .overflow_y_scroll();
        let message = if d.loading {
            Some("Reading local engine")
        } else if let Some(error) = d.error {
            Some(error)
        } else if d.items.is_empty() {
            Some("No local containers")
        } else if d.running_only && running == 0 {
            Some("No running containers")
        } else {
            None
        };
        if let Some(m) = message {
            list = list.child(card().child(bold(self.tr(m), 15., TEXT)));
        } else {
            for c in d
                .items
                .iter()
                .filter(|c| !d.running_only || c.state == "running")
            {
                let ink = match c.state.as_str() {
                    "running" => b,
                    "paused" | "restarting" => 0xffc588,
                    "dead" => 0xff978b,
                    _ => 0xb7b9d1,
                };
                list = list.child(
                    row()
                        .h(px(63.))
                        .flex_shrink_0()
                        .px(px(15.))
                        .gap(px(13.))
                        .border_1()
                        .border_color(rgba((ink << 8) | 40))
                        .rounded(px(15.))
                        .bg(gradient(motion::blend(BG, ink, 0.12), CARD))
                        .child(cube(ink))
                        .child(
                            col()
                                .flex_1()
                                .min_w_0()
                                .gap(px(3.))
                                .child(bold(c.name.clone(), 15., TEXT).truncate())
                                .child(
                                    label(c.image.clone(), 12., DIM)
                                        .font_family("Cascadia Mono")
                                        .truncate(),
                                ),
                        )
                        .child(
                            label(c.status.clone(), 12., DIM)
                                .max_w(relative(0.35))
                                .truncate(),
                        )
                        .child(
                            row()
                                .rounded_full()
                                .bg(rgba((ink << 8) | 24))
                                .px(px(11.))
                                .gap(px(7.))
                                .h(px(26.))
                                .child(div().size(px(6.)).rounded_full().bg(rgb(ink)))
                                .child(bold(c.state.clone(), 12., ink)),
                        ),
                );
            }
        }
        let mut stats = row().gap(px(12.)).h(px(72.)).flex_shrink_0();
        for (i, (key, count, ink)) in [
            ("Containers", d.items.len(), a),
            ("Running", running, b),
            ("Other states", d.items.len() - running, 0xffbd91),
        ]
        .into_iter()
        .enumerate()
        {
            stats = stats.child(
                row()
                    .flex_1()
                    .h_full()
                    .relative()
                    .overflow_hidden()
                    .px(px(15.))
                    .gap(px(9.))
                    .rounded(px(16.))
                    .bg(gradient(motion::blend(BG, ink, 0.2), CARD))
                    .child(crate::art::contours(ink, i))
                    .child(
                        row()
                            .relative()
                            .size(px(38.))
                            .rounded(px(11.))
                            .justify_center()
                            .bg(rgba((ink << 8) | 22))
                            .child(
                                glyph(["\u{e8a9}", "\u{e768}", "\u{e823}"][i]).text_color(rgb(ink)),
                            ),
                    )
                    .child(bold(
                        if d.error.is_some() || d.loading {
                            "—".to_owned()
                        } else {
                            count.to_string()
                        },
                        25.,
                        ink,
                    ))
                    .child(label(self.tr(key), 13., TEXT).truncate()),
            );
        }
        col()
            .flex_1()
            .min_h_0()
            .gap(px(10.))
            .child(stats)
            .child(list)
    }
}
