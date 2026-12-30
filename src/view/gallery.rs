use super::*;
use crate::{boards, plugins};
impl Bar {
    pub(super) fn gallery(&self, width: f32, cx: &mut Context<Self>) -> Div {
        if let Some(plan) = &self.workspace.store.removal {
            return self.removal_panel(plan, cx);
        }
        let (a, b, tint) = self.colors();
        let catalog = &self.workspace.catalog;
        let filter = self.workspace.gallery_filter;
        let title = self.tr(if filter == 3 {
            "Widget store"
        } else {
            "Plugin library"
        });
        let top = self
            .landscape()
            .h(px(113.))
            .flex_shrink_0()
            .child(crate::art::filaments(a, b))
            .child(
                row()
                    .relative()
                    .size_full()
                    .px(px(20.))
                    .gap(px(12.))
                    .child(
                        col()
                            .flex_1()
                            .gap(px(6.))
                            .child(bold(title, 26., TEXT))
                            .child(label(
                                self.tr(if filter == 3 {
                                    "Find new widgets for your desktop"
                                } else {
                                    "Drop a JSON or WebAssembly widget here"
                                }),
                                13.,
                                TEXT,
                            )),
                    )
                    .child(
                        button("plugin-dir")
                            .rounded_full()
                            .px(px(14.))
                            .gap(px(8.))
                            .h(px(37.))
                            .bg(rgba(0x0c1024db))
                            .child(glyph("\u{e8b7}"))
                            .child(bold(self.tr("Open plugins folder"), 12., TEXT))
                            .on_click(cx.listener(|s, _, _, cx| {
                                if !boards::folder().is_some_and(|p| {
                                    std::fs::create_dir_all(&p).is_ok()
                                        && crate::integrations::open(&p)
                                }) {
                                    s.workspace.gallery_status = Some("Could not launch this app");
                                    cx.notify()
                                }
                            })),
                    )
                    .child(
                        button("gallery-board")
                            .h(px(37.))
                            .rounded_full()
                            .px(px(15.))
                            .gap(px(7.))
                            .bg(rgb(a))
                            .child(glyph("\u{e80a}").text_color(rgb(BG)))
                            .child(
                                bold(
                                    self.prefs.boards[self.workspace.index].name.clone(),
                                    13.,
                                    BG,
                                )
                                .max_w(px(116.))
                                .truncate(),
                            )
                            .on_click(cx.listener(|s, _, _, cx| s.navigate(4, cx))),
                    ),
            );
        if let Some(r) = &self.workspace.store.review {
            return col()
                .size_full()
                .gap(px(12.))
                .child(top)
                .child(self.permissions(r, cx));
        }
        let mut tabs = row().h(px(36.)).gap(px(7.)).flex_shrink_0();
        for (i, key, n) in [
            (0, "Discover", plugins::PACKS.len()),
            (3, "Store", self.workspace.store.items.len()),
            (
                4,
                "Themes",
                self.workspace
                    .themes
                    .catalog
                    .as_ref()
                    .map_or(0, |c| c.themes.len()),
            ),
            (5, "Versions", self.prefs.store_receipts.len()),
            (
                1,
                "Installed",
                catalog.keys().filter(|k| k.starts_with("plugin/")).count(),
            ),
            (
                2,
                "Services",
                catalog.keys().filter(|k| k.starts_with("service/")).count(),
            ),
        ] {
            let on = i == filter;
            tabs = tabs.child(
                button(("plugin-filter", i))
                    .px(px(if width < 1050. { 7. } else { 11. }))
                    .gap(px(6.))
                    .h_full()
                    .bg(rgb(if on { tint } else { CARD }))
                    .child(bold(self.tr(key), 13., if on { a } else { TEXT }))
                    .when(width >= 1000. && n != 0, |d| {
                        d.child(label(n.to_string(), 12., DIM))
                    })
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.workspace.gallery_filter = i;
                        s.workspace.store.confirm_restore = None;
                        if i == 4 {
                            s.load_themes(cx)
                        }
                        s.workspace.gallery_status = None;
                        s.query.clear();
                        cx.notify()
                    })),
            );
        }
        tabs = tabs
            .child(
                row()
                    .h_full()
                    .flex_1()
                    .min_w_0()
                    .rounded(px(11.))
                    .border_1()
                    .border_color(rgb(LINE))
                    .gap(px(9.))
                    .px(px(11.))
                    .child(glyph("\u{e721}"))
                    .child(
                        label(
                            if self.query.is_empty() {
                                self.tr("Type to filter").into()
                            } else {
                                self.query.clone()
                            },
                            13.,
                            DIM,
                        )
                        .truncate(),
                    ),
            )
            .when(self.workspace.invalid > 0, |d| {
                d.child(label(
                    format!("{} {}", self.workspace.invalid, self.tr("Invalid")),
                    12.,
                    if self.workspace.invalid > 0 {
                        0xffac91
                    } else {
                        DIM
                    },
                ))
            });
        if filter == 4 || filter == 5 {
            let view = if filter == 4 {
                self.theme_store(width, cx)
            } else {
                self.versions(cx)
            };
            return col().size_full().gap(px(11.)).child(tabs).child(view);
        }
        if filter == 3 {
            return col()
                .size_full()
                .gap(px(10.))
                .child(top)
                .child(tabs)
                .when_some(self.workspace.gallery_status, |r, msg| {
                    r.child(label(self.tr(msg), 12., b))
                })
                .child(self.online(width, cx));
        }
        let mut items = Vec::new();
        if filter == 0 {
            for (index, (id, data)) in plugins::PACKS.iter().enumerate() {
                let key = format!("plugin/{id}");
                let present = catalog.contains_key(&key);
                let mut p = catalog
                    .get(&key)
                    .cloned()
                    .unwrap_or_else(|| boards::parse(data).unwrap());
                if !present {
                    self.fill_widget(&mut p)
                }
                items.push((key, p, (!present).then_some(index)))
            }
        } else {
            for (k, v) in catalog {
                if k.starts_with(if filter == 1 { "plugin/" } else { "service/" }) {
                    items.push((k.clone(), v.clone(), None))
                }
            }
        }
        let query = crate::model::normalize(&self.query);
        items.retain(|(k, p, _)| {
            crate::model::normalize(&format!("{} {} {}", self.plugin_title(k, p), p.title, k))
                .contains(&query)
        });
        let mut grid = col()
            .id(("plugin-grid", filter))
            .flex_1()
            .min_h_0()
            .gap(px(10.))
            .overflow_y_scroll();
        if items.is_empty() {
            grid = grid.child(
                row()
                    .flex_1()
                    .justify_center()
                    .gap(px(12.))
                    .child(label(
                        self.tr(if filter == 2 {
                            "Enable services in Studio"
                        } else {
                            "No matching plugins"
                        }),
                        15.,
                        DIM,
                    ))
                    .child(
                        button("explore-plugins")
                            .h(px(34.))
                            .px(px(12.))
                            .bg(rgb(tint))
                            .child(bold(
                                self.tr(if filter == 2 { "Studio" } else { "Discover" }),
                                13.,
                                a,
                            ))
                            .on_click(cx.listener(move |s, _, _, cx| {
                                if filter == 2 {
                                    s.navigate(10, cx)
                                } else {
                                    s.query.clear();
                                    s.workspace.gallery_filter = 0;
                                    cx.notify()
                                }
                            })),
                    ),
            );
        }
        for (r, chunk) in items.chunks(3).enumerate() {
            let mut line = row()
                .gap(px(11.))
                .items_stretch()
                .h(px(162.))
                .flex_shrink_0();
            for (j, (key, p, install)) in chunk.iter().enumerate() {
                let i = r * 3 + j;
                let style = plugins::PACKS
                    .iter()
                    .position(|(id, _)| key.strip_prefix("plugin/") == Some(*id))
                    .unwrap_or(i % 6);
                let ink = [0x86e5dc, 0x88c8ff, 0xd1afff, 0x95e7a5, 0xffbd91, 0xf6a3c6][style];
                let base = [0x10363d, 0x172f51, 0x32244d, 0x173b34, 0x402a2b, 0x3e223c][style];
                let wasm = self.workspace.hashes.get(key);
                let off = self.prefs.disabled_plugins.contains(key)
                    || wasm.is_some_and(|h| self.prefs.wasm_grants.get(key) != Some(h));
                let spotlight = self.prefs.spotlight.as_ref() == Some(key);
                let remove = key.clone();
                let mut buttons = row().gap(px(6.)).h(px(30.)).flex_shrink_0();
                if let Some(idx) = *install {
                    buttons = buttons.child(
                        button(("install", i))
                            .h_full()
                            .px(px(15.))
                            .gap(px(7.))
                            .bg(rgb(ink))
                            .child(glyph("\u{e896}").text_color(rgb(BG)))
                            .child(bold(self.tr("Install"), 12., BG))
                            .on_click(cx.listener(move |s, _, _, cx| {
                                s.install_pack(idx);
                                cx.notify()
                            })),
                    );
                } else {
                    let toggle = key.clone();
                    let pin = key.clone();
                    let add = key.clone();
                    if !off {
                        buttons = buttons
                            .child(
                                button(("insert", i))
                                    .h_full()
                                    .px(px(11.))
                                    .gap(px(5.))
                                    .bg(rgb(ink))
                                    .child(glyph("\u{e710}").text_color(rgb(BG)))
                                    .child(bold(self.tr("Add to board"), 12., BG))
                                    .on_click(cx.listener(move |s, _, _, cx| {
                                        let len = s.prefs.boards[s.workspace.index].cells.len();
                                        if len >= boards::MAX_WIDGETS {
                                            s.workspace.gallery_status = Some("Board full");
                                            cx.notify();
                                            return;
                                        }
                                        s.change_board(|b| {
                                            b.put(len, add.clone());
                                        });
                                        s.navigate(4, cx);
                                    })),
                            )
                            .child(
                                button(("plugin-pin", i))
                                    .size(px(30.))
                                    .bg(rgba(0xffffff12))
                                    .child(
                                        glyph(if spotlight { "\u{e77a}" } else { "\u{e718}" })
                                            .text_color(rgb(ink)),
                                    )
                                    .on_click(cx.listener(move |s, _, _, cx| {
                                        s.prefs.spotlight =
                                            if spotlight { None } else { Some(pin.clone()) };
                                        s.save();
                                        cx.notify()
                                    })),
                            );
                    }
                    if filter != 2 {
                        buttons = buttons.child(div().flex_1()).child(
                            button(("enable", i))
                                .h_full()
                                .px(px(8.))
                                .bg(rgba(0xffffff10))
                                .child(label(
                                    self.tr(if off { "Enable" } else { "Disable" }),
                                    12.,
                                    TEXT,
                                ))
                                .on_click(cx.listener(move |s, _, _, cx| {
                                    if let Some(id) = toggle.strip_prefix("plugin/wasm:") {
                                        if off {
                                            if let Some(dir) = boards::folder() {
                                                match crate::store::local(
                                                    &dir.join(format!("{id}.wasm")),
                                                ) {
                                                    Ok(mut r) => {
                                                        r.existing = true;
                                                        let name = format!("{id}.wasm");
                                                        if s.prefs.store_receipts.get(&name)
                                                            == Some(&crate::extensions::digest(
                                                                &r.data,
                                                            ))
                                                        {
                                                            r.source =
                                                                crate::publisher::OFFICIAL.into();
                                                        }
                                                        s.workspace.store.review = Some(r)
                                                    }
                                                    Err(e) => s.workspace.gallery_status = Some(e),
                                                }
                                            }
                                            cx.notify();
                                            return;
                                        }
                                        s.prefs.wasm_grants.remove(&toggle);
                                    }
                                    s.prefs.disabled_plugins.retain(|k| *k != toggle);
                                    if !off {
                                        s.prefs.disabled_plugins.push(toggle.clone());
                                        if s.prefs.spotlight.as_ref() == Some(&toggle) {
                                            s.prefs.spotlight = None
                                        }
                                    }
                                    s.refresh_local_widgets();
                                    s.save();
                                    cx.notify()
                                })),
                        );
                    }
                }
                line = line.child(
                    card()
                        .relative()
                        .overflow_hidden()
                        .flex_1()
                        .min_w_0()
                        .p(px(13.))
                        .justify_between()
                        .border_color(rgba((ink << 8) | 62))
                        .bg(gradient(base, 0x101324))
                        .child(crate::art::contours(ink, i))
                        .child(
                            row()
                                .gap(px(9.))
                                .child(
                                    row()
                                        .size(px(31.))
                                        .justify_center()
                                        .rounded(px(10.))
                                        .bg(rgba((ink << 8) | 36))
                                        .child(
                                            glyph(
                                                [
                                                    "\u{e9d9}", "\u{e896}", "\u{e756}", "\u{e945}",
                                                    "\u{e950}", "\u{e737}",
                                                ][style],
                                            )
                                            .text_color(rgb(ink)),
                                        ),
                                )
                                .child(
                                    bold(self.plugin_title(key, p), 15., TEXT)
                                        .flex_1()
                                        .truncate(),
                                )
                                .child(label(
                                    if off {
                                        self.tr("Disabled").to_string()
                                    } else if wasm.is_some() {
                                        "WASM".into()
                                    } else {
                                        format!("v{}", p.version)
                                    },
                                    11.,
                                    ink,
                                ))
                                .when(filter == 1 && !self.workspace.store.busy, |r| {
                                    r.child(
                                        button(("remove-widget", i))
                                            .size(px(28.))
                                            .justify_center()
                                            .rounded_full()
                                            .bg(rgba(0xffffff0e))
                                            .hover(|d| d.bg(rgba(0xff957642)))
                                            .child(glyph("\u{e74d}").text_color(rgb(0xffb49e)))
                                            .on_click(cx.listener(move |s, _, _, cx| {
                                                s.review_removal(&remove);
                                                cx.notify()
                                            })),
                                    )
                                }),
                        )
                        .child(
                            row()
                                .gap(px(12.))
                                .child(
                                    bold(
                                        if off {
                                            "—".to_string()
                                        } else {
                                            p.value.clone()
                                        },
                                        22.,
                                        ink,
                                    )
                                    .max_w(relative(0.57))
                                    .truncate(),
                                )
                                .child(
                                    label(
                                        if off { key.clone() } else { p.detail.clone() },
                                        12.,
                                        DIM,
                                    )
                                    .flex_1()
                                    .truncate(),
                                ),
                        )
                        .when(!off && !p.series.is_empty(), |r| {
                            r.child(row().items_end().gap(px(2.)).h(px(18.)).children(
                                p.series.iter().map(|v| {
                                    div()
                                        .flex_1()
                                        .rounded(px(2.))
                                        .bg(rgba((ink << 8) | 166))
                                        .h(px(2. + *v as f32 * 0.15))
                                }),
                            ))
                        })
                        .when(!off && p.series.is_empty() && p.progress.is_some(), |r| {
                            r.child(meter(u32::from(p.progress.unwrap_or(0)), ink))
                        })
                        .child(buttons.child(div().when(install.is_some(), |d| {
                            d.child(label(self.tr("Local data"), 11., DIM).ml(px(6.)))
                        }))),
                );
            }
            for _ in chunk.len()..3 {
                line = line.child(div().flex_1())
            }
            grid = grid.child(line)
        }
        col()
            .size_full()
            .gap(px(10.))
            .child(top)
            .child(tabs)
            .when_some(self.workspace.gallery_status, |r, msg| {
                r.child(label(self.tr(msg), 12., b))
            })
            .child(grid)
    }
}
