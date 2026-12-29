use gpui::{prelude::*, *};

/// Layered vector landscape drawn at the actual device scale.
pub fn horizon(theme: usize) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let p = |x: f32, y: f32| {
                point(
                    bounds.origin.x + bounds.size.width * x,
                    bounds.origin.y + bounds.size.height * y,
                )
            };
            let (sun, far, mid, near) = [
                (0xffcb98, 0x765dba, 0x443477, 0x241d49),
                (0xffe6a3, 0x207c92, 0x165869, 0x102d43),
                (0xffda83, 0xc45c66, 0x843d56, 0x472640),
                (0xffcc9a, 0x666dce, 0x394493, 0x1b2b55),
            ][theme];
            for i in 1..36 {
                let star = Bounds::new(
                    p(
                        (i * 37 % 101) as f32 / 101.,
                        (i * i * 13 % 56) as f32 / 100.,
                    ),
                    size(px(1.5), px(1.5)),
                );
                window.paint_quad(fill(star, rgba(0xffffff85)));
            }
            for (r, alpha) in [(31., 18), (24., 36), (17., 255)] {
                let center = p(0.82, 0.44);
                let area = Bounds::new(center - point(px(r), px(r)), size(px(r * 2.), px(r * 2.)));
                window.paint_quad(fill(area, rgba((sun << 8) | alpha)).corner_radii(px(r)));
            }
            for (layer, color) in [far, mid, near].into_iter().enumerate() {
                let mut path = PathBuilder::fill();
                path.move_to(p(0., 1.));
                for i in 0..=96 {
                    let x = i as f32 / 96.;
                    let f = layer as f32;
                    let y = 0.58
                        + 0.12 * f
                        + 0.08 * (x * 9. - f).sin()
                        + 0.055 * (x * 17. + f * 4.).sin()
                        + 0.024 * (x * 47. + f * 6.).cos()
                        + 0.012 * (x * 118.).cos();
                    path.line_to(p(x, y));
                }
                path.line_to(p(1., 1.));
                path.close();
                if let Ok(path) = path.build() {
                    window.paint_path(path, rgb(color))
                }
            }
        },
    )
    .absolute()
    .inset_0()
}

pub fn dial(progress: f32, accent: u32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let center = bounds.center();
            for n in 0..60 {
                let theta = (n as f32 / 60. - 0.25) * std::f32::consts::TAU;
                let position = |r: f32| center + point(px(theta.cos() * r), px(theta.sin() * r));
                let mut tick = PathBuilder::stroke(px(if n % 5 == 0 { 2.6 } else { 1.4 }));
                tick.move_to(position(if n % 5 == 0 { 33. } else { 37. }));
                tick.line_to(position(41.));
                if let Ok(path) = tick.build() {
                    window.paint_path(
                        path,
                        rgba(
                            (accent << 8)
                                | if n as f32 <= progress * 60. {
                                    255
                                } else if n % 5 == 0 {
                                    160
                                } else {
                                    70
                                },
                        ),
                    )
                }
            }
            let mut ring = PathBuilder::stroke(px(2.5));
            for n in 0..=120 {
                let theta = (n as f32 / 120. * progress - 0.25) * std::f32::consts::TAU;
                let p = center + point(px(theta.cos() * 29.), px(theta.sin() * 29.));
                if n == 0 {
                    ring.move_to(p)
                } else {
                    ring.line_to(p)
                }
            }
            if progress > 0.
                && let Ok(path) = ring.build()
            {
                window.paint_path(path, rgb(accent))
            }
        },
    )
    .absolute()
    .inset_0()
}

pub fn trace(history: [u8; 40], color: u32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let xy = |x: f32, y: f32| {
                point(
                    bounds.origin.x + x * bounds.size.width,
                    bounds.origin.y + y * bounds.size.height,
                )
            };
            for n in 1..=3 {
                let mut line = PathBuilder::stroke(px(1.));
                line.move_to(xy(0., n as f32 / 4.));
                line.line_to(xy(1., n as f32 / 4.));
                if let Ok(path) = line.build() {
                    window.paint_path(path, rgba(0xffffff12))
                }
            }
            for area in [true, false] {
                let mut path = if area {
                    PathBuilder::fill()
                } else {
                    PathBuilder::stroke(px(2.))
                };
                let y = |i: usize| 0.94 - history[i] as f32 * 0.88 / 100.;
                path.move_to(xy(0., y(0)));
                for n in 1..40 {
                    let middle = (n as f32 - 0.5) / 39.;
                    path.cubic_bezier_to(
                        xy(n as f32 / 39., y(n)),
                        xy(middle, y(n - 1)),
                        xy(middle, y(n)),
                    );
                }
                if area {
                    path.line_to(xy(1., 1.));
                    path.line_to(xy(0., 1.));
                    path.close()
                }
                if let Ok(p) = path.build() {
                    if area {
                        window.paint_path(
                            p,
                            linear_gradient(
                                180.,
                                linear_color_stop(rgba((color << 8) | 110), 0.),
                                linear_color_stop(rgba((color << 8) | 3), 1.),
                            ),
                        )
                    } else {
                        window.paint_path(p, rgb(color))
                    }
                }
            }
            let end = xy(1., 0.94 - history[39] as f32 * 0.88 / 100.);
            window.paint_quad(
                fill(
                    Bounds::new(end - point(px(3.), px(3.)), size(px(6.), px(6.))),
                    rgb(color),
                )
                .corner_radii(px(3.)),
            );
        },
    )
    .w_full()
    .h(px(58.))
}

