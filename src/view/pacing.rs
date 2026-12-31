use super::*;
use crate::frame_meter::{BINS, Meter};

const MINT: u32 = 0x70efd1;
const CORAL: u32 = 0xff907a;
const BLUE: u32 = 0x85aeff;
fn timeline(m: &Meter) -> impl IntoElement {
    let bins = m.bins;
    let limit = m.limit();
    let progress = m.progress;
    let scale = (m.peak as f32 / 1e6).max(limit * 1.65);
    canvas(
        |_, _, _| (),
        move |bounds, _, w, _| {
            let step = bounds.size.width / BINS as f32;
            let height = bounds.size.height - px(4.);
            let bottom = bounds.origin.y + bounds.size.height;
            for (i, value) in bins.into_iter().enumerate() {
                let x = bounds.origin.x + step * i as f32;
                let ms = value as f32 / 1e6;
                let color = if ms > limit {
                    CORAL
                } else {
                    super::motion::blend(BLUE, MINT, i as f32 / BINS as f32)
                };
                let h = (height * (ms / scale)).max(px(1.));
                let width = (step - px(1.25)).max(px(1.));
                let p = point(x, bottom - h);
                if ms > 0. {
                    w.paint_quad(
                        fill(
                            Bounds::new(p, size(width, h)),
                            linear_gradient(
                                180.,
                                linear_color_stop(rgba((color << 8) | 235), 0.),
                                linear_color_stop(rgba((color << 8) | 38), 1.),
                            ),
                        )
                        .corner_radii(px(1.)),
                    );
                    w.paint_quad(
                        fill(Bounds::new(p, size(width, px(1.8))), rgb(color)).corner_radii(px(1.)),
                    );
                }
                if i % 2 == 0 {
                    w.paint_quad(fill(
                        Bounds::new(
                            point(x, bottom - height * (limit / scale)),
                            size(step, px(1.)),
                        ),
                        rgba(0xffbaa278),
                    ));
                }
                if i % 8 == 0 {
                    w.paint_quad(fill(
                        Bounds::new(point(x, bounds.origin.y), size(px(1.), height)),
                        rgba(0xffffff15),
                    ));
                }
            }
            let x = bounds.origin.x + bounds.size.width * progress;
            w.paint_quad(fill(
                Bounds::new(point(x, bounds.origin.y), size(px(1.), height)),
                rgba(0xffffff8a),
            ));
        },
    )
    .w_full()
    .h(px(63.))
}
impl Bar {
    pub(super) fn schedule_meter(&mut self, window: &Window, cx: &mut Context<Self>) {
        let Some(m) = self.tools.island.meter.as_mut() else {
            return;
        };
        if self.expanded || self.tools.tucked || m.pending || m.finished {
            return;
        }
        let epoch = m.epoch;
        m.pending = true;
        let bar = cx.weak_entity();
        window.on_next_frame(move |_, cx| {
            let now = Instant::now();
            let _ = bar.update(cx, |bar, cx| {
                if let Some(m) = bar.tools.island.meter.as_mut()
                    && m.epoch == epoch
                {
                    m.callback(now);
                    cx.notify()
                }
            });
        });
    }
    pub(super) fn pacing_panel(&self, m: &Meter, cx: &mut Context<Self>) -> Div {
        let dur = |v: u64| {
            if v == 0 {
                "—".to_string()
            } else {
                format!("{:.2} ms", v as f64 / 1e6)
            }
        };
        let title = self.tr(if m.finished { "Result" } else { "Recording" });
        let hz = m.hz;
        row()
            .size_full()
            .gap(px(12.))
            .child(
                col()
                    .relative()
                    .overflow_hidden()
                    .w(px(167.))
                    .h_full()
                    .rounded(px(18.))
                    .px(px(15.))
                    .justify_center()
                    .gap(px(8.))
                    .bg(gradient(0x173b4a, 0x10172e))
                    .child(crate::art::contours(MINT, 2))
                    .child(
                        row()
                            .gap(px(7.))
                            .child(div().size(px(7.)).rounded_full().bg(rgb(MINT)))
                            .child(bold(title, 12., MINT)),
                    )
                    .child(
                        bold(
                            m.fps()
                                .map_or_else(|| "—".to_string(), |f| format!("{f:.1}")),
                            32.,
                            TEXT,
                        )
                        .font_family("Cascadia Mono"),
                    )
                    .child(label(self.tr("Callbacks / s"), 12., DIM))
                    .child(
                        button("meter-target")
                            .h(px(28.))
                            .gap(px(7.))
                            .rounded_full()
                            .bg(rgba(0xffffff17))
                            .child(bold(format!("{hz} Hz"), 13., TEXT))
                            .child(glyph("\u{e72c}").text_color(rgb(MINT)))
                            .on_click(cx.listener(|s, _, _, cx| {
                                if let Some(m) = s.tools.island.meter.as_mut() {
                                    m.cycle();
                                    cx.notify()
                                }
                            })),
                    ),
            )
            .child(
                col()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .rounded(px(18.))
                    .px(px(15.))
                    .py(px(10.))
                    .justify_between()
                    .bg(gradient(0x151f38, 0x0b1021))
                    .child(
                        row()
                            .gap(px(8.))
                            .child(bold(self.tr("Frame intervals"), 14., TEXT))
                            .child(label(format!("{:.1} / 12 s", m.progress * 12.), 12., DIM))
                            .child(div().flex_1())
                            .child(bold(
                                format!("{}  >  {:.2} ms", m.late, m.limit()),
                                13.,
                                if m.late == 0 { MINT } else { CORAL },
                            ))
                            .child(
                                button("meter-again")
                                    .h(px(27.))
                                    .rounded_full()
                                    .px(px(12.))
                                    .bg(rgba(0x70efd120))
                                    .child(bold(self.tr("Restart"), 12., MINT))
                                    .on_click(cx.listener(move |s, _, _, cx| {
                                        s.tools.island.meter = Some(Meter::new(hz));
                                        cx.notify()
                                    })),
                            ),
                    )
                    .child(timeline(m))
                    .child(
                        row()
                            .justify_between()
                            .child(label(
                                format!("{}  {}", m.count(), self.tr("intervals")),
                                12.,
                                DIM,
                            ))
                            .child(label(format!("p95  {}", dur(m.p95)), 12., BLUE))
                            .child(label(
                                format!("{}  {}", self.tr("Peak"), dur(m.peak)),
                                12.,
                                TEXT,
                            )),
                    ),
            )
    }
}
