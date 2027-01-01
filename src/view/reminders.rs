use super::*;
use std::time::Instant;
const BLUE: u32 = 0x70deff;
const MINTY: u32 = 0x83f6c6;
const LILAC: u32 = 0xcab1ff;
const SUN: u32 = 0xffce87;

fn time(m: u16) -> String {
    format!("{:02}:{:02}", m / 60, m % 60)
}
fn landscape(water: bool, progress: f32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, w, _| {
            let width = f32::from(bounds.size.width);
            let height = f32::from(bounds.size.height);
            for layer in 0..28 {
                let l = layer as f32;
                let mut curve = PathBuilder::stroke(px(1.25));
                for j in 0..=96 {
                    let t = j as f32 / 96.;
                    let x = t * width;
                    let y = if water {
                        (t * 9. + l * 0.085 + progress * 4.).sin() * 13.
                            + (t * 17. - l * 0.03).cos() * 6.
                    } else {
                        -(1. - ((t - 0.77 + l * 0.002).abs() * 5.).min(1.)) * 46.
                            + (t * 14. + l * 0.07).cos() * 8.
                    };
                    let p = bounds.origin + point(px(x), px(height * 0.50 + y + l * 2.7));
                    if j == 0 {
                        curve.move_to(p)
                    } else {
                        curve.line_to(p)
                    }
                }
                if let Ok(path) = curve.build() {
                    let color = if water {
                        motion::blend(BLUE, 0x4573fa, l / 28.)
                    } else {
                        motion::blend(MINTY, 0x269da2, l / 28.)
                    };
                    w.paint_path(path, rgba((color << 8) | (116 - layer * 4)))
                }
            }
        },
    )
    .absolute()
    .inset_0()
}
impl Bar {
    fn reminder_step(
        &self,
        id: usize,
        i: usize,
        up: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        button(("rhythm-step", id * 8 + i * 2 + usize::from(up)))
            .size(px(27.))
            .rounded_full()
            .bg(rgba(0xffffff1a))
            .child(bold(if up { "+" } else { "−" }, 16., TEXT))
            .on_click(cx.listener(move |bar, _, _, cx| {
                bar.change_reminder(i, if up { 1 } else { -1 });
                cx.notify()
            }))
    }
    fn reminder_switch(
        &self,
        id: usize,
        i: usize,
        on: bool,
        ink: u32,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        button(("rhythm-switch", id))
            .h(px(27.))
            .px(px(10.))
            .gap(px(6.))
            .rounded_full()
            .bg(if on { rgb(ink) } else { rgb(0x374460) })
            .child(
                div()
                    .rounded_full()
                    .size(px(7.))
                    .bg(rgb(if on { BG } else { DIM })),
            )
            .child(bold(
                self.tr(if on { "On" } else { "Off" }),
                12.,
                if on { BG } else { TEXT },
            ))
            .on_click(cx.listener(move |bar, _, _, cx| {
                bar.change_reminder(i, 0);
                cx.notify()
            }))
    }
    pub(super) fn reminder_card(&self, id: usize, i: usize, cx: &mut Context<Self>) -> Div {
        let s = self.prefs.reminders;
        let session = &self.tools.reminders;
        let on = s.enabled[i];
        let ink = if i == 0 { BLUE } else { MINTY };
        let minutes = s.minutes[i];
        let left = session.next[i]
            .map(|t| {
                t.saturating_duration_since(Instant::now())
                    .as_secs()
                    .div_ceil(60)
            })
            .unwrap_or(minutes as u64);
        let progress = 1. - left as f32 / minutes as f32;
        let paused = on && session.paused;
        let unit = self.tr("min");
        let msg = if !on || paused {
            self.tr(if paused { "Paused" } else { "Off" }).to_string()
        } else {
            format!("{}  {left} {unit}", self.tr("Next in"))
        };
        col()
            .relative()
            .flex_1()
            .overflow_hidden()
            .rounded(px(15.))
            .p(px(12.))
            .justify_between()
            .bg(if i == 0 {
                gradient(0x103953, 0x111931)
            } else {
                gradient(0x123e40, 0x12202d)
            })
            .child(landscape(i == 0, progress))
            .child(
                row()
                    .relative()
                    .gap(px(6.))
                    .child(div().flex_1().child(bold(msg, 21., TEXT).truncate()))
                    .child(self.reminder_switch(id, i, on, ink, cx)),
            )
            .child(
                row()
                    .relative()
                    .justify_between()
                    .child(
                        button(("rhythm-reset", id))
                            .rounded_full()
                            .px(px(9.))
                            .h(px(25.))
                            .bg(rgba(0x081024bb))
                            .child(label(
                                self.tr("Reset timer"),
                                12.,
                                if on && !paused { ink } else { DIM },
                            ))
                            .on_click(cx.listener(move |bar, _, _, cx| {
                                bar.tools
                                    .reminders
                                    .restart(i, bar.prefs.reminders, Instant::now());
                                cx.notify()
                            })),
                    )
                    .child(div().rounded_full().size(px(24.)).bg(rgb(if i == 0 {
                        BLUE
                    } else {
                        SUN
                    }))),
            )
            .child(
                col()
                    .relative()
                    .gap(px(7.))
                    .rounded(px(10.))
                    .bg(rgba(0x090f22df))
                    .p(px(8.))
                    .child(
                        row()
                            .gap(px(6.))
                            .child(label(self.tr("Every"), 12., DIM).flex_1())
                            .child(self.reminder_step(id, i, false, cx))
                            .child(bold(format!("{minutes} {unit}"), 14., TEXT))
                            .child(self.reminder_step(id, i, true, cx)),
                    )
                    .child(
                        div()
                            .h(px(4.))
                            .w_full()
                            .rounded_full()
                            .bg(rgb(0x29354a))
                            .child(
                                div()
                                    .h_full()
                                    .rounded_full()
                                    .w(relative(progress.clamp(0., 1.)))
                                    .bg(rgb(ink)),
                            ),
                    ),
            )
    }
    pub(super) fn quiet_card(&self, id: usize, cx: &mut Context<Self>) -> Div {
        let s = self.prefs.reminders;
        let now = self
            .tools
            .reminders
            .preview
            .unwrap_or_else(|| crate::planner::clock().1);
        let status = if !s.quiet || s.hours[0] == s.hours[1] {
            "No quiet hours"
        } else if s.silent(now) {
            "Quiet now"
        } else {
            "Active hours"
        };
        let mut timeline = row().h(px(41.)).items_center().gap(px(2.));
        for j in 0..48 {
            let current = now / 30 == j;
            let quiet = s.silent(j * 30);
            let ink = if current {
                TEXT
            } else if quiet {
                LILAC
            } else {
                SUN
            };
            let h = if current {
                40.
            } else if quiet {
                12.
            } else {
                17. + (j as f32 / 48. * std::f32::consts::PI).sin() * 13.
            };
            timeline = timeline.child(div().flex_1().rounded_full().h(px(h)).bg(rgb(ink)))
        }
        let mut controls = row().justify_between();
        for (i, hour) in s.hours.into_iter().enumerate() {
            controls = controls.child(
                row()
                    .gap(px(5.))
                    .child(label(
                        self.tr(if i == 0 { "Start" } else { "End" }),
                        12.,
                        DIM,
                    ))
                    .child(self.reminder_step(id, i + 2, false, cx))
                    .child(bold(time(hour), 14., LILAC))
                    .child(self.reminder_step(id, i + 2, true, cx)),
            )
        }
        col()
            .flex_1()
            .rounded(px(15.))
            .bg(gradient(0x282044, 0x10162c))
            .p(px(12.))
            .justify_between()
            .child(
                row()
                    .gap(px(8.))
                    .child(glyph("\u{e708}").text_color(rgb(LILAC)))
                    .child(bold(self.tr(status), 14., TEXT).flex_1().truncate())
                    .child(
                        label(
                            format!("{}  {}", self.tr("Local time"), time(now)),
                            12.,
                            DIM,
                        )
                        .truncate(),
                    )
                    .child(self.reminder_switch(id, 2, s.quiet, LILAC, cx)),
            )
            .child(timeline)
            .child(
                row()
                    .justify_between()
                    .children(["00", "06", "12", "18", "24"].map(|v| label(v, 11., DIM))),
            )
            .child(controls)
    }
}
