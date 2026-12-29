use super::*;
use crate::surfaces::Item;

impl Bar {
    fn tray_picture(&self, item: &Item, slot: usize, d: f32) -> Div {
        let live = self.tools.tray_tiles[slot].clone();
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
    fn tray_action(&self, item: &Item, slot: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        let key = item.key.clone();
        let other = key.clone();
        button(("tray-control", slot))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |s, _, _, cx| {
                    s.read_tray(Some((other.clone(), true)), cx);
                    if s.expanded {
                        s.toggle()
                    }
                    cx.notify()
                }),
            )
            .on_click(cx.listener(move |s, _, _, cx| {
                s.read_tray(Some((key.clone(), false)), cx);
                if s.expanded {
                    s.toggle()
                }
                cx.notify()
            }))
    }
    pub(super) fn dock_tray(&self, n: usize, cx: &mut Context<Self>) -> Div {
        let mut strip = row().gap(px(2.)).flex_shrink_0().when(n > 0, |s| {
            s.px(px(5.)).py(px(2.)).rounded(px(11.)).bg(rgb(0xe9ebf1))
        });
        for (i, item) in self.tools.trays.iter().take(n).enumerate() {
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
                        s.navigate(9, cx)
                    }
                    cx.notify()
                })),
        )
    }
    pub(super) fn tray_panel(&self, cx: &mut Context<Self>) -> Div {
        let (a, b, tint) = self.colors();
        let n = self.tools.trays.len();
        let pages = n.div_ceil(12).max(1);
        let mut body = col()
            .size_full()
            .gap(px(12.))
            .child(
                self.landscape().h(px(113.)).flex_shrink_0().child(
                    col()
                        .relative()
                        .size_full()
                        .p(px(20.))
                        .justify_center()
                        .gap(px(7.))
                        .child(bold(self.tr("System tray"), 27., TEXT))
                        .child(
                            row()
                                .gap(px(9.))
                                .child(div().size(px(7.)).bg(rgb(b)).rounded_full())
                                .child(bold(
                                    format!(
                                        "{n}  {}    /    {}  {}",
                                        self.tr("Live actions"),
                                        self.prefs.favorites.len(),
                                        self.tr("Pinned")
                                    ),
                                    13.,
                                    TEXT,
                                )),
                        ),
                ),
            )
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
                            .on_click(cx.listener(|s, _, _, cx| s.read_tray(None, cx))),
                    )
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
            body = body.child(label(self.tr("No controls exposed"), 14., DIM))
        }
        for y in 0..4 {
            let mut line = row().gap(px(10.)).items_stretch().flex_1().min_h_0();
            for x in 0..3 {
                let slot = y * 3 + x;
                let Some(item) = self.tools.trays.get(self.tools.tray_page * 12 + slot) else {
                    line = line.child(div().flex_1());
                    continue;
                };
                let title = item.label();
                let pinned = self.prefs.favorites.contains(&title);
                let subtitle = item
                    .name
                    .lines()
                    .nth(1)
                    .map(str::to_owned)
                    .unwrap_or_else(|| {
                        self.tr(if item.overflow {
                            "Overflow"
                        } else if pinned {
                            "Pinned"
                        } else {
                            "System tray"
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
                        .bg(gradient(if pinned { tint } else { CARD }, BG))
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
                                        .size(px(40.))
                                        .flex_shrink_0()
                                        .rounded(px(11.))
                                        .bg(rgb(0xe9ebf1))
                                        .justify_center()
                                        .child(self.tray_picture(item, slot, 24.)),
                                )
                                .child(
                                    col()
                                        .min_w_0()
                                        .flex_1()
                                        .gap(px(3.))
                                        .child(bold(title.clone(), 14., TEXT).truncate())
                                        .child(label(subtitle, 11., DIM).truncate()),
                                ),
                        )
                        .child(
                            button(("favorite", slot))
                                .size(px(32.))
                                .child(
                                    glyph(if pinned { "\u{e77a}" } else { "\u{e718}" })
                                        .text_color(rgb(if pinned { a } else { DIM })),
                                )
                                .on_click(cx.listener(move |s, _, _, cx| {
                                    s.prefs.favorites.retain(|v| *v != title);
                                    if !pinned {
                                        s.prefs.favorites.insert(0, title.clone());
                                        s.prefs.favorites.truncate(12)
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
        body.child(label(
            self.tr("Click to open · Right-click for menu · Pin for dock priority"),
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
                .child(bold(self.tr("Activity"), 22., TEXT))
                .child(div().flex_1())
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
                                s.read_replies(cx)
                            }
                        })),
                )
                .child(
                    button("sync")
                        .h(px(36.))
                        .px(px(13.))
                        .bg(rgb(CARD))
                        .child(label(self.tr("Read notifications"), 13., TEXT))
                        .on_click(cx.listener(|s, _, _, cx| s.sync_notices(None, cx))),
                )
                .child(
                    button("clear")
                        .h(px(36.))
                        .px(px(10.))
                        .child(label(self.tr("Clear all"), 13., DIM))
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.tools.targets.clear();
                            s.tools.reply = None;
                            s.tools.notices.clear();
                            s.tools.status.clear();
                            s.tools.clip_epoch += 1;
                            s.notifications.clear();
                            s.unread = false;
                            cx.notify()
                        })),
                ),
        );
        if !self.tools.status.is_empty() {
            body = body.child(label(self.tools.status.clone(), 13., b).truncate())
        }
        let mut feed = col()
            .id("messages")
            .flex_1()
            .min_w_0()
            .gap(px(9.))
            .overflow_y_scroll();
        for (i, target) in self.tools.targets.iter().enumerate() {
            let dest = target.clone();
            feed = feed.child(
                card()
                    .gap(px(7.))
                    .flex_shrink_0()
                    .child(bold(target.lines[0].clone(), 15., TEXT).truncate())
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
                    ),
            );
        }
        for item in &self.tools.notices {
            let id = item.id;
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
                            .on_click(cx.listener(move |s, _, _, cx| s.sync_notices(Some(id), cx))),
                    ),
            );
        }
        for (time, message) in &self.notifications {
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
        if self.tools.targets.is_empty()
            && self.tools.notices.is_empty()
            && self.notifications.is_empty()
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
                .child(bold(self.tr("Reply"), 19., a))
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
                .child(side),
        )
    }
}