/// A sky layer rendered only while the bundled landscape is on screen.
pub fn sky() -> impl IntoElement {
    div().absolute().inset_0().with_animation(
        "twilight-sky",
        Animation::new(std::time::Duration::from_secs(16)).repeat(),
        |layer, t| {
            layer.child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        let pos = |x: f32, y: f32| {
                            point(
                                bounds.origin.x + bounds.size.width * x,
                                bounds.origin.y + bounds.size.height * y,
                            )
                        };
                        for i in 0..47 {
                            let x = 0.22 + ((i * 37) % 101) as f32 * 0.0074;
                            let y = 0.04 + ((i * i + 17 * i) % 83) as f32 * 0.002;
                            let phase =
                                (t * (2 + i % 4) as f32 + i as f32 * 0.37) * std::f32::consts::TAU;
                            let strength = (0.5 + 0.5 * phase.sin()).powi(3);
                            let center = pos(x, y);
                            for (radius, alpha) in [(2.8, 28.), (0.9, 204.)] {
                                window.paint_quad(
                                    fill(
                                        Bounds::new(
                                            center - point(px(radius), px(radius)),
                                            size(px(2. * radius), px(2. * radius)),
                                        ),
                                        rgba(0xd7e9ff00 | (alpha * strength) as u32),
                                    )
                                    .corner_radii(px(radius)),
                                );
                            }
                        }
                        for (start, x, y) in [(0.01, 0.64, 0.035), (0.52, 0.87, 0.07)] {
                            let u = (t - start) / 0.105;
                            if !(0.0..1.0).contains(&u) {
                                continue;
                            }
                            let f = (std::f32::consts::PI * u).sin();
                            for j in 0..22 {
                                let v = j as f32 / 22.;
                                let d = u - v * 0.31 * f;
                                if d < 0. {
                                    break;
                                }
                                let mut line = PathBuilder::stroke(px(1.45 - v));
                                line.move_to(pos(x - d * 0.24, y + d * 0.22));
                                line.line_to(pos(
                                    x - (d + 0.015 * f) * 0.24,
                                    y + (d + 0.015 * f) * 0.22,
                                ));
                                if let Ok(p) = line.build() {
                                    window.paint_path(
                                        p,
                                        rgba(0xffeddb00 | ((1. - v) * f * 215.) as u32),
                                    )
                                }
                            }
                        }
                    },
                )
                .size_full(),
            )
        },
    )
}

/// A small field of wind ripples. The brightest crest follows the sun.
pub fn reflections() -> impl IntoElement {
    div().absolute().inset_0().with_animation(
        "harbor-light",
        Animation::new(std::time::Duration::from_secs(14)).repeat(),
        |layer, t| {
            layer.child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        for n in 0..53 {
                            let v = ((n * 41) % 97) as f32 / 97.;
                            let x =
                                0.704 + (((n * 67) % 103) as f32 / 103. - 0.5) * (0.065 + v * 0.13);
                            let angle =
                                std::f32::consts::TAU * (t * (2 + n % 4) as f32 + n as f32 * 0.113);
                            let y = 0.774 + 0.192 * v + angle.sin() * 0.008;
                            let light = ((angle.cos() + 1.) * 0.5).powi(5);
                            let p = point(
                                bounds.origin.x + bounds.size.width * (x + angle.sin() * 0.003),
                                bounds.origin.y + bounds.size.height * y,
                            );
                            window.paint_quad(
                                fill(
                                    Bounds::new(p, size(px(1.5 + light * (3. + 7. * v)), px(1.1))),
                                    rgba(0xfff3bf00 | (light * 210.) as u32),
                                )
                                .corner_radii(px(1.)),
                            );
                        }
                    },
                )
                .size_full(),
            )
        },
    )
}
