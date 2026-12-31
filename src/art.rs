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
                (0xffb35d, 0x147371, 0x174954, 0x102935),
                (0xffbf94, 0x9056a4, 0x5c3a76, 0x241e41),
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
            let progress = progress.clamp(0., 1.);
            let mut ticks = [2.6, 1.4, 2.6, 1.4].map(|size| PathBuilder::stroke(px(size)));
            for n in 0..60 {
                let (sin, cos) = (n as f32 * std::f32::consts::TAU / 60.).sin_cos();
                let at = |r| center + point(px(sin * r), px(-cos * r));
                let major = n % 5 == 0;
                let tick =
                    &mut ticks[usize::from(!major) + 2 * usize::from(n as f32 >= progress * 60.)];
                tick.move_to(at(if major { 33. } else { 37. }));
                tick.line_to(at(41.));
            }
            for (tick, alpha) in ticks.into_iter().zip([255, 235, 160, 70]) {
                if let Ok(path) = tick.build() {
                    window.paint_path(path, rgba((accent << 8) | alpha))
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

pub fn trace(history: [u8; 40], observed: usize, color: u32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let xy = |x: f32, y: f32| {
                point(
                    bounds.origin.x + x * bounds.size.width,
                    bounds.origin.y + y * bounds.size.height,
                )
            };
            // Keep the entire 0–100 scale visible and leave missing history blank.
            for i in (0..40).step_by(3) {
                for j in 1..=3 {
                    window.paint_quad(fill(
                        Bounds::new(xy(i as f32 / 39., j as f32 / 4.), size(px(1.3), px(1.3))),
                        rgba(0xffffff30),
                    ));
                }
            }
            let start = 40 - observed.min(40);
            if start == 40 {
                return;
            }
            let y = |i: usize| 0.92 - history[i].min(100) as f32 * 0.84 / 100.;
            let peak = (start..40).max_by_key(|i| history[*i]).unwrap();
            let peak_x = peak as f32 / 39.;
            let accent = if color == 0x93bdff {
                0xcc9bffu32
            } else {
                0x69edffu32
            };
            for i in start..40 {
                let x = i as f32 / 39.;
                let height = (1. - y(i)) * bounds.size.height;
                let width = (bounds.size.width / 55.).min(px(7.));
                window.paint_quad(
                    fill(
                        Bounds::new(
                            xy(x, y(i)) - point(width * 0.5, px(0.)),
                            size(width, height),
                        ),
                        linear_gradient(
                            180.,
                            linear_color_stop(rgba((color << 8) | 66), 0.),
                            linear_color_stop(rgba((color << 8) | 3), 1.),
                        ),
                    )
                    .corner_radii(px(1.5)),
                );
            }
            if start < 39 {
                for (width, alpha) in [(7., 37), (2., 255)] {
                    let mut line = PathBuilder::stroke(px(width));
                    line.move_to(xy(start as f32 / 39., y(start)));
                    for i in start + 1..40 {
                        let mid = (i as f32 - 0.5) / 39.;
                        line.cubic_bezier_to(
                            xy(i as f32 / 39., y(i)),
                            xy(mid, y(i - 1)),
                            xy(mid, y(i)),
                        );
                    }
                    if let Ok(path) = line.build() {
                        window.paint_path(
                            path,
                            linear_gradient(
                                90.,
                                linear_color_stop(rgba((accent << 8) | alpha), 0.),
                                linear_color_stop(rgba((color << 8) | alpha), 1.),
                            ),
                        )
                    }
                }
            }
            if peak < 39 && history[peak] > history[39] {
                let point_at = xy(peak_x, y(peak));
                for (radius, tint) in [(4., color), (2., 0x0b1021)] {
                    window.paint_quad(
                        fill(
                            Bounds::new(
                                point_at - point(px(radius), px(radius)),
                                size(px(radius * 2.), px(radius * 2.)),
                            ),
                            rgb(tint),
                        )
                        .corner_radii(px(radius)),
                    );
                }
            }
            let end = xy(1., y(39));
            for (r, alpha) in [(9., 20), (5.5, 50)] {
                window.paint_quad(
                    fill(
                        Bounds::new(end - point(px(r), px(r)), size(px(2. * r), px(2. * r))),
                        rgba((color << 8) | alpha),
                    )
                    .corner_radii(px(r)),
                );
            }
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

/// Station clock. The minute hand follows elapsed seconds and the hour hand
/// follows elapsed minutes. All geometry is painted in logical pixels.
pub fn station_clock(
    hour: u16,
    minute: u16,
    second: u16,
    accent: u32,
    signal: u32,
) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let c = bounds.center();
            let circle = |p: Point<Pixels>, r: f32, color: u32| {
                fill(
                    Bounds::new(p - point(px(r), px(r)), size(px(r * 2.), px(r * 2.))),
                    rgba(color),
                )
                .corner_radii(px(r))
            };
            let polar = |t: f32, r: f32| {
                let v = std::f32::consts::TAU * t;
                c + point(px(v.sin() * r), px(-v.cos() * r))
            };
            for (r, color) in [
                (50., (accent << 8) | 42),
                (49., 0x071325ea),
                (45., (accent << 8) | 81),
                (44., 0x10182bff),
                (34., 0x17223cff),
            ] {
                window.paint_quad(circle(c, r, color))
            }
            let mut stroke = |a, b, width, color| {
                let mut path = PathBuilder::stroke(px(width));
                path.move_to(a);
                path.line_to(b);
                if let Ok(p) = path.build() {
                    window.paint_path(p, rgba(color))
                }
            };
            for i in 0..60 {
                let turn = i as f32 / 60.;
                let big = i % 5 == 0;
                stroke(
                    polar(turn, if big { 35. } else { 39. }),
                    polar(turn, 42.),
                    if big { 2.3 } else { 1. },
                    (accent << 8) | if big { 255 } else { 96 },
                );
            }
            let sec = second as f32 / 60.;
            let min = (minute as f32 + sec) / 60.;
            let hr = ((hour % 12) as f32 + min) / 12.;
            stroke(c, polar(hr, 21.), 4., 0xfffffffe);
            stroke(c, polar(min, 31.), 3., (accent << 8) | 255);
            stroke(polar(sec, -9.), polar(sec, 34.), 1.6, (signal << 8) | 255);
            window.paint_quad(circle(c, 3.8, (signal << 8) | 255));
            window.paint_quad(circle(polar(sec, 47.), 3., (signal << 8) | 255));
        },
    )
    .size(px(102.))
    .flex_shrink_0()
}

