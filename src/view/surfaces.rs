use super::*;
use crate::surfaces::Item;

// Each strand represents one source. Motion encodes the distribution, not event traffic.
fn strands(counts: [usize; 3], colors: [u32; 3], motion: bool) -> AnyElement {
    let draw = move |phase: f32| {
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let width = f32::from(bounds.size.width);
                let total = counts.iter().sum::<usize>().max(1) as f32;
                for (i, n) in counts.into_iter().enumerate() {
                    let at = |t: f32| {
                        bounds.origin
                            + point(
                                px(t * width),
                                px(55. + (i as f32 - 1.) * 38. * t * t * (3. - 2. * t)),
                            )
                    };
                    let ink = colors[i] << 8;
                    let weight = 1. + 4. * n as f32 / total;
                    for (thickness, alpha) in [(weight + 9., 12), (weight + 3., 30), (weight, 190)]
                    {
                        let mut path = PathBuilder::stroke(px(thickness));
                        path.move_to(at(0.));
                        for j in 1..=48 {
                            path.line_to(at(j as f32 / 48.));
                        }
                        if let Ok(p) = path.build() {
                            window.paint_path(p, rgba(ink | if n == 0 { alpha / 5 } else { alpha }))
                        }
                    }
                    for j in 0..n.min(8) {
                        let t = (phase + j as f32 / n.min(8) as f32 + i as f32 * 0.17).fract();
                        for (radius, c) in [(6., ink | 55), (3., ink | 255), (1.5, 0xffffffff)] {
                            window.paint_quad(
                                fill(
                                    Bounds::new(
                                        at(t) - point(px(radius), px(radius)),
                                        size(px(radius * 2.), px(radius * 2.)),
                                    ),
                                    rgba(c),
                                )
                                .corner_radii(px(radius)),
                            )
                        }
                    }
                }
            },
        )
        .size_full()
    };
    let layer = div().flex_1().h(px(110.)).min_w(px(45.));
    if motion {
        layer
            .with_animation(
                "tray-strands",
                Animation::new(std::time::Duration::from_secs(6)).repeat(),
                move |r, t| r.child(draw(t)),
            )
            .into_any_element()
    } else {
        layer.child(draw(0.)).into_any_element()
    }
}

