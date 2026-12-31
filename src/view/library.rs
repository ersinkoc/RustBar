use super::studio::action;
use super::*;
const MINT: u32 = 0x71e5c1;
const PEACH: u32 = 0xffac86;

impl Bar {
    fn entry(
        &self,
        field: usize,
        value: &str,
        hint: &'static str,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let b = &self.tools.library;
        let active = b.field == field;
        let display = if value.is_empty() {
            self.tr(hint).to_string()
        } else if active && !b.replace {
            let mut v = value.to_string();
            v.insert(b.cursor, '│');
            v
        } else {
            value.to_string()
        };
        let body = div()
            .text_color(rgb(if value.is_empty() {
                DIM
            } else if active && b.replace {
                MINT
            } else {
                TEXT
            }))
            .font_family("Cascadia Mono")
            .text_size(px(13.))
            .child(display);
        let body = if field == 3 {
            body.whitespace_normal()
        } else {
            body.truncate()
        };
        col()
            .id(("entry", field))
            .min_w_0()
            .gap(px(4.))
            .px(px(11.))
            .py(px(9.))
            .cursor_text()
            .bg(rgb(BG))
            .rounded(px(11.))
            .border_1()
            .border_color(rgba(if active { 0x71e5c1ad } else { 0xffffff18 }))
            .when(field == 3, |d| d.flex_1().min_h_0().overflow_y_scroll())
            .when(field != 3, |d| {
                d.h(px(40.)).flex_shrink_0().overflow_hidden()
            })
            .child(body)
            .on_click(cx.listener(move |bar, _, _, cx| {
                bar.tools.library.focus(field);
                cx.notify()
            }))
    }
    pub(super) fn library_panel(&self, cx: &mut Context<Self>) -> Div {
        let b = &self.tools.library;
        let hits = b.hits();
        let back = button("library-back")
            .rounded_full()
            .size(px(34.))
            .bg(rgb(CARD))
            .child(glyph("\u{e72b}"))
            .on_click(cx.listener(|bar, _, _, cx| {
                bar.tools.library = Default::default();
                cx.notify()
            }));
        let header = row()
            .gap(px(12.))
            .child(back)
            .child(bold(self.tr("Code & color"), 22., TEXT))
            .child(div().flex_1())
            .child(label(
                self.tr(b.error.unwrap_or("Saved locally · Never executed")),
                12.,
                if b.error.is_some() { PEACH } else { DIM },
            ))
            .when(b.draft.is_none(), |r| {
                r.child(
                    action("snippet-new", self.tr("New snippet"), MINT).on_click(cx.listener(
                        |s, _, _, cx| {
                            s.tools.library.edit(true);
                            cx.notify()
                        },
                    )),
                )
            });
        let mut items = col()
            .id("code-list")
            .flex_1()
            .min_h_0()
            .gap(px(6.))
            .overflow_y_scroll();
        for i in hits.iter().copied() {
            let s = &b.rows[i];
            let on = Some(i) == b.selected;
            items = items.child(
                button(("snippet", i))
                    .w_full()
                    .h(px(56.))
                    .flex_shrink_0()
                    .justify_start()
                    .gap(px(9.))
                    .px(px(10.))
                    .rounded(px(12.))
                    .bg(rgb(if on { 0x1d383d } else { BG }))
                    .border_1()
                    .border_color(rgba(if on { 0x71e5c167 } else { 0xffffff0b }))
                    .child(glyph("\u{e943}").text_color(rgb(if on { MINT } else { IRIS })))
                    .child(
                        col()
                            .flex_1()
                            .min_w_0()
                            .child(bold(s.title.clone(), 13., TEXT).truncate())
                            .child(label(s.language.clone(), 11., DIM).truncate()),
                    )
                    .when(b.draft.is_none(), |r| {
                        r.on_click(cx.listener(move |bar, _, _, cx| {
                            bar.tools.library.selected = Some(i);
                            bar.tools.library.focus(0);
                            cx.notify()
                        }))
                    }),
            );
        }
        let mut left = card().min_w_0().flex_1().gap(px(11.));
        if let Some(d) = &b.draft {
            left = left
                .child(bold(self.tr("Edit snippet"), 17., TEXT))
                .child(self.entry(1, &d.title, "Title", cx))
                .child(self.entry(2, &d.language, "Language or tags", cx))
                .child(self.entry(3, &d.body, "Type or paste code", cx))
                .child(
                    row()
                        .gap(px(6.))
                        .child(
                            label(self.tr("Tab to move · Ctrl+S to save"), 12., DIM)
                                .flex_1()
                                .truncate(),
                        )
                        .child(action("snippet-cancel", self.tr("Cancel"), TEXT).on_click(
                            cx.listener(|bar, _, _, cx| {
                                let b = &mut bar.tools.library;
                                b.draft = None;
                                b.error = None;
                                b.selected = b.hits().first().copied();
                                b.focus(0);
                                cx.notify()
                            }),
                        ))
                        .child(action("snippet-save", self.tr("Save"), MINT).on_click(
                            cx.listener(|bar, _, _, cx| {
                                bar.tools.library.save();
                                cx.notify()
                            }),
                        )),
                );
        } else {
            let mut detail = col().flex_1().min_w_0().gap(px(11.));
            if let Some(s) = b.selected.and_then(|i| b.rows.get(i)) {
                let body = s.body.clone();
                let mut code = col()
                    .id("snippet-code")
                    .flex_1()
                    .min_h_0()
                    .overflow_scroll()
                    .p(px(12.))
                    .gap(px(4.))
                    .rounded(px(13.))
                    .bg(rgb(0x0b1020));
                for (n, line) in s.body.lines().take(200).enumerate() {
                    code = code.child(
                        row()
                            .items_start()
                            .flex_shrink_0()
                            .gap(px(11.))
                            .child(label(format!("{:02}", n + 1), 11., DIM).w(px(23.)))
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .text_size(px(13.))
                                    .text_color(rgb(if line.trim_start().starts_with("//") {
                                        DIM
                                    } else if n == 0 {
                                        MINT
                                    } else {
                                        TEXT
                                    }))
                                    .font_family("Cascadia Mono")
                                    .whitespace_nowrap()
                                    .child(line.to_string()),
                            ),
                    );
                }
                if s.body.lines().count() > 200 {
                    code = code.child(label(self.tr("Preview limited to 200 lines"), 12., PEACH))
                }
                let foot =
                    if b.deleting {
                        row()
                            .gap(px(5.))
                            .child(label(self.tr("Delete snippet?"), 12., PEACH).flex_1())
                            .child(
                                action("keep", self.tr("Cancel"), TEXT).on_click(cx.listener(
                                    |s, _, _, cx| {
                                        s.tools.library.deleting = false;
                                        cx.notify()
                                    },
                                )),
                            )
                            .child(action("delete", self.tr("Delete"), PEACH).on_click(
                                cx.listener(|s, _, _, cx| {
                                    s.tools.library.save();
                                    cx.notify()
                                }),
                            ))
                    } else {
                        row()
                            .gap(px(7.))
                            .child(action("copy", self.tr("Copy"), MINT).on_click(
                                move |_, _, cx| {
                                    cx.write_to_clipboard(ClipboardItem::new_string(body.clone()))
                                },
                            ))
                            .child(action("edit", self.tr("Edit"), IRIS).on_click(cx.listener(
                                |s, _, _, cx| {
                                    s.tools.library.edit(false);
                                    cx.notify()
                                },
                            )))
                            .child(div().flex_1())
                            .child(
                                button("trash")
                                    .size(px(33.))
                                    .child(glyph("\u{e74d}").text_color(rgb(PEACH)))
                                    .on_click(cx.listener(|s, _, _, cx| {
                                        s.tools.library.deleting = true;
                                        cx.notify()
                                    })),
                            )
                    };
                detail = detail
                    .child(bold(s.title.clone(), 17., TEXT).truncate())
                    .child(
                        label(format!("{}  ·  {} B", s.language, s.body.len()), 12., IRIS)
                            .truncate(),
                    )
                    .child(code)
                    .child(foot)
            } else {
                detail = detail
                    .items_center()
                    .justify_center()
                    .gap(px(12.))
                    .child(glyph("\u{e943}").text_color(rgb(IRIS)).text_size(px(38.)))
                    .child(bold(
                        self.tr(if b.rows.is_empty() {
                            "Create your first snippet"
                        } else {
                            "No matches"
                        }),
                        15.,
                        TEXT,
                    ))
            }
            left = left
                .child(
                    row()
                        .gap(px(8.))
                        .child(bold(self.tr("Snippets"), 18., TEXT))
                        .child(label(format!("{} / 256", hits.len()), 12., MINT)),
                )
                .child(self.entry(0, &b.query, "Search title, tags or code", cx))
                .child(
                    row()
                        .items_stretch()
                        .gap(px(12.))
                        .flex_1()
                        .min_h_0()
                        .child(col().w(relative(0.39)).child(items))
                        .child(detail),
                )
        }
        let mut right = card()
            .w(relative(0.36))
            .gap(px(10.))
            .child(bold(self.tr("Color converter"), 18., TEXT))
            .child(self.entry(4, &b.color, "HEX, RGB or HSL", cx));
        if let Some(color) = crate::color::Color::parse(&b.color) {
            let values = color.values();
            let tile = col()
                .relative()
                .flex_1()
                .min_h_0()
                .overflow_hidden()
                .justify_center()
                .items_center()
                .rounded(px(18.))
                .bg(rgb(BG))
                .child(
                    row().absolute().inset_0().child(
                        div()
                            .w(relative(0.5))
                            .h_full()
                            .rounded_l(px(18.))
                            .bg(rgb(0xebeefa)),
                    ),
                )
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded(px(18.))
                        .bg(rgba(color.rgba())),
                )
                .child(crate::art::contours(0xffffff, 3))
                .child(
                    bold(values[0].clone(), 22., TEXT)
                        .relative()
                        .font_family("Cascadia Mono")
                        .px(px(14.))
                        .py(px(8.))
                        .rounded(px(13.))
                        .bg(rgba(0x080c20dc)),
                );
            right = right.child(tile);
            for (i, s) in values.into_iter().enumerate() {
                right = right.child(
                    button(("value", i))
                        .w_full()
                        .h(px(50.))
                        .flex_shrink_0()
                        .px(px(11.))
                        .gap(px(6.))
                        .bg(rgb(BG))
                        .rounded(px(12.))
                        .child(
                            col()
                                .flex_1()
                                .min_w_0()
                                .child(label(["HEX", "RGB", "HSL"][i], 10., MINT))
                                .child(
                                    label(s.clone(), 12., TEXT)
                                        .font_family("Cascadia Mono")
                                        .truncate(),
                                ),
                        )
                        .child(glyph("\u{e8c8}").text_color(rgb(DIM)))
                        .on_click(move |_, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(s.clone()))
                        }),
                )
            }
        } else {
            right = right.child(
                col()
                    .flex_1()
                    .justify_center()
                    .items_center()
                    .gap(px(10.))
                    .child(bold(self.tr("Invalid color"), 16., PEACH))
                    .child(label("rgb(113, 229, 193)", 13., TEXT))
                    .child(label("hsl(160, 69%, 67%)", 13., DIM)),
            )
        }
        let mut swatches = row().justify_between();
        for (i, c) in [
            0x71e5c1, 0x82bdff, 0xbfafff, 0xff85ae, 0xffab7f, 0xffda73, 0xebefff,
        ]
        .into_iter()
        .enumerate()
        {
            swatches = swatches.child(
                button(("color-pick", i))
                    .size(px(26.))
                    .rounded_full()
                    .bg(rgb(c))
                    .on_click(cx.listener(move |bar, _, _, cx| {
                        bar.tools.library.color = format!("#{c:06X}");
                        bar.tools.library.focus(4);
                        cx.notify()
                    })),
            )
        }
        col().size_full().gap(px(13.)).child(header).child(
            row()
                .items_stretch()
                .gap(px(12.))
                .flex_1()
                .min_h_0()
                .child(left)
                .child(right.child(swatches)),
        )
    }
}