/// A 24-hour dial laid out as a strip. Each major tick represents six hours.
pub fn daylight(hour: u16, minute: u16, ink: u32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let center = bounds.center();
            let phase = (hour as f32 + minute as f32 / 60.) / 24.;
            let x = |t: f32| bounds.origin.x + bounds.size.width * t;
            for i in 0..=48 {
                let t = i as f32 / 48.;
                let h = if i % 12 == 0 {
                    14.
                } else if i % 2 == 0 {
                    8.
                } else {
                    4.
                };
                let c = if t <= phase {
                    (ink << 8) | 210
                } else {
                    0xffffff77
                };
                window.paint_quad(fill(
                    Bounds::new(point(x(t), center.y - px(h / 2.)), size(px(1.5), px(h))),
                    rgba(c),
                ));
            }
            for (r, alpha) in [(10., 35), (6., 100), (3.5, 255)] {
                window.paint_quad(
                    fill(
                        Bounds::new(
                            point(x(phase) - px(r), center.y - px(r)),
                            size(px(2. * r), px(2. * r)),
                        ),
                        rgba((ink << 8) | alpha),
                    )
                    .corner_radii(px(r)),
                );
            }
        },
    )
    .w_full()
    .h(px(28.))
}

/// A subtle illuminated rail connecting the dashboard shortcuts.
pub fn transit_line(colors: [u32; 5], phase: f32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let at = |x: f32| {
                point(
                    bounds.origin.x + bounds.size.width * x,
                    bounds.origin.y + px(6.),
                )
            };
            for (i, color) in colors.iter().enumerate() {
                let x = i as f32 / 5.;
                for (height, alpha) in [(6., 18), (2., 165)] {
                    let from = x.max(0.1);
                    let to = (x + 0.2).min(0.9);
                    window.paint_quad(fill(
                        Bounds::new(
                            at(from) - point(px(0.), px(height / 2.)),
                            size(bounds.size.width * (to - from), px(height)),
                        ),
                        rgba((color << 8) | alpha),
                    ));
                }
                for (r, ink) in [(5., (color << 8) | 255), (3., 0x101526ff)] {
                    window.paint_quad(
                        fill(
                            Bounds::new(
                                at(x + 0.1) - point(px(r), px(r)),
                                size(px(r * 2.), px(r * 2.)),
                            ),
                            rgba(ink),
                        )
                        .corner_radii(px(r)),
                    );
                }
            }
            let pos = 0.1 + phase * 0.8;
            window.paint_quad(
                fill(
                    Bounds::new(at(pos) - point(px(4.), px(2.)), size(px(8.), px(4.))),
                    rgba(0xfffffffa),
                )
                .corner_radii(px(2.)),
            );
        },
    )
    .h(px(12.))
    .w_full()
    .flex_shrink_0()
}

