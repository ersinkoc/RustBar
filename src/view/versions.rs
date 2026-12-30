use super::*;
fn short(hash: &str) -> String {
    hash.chars().take(12).collect()
}
impl Bar {
    pub(super) fn versions(&self, cx: &mut Context<Self>) -> Div {
        let (a, b, _) = self.colors();
        let store = &self.workspace.store;
        let mut body = col()
            .flex_1()
            .min_h_0()
            .gap(px(10.))
            .child(
                self.landscape()
                    .h(px(103.))
                    .flex_shrink_0()
                    .child(crate::art::filaments(a, b))
                    .child(
                        col()
                            .relative()
                            .size_full()
                            .justify_center()
                            .px(px(20.))
                            .gap(px(6.))
                            .child(bold(self.tr("Version history"), 24., TEXT))
                            .child(label(
                                self.tr("Restoring a build pauses its automatic updates"),
                                13.,
                                TEXT,
                            )),
                    ),
            )
            .when_some(self.workspace.gallery_status, |r, msg| {
                r.child(label(self.tr(msg), 12., b))
            });
        let query = crate::model::normalize(&self.query);
        let mut list = col()
            .id("versions-scroll")
            .overflow_y_scroll()
            .flex_1()
            .min_h_0()
            .gap(px(10.));
        let mut count = 0;
        for (i, (name, digest)) in self.prefs.store_receipts.iter().enumerate() {
            if !crate::model::normalize(name).contains(&query) {
                continue;
            }
            count += 1;
            let (a, b, tint) = if name.ends_with(".wasm") {
                (0xd1aeff, 0xd4c0ff, 0x38264f)
            } else {
                (0x78edcd, 0x89e2cd, 0x143a3c)
            };
            let file = name.clone();
            let held = self.prefs.held_widgets.contains(name);
            let approval = name
                .strip_suffix(".wasm")
                .filter(|id| {
                    self.prefs.wasm_grants.get(&crate::extensions::key(id)) != Some(digest)
                })
                .map(str::to_owned);
            let mut item = card()
                .relative()
                .overflow_hidden()
                .flex_shrink_0()
                .gap(px(8.))
                .bg(gradient(tint, 0x101523))
                .child(crate::art::contours(a, i))
                .child(
                    row()
                        .gap(px(12.))
                        .child(
                            row()
                                .rounded(px(11.))
                                .size(px(34.))
                                .justify_center()
                                .bg(rgba((a << 8) | 34))
                                .child(
                                    glyph(if name.ends_with(".wasm") {
                                        "\u{e943}"
                                    } else {
                                        "\u{e9d9}"
                                    })
                                    .text_color(rgb(a)),
                                ),
                        )
                        .child(bold(name.clone(), 15., TEXT).truncate().flex_1())
                        .child(label(
                            format!("{}  ·  {}", self.tr("Current build"), short(digest)),
                            12.,
                            b,
                        ))
                        .when_some(approval, |r, id| {
                            r.child(
                                button(("review-installed", i))
                                    .px(px(12.))
                                    .h(px(30.))
                                    .rounded_full()
                                    .gap(px(7.))
                                    .bg(rgb(a))
                                    .child(glyph("\u{e72e}").text_color(rgb(BG)))
                                    .child(bold(self.tr("Review permissions"), 12., BG))
                                    .on_click(cx.listener(move |bar, _, _, cx| {
                                        bar.review_installed_wasm(&id);
                                        cx.notify()
                                    })),
                            )
                        })
                        .child(
                            button(("hold", i))
                                .px(px(12.))
                                .h(px(30.))
                                .rounded_full()
                                .gap(px(6.))
                                .bg(rgba(if held { 0xffb87431 } else { 0xffffff16 }))
                                .child(
                                    glyph(if held { "\u{e768}" } else { "\u{e769}" })
                                        .text_color(rgb(if held { 0xffca91 } else { b })),
                                )
                                .child(label(
                                    self.tr(if held {
                                        "Resume updates"
                                    } else {
                                        "Pause updates"
                                    }),
                                    12.,
                                    TEXT,
                                ))
                                .on_click(cx.listener(move |s, _, _, cx| {
                                    if s.workspace.store.busy {
                                        return;
                                    }
                                    if !s.prefs.held_widgets.remove(&file) {
                                        s.prefs.held_widgets.insert(file.clone());
                                    }
                                    s.save();
                                    s.workspace.gallery_status = None;
                                    cx.notify()
                                })),
                        ),
                );
            let history = self
                .prefs
                .versions
                .get(name)
                .map(Vec::as_slice)
                .unwrap_or_default();
            if history.is_empty() {
                item = item.child(label(
                    self.tr("A backup will appear after the first update"),
                    12.,
                    DIM,
                ))
            }
            for (j, hash) in history.iter().enumerate() {
                let file = name.clone();
                let build = hash.clone();
                let pending = store
                    .confirm_restore
                    .as_ref()
                    .is_some_and(|(f, h)| f == name && h == hash);
                item =
                    item.child(
                        row()
                            .gap(px(12.))
                            .h(px(50.))
                            .rounded(px(12.))
                            .border_1()
                            .border_color(rgba(if pending { 0xffb482ad } else { 0xffffff0f }))
                            .bg(rgba(if pending { 0x71382870 } else { 0x070b1a86 }))
                            .px(px(13.))
                            .child(
                                row()
                                    .size(px(25.))
                                    .rounded_full()
                                    .justify_center()
                                    .bg(rgba((a << 8) | 30))
                                    .child(bold(format!("{:02}", j + 1), 11., a)),
                            )
                            .child(label(
                                self.prefs
                                    .archive_dates
                                    .get(&format!("{name}/{hash}"))
                                    .cloned()
                                    .unwrap_or_default(),
                                13.,
                                TEXT,
                            ))
                            .child(row().gap(px(2.)).h(px(22.)).children(
                                hash.bytes().take(24).map(|c| {
                                    let v = (c as char).to_digit(16).unwrap_or_default() as f32;
                                    div()
                                        .rounded_full()
                                        .w(px(2.))
                                        .h(px(3. + v * 1.1))
                                        .bg(rgba((a << 8) | 157))
                                }),
                            ))
                            .child(
                                label(format!("SHA-256  {}", short(hash)), 12., DIM)
                                    .font_family("Cascadia Mono")
                                    .flex_1()
                                    .truncate(),
                            )
                            .when(pending, |r| {
                                r.child(
                                    button(("stop-restore", i))
                                        .h_full()
                                        .px(px(9.))
                                        .child(label(self.tr("Cancel"), 12., TEXT))
                                        .on_click(cx.listener(|s, _, _, cx| {
                                            s.workspace.store.confirm_restore = None;
                                            cx.notify()
                                        })),
                                )
                            })
                            .child(
                                button(("restore", i * 6 + j))
                                    .rounded_full()
                                    .h(px(30.))
                                    .px(px(15.))
                                    .bg(rgb(if pending { 0xffbf94 } else { a }))
                                    .child(bold(
                                        self.tr(if store.busy {
                                            "Loading"
                                        } else if pending {
                                            "Confirm"
                                        } else {
                                            "Roll back"
                                        }),
                                        12.,
                                        BG,
                                    ))
                                    .on_click(cx.listener(move |s, _, _, cx| {
                                        s.restore_widget(&file, &build, cx)
                                    })),
                            ),
                    );
            }
            list = list.child(item)
        }
        if count == 0 {
            list = list.child(
                card()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .gap(px(12.))
                    .child(glyph("\u{e81c}").text_size(px(32.)).text_color(rgb(a)))
                    .child(bold(self.tr("No managed builds"), 18., TEXT))
                    .child(label(
                        self.tr("Install from the verified store to enable version history"),
                        13.,
                        DIM,
                    )),
            )
        }
        body = body.child(list);
        body
    }
}
