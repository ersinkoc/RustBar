use super::*;
use crate::meter::Peaks;
use std::f32::consts::TAU;

fn vinyl(accent: u32, phase: f32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let center = bounds.center();
            let point_at = |turn: f32, r: f32| {
                center + point(px((turn * TAU).cos() * r), px((turn * TAU).sin() * r))
            };
            let disk = |r: f32, ink: u32| {
                fill(
                    Bounds::new(center - point(px(r), px(r)), size(px(r * 2.), px(r * 2.))),
                    rgba(ink),
                )
                .corner_radii(px(r))
            };
            for (r, ink) in [
                (104., 0xffffff38),
                (103., 0x06060aff),
                (100., 0x393844ff),
                (99., 0x090913ff),
            ] {
                window.paint_quad(disk(r, ink));
            }
            for i in 0..29 {
                let r = 97. - 2.1 * i as f32;
                window.paint_quad(disk(r, if i % 7 == 0 { 0x353544ff } else { 0x1e1e2bff }));
                window.paint_quad(disk(r - 0.8, 0x0b0b15ff));
            }
            // Reflections stay fixed relative to the light, while the markings rotate.
            for n in 0..4 {
                let t = 0.11 + n as f32 / 4.;
                for j in -12i32..12 {
                    let u = t + j as f32 * 0.003;
                    let mut path = PathBuilder::stroke(px(1.7));
                    path.move_to(point_at(u, 39.));
                    path.line_to(point_at(u, 99.));
                    if let Ok(p) = path.build() {
                        window.paint_path(
                            p,
                            rgba(
                                0xd1d4ff00
                                    | ((12 - j.unsigned_abs()) * if n % 2 == 0 { 5 } else { 2 }),
                            ),
                        )
                    }
                }
            }
            for i in 0..72 {
                let t = i as f32 / 72. + phase;
                let mut tick = PathBuilder::stroke(px(1.1));
                tick.move_to(point_at(t, 101.));
                tick.line_to(point_at(t, 103.));
                if let Ok(p) = tick.build() {
                    window.paint_path(p, rgba(0xcfd4ef67))
                }
            }
            for (r, ink) in [
                (37., (accent << 8) | 255),
                (32., 0x090d2088),
                (31., (accent << 8) | 255),
                (9., 0x060814d0),
                (4., 0xf6f7ffff),
                (2.5, 0x05050dff),
            ] {
                window.paint_quad(disk(r, ink))
            }
            for shift in [0., 0.5] {
                for i in 0..5 {
                    let t = phase + shift;
                    let len = [6., 10., 14., 9., 5.][i];
                    let mid = point_at(t, 15. + i as f32 * 2.4);
                    let d = point_at(t + 0.25, len * 0.5) - center;
                    let mut bar = PathBuilder::stroke(px(1.45));
                    bar.move_to(mid - d);
                    bar.line_to(mid + d);
                    if let Ok(path) = bar.build() {
                        window.paint_path(path, rgba(0x171628dd))
                    }
                }
            }
        },
    )
    .size_full()
}

fn ribbons(peaks: Peaks, ink: u32, phase: f32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            for k in 0..16 {
                let mut path = PathBuilder::stroke(px(1.1));
                for i in 0..=96 {
                    let t = i as f32 / 96.;
                    let knot = peaks.0[(i / 2).min(47)];
                    let y = 0.50
                        + 0.010 * k as f32
                        + (0.13 + 0.12 * knot) * (t * 9. + 0.19 * k as f32 + TAU * phase).sin()
                        + 0.08 * (t * 18. - TAU * phase).cos();
                    let p = bounds.origin + point(bounds.size.width * t, bounds.size.height * y);
                    if i == 0 {
                        path.move_to(p)
                    } else {
                        path.line_to(p)
                    }
                }
                if let Ok(p) = path.build() {
                    window.paint_path(p, rgba((ink << 8) | (90 - 4 * k)))
                }
            }
        },
    )
    .size_full()
}