/// A fixed-scale utilization history. Unobserved samples stay empty.
pub fn telemetry(history: [u8; 40], observed: usize, color: u32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let at = |i: usize, v: u8| {
                point(
                    bounds.origin.x + bounds.size.width * (i as f32 / 39.),
                    bounds.origin.y + bounds.size.height * (0.94 - 0.88 * v.min(100) as f32 / 100.),
                )
            };
            for n in 0..=13 {
                for level in [20, 50, 80] {
                    window.paint_quad(fill(
                        Bounds::new(at(n * 3, level), size(px(1.2), px(1.2))),
                        rgba(0xffffff30),
                    ));
                }
            }
            let start = 40 - observed.min(40);
            if start == 40 {
                return;
            }
            if start < 39 {
                for (width, alpha) in [(6., 23), (2., 245)] {
                    let mut path = PathBuilder::stroke(px(width));
                    path.move_to(at(start, history[start]));
                    for i in start + 1..40 {
                        let from = at(i - 1, history[i - 1]);
                        let to = at(i, history[i]);
                        let center = (from.x + to.x) * 0.5;
                        path.cubic_bezier_to(to, point(center, from.y), point(center, to.y));
                    }
                    if let Ok(p) = path.build() {
                        window.paint_path(p, rgba((color << 8) | alpha))
                    }
                }
            }
            let tip = at(39, history[39]);
            for (r, alpha) in [(5., 46), (2.5, 255)] {
                window.paint_quad(
                    fill(
                        Bounds::new(tip - point(px(r), px(r)), size(px(r * 2.), px(r * 2.))),
                        rgba((color << 8) | alpha),
                    )
                    .corner_radii(px(r)),
                );
            }
        },
    )
    .w_full()
    .h(px(27.))
}
pub fn utilization(value: u32, color: u32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let c = bounds.center();
            let pos = |n: f32| {
                let angle = (0.375 + n * 0.75) * std::f32::consts::TAU;
                c + point(px(20. * angle.cos()), px(20. * angle.sin()))
            };
            let proportion = value.min(100) as f32 / 100.;
            for (span, alpha) in [(1., 35), (proportion, 255)] {
                if span == 0. {
                    continue;
                }
                let mut arc = PathBuilder::stroke(px(3.));
                arc.move_to(pos(0.));
                for i in 1..=64 {
                    arc.line_to(pos(span * i as f32 / 64.))
                }
                if let Ok(p) = arc.build() {
                    window.paint_path(p, rgba((color << 8) | alpha))
                }
            }
            window.paint_quad(
                fill(
                    Bounds::new(
                        pos(proportion) - point(px(2.5), px(2.5)),
                        size(px(5.), px(5.)),
                    ),
                    rgb(color),
                )
                .corner_radii(px(2.5)),
            );
        },
    )
    .absolute()
    .inset_0()
}

