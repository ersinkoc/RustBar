use super::*;
use crate::removal::Removal;
impl Bar {
    pub(super) fn removal_panel(&self, review: &Removal, cx: &mut Context<Self>) -> Div {
        let warm = 0xffac99;
        let mut details = col()
            .id("impact-scroll")
            .flex_1()
            .min_h_0()
            .gap(px(6.))
            .overflow_y_scroll();
        let tile = |icon: &'static str, color: u32, title: &'static str, value: String| {
            row()
                .rounded(px(16.))
                .flex_shrink_0()
                .gap(px(14.))
                .px(px(15.))
                .py(px(8.))
                .bg(gradient(0x201e32, 0x151925))
                .border_1()
                .border_color(rgba((color << 8) | 0x2a))
                .child(
                    row()
                        .justify_center()
                        .rounded(px(12.))
                        .size(px(38.))
                        .bg(rgba((color << 8) | 0x18))
                        .child(glyph(icon).text_color(rgb(color))),
                )
                .child(bold(self.tr(title), 14., TEXT).flex_1())
                .child(label(value, 13., color))
        };
        details = details.child(tile(
            "\u{e8a9}",
            0x92d8ff,
            "Affected boards",
            review.boards.len().to_string(),
        ));
        for name in &review.boards {
            details = details.child(
                label(name.clone(), 13., TEXT)
                    .pl(px(64.))
                    .truncate()
                    .flex_shrink_0(),
            )
        }
        let yes = |v| self.tr(if v { "Remove" } else { "None" }).to_owned();
        details = details
            .child(tile(
                "\u{e718}",
                0xd0afff,
                "Spotlight pin",
                yes(review.pinned),
            ))
            .child(tile(
                "\u{e72e}",
                0xffc595,
                "WebAssembly approval",
                yes(review.approved),
            ))
            .child(tile(
                "\u{e81c}",
                0x86e5cd,
                "Backups",
                review.backups.len().to_string(),
            ));
        for h in &review.backups {
            let time = self
                .prefs
                .archive_dates
                .get(&format!("{}/{h}", review.name))
                .cloned()
                .unwrap_or_default();
            details = details.child(
                label(
                    format!("{}    {}", h.chars().take(12).collect::<String>(), time),
                    12.,
                    DIM,
                )
                .pl(px(64.))
                .flex_shrink_0(),
            )
        }
        col()
            .size_full()
            .gap(px(10.))
            .child(
                col()
                    .relative()
                    .flex_shrink_0()
                    .overflow_hidden()
                    .rounded(px(22.))
                    .h(px(115.))
                    .bg(gradient(0x302044, 0x772f48))
                    .child(crate::art::filaments(warm, 0xffcb89))
                    .child(
                        col()
                            .relative()
                            .size_full()
                            .justify_center()
                            .px(px(24.))
                            .gap(px(6.))
                            .child(bold(self.tr("Review removal"), 13., warm))
                            .child(bold(review.name.clone(), 26., TEXT).truncate())
                            .child(label(
                                self.tr("Only this widget and its links will be removed."),
                                13.,
                                TEXT,
                            )),
                    ),
            )
            .child(details)
            .child(
                row()
                    .flex_shrink_0()
                    .gap(px(10.))
                    .h(px(48.))
                    .when(!review.backups.is_empty(), |r| {
                        r.child(
                            button("keep-snapshots")
                                .h_full()
                                .gap(px(10.))
                                .px(px(12.))
                                .rounded(px(14.))
                                .bg(rgba(0xffffff0b))
                                .child(
                                    glyph(if review.keep { "\u{e73d}" } else { "\u{e739}" })
                                        .text_color(rgb(if review.keep { 0x86e5cd } else { warm })),
                                )
                                .child(bold(
                                    self.tr(if review.keep {
                                        "Keep backups"
                                    } else {
                                        "Delete backups"
                                    }),
                                    13.,
                                    TEXT,
                                ))
                                .on_click(cx.listener(|s, _, _, cx| {
                                    if let Some(plan) = &mut s.workspace.store.removal {
                                        plan.keep = !plan.keep
                                    }
                                    cx.notify()
                                })),
                        )
                    })
                    .child(div().flex_1())
                    .child(
                        button("cancel-removal")
                            .h_full()
                            .px(px(20.))
                            .rounded_full()
                            .bg(rgb(CARD))
                            .child(bold(self.tr("Cancel"), 14., TEXT))
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.workspace.store.removal = None;
                                cx.notify()
                            })),
                    )
                    .child(
                        button("confirm-removal")
                            .h_full()
                            .px(px(22.))
                            .gap(px(9.))
                            .rounded_full()
                            .bg(rgb(warm))
                            .child(glyph("\u{e74d}").text_color(rgb(BG)))
                            .child(bold(self.tr("Uninstall"), 14., BG))
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.remove_reviewed();
                                cx.notify()
                            })),
                    ),
            )
    }
}
