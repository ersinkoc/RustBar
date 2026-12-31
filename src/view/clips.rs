use super::studio::action;
use super::*;
use crate::clips::Clip;
use gpui::ObjectFit;

const MINT: u32 = 0x7be4cc;
const PLUM: u32 = 0xc6adff;
const PEACH: u32 = 0xffac91;

fn accent(c: &Clip) -> u32 {
    c.color.unwrap_or(if c.picture.is_some() {
        PLUM
    } else if c.link {
        0x8dbaff
    } else {
        PEACH
    })
}
fn mark(c: &Clip) -> Div {
    let ink = accent(c);
    let tile = row()
        .size(px(34.))
        .flex_shrink_0()
        .justify_center()
        .rounded(px(11.))
        .overflow_hidden();
    if let Some(pic) = &c.picture {
        tile.child(img(pic.clone()).size_full().object_fit(ObjectFit::Cover))
    } else if c.color.is_some() {
        tile.bg(rgb(ink)).border_1().border_color(rgba(0xffffff3c))
    } else {
        tile.bg(rgba((ink << 8) | 32))
            .child(glyph(if c.link { "\u{e71b}" } else { "\u{e8e9}" }).text_color(rgb(ink)))
    }
}
fn preview(c: &Clip) -> Div {
    let ink = accent(c);
    let body = col()
        .relative()
        .flex_1()
        .min_h_0()
        .overflow_hidden()
        .rounded(px(18.))
        .justify_center()
        .items_center()
        .bg(gradient(super::motion::blend(CARD, ink, 0.2), BG));
    if let Some(pic) = &c.picture {
        body.child(img(pic.clone()).size_full().object_fit(ObjectFit::Contain))
    } else if let Some(color) = c.color {
        body.child(div().absolute().inset_0().rounded(px(18.)).bg(rgb(color)))
            .child(crate::art::contours(0xffffff, 3))
            .child(
                col()
                    .relative()
                    .rounded(px(14.))
                    .bg(rgba(0x0b1021e8))
                    .px(px(15.))
                    .py(px(10.))
                    .gap(px(5.))
                    .child(bold(format!("#{color:06X}"), 20., TEXT).font_family("Cascadia Mono"))
                    .child(label(
                        format!(
                            "RGB   {}  {}  {}",
                            color >> 16,
                            (color >> 8) & 255,
                            color & 255
                        ),
                        12.,
                        MINT,
                    )),
            )
    } else {
        body.items_start().justify_start().p(px(13.)).child(
            col()
                .id("clip-preview-text")
                .size_full()
                .overflow_y_scroll()
                .child(
                    div()
                        .text_size(px(14.))
                        .text_color(rgb(TEXT))
                        .whitespace_normal()
                        .child(c.text.chars().take(2048).collect::<String>()),
                ),
        )
    }
}
impl Bar {
    pub(super) fn clip_panel(&self, cx: &mut Context<Self>) -> Div {
        let h = &self.tools.clips;
        let active = h.selected;
        let epoch = self.tools.clip_epoch;
        let mut list = col()
            .id("clip-list")
            .flex_1()
            .min_w_0()
            .min_h_0()
            .overflow_y_scroll()
            .gap(px(6.));
        let matches = h.matches();
        let count = matches.len();
        let selected = matches.contains(&active).then(|| &h.rows[active]);
        for i in matches {
            let item = &h.rows[i];
            let tint = accent(item);
            let on = i == active;
            list = list.child(
                button(("clip", i))
                    .w_full()
                    .h(px(56.))
                    .flex_shrink_0()
                    .justify_start()
                    .rounded(px(14.))
                    .px(px(10.))
                    .gap(px(10.))
                    .bg(rgb(if on {
                        super::motion::blend(BG, tint, 0.13)
                    } else {
                        BG
                    }))
                    .border_1()
                    .border_color(rgba((tint << 8) | if on { 112 } else { 16 }))
                    .child(mark(item))
                    .child(
                        col()
                            .flex_1()
                            .min_w_0()
                            .gap(px(2.))
                            .child(
                                label(
                                    item.text
                                        .chars()
                                        .take(96)
                                        .collect::<String>()
                                        .replace(['\r', '\n'], " "),
                                    13.,
                                    TEXT,
                                )
                                .truncate(),
                            )
                            .child(label(self.tr(item.kind()), 11., DIM)),
                    )
                    .when(item.pinned, |r| {
                        r.child(glyph("\u{e718}").text_color(rgb(MINT)))
                    })
                    .on_click(cx.listener(move |bar, _, _, cx| {
                        if bar.tools.clip_epoch == epoch && i < bar.tools.clips.rows.len() {
                            bar.tools.clips.selected = i;
                            bar.tools.clips.confirmation = None;
                            cx.notify()
                        }
                    })),
            );
        }
        let mut content = row().flex_1().min_h_0().items_stretch().gap(px(12.));
        if let Some(c) = selected {
            let pin = if c.pinned { "Unpin" } else { "Pin" };
            let tag = if c.color.is_some() { MINT } else { accent(c) };
            content = content.child(list).child(
                col()
                    .flex_1()
                    .min_w_0()
                    .gap(px(10.))
                    .child(
                        row()
                            .justify_between()
                            .child(bold(self.tr("Preview"), 13., TEXT))
                            .child(label(self.tr(c.kind()), 12., tag)),
                    )
                    .child(preview(c))
                    .child(
                        row()
                            .gap(px(5.))
                            .child(
                                button("copy-clip")
                                    .h(px(36.))
                                    .flex_1()
                                    .rounded_full()
                                    .gap(px(6.))
                                    .bg(rgb(MINT))
                                    .child(glyph("\u{e8c8}").text_color(rgb(BG)))
                                    .child(bold(self.tr("Copy"), 13., BG))
                                    .on_click(cx.listener(move |s, _, _, cx| {
                                        if s.tools.clip_epoch == epoch
                                            && let Some(c) = s.tools.clips.rows.get(active)
                                        {
                                            cx.write_to_clipboard(c.copy());
                                            s.tools.clips.confirmation = None;
                                            cx.notify()
                                        }
                                    })),
                            )
                            .child(action("pin-clip", self.tr(pin), PLUM).on_click(cx.listener(
                                move |s, _, _, cx| {
                                    if s.tools.clip_epoch != epoch {
                                        return;
                                    }
                                    s.tools.clips.confirmation = None;
                                    if !s.tools.clips.pin(active) {
                                        s.note(s.tr("Pin limit reached").into())
                                    }
                                    cx.notify()
                                },
                            )))
                            .child(
                                button("remove-clip")
                                    .size(px(33.))
                                    .rounded_full()
                                    .bg(rgba(0xff94791a))
                                    .child(glyph("\u{e74d}").text_color(rgb(PEACH)))
                                    .on_click(cx.listener(move |s, _, _, cx| {
                                        if s.tools.clip_epoch == epoch {
                                            s.tools.clips.remove(active);
                                            s.tools.clips.confirmation = None;
                                            cx.notify()
                                        }
                                    })),
                            ),
                    ),
            );
        } else {
            content = content.child(
                col()
                    .relative()
                    .size_full()
                    .justify_center()
                    .items_center()
                    .overflow_hidden()
                    .rounded(px(18.))
                    .gap(px(10.))
                    .bg(gradient(0x1e2b47, 0x14162c))
                    .child(crate::art::contours(PLUM, 1))
                    .child(glyph("\u{e77f}").text_size(px(37.)).text_color(rgb(PLUM)))
                    .child(bold(
                        self.tr(if h.reading {
                            "Loading"
                        } else if h.loaded {
                            "No matching clips"
                        } else {
                            "Your clipboard stays private"
                        }),
                        18.,
                        TEXT,
                    ))
                    .child(label(
                        self.tr("Load Windows history only when needed."),
                        12.,
                        DIM,
                    )),
            );
        }
        let footer = if h.confirmation.is_some() {
            row()
                .gap(px(7.))
                .child(
                    label(self.tr("Clear the current Windows clipboard?"), 12., PEACH)
                        .flex_1()
                        .truncate(),
                )
                .child(
                    action("confirm-clipboard", self.tr("Clear"), PEACH).on_click(cx.listener(
                        |s, _, _, cx| {
                            if let Some(seq) = s.tools.clips.confirmation.take() {
                                if crate::clips::clear_current(seq) {
                                    s.tools.clips.clear();
                                    s.tools.clip_epoch += 1
                                } else {
                                    s.note(s.tr("Clipboard changed or unavailable").into())
                                }
                                cx.notify()
                            }
                        },
                    )),
                )
                .child(
                    action("cancel-clipboard", self.tr("Cancel"), TEXT).on_click(cx.listener(
                        |s, _, _, cx| {
                            s.tools.clips.confirmation = None;
                            cx.notify()
                        },
                    )),
                )
        } else {
            row()
                .gap(px(9.))
                .child(
                    label(self.tr("Pins expire when you leave Shelf."), 12., DIM)
                        .flex_1()
                        .truncate(),
                )
                .child(
                    action("clear-clipboard", self.tr("Clear clipboard"), PEACH).on_click(
                        cx.listener(|s, _, _, cx| {
                            let seq = crate::clips::sequence();
                            if seq == 0 {
                                s.note(s.tr("Clipboard changed or unavailable").into())
                            } else {
                                s.tools.clips.confirmation = Some(seq)
                            }
                            cx.notify()
                        }),
                    ),
                )
        };
        card()
            .flex_1()
            .min_w_0()
            .gap(px(12.))
            .child(
                row()
                    .gap(px(9.))
                    .child(
                        bold(self.tr("Clipboard history"), 19., TEXT)
                            .flex_1()
                            .truncate(),
                    )
                    .child(
                        action(
                            "read",
                            self.tr(if h.reading {
                                "Loading"
                            } else if h.loaded {
                                "Refresh"
                            } else {
                                "Load history"
                            }),
                            MINT,
                        )
                        .on_click(cx.listener(|s, _, _, cx| s.load_clips(cx))),
                    )
                    .child(action("hide", self.tr("Hide"), DIM).on_click(cx.listener(
                        |s, _, _, cx| {
                            s.tools.clips.clear();
                            s.tools.clip_epoch += 1;
                            cx.notify()
                        },
                    ))),
            )
            .child(
                row()
                    .h(px(42.))
                    .px(px(13.))
                    .gap(px(9.))
                    .bg(rgb(BG))
                    .rounded(px(13.))
                    .child(glyph("\u{e721}").text_color(rgb(DIM)))
                    .child(
                        label(
                            if h.query.is_empty() {
                                self.tr("Type to search clips").to_string()
                            } else {
                                h.query.clone()
                            },
                            14.,
                            if h.query.is_empty() { DIM } else { TEXT },
                        )
                        .flex_1()
                        .truncate(),
                    )
                    .child(bold(count.to_string(), 13., MINT))
                    .when(!h.query.is_empty(), |r| {
                        r.child(
                            button("reset-clip-search")
                                .size(px(26.))
                                .child(glyph("\u{e711}"))
                                .on_click(cx.listener(|s, _, _, cx| {
                                    s.tools.clips.query.clear();
                                    s.tools.clips.select_first();
                                    cx.notify()
                                })),
                        )
                    }),
            )
            .child(content)
            .child(footer)
    }
}