/// Project the lantern and reflections through the same center crop as the artwork.
pub fn beacon() -> impl IntoElement {
    div().absolute().inset_0().with_animation(
        "beacon-sweep",
        Animation::new(std::time::Duration::from_secs(12)).repeat(),
        |layer, t| {
            layer.child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        let w = f32::from(bounds.size.width);
                        let h = f32::from(bounds.size.height);
                        let scale = (w / 2172.).max(h / 724.);
                        let at = |x: f32, y: f32| {
                            bounds.center() + point(px((x - 1086.) * scale), px((y - 362.) * scale))
                        };
                        let light = at(1467., 308.);
                        let theta = t * std::f32::consts::TAU;
                        let intensity = theta.cos().max(0.).powi(10);
                        if light.y > bounds.origin.y + px(14.)
                            && light.y < bounds.bottom() - px(14.)
                        {
                            for n in 1..=12 {
                                let r = px((10. + n as f32 * 4.) * scale * (1. + intensity));
                                window.paint_quad(
                                    fill(
                                        Bounds::new(light - point(r, r), size(r * 2., r * 2.)),
                                        rgba(0xffdb9000 | (4. + intensity * 12.) as u32),
                                    )
                                    .corner_radii(r),
                                );
                            }
                            let span = theta.sin() * 640.;
                            let spread = span.abs() * 0.055;
                            for i in 1..=7 {
                                let mut beam = PathBuilder::fill();
                                let reach = spread * i as f32 / 7.;
                                beam.move_to(light);
                                beam.line_to(at(1467. + span, 304. - reach));
                                beam.line_to(at(1467. + span, 304. + reach));
                                beam.close();
                                if let Ok(path) = beam.build() {
                                    window.paint_path(
                                        path,
                                        linear_gradient(
                                            if span > 0. { 90. } else { 270. },
                                            linear_color_stop(rgba(0xffedb512), 0.),
                                            linear_color_stop(rgba(0xffedb500), 1.),
                                        ),
                                    );
                                }
                            }
                        }
                        for i in 0..68 {
                            let phase = theta * (2 + i % 4) as f32 + i as f32 * 1.73;
                            let wave = (0.5 + 0.5 * phase.sin()).powi(4);
                            let x = 1460. + ((i * 73 % 203) as f32 - 101.) + 12. * phase.cos();
                            let y = 492. + (i * 41 % 201) as f32 + phase.sin() * 3.;
                            let pos = at(x, y);
                            if pos.y >= bounds.bottom() - px(2.)
                                || pos.x >= bounds.right() - px(20.)
                            {
                                continue;
                            }
                            window.paint_quad(
                                fill(
                                    Bounds::new(pos, size(px(2. + 12. * wave), px(1.2))),
                                    rgba(0xffdd9b00 | (195. * wave) as u32),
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

/// Three travelling signal arcs anchored to the antenna after aspect-fill.
pub fn orbital_signal() -> impl IntoElement {
    div().absolute().inset_0().with_animation(
        "observatory-signal",
        Animation::new(std::time::Duration::from_secs(8)).repeat(),
        |layer, t| {
            layer.child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        let scale = (f32::from(bounds.size.width) / 2172.)
                            .max(f32::from(bounds.size.height) / 724.);
                        let point_at = |x: f32, y: f32| {
                            bounds.center() + point(px((x - 1086.) * scale), px((y - 362.) * scale))
                        };
                        // Trace two satellites on the same clock as the antenna pulse.
                        for (offset, ink) in [(0., 0xffd5a5u32), (0.5, 0xa7ddff)] {
                            let progress = (t + offset).fract();
                            let fade = (progress * std::f32::consts::PI).sin().powi(2);
                            let at = |q: f32| {
                                point_at(
                                    700. + q * 830.,
                                    260. - q * 180. - 90. * (q * 3.4).sin() + offset * 118.,
                                )
                            };
                            for step in 0..14 {
                                let u = step as f32 / 14.;
                                let mut trail = PathBuilder::stroke(px(0.55 + u));
                                trail.move_to(at(progress - 0.155 * (1. - u)));
                                trail.line_to(at(progress - 0.155 * (1. - u - 1. / 14.)));
                                if let Ok(path) = trail.build() {
                                    window.paint_path(
                                        path,
                                        rgba((ink << 8) | (180. * fade * u * u) as u32),
                                    );
                                }
                            }
                            for (r, opacity) in [(9., 13.), (5., 32.), (2., 240.)] {
                                let r = px(r);
                                window.paint_quad(
                                    fill(
                                        Bounds::new(
                                            at(progress) - point(r, r),
                                            size(r * 2., r * 2.),
                                        ),
                                        rgba((ink << 8) | (opacity * fade) as u32),
                                    )
                                    .corner_radii(r),
                                );
                            }
                        }
                        for i in 0..3 {
                            let phase = (t * 2. + i as f32 / 3.).fract();
                            let radius = 24. + phase * 280.;
                            let mut line = PathBuilder::stroke(px(1.3));
                            for j in 0..=48 {
                                let angle = 3.35 + j as f32 * 0.022;
                                let p = point_at(
                                    1530. + radius * angle.cos(),
                                    178. + radius * angle.sin(),
                                );
                                if j == 0 {
                                    line.move_to(p)
                                } else {
                                    line.line_to(p)
                                }
                            }
                            if let Ok(p) = line.build() {
                                window.paint_path(
                                    p,
                                    rgba(
                                        0xffeddb00
                                            | ((phase * std::f32::consts::PI).sin() * 98.) as u32,
                                    ),
                                )
                            }
                        }
                        let pulse = (std::f32::consts::TAU * t * 4.).sin().max(0.).powi(5);
                        for r in 1..=7 {
                            let radius = px((r as f32) * scale * (1.5 + 2. * pulse));
                            window.paint_quad(
                                fill(
                                    Bounds::new(
                                        point_at(1530., 178.) - point(radius, radius),
                                        size(radius * 2., radius * 2.),
                                    ),
                                    rgba(0xffb88600 | (12. + pulse * 61.) as u32),
                                )
                                .corner_radii(radius),
                            )
                        }
                    },
                )
                .size_full(),
            )
        },
    )
}
/// Fine contour lines are decorative and never encode monitoring values.
/// A folded ribbon drawn in device pixels. No continuous animation timer.
pub fn filaments(a: u32, b: u32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            for i in 0..42 {
                let u = i as f32 / 41.;
                let mut line = PathBuilder::stroke(px(if i % 7 == 0 { 1.6 } else { 0.85 }));
                for j in 0..=96 {
                    let t = j as f32 / 96.;
                    let x = 0.36 + t * 0.68;
                    let y = 0.64
                        + 0.38 * (7.6 * t + 1.6 * u).sin()
                        + 0.26 * (10. * t - 3.1 * u).cos()
                        + 0.28 * u
                        - 0.18 * t
                        + 0.65 * (1. - t * 5.).max(0.).powi(2);
                    let p = point(
                        bounds.origin.x + bounds.size.width * x,
                        bounds.origin.y + bounds.size.height * y,
                    );
                    if j == 0 {
                        line.move_to(p)
                    } else {
                        line.line_to(p)
                    }
                }
                if let Ok(path) = line.build() {
                    let color = if i < 22 { a } else { b };
                    window.paint_path(path, rgba((color << 8) | if i % 7 == 0 { 142 } else { 65 }))
                }
            }
        },
    )
    .absolute()
    .inset_0()
}
pub fn contours(color: u32, index: usize) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            for i in 0..12 {
                let mut line = PathBuilder::stroke(px(0.85));
                for j in 0..=60 {
                    let x = j as f32 / 60.;
                    let y = 0.16
                        + 0.023 * i as f32
                        + 0.10 * (x * 6.3 + index as f32 * 1.6 + i as f32 * 0.11).sin()
                        + 0.16 * (1. - x);
                    let p = point(
                        bounds.origin.x + bounds.size.width * x,
                        bounds.origin.y + bounds.size.height * y,
                    );
                    if j == 0 {
                        line.move_to(p)
                    } else {
                        line.line_to(p)
                    }
                }
                if let Ok(p) = line.build() {
                    window.paint_path(p, rgba((color << 8) | 16))
                }
            }
        },
    )
    .absolute()
    .inset_0()
}
pub fn source_ring(counts: [usize; 3], colors: [u32; 3]) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let total = counts.iter().sum::<usize>().max(1) as f32;
            let mut start = 0.;
            for (i, n) in counts.into_iter().enumerate() {
                let span = n as f32 / total;
                if n == 0 {
                    continue;
                }
                let pad = 0.012_f32.min(span * 0.18);
                let mut path = PathBuilder::stroke(px(4.));
                for j in 0..=96 {
                    let angle = std::f32::consts::TAU
                        * (start + pad + (span - 2. * pad) * j as f32 / 96. - 0.25);
                    let p = bounds.center() + point(px(angle.cos() * 25.), px(angle.sin() * 25.));
                    if j == 0 {
                        path.move_to(p)
                    } else {
                        path.line_to(p)
                    }
                }
                if let Ok(p) = path.build() {
                    window.paint_path(p, rgb(colors[i]))
                }
                start += span
            }
        },
    )
    .absolute()
    .inset_0()
}

