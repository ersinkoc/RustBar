use super::*;
use crate::forms::{Draft, NAMES, PALETTE, SCENES, pieces};
use gpui::ObjectFit;

fn silhouette(form: usize, ink: u32) -> Div {
    let mut layer = div().relative().w_full().h(px(26.));
    for piece in pieces(form, 1080.) {
        layer = layer.child(
            div()
                .absolute()
                .left(relative(piece.left / 1080.))
                .w(relative((piece.right - piece.left) / 1080.))
                .top(px(13. - piece.height * 0.16))
                .h(px(piece.height * 0.32))
                .rounded(px(piece.radius * 0.32))
                .bg(rgb(ink)),
        );
    }
    layer
}
fn preview(form: usize, a: u32, b: u32) -> Div {
    let mut rail = row()
        .relative()
        .w_full()
        .h(px(58.))
        .justify_between()
        .px(px(15.));
    for p in pieces(form, 1080.) {
        rail = rail.child(
            div()
                .absolute()
                .left(relative(p.left / 1080.))
                .w(relative((p.right - p.left) / 1080.))
                .top(px(29. - p.height * 0.42))
                .h(px(p.height * 0.84))
                .rounded(px(p.radius * 0.84))
                .overflow_hidden()
                .border_1()
                .border_color(rgba((a << 8) | 115))
                .bg(gradient(
                    motion::blend(BG, a, 0.18),
                    motion::blend(BG, b, 0.06),
                )),
        );
    }
    let mut logo = row().gap(px(3.));
    for h in [12., 23., 17., 9.] {
        logo = logo.child(div().w(px(4.)).h(px(h)).rounded_full().bg(rgb(a)))
    }
    let mut apps = row()
        .relative()
        .gap(px(10.))
        .justify_center()
        .w(relative(0.45));
    for (icon, color) in [
        ("\u{e8b7}", 0xfcd184),
        ("\u{e774}", 0x79dcfc),
        ("\u{e943}", 0xb5abff),
        ("\u{e756}", 0x74edca),
        ("\u{e8d6}", 0xf29dbd),
        ("\u{e713}", 0xe4e9ff),
    ] {
        apps = apps.child(
            row()
                .size(px(30.))
                .rounded(px(9.))
                .justify_center()
                .bg(rgb(color))
                .child(glyph(icon).text_color(rgb(BG))),
        );
    }
    rail.child(
        row()
            .relative()
            .w(relative(0.21))
            .gap(px(12.))
            .child(logo)
            .child(glyph("\u{e8d6}").text_color(rgb(a)))
            .child(bold("Studio", 13., TEXT)),
    )
    .child(apps)
    .child(
        row()
            .relative()
            .justify_end()
            .w(relative(0.26))
            .gap(px(13.))
            .child(glyph("\u{e70e}"))
            .child(glyph("\u{e767}"))
            .child(glyph("\u{e701}"))
            .child(bold("10:24", 14., TEXT)),
    )
}
impl Bar {
    pub(super) fn form_panel(&self, d: Draft, cx: &mut Context<Self>) -> Div {
        let (a, b, _) = d.theme.map_or_else(|| self.colors(), |i| PALETTE[i]);
        let art = self
            .tools
            .form_art
            .as_ref()
            .map(|(_, img)| img)
            .or_else(|| d.scene.and_then(|i| self.workspace.themes.art.get(i)))
            .or(self.tools.hero.as_ref());
        let title = row()
            .h(px(36.))
            .flex_shrink_0()
            .gap(px(12.))
            .child(
                button("shape-back")
                    .rounded_full()
                    .size(px(34.))
                    .bg(rgb(CARD))
                    .child(glyph("\u{e72b}"))
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.clear_form_art();
                        s.tools.form = None;
                        cx.notify()
                    })),
            )
            .child(bold(self.tr("Dock shapes"), 22., TEXT).flex_1())
            .when(self.prefs.before_form.is_some(), |r| {
                r.child(
                    studio::action("undo-form", self.tr("Undo"), TEXT)
                        .on_click(cx.listener(|s, _, _, cx| s.save_form(true, cx))),
                )
            })
            .child(
                button("save-form")
                    .rounded_full()
                    .h(px(35.))
                    .px(px(16.))
                    .gap(px(7.))
                    .bg(rgb(a))
                    .child(glyph("\u{e73e}").text_color(rgb(BG)))
                    .child(bold(self.tr("Apply"), 13., BG))
                    .on_click(cx.listener(|s, _, _, cx| s.save_form(false, cx))),
            );
        let hero = col()
            .flex_1()
            .min_h_0()
            .relative()
            .rounded(px(22.))
            .overflow_hidden()
            .bg(rgb(CARD))
            .p(px(22.))
            .justify_between()
            .when_some(art, |r, pic| {
                r.child(
                    img(pic.clone())
                        .absolute()
                        .inset_0()
                        .size_full()
                        .rounded(px(22.))
                        .object_fit(ObjectFit::Cover),
                )
            })
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(22.))
                    .bg(linear_gradient(
                        90.,
                        linear_color_stop(rgba(0x030619d6), 0.),
                        linear_color_stop(rgba(0x06081720), 1.),
                    )),
            )
            .child(
                col()
                    .relative()
                    .gap(px(4.))
                    .child(label(self.tr("Floating dock preview"), 13., a))
                    .child(bold(self.tr(NAMES[d.form]), 32., TEXT))
                    .child(label(
                        self.tr(if self.tools.form_loading {
                            "Loading"
                        } else if self.takeover.is_some() {
                            "Switch to floating mode to see this shape"
                        } else {
                            "Drop a PNG or JPEG to preview your own background"
                        }),
                        13.,
                        TEXT,
                    )),
            )
            .child(preview(d.form, a, b));
        let hero = if self.motion_allowed() {
            hero.with_animation(
                (
                    "form-preview",
                    d.form + 5 * d.scene.unwrap_or(6) + 35 * d.theme.unwrap_or(6),
                ),
                Animation::new(std::time::Duration::from_millis(240)),
                |r, t| r.opacity(0.66 + t * 0.34),
            )
            .into_any_element()
        } else {
            hero.into_any_element()
        };
        let mut shapes = row().gap(px(9.)).h(px(82.)).flex_shrink_0();
        for (i, key) in NAMES.iter().enumerate() {
            let on = i == d.form;
            shapes = shapes.child(
                button(("form-kind", i))
                    .flex_col()
                    .items_start()
                    .justify_between()
                    .flex_1()
                    .min_w_0()
                    .p(px(12.))
                    .h_full()
                    .rounded(px(15.))
                    .border_1()
                    .border_color(rgba(if on { (a << 8) | 157 } else { 0xffffff17 }))
                    .bg(gradient(
                        if on {
                            motion::blend(CARD, a, 0.18)
                        } else {
                            CARD
                        },
                        BG,
                    ))
                    .child(silhouette(i, if on { a } else { DIM }))
                    .child(
                        row()
                            .w_full()
                            .justify_between()
                            .child(bold(self.tr(key), 13., TEXT))
                            .when(on, |r| r.child(glyph("\u{e73e}").text_color(rgb(a)))),
                    )
                    .on_click(cx.listener(move |bar, _, _, cx| {
                        if let Some(d) = &mut bar.tools.form {
                            d.form = i;
                            cx.notify()
                        }
                    })),
            );
        }
        let mut themes = row()
            .gap(px(10.))
            .h(px(39.))
            .flex_shrink_0()
            .child(bold(self.tr("Palette"), 14., TEXT).w(px(88.)));
        for (i, (x, y, _)) in PALETTE.iter().copied().enumerate() {
            themes = themes.child(
                button(("form-palette", i))
                    .rounded_full()
                    .h(px(33.))
                    .gap(px(7.))
                    .px(px(11.))
                    .border_1()
                    .border_color(rgba(if d.theme == Some(i) {
                        (x << 8) | 180
                    } else {
                        0xffffff16
                    }))
                    .bg(rgb(CARD))
                    .child(div().size(px(17.)).rounded_full().bg(gradient(x, y)))
                    .child(label(self.tr(SCENES[i]), 12., TEXT))
                    .on_click(cx.listener(move |bar, _, _, cx| {
                        if let Some(d) = &mut bar.tools.form {
                            d.theme = Some(i);
                            cx.notify()
                        }
                    })),
            );
        }
        themes = themes.child(
            button("form-reset")
                .flex_1()
                .h(px(31.))
                .child(label(self.tr("Reset preview"), 12., DIM))
                .on_click(cx.listener(|s, _, _, cx| s.open_forms(cx))),
        );
        let mut scenes = row().h(px(94.)).flex_shrink_0().gap(px(9.));
        for (i, key) in SCENES.iter().enumerate() {
            let selected = d.scene == Some(i)
                || (d.scene.is_none()
                    && self.tools.form_art.is_none()
                    && self.prefs.wallpaper.is_none()
                    && self.prefs.scene() == i);
            scenes = scenes.child(
                button(("form-scene", i))
                    .relative()
                    .flex_1()
                    .h_full()
                    .min_w_0()
                    .rounded(px(15.))
                    .border_2()
                    .overflow_hidden()
                    .border_color(rgba(if selected { (a << 8) | 255 } else { 0xffffff11 }))
                    .when_some(self.workspace.themes.art.get(i), |r, pic| {
                        r.child(
                            img(pic.clone())
                                .absolute()
                                .inset_0()
                                .size_full()
                                .rounded(px(13.))
                                .object_fit(ObjectFit::Cover),
                        )
                    })
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .rounded(px(13.))
                            .bg(linear_gradient(
                                180.,
                                linear_color_stop(rgba(0x06091200), 0.2),
                                linear_color_stop(rgba(0x030619f9), 1.),
                            )),
                    )
                    .child(
                        row()
                            .absolute()
                            .bottom(px(9.))
                            .left(px(10.))
                            .gap(px(5.))
                            .child(bold(self.tr(key), 13., TEXT))
                            .when(selected, |r| r.child(glyph("\u{e73e}").text_color(rgb(a)))),
                    )
                    .on_click(cx.listener(move |bar, _, _, cx| {
                        if let Some(d) = &mut bar.tools.form {
                            d.scene = Some(i);
                            bar.clear_form_art();
                            cx.notify()
                        }
                    })),
            );
        }
        col()
            .size_full()
            .gap(px(11.))
            .child(title)
            .child(hero)
            .child(shapes)
            .child(themes)
            .child(scenes)
    }
}
