use super::*;
use crate::{collection, extensions, plugins, store, store_details};

impl Bar {
    pub(super) fn widget_details(
        &self,
        r: &store::Review,
        d: &crate::store_details::Details,
        cx: &mut Context<Self>,
    ) -> Div {
        if d.proof
            && let (Some(key), Some(rev)) = (&d.signer, d.revision)
        {
            return self.publisher_proof(r, key, rev, cx);
        }
        let ink = if r.wasm { 0xc2acff } else { 0x85ebd5 };
        let filename = format!("{}.{}", r.id, if r.wasm { "wasm" } else { "json" });
        let native = d.native;
        let title = if d.revision.is_some()
            && let Some(i) = store_details::position(&filename).filter(|i| *i >= 9)
        {
            self.tr(store_details::title(i)).to_owned()
        } else {
            self.store_title(&filename)
        };
        let source = d.url.clone();
        let kind = if r.wasm { "WebAssembly" } else { "JSON" };
        let digest = extensions::digest(&r.data);
        let mut image = col()
            .relative()
            .flex_1()
            .min_w_0()
            .items_center()
            .justify_center()
            .rounded(px(20.))
            .overflow_hidden()
            .bg(gradient(super::motion::blend(BG, ink, 0.22), BG))
            .child(crate::art::contours(ink, 3));
        if let Some(pic) = &d.image {
            image = image
                .child(
                    img(pic.clone())
                        .relative()
                        .w_full()
                        .h(px(231.))
                        .object_fit(ObjectFit::Contain),
                )
                .child(label(self.tr("Board screenshot"), 12., DIM).mt(px(12.)));
        } else {
            image = image
                .child(glyph("\u{e8b9}").text_size(px(44.)).text_color(rgb(ink)))
                .child(label(self.tr("Preview unavailable"), 13., DIM).mt(px(12.)));
        }
        let details = card()
            .flex_1()
            .min_w_0()
            .gap(px(11.))
            .child(
                col()
                    .id("release-description")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .gap(px(10.))
                    .child(bold(
                        self.tr(
                            if d.revision.is_some()
                                && store_details::position(&filename).is_some_and(|i| i >= 9)
                            {
                                "Data use"
                            } else {
                                "Version notes"
                            },
                        ),
                        15.,
                        ink,
                    ))
                    .child(
                        div().text_size(px(14.)).text_color(rgb(TEXT)).child(
                            self.tr(d
                                .notes
                                .unwrap_or("The publisher has not supplied notes for this build.")),
                        ),
                    )
                    .child(div().h(px(1.)).bg(rgb(LINE)))
                    .child(
                        row()
                            .gap(px(8.))
                            .child(glyph("\u{e73e}").text_color(rgb(0x87edc4)))
                            .child(bold(self.tr("Compatible with this build"), 14., TEXT)),
                    )
                    .child(
                        label(
                            format!(
                                "RustBar {}   /   {kind}   /   {} B",
                                env!("CARGO_PKG_VERSION"),
                                r.data.len()
                            ),
                            12.,
                            DIM,
                        )
                        .truncate(),
                    )
                    .child(
                        label(
                            format!("SHA-256   {}…{}", &digest[..16], &digest[56..]),
                            12.,
                            DIM,
                        )
                        .font_family("Cascadia Mono")
                        .truncate(),
                    ),
            )
            .child(
                button("widget-source")
                    .h(px(38.))
                    .rounded_full()
                    .bg(rgb(LINE))
                    .gap(px(8.))
                    .child(glyph("\u{e8a7}"))
                    .child(bold(self.tr("View source"), 13., TEXT))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        if !crate::integrations::open(std::path::Path::new(&source)) {
                            s.note(s.tr("Could not launch this app").into());
                            cx.notify()
                        }
                    })),
            );
        col()
            .size_full()
            .gap(px(14.))
            .child(
                self.landscape()
                    .h(px(157.))
                    .flex_shrink_0()
                    .child(crate::art::filaments(ink, 0x88f4ce))
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .rounded(px(20.))
                            .bg(linear_gradient(
                                90.,
                                linear_color_stop(rgba(0x060918c9), 0.),
                                linear_color_stop(rgba(0x06091818), 1.),
                            )),
                    )
                    .child(
                        col()
                            .relative()
                            .size_full()
                            .justify_center()
                            .px(px(24.))
                            .gap(px(10.))
                            .child(
                                row()
                                    .gap(px(7.))
                                    .child(glyph("\u{e72e}").text_color(rgb(ink)))
                                    .child(bold(
                                        self.tr(if d.revision.is_some() {
                                            "Verified publisher"
                                        } else {
                                            "Publisher not verified"
                                        }),
                                        13.,
                                        ink,
                                    ))
                                    .when_some(d.revision, |v, n| {
                                        v.child(label(
                                            format!("  /  {} {n}", self.tr("Catalog revision")),
                                            13.,
                                            TEXT,
                                        ))
                                    }),
                            )
                            .child(bold(title, 31., TEXT).truncate())
                            .child(
                                label(format!("{}    /    {filename}", r.source), 14., TEXT)
                                    .truncate(),
                            ),
                    ),
            )
            .child(
                row()
                    .items_stretch()
                    .gap(px(14.))
                    .flex_1()
                    .min_h_0()
                    .child(image)
                    .child(details),
            )
            .child(
                row()
                    .h(px(43.))
                    .gap(px(12.))
                    .flex_shrink_0()
                    .child(
                        button("details-back")
                            .h_full()
                            .rounded_full()
                            .bg(rgb(CARD))
                            .gap(px(8.))
                            .px(px(18.))
                            .child(glyph("\u{e76b}"))
                            .child(bold(self.tr("Store"), 13., TEXT))
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.workspace.store.review = None;
                                cx.notify()
                            })),
                    )
                    .when(d.signer.is_some(), |line| {
                        line.child(
                            button("publisher-proof")
                                .h_full()
                                .rounded_full()
                                .bg(rgb(0x15312f))
                                .gap(px(7.))
                                .px(px(16.))
                                .child(glyph("\u{e72e}").text_color(rgb(0x70efd1)))
                                .child(bold(self.tr("Publisher verification"), 13., 0x70efd1))
                                .on_click(cx.listener(|s, _, _, cx| {
                                    if let Some(d) = s
                                        .workspace
                                        .store
                                        .review
                                        .as_mut()
                                        .and_then(|r| r.details.as_mut())
                                    {
                                        d.proof = true;
                                        cx.notify()
                                    }
                                })),
                        )
                    })
                    .child(div().flex_1())
                    .child(
                        button("details-next")
                            .h_full()
                            .rounded_full()
                            .bg(rgb(ink))
                            .gap(px(10.))
                            .px(px(18.))
                            .child(bold(
                                self.tr(if native.is_some() {
                                    "Open in RustBar"
                                } else {
                                    "Review permissions"
                                }),
                                14.,
                                BG,
                            ))
                            .child(glyph("\u{e76c}").text_color(rgb(BG)))
                            .on_click(cx.listener(move |s, _, _, cx| {
                                if let Some(i) = native {
                                    s.open_daily(i, cx);
                                    return;
                                }
                                if let Some(d) = s
                                    .workspace
                                    .store
                                    .review
                                    .as_mut()
                                    .and_then(|r| r.details.as_mut())
                                {
                                    d.permissions = true;
                                }
                                cx.notify()
                            })),
                    ),
            )
    }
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
            .child(crate::art::fingerprint(&hash, ink, self.motion_allowed()))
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
        let offline = official
            && !store.connected
            && collection::index(self.prefs.catalog_revision).is_some();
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
                .when(offline, |d| {
                    d.child(bold(self.tr("Offline collection"), 12., 0x82eed3))
                })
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
                            } else if store.connected || offline {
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
        let source = if offline {
            &*collection::NAMES
        } else {
            &store.items
        };
        let mut items: Vec<_> = source
            .iter()
            .filter(|n| {
                let tags = if official {
                    store_details::position(n)
                        .filter(|i| *i >= 9)
                        .map(|i| self.tr(collection::subtitle(i)))
                        .unwrap_or("")
                } else {
                    ""
                };
                crate::model::normalize(&format!("{} {} {}", n, self.store_title(n), tags))
                    .contains(&q)
            })
            .collect();
        if official {
            items.sort_by_key(|file| {
                store_details::position(file)
                    .filter(|i| *i >= 9)
                    .unwrap_or(usize::MAX)
            });
        }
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
                        } else if store.connected || offline {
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
                let daily = if official {
                    store_details::position(name).filter(|i| *i >= 9)
                } else {
                    None
                };
                let native = daily.is_some_and(|i| i < 17);
                let installed = !native && self.workspace.catalog.contains_key(&k);
                let file = name.clone();
                let style = if let Some(i) = daily {
                    [1, 3, 2, 4, 0, 5, 2, 3, 1, 0, 5][i - 9]
                } else if wasm {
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
                let icon = daily.filter(|i| *i < 17).map_or(icon, |i| {
                    [
                        "\u{e9d9}", "\u{e8fd}", "\u{e774}", "\u{e950}", "\u{e90f}", "\u{ea8f}",
                        "\u{e823}", "\u{e8b7}",
                    ][i - 9]
                });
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
                            r.child(crate::art::sculpture(ink, style, self.motion_allowed()))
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
                                        .when(wasm, |r| {
                                            r.child(bold(
                                                if daily.is_some() {
                                                    "SDK · WASM"
                                                } else {
                                                    "WASM"
                                                },
                                                10.,
                                                ink,
                                            ))
                                        })
                                        .when(native, |r| {
                                            r.child(bold(self.tr("Built in"), 10., ink))
                                        })
                                        .child(bold(self.store_title(name), 15., TEXT).truncate())
                                        .child(
                                            label(
                                                daily
                                                    .map(|i| {
                                                        self.tr(crate::collection::subtitle(i))
                                                            .to_owned()
                                                    })
                                                    .unwrap_or_else(|| name.clone()),
                                                11.,
                                                ink,
                                            )
                                            .truncate(),
                                        ),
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
                                            self.tr(if installed {
                                                "Installed"
                                            } else {
                                                "Details"
                                            }),
                                            12.,
                                            if installed { ink } else { BG },
                                        ))
                                        .on_click(cx.listener(move |s, _, _, cx| {
                                            if installed {
                                                s.workspace.gallery_filter = 1;
                                                s.query.clear();
                                                cx.notify()
                                            } else if offline {
                                                if !s.workspace.store.busy {
                                                    s.workspace.store.review = collection::bundled(
                                                        &file,
                                                        s.prefs.catalog_revision,
                                                    );
                                                    if s.workspace.store.review.is_none() {
                                                        s.workspace.gallery_status =
                                                            Some("Publisher verification failed")
                                                    }
                                                    cx.notify()
                                                }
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
        if store::repo() == crate::publisher::OFFICIAL
            && let Some(i) = store_details::position(name).filter(|i| *i >= 9)
        {
            return self.tr(store_details::title(i)).into();
        }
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