/// Each pair of radial strokes encodes one byte of the reviewed file digest.
pub fn fingerprint(hash: &str, ink: u32, motion: bool) -> impl IntoElement {
    let values: Vec<_> = hash.chars().filter_map(|c| c.to_digit(16)).collect();
    let layer = move |phase: f32| {
        let values = values.clone();
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                use std::f32::consts::TAU;
                let width = f32::from(bounds.size.width);
                if width < 840. {
                    return;
                }
                let center = bounds.center() + point(px(width * 0.302), px(-7.));
                let polar = |t: f32, r: f32| {
                    center + point(px((t * TAU).cos() * r), px((t * TAU).sin() * r))
                };
                for (i, &v) in values.iter().enumerate() {
                    let t = i as f32 / 64. - 0.25;
                    let pulse = ((phase - t) * TAU).cos().max(0.).powi(8);
                    let mut path = PathBuilder::stroke(px(4.));
                    path.move_to(polar(t, 81.));
                    path.line_to(polar(t, 88. + v as f32 * 2.9));
                    if let Ok(p) = path.build() {
                        window.paint_path(p, rgba((ink << 8) | (90. + pulse * 165.) as u32))
                    }
                }
                for (r, alpha) in [(56., 185), (71., 63), (141., 55), (148., 22)] {
                    let mut line = PathBuilder::stroke(px(1.));
                    line.move_to(polar(0., r));
                    for i in 1..=128 {
                        line.line_to(polar(i as f32 / 128., r))
                    }
                    if let Ok(p) = line.build() {
                        window.paint_path(p, rgba((ink << 8) | alpha))
                    }
                }
                for n in 0..3 {
                    let mut segment = PathBuilder::stroke(px(2.5));
                    let a = phase + n as f32 / 3.;
                    segment.move_to(polar(a, 65.));
                    for i in 1..=14 {
                        segment.line_to(polar(a + i as f32 / 90., 65.))
                    }
                    if let Ok(p) = segment.build() {
                        window.paint_path(p, rgb(0x84f6de))
                    }
                }
                let mut cube = PathBuilder::stroke(px(2.));
                cube.move_to(polar(-0.25, 34.));
                for i in 1..=6 {
                    cube.line_to(polar(i as f32 / 6. - 0.25, 34.))
                }
                for i in [1, 3, 5] {
                    cube.move_to(center);
                    cube.line_to(polar(i as f32 / 6. - 0.25, 34.))
                }
                if let Ok(p) = cube.build() {
                    window.paint_path(p, rgb(ink))
                }
            },
        )
        .absolute()
        .inset_0()
    };
    let background = div().inset_0().absolute();
    if motion {
        background
            .with_animation(
                "digest-pulse",
                Animation::new(std::time::Duration::from_secs(8)).repeat(),
                move |div, t| div.child(layer(t)),
            )
            .into_any_element()
    } else {
        background.child(layer(0.)).into_any_element()
    }
}