impl Bar {
    pub(super) fn tray_picture(&self, item: &Item, slot: usize, d: f32) -> Div {
        let live = self.tools.tray_tiles[slot].clone();
        if item.native || item.snapshot.is_some() || (item.overflow && item.crop.right == 0) {
            live.borrow_mut().clear();
            return row().size(px(d)).justify_center().child(
                if let Some(picture) = &item.picture {
                    img(picture.clone()).size(px(d)).into_any_element()
                } else {
                    glyph(item.code)
                        .text_color(rgb(if item.native {
                            0x78edc6
                        } else if item.snapshot.is_some() {
                            0xffc28c
                        } else {
                            0x98caff
                        }))
                        .into_any_element()
                },
            );
        }
        if item.wide {
            live.borrow_mut().clear();
            return row()
                .size(px(d))
                .rounded(px(5.))
                .bg(rgb(0x243546))
                .justify_center()
                .child(glyph("\u{e823}").text_size(px(13.)));
        }
        let source = item.key.source;
        let crop = item.crop;
        let dest = self.id;
        row()
            .relative()
            .size(px(d))
            .flex_shrink_0()
            .justify_center()
            .child(glyph(item.code).opacity(0.55))
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        live.borrow_mut().draw_region(
                            dest,
                            source,
                            bounds,
                            window.scale_factor(),
                            Some(crop),
                        );
                    },
                )
                .absolute()
                .inset_0(),
            )
    }
    fn focus_snapshot(&mut self, path: &str) {
        let task = self
            .state
            .tasks
            .iter()
            .find(|t| t.path.to_lowercase() == path);
        if task.is_some_and(|t| {
            crate::desktop::executable(t.pid).is_some_and(|exe| exe.to_lowercase() == path)
                && (t.active || crate::desktop::select(t))
        }) {
            if self.expanded {
                self.toggle()
            }
        } else {
            self.note(self.tr("No open window for this snapshot").into())
        }
    }
    fn activate_snapshot(&mut self, item: &Item, context: bool, cx: &mut Context<Self>) {
        let Some(path) = item.snapshot.clone() else {
            return;
        };
        if self.tools.opening_menu
            || !self
                .tools
                .trays
                .iter()
                .any(|v| v.key == item.key && v.snapshot.as_ref() == Some(&path))
        {
            return;
        }
        if !self.auto_tray || !self.external_tray() {
            if context {
                self.note(self.tr("Live menus require Automatic mode").into())
            } else {
                self.focus_snapshot(&path)
            }
            cx.notify();
            return;
        }
        let generation = self.tools.catalog.generation;
        let key = item.key.clone();
        let name = item.name.clone();
        self.tools.opening_menu = true;
        if self.expanded {
            self.toggle()
        }
        cx.notify();
        cx.spawn(async move |this, cx| {
            let (ok, path) = cx
                .background_executor()
                .spawn(async move {
                    let ok = crate::overflow::activate(&key, &path, &name, context);
                    (ok, path)
                })
                .await;
            let _ = this.update(cx, |bar, cx| {
                bar.tools.opening_menu = false;
                if !ok && bar.tools.catalog.generation == generation && !bar.expanded {
                    if context {
                        bar.note(bar.tr("Original menu unavailable").into())
                    } else {
                        bar.focus_snapshot(&path)
                    }
                }
                cx.notify()
            });
        })
        .detach()
    }
    pub(super) fn tray_action(
        &self,
        item: &Item,
        slot: usize,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        if item.snapshot.is_some() {
            let left = item.clone();
            let right = item.clone();
            return button(("tray-control", slot))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |s, _, _, cx| s.activate_snapshot(&right, true, cx)),
                )
                .on_click(cx.listener(move |s, _, _, cx| s.activate_snapshot(&left, false, cx)));
        }
        let native = item.native;
        let own = item.native && item.key.source == self.id;
        let key = item.key.clone();
        let other = key.clone();
        button(("tray-control", slot))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |s, _, _, cx| {
                    s.read_tray(Some((other.clone(), true, native)), cx);
                    if s.expanded && !own {
                        s.toggle()
                    }
                    cx.notify()
                }),
            )
            .on_click(cx.listener(move |s, _, _, cx| {
                s.read_tray(Some((key.clone(), false, native)), cx);
                if s.expanded && !own {
                    s.toggle()
                }
                cx.notify()
            }))
    }
    pub(super) fn dock_tray(&self, n: usize, cx: &mut Context<Self>) -> Div {
        let mut strip = row().gap(px(2.)).flex_shrink_0().when(n > 0, |s| {
            s.px(px(5.)).py(px(2.)).rounded(px(11.)).bg(rgb(0x22283b))
        });
        for (i, item) in self
            .tools
            .trays
            .iter()
            .filter(|v| self.on_dock(v))
            .take(n)
            .enumerate()
        {
            strip = strip.child(
                self.tray_action(item, 12 + i, cx)
                    .size(px(30.))
                    .child(self.tray_picture(item, 12 + i, 21.)),
            );
        }
        row().gap(px(4.)).child(strip).child(
            button("tray-pop")
                .size(px(35.))
                .child(glyph(if self.tab == 9 && self.expanded {
                    "\u{e70d}"
                } else {
                    "\u{e70e}"
                }))
                .on_click(cx.listener(|s, _, _, cx| {
                    if s.expanded && s.tab == 9 {
                        s.toggle()
                    } else {
                        s.navigate(if s.expanded { 9 } else { 12 }, cx)
                    }
                    cx.notify()
                })),
        )
    }
    fn quick_controls(&self, cx: &mut Context<Self>) -> Div {
        use crate::controls::Change;
        let (a, b, tint) = self.colors();
        let sys = &self.tools.controls;
        let (volume, muted) = sys.audio.unwrap_or((0, false));
        let volume_label = if sys.audio.is_none() {
            "—".to_string()
        } else if muted {
            self.tr("Muted").into()
        } else {
            format!("{volume}%")
        };
        let audio = card()
            .flex_1()
            .gap(px(12.))
            .bg(gradient(tint, BG))
            .child(
                row()
                    .justify_between()
                    .child(bold(self.tr("Audio"), 15., TEXT))
                    .child(bold(volume_label, 18., a)),
            )
            .child(meter(if muted { 0 } else { volume as u32 }, a))
            .child(
                row()
                    .gap(px(8.))
                    .child(
                        button("quieter")
                            .flex_1()
                            .h(px(32.))
                            .bg(rgba(0xffffff0e))
                            .child(glyph("\u{e949}"))
                            .on_click(
                                cx.listener(|s, _, _, cx| s.controls(Change::Adjust(-0.05), cx)),
                            ),
                    )
                    .child(
                        button("mute")
                            .flex_1()
                            .h(px(32.))
                            .bg(rgba(0xffffff14))
                            .child(glyph(if muted { "\u{e74f}" } else { "\u{e767}" }))
                            .on_click(cx.listener(|s, _, _, cx| s.controls(Change::Mute, cx))),
                    )
                    .child(
                        button("louder")
                            .flex_1()
                            .h(px(32.))
                            .bg(rgba(0xffffff0e))
                            .child(glyph("\u{e948}"))
                            .on_click(
                                cx.listener(|s, _, _, cx| s.controls(Change::Adjust(0.05), cx)),
                            ),
                    ),
            );
        let mut line = row().items_stretch().gap(px(12.)).h(px(132.)).child(audio);
        for (i, key, code, detail, uri, color, bg) in [
            (
                0,
                "Network",
                "\u{e774}",
                sys.network,
                "ms-settings:network",
                b,
                0x163537,
            ),
            (
                1,
                "Power",
                "\u{e945}",
                sys.power,
                "ms-settings:powersleep",
                0xd3c2ff,
                0x30284b,
            ),
        ] {
            line = line.child(
                card()
                    .flex_1()
                    .bg(gradient(bg, BG))
                    .justify_between()
                    .child(
                        row()
                            .gap(px(9.))
                            .child(glyph(code).text_color(rgb(color)))
                            .child(bold(self.tr(key), 15., TEXT))
                            .child(div().flex_1())
                            .child(
                                button(("quick-pref", i as usize))
                                    .size(px(28.))
                                    .child(glyph("\u{e8a7}"))
                                    .on_click(cx.listener(move |s, _, _, cx| {
                                        if crate::integrations::open(std::path::Path::new(uri)) {
                                            s.toggle()
                                        } else {
                                            s.note(s.tr("Could not launch this app").into())
                                        }
                                        cx.notify()
                                    })),
                            ),
                    )
                    .child(bold(detail.map(|v| self.tr(v)).unwrap_or("—"), 21., color))
                    .child(if i == 1 {
                        if let Some(level) = sys.battery {
                            meter(level as u32, color)
                        } else {
                            label(self.tr("AC power"), 12., DIM)
                        }
                    } else {
                        label(self.tr("Connection status"), 12., DIM)
                    }),
            );
        }
        line
    }

    pub(super) fn tray_panel(&self, cx: &mut Context<Self>) -> Div {
        let (a, b, tint) = self.colors();
        if self.tools.audit_visible {
            return self.tray_inspector(cx);
        }
        let filtered = self.filtered_tray();
        let n = filtered.len();
        let all = &self.tools.trays;
        let direct = all.iter().filter(|v| v.native).count();
        let pinned = all
            .iter()
            .filter(|v| self.prefs.favorites.contains(&v.label()))
            .count();
        let mode = if self.auto_tray
            || (cfg!(feature = "visual-tests") && std::env::args().any(|a| a == "--visual-tray"))
        {
            0
        } else if self.local_icons {
            1
        } else {
            2
        };
        let mut modes = row()
            .gap(px(3.))
            .h_full()
            .bg(rgb(BG))
            .rounded(px(11.))
            .p(px(3.));
        for (i, key) in ["Automatic", "Local", "Direct"].into_iter().enumerate() {
            modes = modes.child(
                button(("provider", i))
                    .px(px(13.))
                    .h_full()
                    .bg(rgb(if mode == i { tint } else { BG }))
                    .child(bold(self.tr(key), 12., if mode == i { a } else { DIM }))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        if mode != i {
                            s.switch_provider(i, cx)
                        }
                    })),
            );
        }
        let cached = all
            .iter()
            .filter(|v| v.snapshot.is_some() && !v.confirmed)
            .count();
        let mut filters = row().h(px(36.)).flex_shrink_0().gap(px(6.));
        for (i, name, count) in [
            (
                0,
                if self.auto_tray { "Live" } else { "All" },
                self.live_count(),
            ),
            (7, "All", all.len()),
            (6, "On dock", all.iter().filter(|v| self.on_dock(v)).count()),
            (3, "Pinned", pinned),
            (
                4,
                "Overflow",
                all.iter()
                    .filter(|i| i.overflow && self.visible_icon(i))
                    .count(),
            ),
        ] {
            if i == 7 && !self.auto_tray {
                continue;
            }
            let selected = self.tools.tray_filter == i;
            filters = filters.child(
                button(("source", i))
                    .px(px(12.))
                    .h_full()
                    .gap(px(6.))
                    .bg(rgb(if selected { a } else { CARD }))
                    .child(bold(self.tr(name), 13., if selected { BG } else { TEXT }))
                    .child(label(
                        count.to_string(),
                        12.,
                        if selected { BG } else { DIM },
                    ))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.tools.tray_filter = i;
                        s.tools.tray_page = 0;
                        cx.notify()
                    })),
            );
        }
        filters = filters.child(
            row()
                .min_w_0()
                .flex_1()
                .h_full()
                .px(px(12.))
                .gap(px(10.))
                .rounded(px(11.))
                .border_1()
                .border_color(rgb(LINE))
                .bg(rgb(BG))
                .child(glyph("\u{e721}").text_color(rgb(a)))
                .child(
                    label(
                        if self.query.is_empty() {
                            self.tr("Type to filter").to_owned()
                        } else {
                            self.query.clone()
                        },
                        13.,
                        if self.query.is_empty() { DIM } else { TEXT },
                    )
                    .flex_1()
                    .truncate(),
                )
                .when(!self.query.is_empty(), |r| {
                    r.child(
                        button("clear-tray")
                            .size(px(24.))
                            .child(glyph("\u{e711}"))
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.query.clear();
                                s.tools.tray_page = 0;
                                cx.notify()
                            })),
                    )
                }),
        );
        let pages = n.div_ceil(12).max(1);
        let standard = self.host.as_ref().is_some_and(|host| host.owns_standard());
        let (registered, recovered) = self
            .host
            .as_ref()
            .map(|h| h.standard_counts())
            .unwrap_or_default();
        let owner = if standard {
            "RustBar host"
        } else if self.external_tray() {
            "Explorer host"
        } else {
            "Waiting for shell"
        };
        let legend = if standard {
            format!(
                "{} {}   ·   {} {}",
                registered,
                self.tr("Registered"),
                recovered,
                self.tr("Recovered")
            )
        } else if self.auto_tray && self.tools.catalog.failed {
            self.tr("Explorer unavailable").to_owned()
        } else {
            format!(
                "{} {}   ·   {} {}",
                pinned,
                self.tr("Pinned"),
                all.iter()
                    .filter(|v| v.overflow && self.visible_icon(v))
                    .count(),
                self.tr("Overflow")
            )
        };
        let counts = [direct, all.len() - cached - direct, cached];
        let colors = [0x72e7ca, 0x98caff, 0xffbb8f];
        let mut labels = col().gap(px(4.)).w(px(208.));
        for (i, key) in ["Direct clients", "Explorer", "Cached"]
            .into_iter()
            .enumerate()
        {
            let filter = [1, 2, 5][i];
            let selected = self.tools.tray_filter == filter;
            let ink = colors[i];
            labels = labels.child(
                button(("tray-route", i))
                    .w_full()
                    .h(px(34.))
                    .px(px(11.))
                    .gap(px(9.))
                    .border_1()
                    .border_color(rgba((ink << 8) | if selected { 255 } else { 78 }))
                    .bg(rgb(if selected { ink } else { 0x101324 }))
                    .child(
                        glyph(["\u{e968}", "\u{e770}", "\u{e81c}"][i])
                            .text_color(rgb(if selected { BG } else { ink })),
                    )
                    .child(
                        bold(self.tr(key), 12., if selected { BG } else { TEXT })
                            .flex_1()
                            .truncate(),
                    )
                    .child(bold(
                        counts[i].to_string(),
                        15.,
                        if selected { BG } else { ink },
                    ))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.tools.tray_filter = if selected { 0 } else { filter };
                        s.tools.tray_page = 0;
                        cx.notify()
                    })),
            );
        }
        let mut body = col()
            .size_full()
            .gap(px(9.))
            .child(
                self.landscape().h(px(138.)).flex_shrink_0().child(
                    row()
                        .relative()
                        .size_full()
                        .px(px(16.))
                        .gap(px(16.))
                        .child(
                            col()
                                .gap(px(7.))
                                .pl(px(6.))
                                .child(
                                    row()
                                        .gap(px(8.))
                                        .child(div().rounded_full().size(px(7.)).bg(rgb(
                                            if self.tools.catalog.failed {
                                                b
                                            } else {
                                                colors[0]
                                            },
                                        )))
                                        .child(bold(self.tr(owner), 12., TEXT)),
                                )
                                .child(
                                    row()
                                        .gap(px(14.))
                                        .child(bold(self.tr("System tray"), 30., TEXT))
                                        .child(
                                            button("arrange-tray")
                                                .h(px(32.))
                                                .gap(px(8.))
                                                .px(px(11.))
                                                .border_1()
                                                .border_color(rgba(0xffffff4a))
                                                .bg(rgba(0x0d152cee))
                                                .child(glyph("\u{e8a9}").text_color(rgb(a)))
                                                .child(bold(self.tr("Arrange"), 12., TEXT))
                                                .on_click(cx.listener(|s, _, _, cx| {
                                                    s.tools.arranging = true;
                                                    cx.notify()
                                                })),
                                        ),
                                )
                                .child(label(legend, 13., TEXT)),
                        )
                        .child(div().flex_1())
                        .child(
                            row()
                                .w(px(456.))
                                .h(px(124.))
                                .px(px(9.))
                                .bg(rgba(0x070c1bcf))
                                .rounded(px(18.))
                                .border_1()
                                .border_color(rgba(0xffffff21))
                                .child(
                                    row()
                                        .relative()
                                        .justify_center()
                                        .rounded_full()
                                        .size(px(74.))
                                        .bg(rgb(0x0b1122))
                                        .child(crate::art::source_ring(counts, colors))
                                        .child(
                                            button("tray-total")
                                                .rounded_full()
                                                .size(px(44.))
                                                .child(bold(all.len().to_string(), 20., TEXT))
                                                .on_click(cx.listener(|s, _, _, cx| {
                                                    s.tools.tray_filter =
                                                        if s.auto_tray { 7 } else { 0 };
                                                    s.tools.tray_page = 0;
                                                    cx.notify()
                                                })),
                                        ),
                                )
                                .child(strands(counts, colors, self.motion_allowed()))
                                .child(labels),
                        ),
                ),
            )
            .child(filters)
            .child(
                row()
                    .gap(px(8.))
                    .h(px(34.))
                    .child(
                        button("rescan")
                            .px(px(13.))
                            .gap(px(8.))
                            .h_full()
                            .bg(rgb(tint))
                            .child(glyph("\u{e72c}"))
                            .child(bold(self.tr("Refresh"), 13., a))
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.tools.catalog.next_scan = None;
                                s.read_tray(None, cx)
                            })),
                    )
                    .child(modes)
                    .when(self.auto_tray && self.external_tray(), |d| {
                        d.child(
                            button("inspect-overflow")
                                .h_full()
                                .gap(px(7.))
                                .px(px(12.))
                                .bg(rgb(CARD))
                                .child(glyph("\u{e9d9}").text_color(rgb(b)))
                                .child(bold(self.tr("Verify hidden"), 13., TEXT))
                                .on_click(cx.listener(|s, _, _, cx| s.inspect_hidden(cx))),
                        )
                    })
                    .child(
                        button("tray-toggle")
                            .px(px(13.))
                            .h_full()
                            .bg(rgb(CARD))
                            .child(bold(
                                self.tr(if self.takeover.is_some() {
                                    "Restore Windows taskbar"
                                } else {
                                    "Use as taskbar"
                                }),
                                13.,
                                TEXT,
                            ))
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.change_mode();
                                cx.notify()
                            })),
                    )
                    .child(div().flex_1())
                    .child(label(
                        format!("{} / {}", self.tools.tray_page + 1, pages),
                        13.,
                        DIM,
                    ))
                    .child(
                        button("prev-tray")
                            .size(px(32.))
                            .child(glyph("\u{e76b}"))
                            .on_click(cx.listener(move |s, _, _, cx| {
                                s.tools.tray_page = (s.tools.tray_page + pages - 1) % pages;
                                cx.notify()
                            })),
                    )
                    .child(
                        button("next-tray")
                            .size(px(32.))
                            .child(glyph("\u{e76c}"))
                            .on_click(cx.listener(move |s, _, _, cx| {
                                s.tools.tray_page = (s.tools.tray_page + 1) % pages;
                                cx.notify()
                            })),
                    ),
            );
        if n == 0 {
            body = body.child(label(
                self.tr(if self.tools.trays.is_empty() {
                    "No controls exposed"
                } else {
                    "No matching icons"
                }),
                14.,
                DIM,
            ))
        }
        let page_size = n.saturating_sub(self.tools.tray_page * 12).min(12);
        let rows = page_size.div_ceil(3);
        if rows <= 2 {
            body = body.child(self.quick_controls(cx))
        }
        for y in 0..rows {
            let mut line = row().gap(px(10.)).items_stretch().flex_1().min_h_0();
            for x in 0..3 {
                let slot = y * 3 + x;
                if slot >= page_size && page_size < 3 {
                    continue;
                }
                let Some(item) = filtered.get(self.tools.tray_page * 12 + slot).copied() else {
                    line = line.child(div().flex_1());
                    continue;
                };
                let title = item.label();
                let icon_key = item.key.clone();
                let native = item.native;
                let hidden = !self.on_dock(item);
                let dock_label = title.clone();
                let pinned = self.prefs.favorites.contains(&title);
                let pin_key = item.key.clone();
                let color = if item.confirmed {
                    0x98caff
                } else if item.snapshot.is_some() {
                    0xffc28c
                } else if item.native {
                    0x78edc6
                } else if item.overflow {
                    0xc7acff
                } else {
                    a
                };
                let subtitle = item
                    .name
                    .lines()
                    .nth(1)
                    .map(str::to_owned)
                    .unwrap_or_else(|| {
                        self.tr(if item.confirmed {
                            "Windows verified"
                        } else if item.snapshot.is_some() {
                            "Cached icon"
                        } else if item.native && item.overflow {
                            "Overflow"
                        } else if item.native {
                            "Native host"
                        } else if item.overflow {
                            "Overflow"
                        } else if pinned {
                            "Pinned"
                        } else {
                            "Explorer"
                        })
                        .into()
                    });
                line = line.child(
                    row()
                        .min_w_0()
                        .flex_1()
                        .rounded(px(14.))
                        .border_1()
                        .border_color(rgb(if pinned { a } else { LINE }))
                        .bg(gradient(
                            if pinned {
                                tint
                            } else if item.snapshot.is_some() {
                                0x29212a
                            } else if item.native {
                                0x153339
                            } else {
                                CARD
                            },
                            BG,
                        ))
                        .pr(px(6.))
                        .child(
                            self.tray_action(item, slot, cx)
                                .justify_start()
                                .min_w_0()
                                .flex_1()
                                .h_full()
                                .gap(px(11.))
                                .px(px(12.))
                                .child(
                                    row()
                                        .size(px(42.))
                                        .flex_shrink_0()
                                        .border_1()
                                        .border_color(rgba((color << 8) | 72))
                                        .rounded(px(15.))
                                        .bg(rgb(
                                            if item.native
                                                || item.snapshot.is_some()
                                                || item.crop.right == 0
                                            {
                                                if item.native {
                                                    0x214643
                                                } else if item.confirmed {
                                                    0x203858
                                                } else {
                                                    0x372c39
                                                }
                                            } else {
                                                0xe9ebf1
                                            },
                                        ))
                                        .justify_center()
                                        .child(self.tray_picture(item, slot, 24.)),
                                )
                                .child(
                                    col()
                                        .min_w_0()
                                        .flex_1()
                                        .gap(px(3.))
                                        .child(bold(title.clone(), 14., TEXT).truncate())
                                        .child(
                                            row()
                                                .gap(px(6.))
                                                .child(
                                                    div()
                                                        .rounded_full()
                                                        .size(px(5.))
                                                        .bg(rgb(color)),
                                                )
                                                .child(
                                                    label(subtitle, 11., color).flex_1().truncate(),
                                                ),
                                        ),
                                ),
                        )
                        .when(self.visible_icon(item), |r| {
                            r.child(
                                button(("move-tray", slot))
                                    .size(px(30.))
                                    .child(
                                        glyph(if hidden { "\u{e70d}" } else { "\u{e70e}" })
                                            .text_color(rgb(if hidden { a } else { DIM })),
                                    )
                                    .on_click(cx.listener(move |s, _, _, cx| {
                                        if native {
                                            if let Some(h) = &s.host {
                                                h.set_overflow(&icon_key, !hidden);
                                            }
                                        } else {
                                            s.prefs.set_dock_hidden(&dock_label, !hidden);
                                            s.save()
                                        }
                                        s.reconcile_tray(cx);
                                        cx.notify()
                                    })),
                            )
                        })
                        .child(
                            button(("favorite", slot))
                                .size(px(32.))
                                .child(
                                    glyph(if pinned { "\u{e77a}" } else { "\u{e718}" })
                                        .text_color(rgb(if pinned { a } else { DIM })),
                                )
                                .on_click(cx.listener(move |s, _, _, cx| {
                                    if pinned {
                                        s.prefs.favorites.retain(|v| *v != title);
                                    } else if !s.prefs.prioritize(&title) {
                                        s.note(s.tr("Unpin an icon first").into());
                                        cx.notify();
                                        return;
                                    } else if native && let Some(h) = &s.host {
                                        h.set_overflow(&pin_key, false);
                                    }
                                    s.save();
                                    s.read_tray(None, cx);
                                    cx.notify()
                                })),
                        ),
                );
            }
            body = body.child(line);
        }
        if rows <= 1 {
            body = body.child(
                row()
                    .gap(px(9.))
                    .h(px(40.))
                    .child(glyph("\u{e946}").text_color(rgb(a)))
                    .child(label(
                        self.tr(
                            if !self.local_icons && !self.auto_tray && self.external_tray() {
                                "Only direct clients are registered in this session."
                            } else {
                                "Tray registrations refresh automatically."
                            },
                        ),
                        13.,
                        DIM,
                    )),
            )
        }
        body.child(label(
            self.tr(if mode==0{"Arrows hide or restore icons on this dock · Windows settings stay unchanged"}else if cached > 0 {
                "Cached icons focus open windows only · Right-click menus require a live icon"
            } else {
                "Right-click for menu · Arrows move direct icons to or from overflow · Pin for dock priority"
            }),
            12.,
            DIM,
        ))
    }
    pub(super) fn inbox(&self, cx: &mut Context<Self>) -> Div {
        let (a, b, tint) = self.colors();
        let mut body = col().size_full().gap(px(13.)).child(
            row()
                .gap(px(10.))
                .h(px(43.))
                .child(
                    row()
                        .gap(px(11.))
                        .child(
                            row()
                                .size(px(39.))
                                .rounded(px(11.))
                                .bg(rgb(tint))
                                .justify_center()
                                .child(glyph("\u{e715}").text_color(rgb(a))),
                        )
                        .child(bold(self.tr("Activity"), 22., TEXT)),
                )
                .child(div().flex_1())
                .child(
                    button("test-chats")
                        .h(px(36.))
                        .px(px(11.))
                        .gap(px(7.))
                        .bg(rgb(CARD))
                        .child(glyph("\u{e8bd}").text_color(rgb(b)))
                        .child(bold(self.tr("Test chats"), 13., TEXT))
                        .on_click(cx.listener(|s, _, _, cx| {
                            if !s.tools.sending && !s.tools.scanning {
                                s.tools.reply = None;
                                s.read_replies(true, cx)
                            }
                        })),
                )
                .child(
                    button("scan-replies")
                        .px(px(15.))
                        .gap(px(8.))
                        .h(px(36.))
                        .bg(rgb(tint))
                        .child(glyph("\u{e97a}"))
                        .child(bold(self.tr("Find replies"), 13., a))
                        .on_click(cx.listener(|s, _, _, cx| {
                            if !s.tools.sending && !s.tools.scanning {
                                s.tools.reply = None;
                                s.read_replies(false, cx)
                            }
                        })),
                )
                .child(
                    button("sync")
                        .h(px(36.))
                        .px(px(13.))
                        .bg(rgb(CARD))
                        .child(label(self.tr("Read notifications"), 13., TEXT))
                        .on_click(cx.listener(|s, _, _, cx| {
                            if !s.tools.scanning && !s.tools.sending {
                                s.tools.watch_until = None;
                                s.tools.stored_chats = None;
                                s.tools.test_chats = false;
                                s.tools.targets.clear();
                                s.tools.reply = None;
                                s.sync_notices(None, cx)
                            }
                        })),
                )
                .child(
                    button("clear")
                        .h(px(36.))
                        .px(px(10.))
                        .child(label(self.tr("Clear all"), 13., DIM))
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.tools.targets.clear();
                            s.tools.watch_until = None;
                            s.tools.stored_chats = None;
                            s.tools.test_chats = false;
                            s.tools.message_app = None;
                            s.tools.reply = None;
                            s.tools.center.leave();
                            s.query.clear();
                            s.tools.notices.clear();
                            s.tools.center.history.clear();
                            s.tools.center.read.clear();
                            s.tools.feed.reset(false);
                            s.tools.status.clear();
                            s.tools.clip_epoch += 1;
                            s.notifications.clear();
                            s.unread = false;
                            cx.notify()
                        })),
                ),
        );
        if self.tools.test_chats && self.tools.reply.is_none() {
            return body.child(self.chat_report(cx));
        }
        if self.tools.targets.is_empty() && self.tools.reply.is_none() && !self.tools.scanning {
            return body.child(self.notification_center(cx));
        }
        if !self.tools.status.is_empty() {
            body = body.child(label(self.tools.status.clone(), 13., b).truncate())
        }
        let source = self
            .tools
            .message_app
            .filter(|_| !self.tools.targets.is_empty());
        let mut tabs = row().gap(px(8.)).h(px(34.)).flex_shrink_0();
        for (i, (app, color)) in [
            (None, a),
            (Some("WhatsApp"), 0x86e5b3),
            (Some("Telegram"), 0x85cbff),
        ]
        .into_iter()
        .enumerate()
        {
            let count = self
                .tools
                .targets
                .iter()
                .filter(|t| app.is_none_or(|name| t.matches_app(name)))
                .count();
            tabs = tabs.child(
                button(("app-source", i))
                    .px(px(15.))
                    .h_full()
                    .gap(px(9.))
                    .bg(rgb(if source == app { tint } else { CARD }))
                    .child(div().rounded_full().size(px(7.)).bg(rgb(color)))
                    .child(bold(app.unwrap_or(self.tr("All")), 13., TEXT))
                    .child(label(count.to_string(), 12., color))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        if s.tools.reply.is_none() && !s.tools.scanning {
                            s.tools.message_app = app;
                            cx.notify()
                        }
                    })),
            );
        }
        if !self.tools.targets.is_empty() {
            body = body.child(tabs.child(label(self.tr("Reply candidates"), 12., DIM)));
        }
        let mut feed = col()
            .id("messages")
            .flex_1()
            .min_w_0()
            .gap(px(9.))
            .overflow_y_scroll();
        for (i, target) in self.tools.targets.iter().enumerate() {
            if source.is_some_and(|app| !target.matches_app(app)) {
                continue;
            }
            let dest = target.clone();
            let tile = card()
                .gap(px(7.))
                .flex_shrink_0()
                .bg(gradient(tint, BG))
                .child(
                    row()
                        .gap(px(10.))
                        .child(
                            row()
                                .size(px(30.))
                                .rounded_full()
                                .bg(rgb(LINE))
                                .justify_center()
                                .child(bold(
                                    target.lines[0]
                                        .chars()
                                        .take(1)
                                        .collect::<String>()
                                        .to_uppercase(),
                                    14.,
                                    a,
                                )),
                        )
                        .child(bold(target.lines[0].clone(), 15., TEXT).flex_1().truncate())
                        .child(glyph("\u{e8bd}").text_color(rgb(b))),
                )
                .child(
                    label(
                        target
                            .lines
                            .iter()
                            .skip(1)
                            .cloned()
                            .collect::<Vec<_>>()
                            .join(" · "),
                        13.,
                        DIM,
                    )
                    .truncate(),
                )
                .child(
                    button(("reply", i))
                        .bg(rgb(tint))
                        .h(px(33.))
                        .child(bold(self.tr("Reply"), 13., a))
                        .on_click(cx.listener(move |s, _, _, cx| {
                            if s.tools.reply.is_none() {
                                s.prepare_reply(dest.clone(), cx)
                            }
                        })),
                );
            feed = feed.child(if self.motion_allowed() {
                tile.with_animation(
                    ("message-entry", i),
                    Animation::new(std::time::Duration::from_millis(360)),
                    move |d, t| {
                        let p = (t * 1.5 - i.min(5) as f32 * 0.09).clamp(0., 1.);
                        let shift = (1. - p).powi(3);
                        d.relative().top(px(12. * shift)).opacity(1. - shift)
                    },
                )
                .into_any_element()
            } else {
                tile.into_any_element()
            });
        }
        for item in &self.tools.notices {
            if self.tools.center.hidden(item) {
                continue;
            }
            if source.is_some_and(|app| !crate::surfaces::app_matches(&item.app, app)) {
                continue;
            }
            let id = item.id;
            let identity = item.identity();
            let app = item.app_id.clone();
            feed = feed.child(
                row()
                    .gap(px(8.))
                    .h(px(71.))
                    .flex_shrink_0()
                    .bg(rgb(CARD))
                    .rounded(px(12.))
                    .px(px(14.))
                    .child(
                        col()
                            .flex_1()
                            .min_w_0()
                            .child(bold(item.app.clone(), 13., a))
                            .child(label(item.message.clone(), 13., TEXT).truncate()),
                    )
                    .child(
                        button(("open-notice", id as usize))
                            .size(px(32.))
                            .child(glyph("\u{e8a7}"))
                            .on_click(cx.listener(move |s, _, _, cx| {
                                if crate::integrations::activate(&app) {
                                    s.toggle()
                                } else {
                                    s.note(s.tr("Could not launch this app").into())
                                }
                                cx.notify()
                            })),
                    )
                    .child(
                        button(("dismiss", id as usize))
                            .size(px(32.))
                            .child(glyph("\u{e711}"))
                            .on_click(cx.listener(move |s, _, _, cx| {
                                s.sync_notices(Some(identity.clone()), cx)
                            })),
                    ),
            );
        }
        for (time, message) in self
            .notifications
            .iter()
            .filter(|_| source.is_none() && !self.tools.test_chats)
        {
            feed = feed.child(
                row()
                    .gap(px(14.))
                    .bg(rgb(CARD))
                    .rounded(px(11.))
                    .px(px(16.))
                    .h(px(46.))
                    .flex_shrink_0()
                    .child(label(time.clone(), 13., a))
                    .child(label(message.clone(), 14., TEXT).truncate()),
            );
        }
        if source.is_some_and(|app| {
            !self.tools.targets.iter().any(|t| t.matches_app(app))
                && !self
                    .tools
                    .notices
                    .iter()
                    .any(|n| crate::surfaces::app_matches(&n.app, app))
        }) || (self.tools.targets.is_empty()
            && self.tools.notices.is_empty()
            && self.notifications.is_empty())
        {
            feed = feed
                .child(
                    self.landscape().h(px(180.)).child(
                        col()
                            .relative()
                            .size_full()
                            .justify_end()
                            .p(px(20.))
                            .child(bold(self.tr("All caught up"), 22., TEXT)),
                    ),
                )
                .child(div().text_size(px(14.)).text_color(rgb(DIM)).child(self.tr(
                    "Find replies opens Windows Notification Center briefly. Select a notification to check for a reply field.",
                )))
        }
        let side = if let Some(reply) = &self.tools.reply {
            card()
                .gap(px(10.))
                .w(relative(0.42))
                .child(bold(self.tr("Reply from RustBar"), 19., a))
                .child(
                    div()
                        .id("recipient")
                        .overflow_y_scroll()
                        .max_h(px(128.))
                        .text_size(px(13.))
                        .text_color(rgb(TEXT))
                        .child(reply.target.lines.join("\n")),
                )
                .child(
                    div()
                        .id("draft")
                        .flex_1()
                        .p(px(14.))
                        .rounded(px(12.))
                        .bg(rgb(BG))
                        .border_1()
                        .border_color(rgb(a))
                        .overflow_y_scroll()
                        .text_size(px(15.))
                        .text_color(rgb(TEXT))
                        .child(format!("{}│", reply.draft)),
                )
                .child(label(
                    format!("{} / 1000", reply.draft.chars().count()),
                    12.,
                    DIM,
                ))
                .child(
                    row()
                        .gap(px(8.))
                        .child(
                            button("cancel")
                                .h(px(37.))
                                .flex_1()
                                .child(label(self.tr("Cancel"), 13., TEXT))
                                .on_click(cx.listener(|s, _, _, cx| {
                                    if !s.tools.sending && !s.tools.scanning {
                                        s.tools.reply = None;
                                        cx.notify()
                                    }
                                })),
                        )
                        .child(
                            button("send")
                                .h(px(37.))
                                .bg(rgb(tint))
                                .flex_1()
                                .child(bold(
                                    self.tr(if self.tools.sending {
                                        "Sending"
                                    } else {
                                        "Send"
                                    }),
                                    13.,
                                    a,
                                ))
                                .on_click(cx.listener(|s, _, _, cx| s.submit_reply(cx))),
                        ),
                )
        } else {
            col().w(relative(0.34)).child(self.shortcuts(cx))
        };
        body.child(
            row()
                .flex_1()
                .min_h_0()
                .items_stretch()
                .gap(px(14.))
                .child(feed)
                .child(if self.motion_allowed() && self.tools.reply.is_some() {
                    side.with_animation(
                        "reply-open",
                        Animation::new(std::time::Duration::from_millis(260)),
                        |d, t| {
                            d.relative()
                                .left(px(18. * (1. - t).powi(3)))
                                .opacity(1. - (1. - t).powi(3))
                        },
                    )
                    .into_any_element()
                } else {
                    side.into_any_element()
                }),
        )
    }
}
