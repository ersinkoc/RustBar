use super::*;
use crate::themes::Theme;

fn palette(t: &Theme, size: f32) -> Div {
    row().gap(px(5.)).children(t.colors.iter().map(|c| {
        div()
            .size(px(size))
            .rounded_full()
            .bg(rgb(*c))
            .border_1()
            .border_color(rgba(0xffffff55))
    }))
}
fn badge(title: &'static str, ink: u32) -> Div {
    row()
        .rounded_full()
        .h(px(23.))
        .px(px(10.))
        .bg(rgba(0x080c1dbb))
        .child(bold(title, 11., ink))
}
impl Bar {
    fn scene_art(&self, t: &Theme) -> Div {
        div()
            .absolute()
            .inset_0()
            .bg(gradient(t.colors[2], BG))
            .when_some(self.workspace.themes.art.get(t.scene), |d, pic| {
                d.child(
                    img(pic.clone())
                        .absolute()
                        .inset_0()
                        .size_full()
                        .rounded(px(16.))
                        .object_fit(ObjectFit::Cover),
                )
            })
            .child(div().absolute().inset_0().bg(linear_gradient(
                90.,
                linear_color_stop(rgba(0x05091ae3), 0.),
                linear_color_stop(rgba((t.colors[2] << 8) | 18), 0.84),
            )))
    }
    pub(super) fn theme_store(&self, width: f32, cx: &mut Context<Self>) -> Div {
        let library = &self.workspace.themes;
        let mut body = col().flex_1().min_h_0().gap(px(11.));
        let Some(catalog) = &library.catalog else {
            return body.child(label(
                self.tr(library.status.unwrap_or("Loading")),
                14.,
                DIM,
            ));
        };
        let query = crate::model::normalize(&self.query);
        let visible = catalog
            .themes
            .iter()
            .enumerate()
            .filter(|(_, t)| {
                (!library.favorites_only || self.prefs.favorite_themes.contains(&t.id))
                    && crate::model::normalize(&t.title).contains(&query)
            })
            .collect::<Vec<_>>();
        let selection = visible
            .iter()
            .find(|(i, _)| *i == library.selected)
            .or_else(|| visible.first());
        let Some(&(selected, t)) = selection else {
            return body
                .items_center()
                .justify_center()
                .child(bold(self.tr("No matching themes"), 18., TEXT))
                .child(
                    button("reset-themes")
                        .px(px(17.))
                        .h(px(34.))
                        .bg(rgb(CARD))
                        .child(label(self.tr("Show all"), 14., IRIS))
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.query.clear();
                            s.workspace.themes.favorites_only = false;
                            cx.notify()
                        })),
                );
        };
        let [a, b, tint] = t.colors;
        let picked = t.clone();
        let applied = self.prefs.pack.as_ref() == Some(t);
        let preview = row()
            .relative()
            .h(px(184.))
            .flex_shrink_0()
            .rounded(px(20.))
            .overflow_hidden()
            .border_1()
            .border_color(rgba((a << 8) | 93))
            .child(self.scene_art(t))
            .when(self.motion_allowed(), |r| r.child(crate::art::sky()))
            .child(
                col()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .pl(px(22.))
                    .gap(px(7.))
                    .child(
                        row()
                            .gap(px(7.))
                            .child(glyph("\u{e73e}").text_color(rgb(a)))
                            .child(bold(self.tr("Verified publisher"), 12., a))
                            .child(badge(
                                self.tr(["Mica", "Acrylic", "Solid"][t.material]),
                                TEXT,
                            ))
                            .child(palette(t, 14.)),
                    )
                    .child(bold(t.title.clone(), 32., TEXT).truncate())
                    .child(
                        row()
                            .gap(px(8.))
                            .child(
                                button("apply-theme")
                                    .h(px(36.))
                                    .rounded_full()
                                    .px(px(16.))
                                    .gap(px(7.))
                                    .bg(rgb(a))
                                    .child(
                                        glyph(if applied { "\u{e73e}" } else { "\u{e790}" })
                                            .text_color(rgb(BG)),
                                    )
                                    .child(bold(
                                        self.tr(if applied { "Applied" } else { "Apply theme" }),
                                        13.,
                                        BG,
                                    ))
                                    .on_click(cx.listener(move |s, _, w, cx| {
                                        if !applied {
                                            s.apply_style(Some(&picked), w, cx)
                                        }
                                    })),
                            )
                            .when(self.prefs.previous_style.is_some(), |r| {
                                r.child(
                                    button("undo-theme")
                                        .h(px(35.))
                                        .px(px(12.))
                                        .rounded_full()
                                        .bg(rgba(0x080e21cc))
                                        .gap(px(6.))
                                        .child(glyph("\u{e7a7}"))
                                        .child(label(self.tr("Undo"), 12., TEXT))
                                        .on_click(
                                            cx.listener(|s, _, w, cx| s.apply_style(None, w, cx)),
                                        ),
                                )
                            }),
                    ),
            )
            .child(
                col()
                    .relative()
                    .mr(px(22.))
                    .items_end()
                    .gap(px(9.))
                    .child(bold(self.state.time.clone(), 38., TEXT).shadow_lg())
                    .child(
                        row()
                            .h(px(42.))
                            .px(px(8.))
                            .gap(px(8.))
                            .rounded_full()
                            .border_1()
                            .border_color(rgba((a << 8) | 117))
                            .bg(gradient(tint, 0x0b1021))
                            .child(
                                row()
                                    .size(px(28.))
                                    .justify_center()
                                    .rounded_full()
                                    .bg(rgb(a))
                                    .child(glyph("\u{e8d6}").text_color(rgb(BG))),
                            )
                            .child(row().h(px(22.)).items_center().gap(px(2.)).children(
                                (0..24).map(|i| {
                                    let v = 3.
                                        + 16.
                                            * ((i as f32 * 0.84).sin() * (i as f32 * 0.21).cos())
                                                .abs();
                                    div()
                                        .w(px(2.))
                                        .h(px(v))
                                        .rounded_full()
                                        .bg(rgb(super::motion::blend(a, b, i as f32 / 23.)))
                                }),
                            ))
                            .child(glyph("\u{e769}").text_color(rgb(b))),
                    ),
            );
        body = body.child(preview).child(
            row()
                .h(px(29.))
                .flex_shrink_0()
                .gap(px(10.))
                .child(bold(
                    format!("{}   /   {}", self.tr("Theme store"), visible.len()),
                    15.,
                    TEXT,
                ))
                .child(
                    button("favorite-only")
                        .h_full()
                        .gap(px(5.))
                        .px(px(10.))
                        .rounded_full()
                        .bg(rgb(if library.favorites_only { tint } else { CARD }))
                        .child(
                            glyph(if library.favorites_only {
                                "\u{e735}"
                            } else {
                                "\u{e734}"
                            })
                            .text_color(rgb(a)),
                        )
                        .child(label(self.tr("Favorites"), 12., TEXT))
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.workspace.themes.favorites_only = !s.workspace.themes.favorites_only;
                            cx.notify()
                        })),
                )
                .child(div().flex_1())
                .when_some(library.status, |r, msg| {
                    r.child(label(self.tr(msg), 12., b).truncate())
                })
                .child(
                    button("sync-themes")
                        .px(px(12.))
                        .gap(px(6.))
                        .h_full()
                        .bg(rgb(CARD))
                        .rounded_full()
                        .child(glyph("\u{e72c}").text_color(rgb(a)))
                        .child(bold(
                            self.tr(if library.syncing {
                                "Loading"
                            } else {
                                "Refresh themes"
                            }),
                            12.,
                            TEXT,
                        ))
                        .on_click(cx.listener(|s, _, _, cx| s.sync_themes(cx))),
                ),
        );
        let columns = if width >= 1100. {
            4
        } else if width >= 820. {
            3
        } else {
            2
        };
        let mut grid = col()
            .id("theme-scroll")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .gap(px(10.));
        for chunk in visible.chunks(columns) {
            let mut line = row()
                .items_stretch()
                .gap(px(10.))
                .h(px(124.))
                .flex_shrink_0();
            for &(i, theme) in chunk {
                let active = i == selected;
                let id = theme.id.clone();
                let favorite = self.prefs.favorite_themes.contains(&id);
                let ink = theme.colors[0];
                line = line.child(
                    col()
                        .relative()
                        .overflow_hidden()
                        .flex_1()
                        .min_w_0()
                        .rounded(px(16.))
                        .border_1()
                        .border_color(rgba(if active { (ink << 8) | 255 } else { 0xffffff24 }))
                        .child(self.scene_art(theme))
                        .child(
                            row()
                                .relative()
                                .px(px(10.))
                                .pt(px(8.))
                                .justify_between()
                                .child(palette(theme, 12.))
                                .child(
                                    button(("heart", i))
                                        .size(px(26.))
                                        .rounded_full()
                                        .bg(rgba(0x080b1dcc))
                                        .child(
                                            glyph(if favorite { "\u{e735}" } else { "\u{e734}" })
                                                .text_color(rgb(if favorite {
                                                    0xffd480
                                                } else {
                                                    TEXT
                                                })),
                                        )
                                        .on_click(cx.listener(move |s, _, _, cx| {
                                            if !s.prefs.favorite_themes.remove(&id) {
                                                s.prefs.favorite_themes.insert(id.clone());
                                            }
                                            s.save();
                                            cx.notify()
                                        })),
                                ),
                        )
                        .child(
                            button(("choose-theme", i))
                                .relative()
                                .flex_1()
                                .items_end()
                                .justify_start()
                                .p(px(12.))
                                .gap(px(6.))
                                .bg(linear_gradient(
                                    180.,
                                    linear_color_stop(rgba(0x06091400), 0.),
                                    linear_color_stop(rgba(0x060914e8), 1.),
                                ))
                                .hover(move |r| r.bg(rgba((ink << 8) | 35)))
                                .child(
                                    bold(theme.title.clone(), 15., if active { ink } else { TEXT })
                                        .flex_1()
                                        .truncate(),
                                )
                                .when(active, |r| r.child(glyph("\u{e73e}").text_color(rgb(ink))))
                                .on_click(cx.listener(move |s, _, _, cx| {
                                    s.workspace.themes.selected = i;
                                    s.workspace.themes.status = None;
                                    cx.notify()
                                })),
                        ),
                );
            }
            for _ in chunk.len()..columns {
                line = line.child(div().flex_1())
            }
            grid = grid.child(line)
        }
        body.child(grid)
    }
}