/// Project a rotating torus, helix or twisted ring into the executable card.
pub fn sculpture(ink: u32, kind: usize, motion: bool) -> impl IntoElement {
    let draw = move |phase: f32| {
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                use std::f32::consts::TAU;
                let center =
                    bounds.center() + point(px(f32::from(bounds.size.width) * 0.33), px(0.));
                for i in 0..42 {
                    let u = TAU * i as f32 / 42.;
                    let angle = u + phase * TAU;
                    let mut path = PathBuilder::stroke(px(1.05));
                    for j in 0..=48 {
                        let t = TAU * j as f32 / 48.;
                        let radius = match kind % 3 {
                            0 => 30. + 10. * t.cos(),
                            1 => 23. + 13. * (t + 2. * u).cos(),
                            _ => 30. + 10. * (u * 3.).sin() + 6. * t.cos(),
                        };
                        let z = match kind % 3 {
                            0 => 11. * t.sin() + 7. * (3. * u).cos(),
                            1 => 13. * t.sin() + 14. * (u * 2.).sin(),
                            _ => 8. * t.sin() + 11. * (u * 3.).cos(),
                        };
                        let x = radius * angle.cos();
                        let y = radius * angle.sin();
                        let p = center
                            + point(
                                px(0.84 * x - 0.46 * y + 0.4 * z),
                                px(0.45 * x + 0.59 * y - 0.77 * z),
                            );
                        if j == 0 {
                            path.move_to(p)
                        } else {
                            path.line_to(p)
                        }
                    }
                    if let Ok(p) = path.build() {
                        window.paint_path(p, rgba((ink << 8) | (108. + 68. * angle.sin()) as u32))
                    }
                }
            },
        )
        .absolute()
        .inset_0()
    };
    let layer = div().absolute().inset_0();
    if motion {
        layer
            .with_animation(
                ("wasm-mesh", kind),
                Animation::new(std::time::Duration::from_secs(8)).repeat(),
                move |div, t| div.child(draw(t)),
            )
            .into_any_element()
    } else {
        layer.child(draw(0.)).into_any_element()
    }
}

/// Eight sectors correspond to the visible results in keyboard order.
pub fn launcher_dial(selected: usize, primary: u32, secondary: u32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let center = bounds.center();
            let at = |turn: f32, r: f32| {
                let (s, c) = (turn * std::f32::consts::TAU).sin_cos();
                center + point(px(s * r), px(-c * r))
            };
            for i in 0..8 {
                let active = i == selected;
                let color = if active { primary } else { secondary };
                let mut path = PathBuilder::stroke(px(if active { 3.5 } else { 1. }));
                for n in 0..=14 {
                    let p = at((i as f32 + (n as f32 - 7.) / 17.) / 8., 45.);
                    if n == 0 {
                        path.move_to(p)
                    } else {
                        path.line_to(p)
                    }
                }
                if let Ok(p) = path.build() {
                    window.paint_path(p, rgba((color << 8) | if active { 255 } else { 150 }))
                }
                let mid = at(i as f32 / 8., 52.);
                let r = px(if active { 2.6 } else { 1.4 });
                window.paint_quad(
                    fill(
                        Bounds::new(mid - point(r, r), size(r * 2., r * 2.)),
                        rgb(color),
                    )
                    .corner_radii(r),
                );
            }
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}
