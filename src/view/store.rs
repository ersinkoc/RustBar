use super::*;
use crate::{extensions, plugins, store};

impl Bar {
    pub(super) fn permissions(&self, r: &store::Review, cx: &mut Context<Self>) -> Div {
        let ink = if r.wasm { 0xcfafff } else { 0x79e5c4 };
        let hash = extensions::digest(&r.data);
        let source = if r.source == "Local file" {
            self.tr("Local file").to_string()
        } else {
            r.source.clone()
        };
        let mut body = card()
            .relative()
            .overflow_hidden()
            .bg(gradient(0x282044, 0x101827))
            .p(px(24.))
            .gap(px(14.))
            .flex_1()
            .child(crate::art::contours(ink, 3))
            .child(crate::art::fingerprint(&hash, ink, self.prefs.motion))
            .child(
                row()
                    .gap(px(12.))
                    .child(glyph("\u{e72e}").text_size(px(23.)).text_color(rgb(ink)))
                    .child(bold(self.tr("Review permissions"), 21., TEXT))
                    .when(r.source == crate::publisher::OFFICIAL, |d| {
                        d.child(bold(self.tr("Verified publisher"), 13., 0x87edc4))
                    })
                    .when(r.source != crate::publisher::OFFICIAL, |d| {
                        d.child(bold(self.tr("Publisher not verified"), 13., 0xffb184))
                    }),
            )
            .child(bold(r.title.clone(), 26., ink).truncate())
            .child(
                label(
                    format!(
                        "{source}   /   {}.{}   /   {} B",
                        r.id,
                        if r.wasm { "wasm" } else { "json" },
                        r.data.len()
                    ),
                    14.,
                    TEXT,
                )
                .truncate(),
            );
        for text in if r.wasm {
            [
                "Runs on each refresh · clock, CPU and memory",
                "No host imports · 2 MiB memory · 200,000 fuel",
            ]
        } else {
            ["Data widget · built-in actions only", "No third-party code"]
        } {
            body = body.child(
                row()
                    .gap(px(10.))
                    .child(glyph("\u{e73e}").text_color(rgb(ink)))
                    .child(label(self.tr(text), 14., TEXT)),
            )
        }
        body.child(label(format!("SHA-256   {hash}"), 12., DIM).truncate())
            .child(
                row()
                    .gap(px(12.))
                    .child(
                        button("grant")
                            .h(px(37.))
                            .px(px(18.))
                            .bg(rgb(ink))
                            .child(bold(
                                self.tr(if r.wasm { "Allow and run" } else { "Install" }),
                                14.,
                                BG,
                            ))
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.workspace.gallery_status =
                                    Some(s.approve_widget().err().unwrap_or("Installed"));
                                cx.notify()
                            })),
                    )
                    .child(
                        button("reject")
                            .h(px(37.))
                            .px(px(16.))
                            .bg(rgb(CARD))
                            .child(label(self.tr("Cancel"), 14., TEXT))
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.workspace.store.review = None;
                                cx.notify()
                            })),
                    ),
            )
    }
    pub(super) fn online(&self, width: f32, cx: &mut Context<Self>) -> Div {
        let store = &self.workspace.store;
        let official = store::repo() == crate::publisher::OFFICIAL;
        let auto = self.prefs.automatic_updates;
        let columns = if width >= 960. {
            3
        } else if width >= 720. {
            2
        } else {
            1
        };
        let mut area = col().flex_1().min_h_0().gap(px(10.)).child(
            row()
                .gap(px(10.))
                .h(px(36.))
                .child(glyph("\u{e774}").text_color(rgb(0x79e5c4)))
                .child(bold(format!("GitHub   /   {}", store::repo()), 14., TEXT).truncate())
                .child(div().flex_1())
                .when_some(store.index.as_ref(), |d, index| {
                    d.child(
                        row()
                            .gap(px(5.))
                            .child(glyph("\u{e73e}").text_color(rgb(0x82eed3)))
                            .child(bold(
                                format!("{}  ·  {}", self.tr("Verified publisher"), index.revision),
                                12.,
                                0x82eed3,
                            )),
                    )
                })
                .when(!official, |d| {
                    d.child(label(self.tr("Unsigned catalog"), 12., 0xffb184))
                })
                .when(official, |d| {
                    d.child(
                        button("automatic-updates")
                            .h(px(34.))
                            .gap(px(8.))
                            .px(px(11.))
                            .bg(rgb(if auto { 0x183932 } else { CARD }))
                            .child(
                                glyph(if auto { "\u{e73d}" } else { "\u{e739}" })
                                    .text_color(rgb(if auto { 0x82eed3 } else { DIM })),
                            )
                            .child(bold(self.tr("Auto-update"), 12., TEXT))
                            .on_click(cx.listener(|s, _, _, cx| {
                                if !s.workspace.store.busy {
                                    s.prefs.automatic_updates = !s.prefs.automatic_updates;
                                    s.workspace.store.summary = None;
                                    s.save();
                                    if s.prefs.automatic_updates {
                                        s.browse_store(None, cx)
                                    }
                                    cx.notify()
                                }
                            })),
                    )
                })
                .child(
                    button("sync")
                        .h(px(34.))
                        .px(px(14.))
                        .gap(px(7.))
                        .bg(rgb(0x94e3d2))
                        .child(glyph("\u{e72c}").text_color(rgb(BG)))
                        .child(bold(
                            self.tr(if store.busy {
                                "Loading"
                            } else if store.connected {
                                "Refresh"
                            } else {
                                "Connect"
                            }),
                            13.,
                            BG,
                        ))
                        .on_click(cx.listener(|s, _, _, cx| s.browse_store(None, cx))),
                ),
        );
        if let Some((updated, blocked)) = store.summary {
            area = area.child(label(
                format!(
                    "{}  {}    /    {}  {}    ·    {}",
                    updated,
                    self.tr("updated"),
                    blocked,
                    self.tr("skipped"),
                    self.tr("Checks every six hours")
                ),
                12.,
                DIM,
            ))
        }
        let q = crate::model::normalize(&self.query);
        let items: Vec<_> = store
            .items
            .iter()
            .filter(|n| {
                crate::model::normalize(&format!("{} {}", n, self.store_title(n))).contains(&q)
            })
            .collect();
        if items.is_empty() {
            return area.child(
                card()
                    .relative()
                    .overflow_hidden()
                    .items_center()
                    .justify_center()
                    .gap(px(13.))
                    .flex_1()
                    .bg(gradient(0x1e284a, 0x15162b))
                    .child(crate::art::contours(0x7adad7, 2))
                    .child(
                        glyph("\u{e753}")
                            .text_size(px(40.))
                            .text_color(rgb(0x94e3d2)),
                    )
                    .child(bold(
                        self.tr(if store.busy {
                            "Loading"
                        } else if store.connected {
                            "No matching plugins"
                        } else {
                            "Connect to browse the public catalog"
                        }),
                        18.,
                        TEXT,
                    ))
                    .child(label(
                        self.tr("Review each download before installing"),
                        13.,
                        DIM,
                    )),
            );
        }
        let mut grid = col()
            .id("store-list")
            .overflow_y_scroll()
            .min_h_0()
            .flex_1()
            .gap(px(10.));
        for (i, pair) in items.chunks(columns).enumerate() {
            let mut line = row().gap(px(12.)).h(px(102.)).flex_shrink_0();
            for (j, &name) in pair.iter().enumerate() {
                let idx = i * columns + j;
                let (id, ext) = name.rsplit_once('.').unwrap();
                let wasm = ext == "wasm";
                let k = if wasm {
                    extensions::key(id)
                } else {
                    format!("plugin/{id}")
                };
                let installed = self.workspace.catalog.contains_key(&k);
                let file = name.clone();
                let style = if wasm {
                    match id {
                        "headroom" => 0,
                        "load-meter" => 1,
                        "peak-load" => 2,
                        _ => idx % 6,
                    }
                } else {
                    plugins::PACKS
                        .iter()
                        .position(|(key, _)| *key == id)
                        .map_or(idx % 6, |n| [1, 2, 0, 4, 3, 5][n])
                };
                let (ink, bg, icon) = [
                    (0xb7a3ff, 0x352651, "\u{e756}"),
                    (0x78edcd, 0x123c41, "\u{e9d9}"),
                    (0x87c9ff, 0x173455, "\u{e896}"),
                    (0xffc595, 0x492f2e, "\u{e950}"),
                    (0xb6ed86, 0x203e35, "\u{e945}"),
                    (0xff9aba, 0x45223b, "\u{e737}"),
                ][style];
                line = line.child(
                    card()
                        .relative()
                        .overflow_hidden()
                        .h_full()
                        .min_w_0()
                        .flex_1()
                        .justify_center()
                        .p(px(12.))
                        .bg(gradient(bg, 0x14182b))
                        .border_color(rgba((ink << 8) | 58))
                        .child(crate::art::contours(ink, idx))
                        .when(wasm, |r| {
                            r.child(crate::art::sculpture(ink, style, self.prefs.motion))
                        })
                        .child(
                            row()
                                .gap(px(9.))
                                .when(!wasm, |r| {
                                    r.child(
                                        row()
                                            .size(px(40.))
                                            .justify_center()
                                            .flex_shrink_0()
                                            .rounded(px(16.))
                                            .bg(rgba((ink << 8) | 34))
                                            .child(
                                                glyph(icon).text_size(px(23.)).text_color(rgb(ink)),
                                            ),
                                    )
                                })
                                .child(
                                    col()
                                        .flex_1()
                                        .min_w_0()
                                        .gap(px(6.))
                                        .when(wasm, |r| r.child(bold("WASM", 10., ink)))
                                        .child(bold(self.store_title(name), 15., TEXT).truncate())
                                        .child(label(name.clone(), 11., ink).truncate()),
                                )
                                .child(
                                    button(("inspect", idx))
                                        .when(wasm, |d| d.mr(px(83.)))
                                        .h(px(32.))
                                        .gap(px(6.))
                                        .px(px(10.))
                                        .rounded_full()
                                        .bg(if installed {
                                            rgba(0xffffff11)
                                        } else {
                                            rgba((ink << 8) | 255)
                                        })
                                        .child(bold(
                                            self.tr(if installed { "Installed" } else { "Review" }),
                                            12.,
                                            if installed { ink } else { BG },
                                        ))
                                        .on_click(cx.listener(move |s, _, _, cx| {
                                            if installed {
                                                s.workspace.gallery_filter = 1;
                                                s.query.clear();
                                                cx.notify()
                                            } else {
                                                s.browse_store(Some(file.clone()), cx)
                                            }
                                        })),
                                ),
                        ),
                );
            }
            for _ in pair.len()..columns {
                line = line.child(div().flex_1())
            }
            grid = grid.child(line)
        }
        area = area.child(grid);
        area
    }
    fn store_title(&self, name: &str) -> String {
        if self.workspace.store.index.is_some() {
            match name {
                "load-meter.wasm" => return self.tr("Load meter").into(),
                "headroom.wasm" => return self.tr("Free memory").into(),
                "peak-load.wasm" => return self.tr("Peak load").into(),
                _ => {}
            }
        }
        let id = name.trim_end_matches(".json");
        if let Some((_, data)) = plugins::PACKS.iter().find(|(k, _)| *k == id) {
            return self.plugin_title(
                &format!("plugin/{id}"),
                &crate::boards::parse(data).unwrap(),
            );
        }
        name.split('.')
            .next()
            .unwrap_or(name)
            .replace(['-', '_'], " ")
    }
}
