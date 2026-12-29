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
