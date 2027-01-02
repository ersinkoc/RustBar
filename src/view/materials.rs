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
pub(super) fn layer(source: std::sync::Arc<RenderImage>, radius: f32) -> impl IntoElement {
    img(source)
        .absolute()
        .inset_0()
        .size_full()
        .rounded(px(radius))
        .object_fit(gpui::ObjectFit::Fill)
}
impl Bar {
    pub(super) fn glass_color(&self) -> u32 {
        if !self.tools.glass.enabled {
            0x101521ff
        } else if self.tools.glass.panel().is_some() {
            0
        } else {
            INK[self.prefs.material]
        }
    }
    pub(super) fn rim(&self, r: f32) -> impl IntoElement + use<> {
        let i = self.prefs.material;
        let c = self.tools.glass.accent(LIGHT[i]);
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
        let light = self.tools.glass.accent(LIGHT[i]);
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
        let glass = i >= 3;
        let mut scenes = row().gap(px(5.));
        for (n, c) in [0xf6a074, 0x71ebcf, 0x73caff, 0x8997fc, 0xc0e6ea, 0xe29cff]
            .into_iter()
            .enumerate()
        {
            scenes = scenes.child(
                button(("backdrop", n))
                    .size(px(24.))
                    .rounded_full()
                    .when(
                        self.prefs.wallpaper.is_none() && self.prefs.scene() == n,
                        |d| d.border_1().border_color(rgb(c)),
                    )
                    .child(div().size(px(14.)).rounded_full().bg(gradient(c, 0x282455)))
                    .on_click(cx.listener(move |bar, _, _, cx| bar.select_scene(n, cx))),
            );
        }
        let source = if glass {
            self.tools.glass.sample()
        } else {
            self.tools.hero.clone()
        };
        let stage = col()
            .relative()
            .flex_1()
            .min_h_0()
            .items_center()
            .justify_center()
            .rounded(px(20.))
            .overflow_hidden()
            .bg(gradient(0x121938, 0x3f2474))
            .when_some(source, |d, image| d.child(layer(image, 20.)))
            .child(
                col()
                    .relative()
                    .rounded(px(25.))
                    .w(relative(0.74))
                    .h(relative(0.56))
                    .items_center()
                    .justify_center()
                    .gap(px(6.))
                    .border_1()
                    .border_color(rgba((light << 8) | 155))
                    .when(!glass, |d| d.bg(rgba(INK[i])))
                    .when(glass, |d| d.child(self.rim(25.)))
                    .child(glyph("\u{e790}").text_size(px(20.)).text_color(rgb(light)))
                    .child(bold(self.tr(NAMES[i]), 26., TEXT))
                    .child(label(
                        self.tr(if glass && !self.tools.glass.enabled {
                            "Windows transparency is off"
                        } else if self.motion_allowed() && glass {
                            "Light follows the pointer"
                        } else {
                            "Fixed lighting"
                        }),
                        12.,
                        TEXT,
                    )),
            )
            .child(
                row()
                    .absolute()
                    .bottom(px(9.))
                    .gap(px(9.))
                    .rounded_full()
                    .bg(rgba(0x090f22d8))
                    .px(px(11.))
                    .h(px(32.))
                    .child(label(self.tr("Scene"), 11., TEXT))
                    .child(scenes),
            );
        let mut controls = card().gap(px(10.)).child(
            row()
                .justify_between()
                .child(bold(self.tr("Glass optics"), 15., TEXT))
                .child(
                    row()
                        .gap(px(8.))
                        .child(div().size(px(11.)).rounded_full().bg(rgb(light)))
                        .child(label(format!("#{light:06X}"), 11., light)),
                ),
        );
        if glass {
            let g = self.prefs.glass;
            let fields = [
                ("Refraction", g.bend, &["Off", "Soft", "Strong"][..]),
                ("Blur", g.blur, &["Clear", "Soft", "Deep"][..]),
                ("Tint", usize::from(g.adaptive), &["Fixed", "Adaptive"][..]),
                ("Opacity", g.shade, &["Low", "Regular", "High"][..]),
                ("Edge", self.prefs.rim, &["Fine", "Regular", "Bold"][..]),
                (
                    "Prism",
                    usize::from(self.prefs.dispersion),
                    &["Off", "On"][..],
                ),
            ];
            for group in 0..3 {
                let mut strip = row().gap(px(16.));
                for j in [group * 2, group * 2 + 1] {
                    let (name, current, values) = fields[j];
                    let mut options = row().rounded(px(10.)).bg(rgb(BG)).p(px(2.));
                    for (k, key) in values.iter().enumerate() {
                        options = options.child(
                            button(("optics", j * 3 + k))
                                .px(px(8.))
                                .h(px(26.))
                                .when(current == k, |d| d.bg(rgb(light)))
                                .child(bold(self.tr(key), 11., if current == k { BG } else { DIM }))
                                .on_click(cx.listener(move |s, _, _, cx| {
                                    let g = &mut s.prefs.glass;
                                    match j {
                                        0 => g.bend = k,
                                        1 => g.blur = k,
                                        2 => g.adaptive = k == 1,
                                        3 => g.shade = k,
                                        4 => s.prefs.rim = k,
                                        _ => s.prefs.dispersion = k == 1,
                                    }
                                    s.save();
                                    cx.notify()
                                })),
                        );
                    }
                    strip = strip.child(
                        row()
                            .flex_1()
                            .justify_between()
                            .gap(px(4.))
                            .child(label(self.tr(name), 12., TEXT))
                            .child(options),
                    );
                }
                controls = controls.child(strip);
            }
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
