use super::*;
use crate::controls::Change;

impl Bar {
    pub(super) fn pocket_tray(&self, cx: &mut Context<Self>) -> Div {
        let (a, b, tint) = self.colors();
        let all = &self.tools.trays;
        let native = all.iter().filter(|v| v.native).count();
        let cached = all
            .iter()
            .filter(|v| v.snapshot.is_some() && !v.confirmed)
            .count();
        let live = all.len() - native - cached;
        let icons = self.filtered_tray();
        let pages = icons.len().div_ceil(12).max(1);
        let page = self.tools.tray_page.min(pages - 1);
        let mut sources = row().gap(px(7.)).h(px(32.));
        for (i, key, count, color) in [
            (1, "Direct", native, 0x78edc6),
            (2, "Explorer", live, a),
            (5, "Cached", cached, b),
        ] {
            let on = self.tools.tray_filter == i;
            sources = sources.child(
                button(("pocket-source", i))
                    .px(px(11.))
                    .gap(px(7.))
                    .h_full()
                    .rounded_full()
                    .bg(if on {
                        rgb(color).into()
                    } else {
                        Background::from(rgba(0x090d1ada))
                    })
                    .child(
                        div()
                            .rounded_full()
                            .size(px(6.))
                            .bg(rgb(if on { BG } else { color })),
                    )
                    .child(bold(self.tr(key), 12., if on { BG } else { TEXT }))
                    .child(label(count.to_string(), 12., if on { BG } else { color }))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.tools.tray_filter = if on { 0 } else { i };
                        s.tools.tray_page = 0;
                        cx.notify()
                    })),
            );
        }
        let header = self.landscape().h(px(117.)).child(
            col()
                .relative()
                .size_full()
                .p(px(14.))
                .justify_between()
                .child(
                    row()
                        .gap(px(7.))
                        .child(bold(self.tr("System tray"), 24., TEXT).flex_1())
                        .child(
                            button("quick-open")
                                .size(px(33.))
                                .rounded_full()
                                .bg(rgb(0x74eed4))
                                .child(glyph("\u{e9e9}").text_color(rgb(BG)))
                                .on_click(cx.listener(|bar, _, _, cx| bar.open_quick(cx))),
                        )
                        .child(
                            button("pocket-expand")
                                .size(px(33.))
                                .rounded_full()
                                .bg(rgba(0x080c19d9))
                                .child(glyph("\u{e8a7}"))
                                .on_click(cx.listener(|s, _, _, cx| s.navigate(9, cx))),
                        )
                        .child(
                            button("pocket-close")
                                .size(px(33.))
                                .rounded_full()
                                .bg(rgba(0x080c19d9))
                                .child(glyph("\u{e711}"))
                                .on_click(cx.listener(|s, _, _, cx| {
                                    s.toggle();
                                    cx.notify()
                                })),
                        ),
                )
                .child(sources),
        );
        let mut filters = row().h(px(34.)).gap(px(6.));
        for (i, key, code) in [
            (0, if self.auto_tray { "Live" } else { "All" }, "\u{e80a}"),
            (3, "Pinned", "\u{e718}"),
            (4, "Overflow", "\u{e70e}"),
        ] {
            let selected = self.tools.tray_filter == i;
            filters = filters.child(
                button(("pocket-scope", i))
                    .gap(px(5.))
                    .h_full()
                    .rounded_full()
                    .px(px(10.))
                    .when(selected, |d| d.bg(rgb(tint)))
                    .child(glyph(code).text_size(px(12.)).text_color(rgb(if selected {
                        a
                    } else {
                        DIM
                    })))
                    .child(bold(self.tr(key), 12., if selected { a } else { DIM }))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.tools.tray_page = 0;
                        s.tools.tray_filter = i;
                        cx.notify()
                    })),
            );
        }
        filters = filters.child(div().flex_1()).child(
            button("pocket-sync")
                .rounded_full()
                .size(px(31.))
                .bg(rgb(CARD))
                .child(glyph("\u{e72c}"))
                .on_click(cx.listener(|s, _, _, cx| {
                    s.tools.catalog.next_scan = None;
                    s.read_tray(None, cx)
                })),
        );
        let mut grid = col().h(px(250.)).gap(px(8.));
        if icons.is_empty() {
            grid = grid
                .items_center()
                .justify_center()
                .rounded(px(18.))
                .bg(rgb(CARD))
                .child(glyph("\u{e721}").text_size(px(26.)).text_color(rgb(a)))
                .child(bold(self.tr("No matching icons"), 14., TEXT))
                .child(
                    button("pocket-reset")
                        .px(px(14.))
                        .h(px(30.))
                        .rounded_full()
                        .bg(rgb(tint))
                        .child(label(self.tr("All"), 13., a))
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.tools.tray_filter = 0;
                            s.query.clear();
                            s.tools.tray_page = 0;
                            cx.notify()
                        })),
                );
        } else {
            for y in 0..3 {
                let mut line = row().gap(px(8.)).h(px(78.));
                for x in 0..4 {
                    let slot = y * 4 + x;
                    let Some(&v) = icons.get(page * 12 + slot) else {
                        line = line.child(div().flex_1());
                        continue;
                    };
                    let name = v.label();
                    let color = if v.native {
                        0x78edc6
                    } else if v.snapshot.is_some() && !v.confirmed {
                        b
                    } else {
                        a
                    };
                    let pinned = self.prefs.favorites.contains(&name);
                    let entry = self
                        .tray_action(v, slot, cx)
                        .relative()
                        .flex_1()
                        .min_w_0()
                        .flex_col()
                        .h_full()
                        .gap(px(6.))
                        .rounded(px(16.))
                        .border_1()
                        .border_color(rgba((color << 8) | if pinned { 178 } else { 31 }))
                        .bg(gradient(
                            if v.native {
                                0x18323b
                            } else if v.snapshot.is_some() && !v.confirmed {
                                0x2d2330
                            } else {
                                0x1c283f
                            },
                            0x111520,
                        ))
                        .hover(move |d| d.border_color(rgb(color)))
                        .child(
                            div()
                                .absolute()
                                .top(px(9.))
                                .right(px(10.))
                                .rounded_full()
                                .size(px(5.))
                                .bg(rgb(color)),
                        )
                        .when(pinned, |d| {
                            d.child(
                                glyph("\u{e718}")
                                    .absolute()
                                    .top(px(6.))
                                    .left(px(7.))
                                    .text_size(px(10.))
                                    .text_color(rgb(color)),
                            )
                        })
                        .child(if v.picture.is_none() && v.crop.right == 0 {
                            self.tools.tray_tiles[slot].borrow_mut().clear();
                            row()
                                .size(px(31.))
                                .rounded(px(11.))
                                .justify_center()
                                .bg(rgba((color << 8) | 23))
                                .child(glyph(v.code).text_size(px(19.)).text_color(rgb(color)))
                        } else {
                            self.tray_picture(v, slot, 28.)
                        })
                        .child(label(name, 12., TEXT).px(px(5.)).max_w_full().truncate());
                    line = line.child(entry)
                }
                grid = grid.child(line)
            }
        }
        let mut pager = row().gap(px(6.)).h(px(33.)).child(
            row()
                .flex_1()
                .min_w_0()
                .px(px(11.))
                .rounded_full()
                .h_full()
                .bg(rgb(CARD))
                .gap(px(7.))
                .child(glyph("\u{e721}").text_size(px(13.)).text_color(rgb(a)))
                .child(
                    label(
                        if self.query.is_empty() {
                            self.tr("Type to filter").to_owned()
                        } else {
                            self.query.clone()
                        },
                        12.,
                        DIM,
                    )
                    .flex_1()
                    .truncate(),
                )
                .when(!self.query.is_empty(), |r| {
                    r.child(
                        button("pocket-clear")
                            .size(px(22.))
                            .child(glyph("\u{e711}"))
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.query.clear();
                                s.tools.tray_page = 0;
                                cx.notify()
                            })),
                    )
                }),
        );
        for (i, step, icon) in [(0usize, pages - 1, "\u{e76b}"), (1, 1, "\u{e76c}")] {
            if i == 1 {
                pager = pager.child(bold(format!("{} / {}", page + 1, pages), 12., TEXT))
            }
            pager = pager.child(
                button(("pocket-step", i))
                    .size(px(29.))
                    .rounded_full()
                    .child(glyph(icon))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.tools.tray_page = (page + step) % pages;
                        cx.notify()
                    })),
            )
        }
        let status = &self.tools.controls;
        let (level, muted) = status.audio.unwrap_or((0, false));
        let mut sound = row()
            .gap(px(9.))
            .h(px(41.))
            .rounded_full()
            .bg(rgb(CARD))
            .px(px(8.));
        for (i, action, icon) in [
            (
                0usize,
                Change::Mute,
                if muted { "\u{e74f}" } else { "\u{e767}" },
            ),
            (1, Change::Adjust(-0.05), "\u{e949}"),
            (2, Change::Adjust(0.05), "\u{e948}"),
        ] {
            if i == 2 {
                sound = sound
                    .child(
                        div()
                            .flex_1()
                            .child(meter(if muted { 0 } else { level as u32 }, a)),
                    )
                    .child(label(
                        if status.audio.is_some() {
                            format!("{level}%")
                        } else {
                            "—".to_owned()
                        },
                        12.,
                        TEXT,
                    ))
            }
            sound = sound.child(
                button(("pocket-audio", i))
                    .size(px(31.))
                    .rounded_full()
                    .child(glyph(icon))
                    .on_click(cx.listener(move |s, _, _, cx| s.controls(action, cx))),
            )
        }
        let foot = row()
            .justify_between()
            .px(px(7.))
            .h(px(28.))
            .child(
                row()
                    .gap(px(6.))
                    .child(glyph("\u{e774}").text_color(rgb(a)))
                    .child(label(
                        status.network.map(|k| self.tr(k)).unwrap_or("—"),
                        12.,
                        DIM,
                    )),
            )
            .child(
                button("pocket-glance")
                    .px(px(10.))
                    .gap(px(7.))
                    .h_full()
                    .rounded_full()
                    .child(glyph("\u{e80f}"))
                    .child(bold(self.state.time.clone(), 13., TEXT))
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.tools.music = false;
                        s.navigate(11, cx)
                    })),
            )
            .child(
                row()
                    .gap(px(6.))
                    .child(glyph("\u{e945}").text_color(rgb(b)))
                    .child(label(
                        status.power.map(|k| self.tr(k)).unwrap_or("—"),
                        12.,
                        DIM,
                    )),
            );
        div().size_full().bg(gradient(0x111829, 0x080a11)).child(
            col()
                .id("pocket-scroll")
                .size_full()
                .overflow_y_scroll()
                .child(
                    col()
                        .flex_shrink_0()
                        .p(px(16.))
                        .gap(px(10.))
                        .child(header)
                        .child(filters)
                        .child(grid)
                        .child(pager)
                        .child(sound)
                        .child(foot),
                ),
        )
    }
}