impl Bar {
    pub(super) fn turntable(&self, peaks: Peaks, color: u32) -> Div {
        let spin = self.prefs.motion && self.track.playing;
        let record = div().absolute().size(px(208.)).right(px(0.)).top(px(10.));
        let record = if spin {
            record
                .with_animation(
                    "vinyl",
                    Animation::new(std::time::Duration::from_secs(5)).repeat(),
                    move |d, t| d.child(vinyl(color, t)),
                )
                .into_any_element()
        } else {
            record.child(vinyl(color, 0.)).into_any_element()
        };
        let waves = div().absolute().inset_0();
        let waves = if spin {
            waves
                .with_animation(
                    "ribbons",
                    Animation::new(std::time::Duration::from_secs(7)).repeat(),
                    move |d, t| d.child(ribbons(peaks, color, t)),
                )
                .into_any_element()
        } else {
            waves.child(ribbons(peaks, color, 0.)).into_any_element()
        };
        let mut cover = div()
            .absolute()
            .top(px(6.))
            .left_0()
            .size(px(216.))
            .rounded(px(9.))
            .overflow_hidden()
            .bg(rgb(CARD))
            .shadow_xl();
        if let Some(pic) = self.track.art.as_ref().or(self.tools.hero.as_ref()) {
            cover = cover.child(
                img(pic.clone())
                    .size_full()
                    .rounded(px(9.))
                    .object_fit(ObjectFit::Cover),
            )
        }
        cover = cover
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .border_1()
                    .border_color(rgba(0xffffff42))
                    .rounded(px(9.))
                    .bg(linear_gradient(
                        115.,
                        linear_color_stop(rgba(0xffffff24), 0.),
                        linear_color_stop(rgba(0xffffff00), 0.45),
                    )),
            )
            .child(
                div()
                    .absolute()
                    .left(px(6.))
                    .top_0()
                    .bottom_0()
                    .w(px(3.))
                    .bg(rgba(0x05041548))
                    .border_r_1()
                    .border_color(rgba(0xffffff2a)),
            )
            .child(
                row()
                    .absolute()
                    .left(px(19.))
                    .bottom(px(13.))
                    .gap(px(3.))
                    .when(self.track.art.is_none(), |mut r| {
                        for h in [9., 18., 13., 6.] {
                            r = r.child(div().w(px(3.)).h(px(h)).rounded_full().bg(rgb(0xffffff)))
                        }
                        r
                    }),
            );
        row()
            .relative()
            .h(px(230.))
            .justify_center()
            .child(waves)
            .child(
                div()
                    .relative()
                    .w(px(342.))
                    .h_full()
                    .child(record)
                    .child(cover),
            )
    }

    pub(super) fn timeline(&self, progress: f32, color: u32, cx: &mut Context<Self>) -> AnyElement {
        let span = std::rc::Rc::new(std::cell::Cell::new((0f32, 0f32)));
        let record = span.clone();
        let rail = canvas(
            move |bounds, _, _| record.set((bounds.origin.x.into(), bounds.size.width.into())),
            move |bounds, _, window, _| {
                let x = bounds.origin.x;
                let y = bounds.center().y;
                let width = bounds.size.width;
                for (w, ink) in [(width, LINE), (width * progress, color)] {
                    if w > px(0.) {
                        window.paint_quad(
                            fill(Bounds::new(point(x, y - px(2.)), size(w, px(4.))), rgb(ink))
                                .corner_radii(px(2.)),
                        )
                    }
                }
                for (r, ink) in [(8., (color << 8) | 52), (4.5, 0xffffffff)] {
                    window.paint_quad(
                        fill(
                            Bounds::new(
                                point(x + width * progress - px(r), y - px(r)),
                                size(px(2. * r), px(2. * r)),
                            ),
                            rgba(ink),
                        )
                        .corner_radii(px(r)),
                    )
                }
            },
        )
        .size_full();
        let line = div().h(px(18.)).child(rail);
        if self.track.duration == 0 || self.track.title.is_empty() {
            return line.into_any_element();
        }
        line.id("seek")
            .cursor_pointer()
            .on_click(cx.listener(move |s, event: &ClickEvent, _, cx| {
                let (left, width) = span.get();
                if width > 0. {
                    let fraction = ((f32::from(event.position().x) - left) / width).clamp(0., 1.);
                    if s.media.send(crate::media::Command::Seek(fraction)).is_err() {
                        s.note(s.tr("Media control unavailable").into());
                        cx.notify()
                    }
                }
            }))
            .into_any_element()
    }
}
