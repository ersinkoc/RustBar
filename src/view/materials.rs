use super::*;
pub(super) const NAMES: [&str; 7] = [
    "Mica",
    "Acrylic",
    "Solid",
    "Frosted Glass",
    "Liquid Glass",
    "Crystal",
    "Smoked Glass",
];
pub(super) const INK: [u32; 7] = [
    0x181a2ce6, 0x151c35cb, 0x101521ff, 0x253650d9, 0x101b36ba, 0x231b40c7, 0x100f19ee,
];
const LIGHT: [u32; 7] = [
    0xa6b8eb, 0xb7a6ff, 0xaab4cd, 0xb4e6ff, 0x62f3e3, 0xf6baff, 0xeeb897,
];

fn glint(w: f32, offset: f32, thickness: usize) -> (f32, f32, f32) {
    let inner = (w - 44.).max(0.);
    let span = (inner * 0.32).min(255.);
    let x = (w * 0.5 + offset - span * 0.5).clamp(22., 22. + inner - span);
    (x, span, [1., 2., 3.][thickness.min(2)])
}
impl Bar {
    pub(super) fn rim(&self, r: f32) -> impl IntoElement + use<> {
        let i = self.prefs.material;
        let c = LIGHT[i];
        let split = self.prefs.dispersion;
        let t = self.prefs.rim;
        let offset = if self.motion_allowed() {
            self.tools.light.x()
        } else {
            0.
        };
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let w = f32::from(bounds.size.width);
                let h = f32::from(bounds.size.height);
                let (x, span, line) = glint(w, offset, t);
                if span < 2. || h < 2. * r {
                    return;
                }
                let mut draw = |left: f32, top: f32, width: f32, height: f32, color: u32| {
                    window.paint_quad(
                        fill(
                            Bounds::new(
                                bounds.origin + point(px(left), px(top)),
                                size(px(width), px(height)),
                            ),
                            rgba(color),
                        )
                        .corner_radii(px(height.min(width) / 2.)),
                    );
                };
                draw(r, 0., w - 2. * r, line, (c << 8) | 66);
                draw(r, h - line, w - 2. * r, line, (c << 8) | 40);
                for n in 0..8 {
                    let k = n as f32 / 8.;
                    draw(
                        x + span * k * 0.45,
                        0.,
                        span * (1. - k * 0.9),
                        line + 8. * (1. - k).powi(2),
                        (c << 8) | (4 + n * 2),
                    );
                }
                draw(x + span * 0.26, 0., span * 0.48, line, 0xffffffb8);
                if split {
                    for (p, color) in [(0.01, 0xff75d499), (0.74, 0x5aefffbb)] {
                        draw(x + span * p, 0., span * 0.25, line, color);
                        draw(
                            w - x - span * (p + 0.25),
                            h - line,
                            span * 0.25,
                            line,
                            color,
                        );
                    }
                }
            },
        )
        .absolute()
        .inset_0()
    }
    pub(super) fn material_lab(&self, cx: &mut Context<Self>) -> Div {
        let i = self.prefs.material;
        let light = LIGHT[i];
        let mut list = card().w(relative(0.31)).justify_between().child(bold(
            self.tr("Surface library"),
            16.,
            TEXT,
        ));
        for j in [2, 0, 1, 3, 4, 5, 6] {
            let c = LIGHT[j];
            list = list.child(
                button(("mat", j))
                    .w_full()
                    .h(px(46.))
                    .px(px(9.))
                    .gap(px(11.))
                    .justify_start()
                    .when(i == j, |d| {
                        d.bg(rgba((c << 8) | 32))
                            .border_1()
                            .border_color(rgba((c << 8) | 110))
                    })
                    .child(
                        row()
                            .relative()
                            .w(px(52.))
                            .h(px(32.))
                            .rounded(px(9.))
                            .overflow_hidden()
                            .bg(gradient(c, 0x37207d))
                            .child(
                                div()
                                    .absolute()
                                    .left(px(8.))
                                    .top(px(6.))
                                    .w(px(44.))
                                    .h(px(26.))
                                    .rounded(px(9.))
                                    .bg(rgba(INK[j]))
                                    .border_1()
                                    .border_color(rgba((c << 8) | 155)),
                            ),
                    )
                    .child(bold(self.tr(NAMES[j]), 13., if i == j { c } else { TEXT }))
                    .when(i == j, |d| d.child(glyph("\u{e73e}").text_color(rgb(c))))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.prefs.material = j;
                        s.prefs.pack = None;
                        s.save();
                        cx.notify()
                    })),
            );
        }
        let stage = col()
            .relative()
            .flex_1()
            .min_h_0()
            .items_center()
            .justify_center()
            .rounded(px(20.))
            .overflow_hidden()
            .bg(gradient(0x121938, 0x3f2474))
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        let w = f32::from(bounds.size.width);
                        let h = f32::from(bounds.size.height);
                        for (u, v, size_factor, color) in [
                            (0.14, 0.28, 0.46, 0x4d83ff),
                            (0.87, 0.85, 0.55, light),
                            (0.82, 0.08, 0.27, 0xd66dfc),
                        ] {
                            let d = h * size_factor;
                            for n in 0..12 {
                                let radius = d * (1.15 - n as f32 * 0.06);
                                window.paint_quad(
                                    fill(
                                        Bounds::new(
                                            bounds.origin
                                                + point(px(w * u - radius), px(h * v - radius)),
                                            size(px(radius * 2.), px(radius * 2.)),
                                        ),
                                        rgba((color << 8) | 23),
                                    )
                                    .corner_radii(px(radius)),
                                );
                            }
                        }
                    },
                )
                .absolute()
                .inset_0(),
            )
            .child(
                col()
                    .relative()
                    .rounded(px(23.))
                    .w(relative(0.74))
                    .h(px(142.))
                    .items_center()
                    .justify_center()
                    .gap(px(10.))
                    .border_1()
                    .border_color(rgba((light << 8) | 98))
                    .bg(rgba(INK[i]))
                    .when(i >= 3, |d| d.child(self.rim(23.)))
                    .child(glyph("\u{e790}").text_size(px(23.)).text_color(rgb(light)))
                    .child(bold(self.tr(NAMES[i]), 29., TEXT))
                    .child(label(
                        self.tr(if self.motion_allowed() && i >= 3 {
                            "Light follows the pointer"
                        } else {
                            "Fixed lighting"
                        }),
                        12.,
                        0xdfdffb,
                    )),
            );
        let mut controls = card()
            .gap(px(10.))
            .child(bold(self.tr("Glass controls"), 15., TEXT));
        if i >= 3 {
            let mut options = row().gap(px(5.));
            for (k, name) in ["Fine", "Regular", "Bold"].iter().enumerate() {
                options = options.child(
                    button(("rim", k))
                        .px(px(9.))
                        .h(px(29.))
                        .when(k == self.prefs.rim, |d| d.bg(rgb(ACTIVE)))
                        .child(label(self.tr(name), 12., TEXT))
                        .on_click(cx.listener(move |s, _, _, cx| {
                            s.prefs.rim = k;
                            s.save();
                            cx.notify()
                        })),
                );
            }
            controls = controls
                .child(
                    row()
                        .justify_between()
                        .child(label(self.tr("Edge thickness"), 13., TEXT))
                        .child(options),
                )
                .child(
                    row()
                        .justify_between()
                        .child(label(self.tr("Prismatic edges"), 13., TEXT))
                        .child(
                            button("dispersion")
                                .px(px(14.))
                                .h(px(28.))
                                .bg(rgb(ACTIVE))
                                .child(bold(
                                    self.tr(if self.prefs.dispersion { "On" } else { "Off" }),
                                    12.,
                                    light,
                                ))
                                .on_click(cx.listener(|s, _, _, cx| {
                                    s.prefs.dispersion = !s.prefs.dispersion;
                                    s.save();
                                    cx.notify()
                                })),
                        ),
                );
        } else {
            controls = controls.child(label(
                self.tr("Select a glass surface to adjust the edges."),
                13.,
                DIM,
            ));
        }
        col()
            .size_full()
            .gap(px(14.))
            .child(
                row()
                    .gap(px(14.))
                    .child(
                        button("back-to-settings")
                            .size(px(34.))
                            .bg(rgb(ACTIVE))
                            .child(glyph("\u{e72b}"))
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.tools.materials = false;
                                cx.notify()
                            })),
                    )
                    .child(bold(self.tr("Material studio"), 21., TEXT))
                    .child(label(
                        self.tr("Choose a surface to apply it immediately."),
                        12.,
                        DIM,
                    )),
            )
            .child(
                row()
                    .items_stretch()
                    .flex_1()
                    .gap(px(14.))
                    .child(list)
                    .child(col().flex_1().gap(px(12.)).child(stage).child(controls)),
            )
    }
}
#[cfg(test)]
mod tests {
    use super::glint;
    #[test]
    fn edge_light_stays_within_the_straight_section() {
        for w in [48., 256., 520., 1220., 3840.] {
            for scale in [1., 1.25, 1.5, 2.] {
                for offset in [-4096., 0., 4096.] {
                    for t in 0..3 {
                        let (x, l, h) = glint(w, offset, t);
                        assert!(
                            x * scale >= 22. * scale && (x + l) * scale <= (w - 22.) * scale + 0.01
                        );
                        assert_eq!(h, t as f32 + 1.);
                    }
                }
            }
        }
    }
}
