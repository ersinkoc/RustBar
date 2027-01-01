use super::*;
use std::collections::BTreeMap;

impl Bar {
    pub(super) fn notification_center(&self, cx: &mut Context<Self>) -> Div {
        let (a, b, tint) = self.colors();
        let state = &self.tools.center;
        let query = crate::model::normalize(&self.query);
        let mut sources = BTreeMap::<String, (String, usize)>::new();

        let data = if state.timeline && state.remember {
            &state.history
        } else {
            &self.tools.notices
        };
        let unread = data
            .iter()
            .filter(|n| !state.read.contains(&n.identity()))
            .count();
        for n in data {
            let hidden = state.hidden(n);

            let name = if n.app.is_empty() {
                self.tr("Notifications").into()
            } else {
                n.app.clone()
            };
            let group = sources.entry(n.source()).or_insert((name, 0));
            group.1 += usize::from(state.timeline || state.later == hidden)
        }
        let count = self
            .tools
            .notices
            .iter()
            .filter(|n| !state.hidden(n))
            .count()
            + self.notifications.len();
        let hidden_count = self.tools.notices.len() + self.notifications.len() - count;
        let mut sources: Vec<_> = sources.into_iter().collect();
        sources.sort_by_key(|(id, _)| {
            (
                !self.prefs.priority_sources.contains(id),
                std::cmp::Reverse(
                    data.iter()
                        .filter(|n| n.source() == *id)
                        .map(|n| n.created)
                        .max(),
                ),
            )
        });
        let dim = state.quiet();
        let top = self
            .landscape()
            .h(px(88.))
            .flex_shrink_0()
            .child(crate::art::filaments(a, b))
            .child(
                row()
                    .relative()
                    .size_full()
                    .gap(px(14.))
                    .px(px(20.))
                    .child(
                        col()
                            .flex_1()
                            .min_w_0()
                            .gap(px(5.))
                            .child(
                                bold(
                                    self.tr(if state.timeline {
                                        "Timeline"
                                    } else {
                                        "Notification center"
                                    }),
                                    23.,
                                    TEXT,
                                )
                                .truncate(),
                            )
                            .child(
                                label(
                                    if self.tools.status.is_empty() {
                                        self.tr("Read notifications to include Windows alerts")
                                            .to_owned()
                                    } else {
                                        self.tools.status.clone()
                                    },
                                    12.,
                                    TEXT,
                                )
                                .truncate(),
                            ),
                    )
                    .child(
                        button("quiet-hour")
                            .h(px(38.))
                            .rounded_full()
                            .px(px(12.))
                            .gap(px(6.))
                            .bg(rgba(if dim { 0x54396aec } else { 0x0b1021ee }))
                            .child(glyph("\u{e708}").text_color(rgb(IRIS)))
                            .child(bold(
                                if dim {
                                    format!(
                                        "{} · {} {}",
                                        self.tr("Quiet"),
                                        state
                                            .quiet_until
                                            .unwrap()
                                            .saturating_duration_since(Instant::now())
                                            .as_secs()
                                            .div_ceil(60),
                                        self.tr("min")
                                    )
                                } else {
                                    self.tr("Quiet for 1 hour").into()
                                },
                                12.,
                                TEXT,
                            ))
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.tools.center.quiet_until = (!s.tools.center.quiet())
                                    .then(|| Instant::now() + std::time::Duration::from_secs(3600));
                                s.tools.feed.silence();
                                s.last_notice = None;
                                s.unread = false;
                                cx.notify()
                            })),
                    )
                    .child(
                        button("dock-feed")
                            .h(px(38.))
                            .gap(px(6.))
                            .px(px(12.))
                            .rounded_full()
                            .bg(rgba(if self.tools.feed.enabled {
                                0x78edcf39
                            } else {
                                0x0b1021ee
                            }))
                            .child(
                                glyph("\u{e715}").text_color(rgb(if self.tools.feed.enabled {
                                    0x78edcf
                                } else {
                                    DIM
                                })),
                            )
                            .child(bold(
                                self.tr(if self.tools.feed.enabled {
                                    "Ticker on"
                                } else {
                                    "Dock ticker"
                                }),
                                12.,
                                TEXT,
                            ))
                            .on_click(cx.listener(|s, _, _, cx| {
                                let on = !s.tools.feed.enabled;
                                s.tools.feed.reset(on);
                                if on {
                                    s.poll_feed(cx)
                                }
                                cx.notify()
                            })),
                    )
                    .child(
                        button("center-live")
                            .h(px(38.))
                            .gap(px(7.))
                            .px(px(13.))
                            .rounded_full()
                            .bg(rgba(0x0b1021ee))
                            .child(div().rounded_full().size(px(7.)).bg(rgb(if state.live {
                                0x73efc1
                            } else {
                                DIM
                            })))
                            .child(bold(
                                self.tr("Live"),
                                12.,
                                if state.live { 0x73efc1 } else { TEXT },
                            ))
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.tools.center.live = !s.tools.center.live;
                                if s.tools.center.live {
                                    s.sync_notices(None, cx)
                                } else {
                                    s.tools.center.epoch = s.tools.center.epoch.wrapping_add(1);
                                    s.tools.center.refreshing = false;
                                }
                                cx.notify()
                            })),
                    )
                    .child(
                        row()
                            .w(relative(0.31))
                            .h(px(42.))
                            .px(px(14.))
                            .gap(px(9.))
                            .rounded(px(14.))
                            .bg(rgba(0x090d20e9))
                            .border_1()
                            .border_color(rgba(0xffffff3c))
                            .child(glyph("\u{e721}").text_color(rgb(a)))
                            .child(
                                label(
                                    if self.query.is_empty() {
                                        self.tr("Search notifications").to_owned()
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
                                    button("clear-notice-search")
                                        .size(px(25.))
                                        .child(glyph("\u{e711}"))
                                        .on_click(cx.listener(|s, _, _, cx| {
                                            s.query.clear();
                                            cx.notify()
                                        })),
                                )
                            }),
                    ),
            );
        let total = count + hidden_count;
        let mut rail = col().w(px(233.)).flex_shrink_0().gap(px(6.)).child(
            card()
                .relative()
                .overflow_hidden()
                .h(px(72.))
                .flex_shrink_0()
                .justify_center()
                .bg(gradient(0x28213d, 0x151b32))
                .child(crate::art::contours(b, 1))
                .child(
                    row()
                        .px(px(11.))
                        .gap(px(10.))
                        .child(
                            row()
                                .relative()
                                .size(px(58.))
                                .justify_center()
                                .child(crate::art::source_ring(
                                    [
                                        self.tools.notices.len() - hidden_count,
                                        hidden_count,
                                        self.notifications.len(),
                                    ],
                                    [a, IRIS, 0x70e2cc],
                                ))
                                .child(bold(total.to_string(), 19., TEXT)),
                        )
                        .child(
                            col()
                                .flex_1()
                                .gap(px(6.))
                                .child(bold(self.tr("Alert distribution"), 12., TEXT).truncate())
                                .child(label(
                                    format!("{}  /  {}", sources.len(), self.tr("Sources")),
                                    12.,
                                    DIM,
                                )),
                        ),
                ),
        );
        for (i, key, code, number) in [
            (0, "Inbox", "\u{e715}", count),
            (1, "Later", "\u{e823}", hidden_count),
            (
                2,
                "Timeline",
                "\u{e81c}",
                if state.remember {
                    state.history.len()
                } else {
                    self.tools.notices.len()
                },
            ),
        ] {
            let on = if i == 2 {
                state.timeline
            } else {
                !state.timeline && state.later == (i == 1)
            };
            rail = rail.child(
                button(("center-page", i as usize))
                    .w_full()
                    .h(px(32.))
                    .gap(px(10.))
                    .px(px(12.))
                    .bg(rgb(if on { tint } else { CARD }))
                    .child(glyph(code).text_color(rgb(if on { a } else { DIM })))
                    .child(bold(self.tr(key), 14., TEXT).flex_1())
                    .child(bold(number.to_string(), 13., if on { a } else { DIM }))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.tools.center.source = None;
                        s.tools.center.later = i == 1;
                        s.tools.center.timeline = i == 2;
                        s.tools.center.open = None;
                        cx.notify()
                    })),
            );
        }
        let mut apps = col()
            .id("notification-apps")
            .flex_1()
            .overflow_y_scroll()
            .gap(px(5.));
        for (i, (id, (name, n))) in sources.iter().enumerate() {
            let muted = state.muted.contains(id);
            let star = id.clone();
            let priority = self.prefs.priority_sources.contains(id);
            let selected = state.source.as_ref() == Some(id);
            let source = id.clone();
            let key = id.clone();
            apps = apps.child(
                row()
                    .h(px(35.))
                    .flex_shrink_0()
                    .rounded(px(10.))
                    .when(selected, |r| r.bg(rgb(ACTIVE)))
                    .child(
                        button(("filter-notice", i))
                            .flex_1()
                            .h_full()
                            .gap(px(9.))
                            .min_w_0()
                            .px(px(10.))
                            .child(
                                div()
                                    .rounded_full()
                                    .size(px(7.))
                                    .bg(rgb([a, b, IRIS, 0x7cead0][i % 4])),
                            )
                            .child(label(name.clone(), 13., TEXT).flex_1().truncate())
                            .child(label(n.to_string(), 12., DIM))
                            .on_click(cx.listener(move |s, _, _, cx| {
                                s.tools.center.source =
                                    if selected { None } else { Some(source.clone()) };
                                cx.notify()
                            })),
                    )
                    .child(
                        button(("prioritize", i))
                            .size(px(25.))
                            .child(
                                glyph(if priority { "\u{e735}" } else { "\u{e734}" })
                                    .text_color(rgb(if priority { 0xffcf82 } else { DIM })),
                            )
                            .on_click(cx.listener(move |s, _, _, cx| {
                                if !s.prefs.priority_sources.remove(&star) {
                                    s.prefs.priority_sources.insert(star.clone());
                                }
                                s.save();
                                cx.notify()
                            })),
                    )
                    .child(
                        button(("mute-source", i))
                            .size(px(30.))
                            .child(
                                glyph(if muted { "\u{e7ed}" } else { "\u{ea8f}" })
                                    .text_color(rgb(if muted { a } else { DIM })),
                            )
                            .on_click(cx.listener(move |s, _, _, cx| {
                                if !s.tools.center.muted.remove(&key) {
                                    s.tools.center.muted.insert(key.clone());
                                }
                                s.tools.center.source = None;
                                cx.notify()
                            })),
                    ),
            );
        }
        rail = rail
            .child(bold(self.tr("Sources"), 12., DIM).mt(px(7.)).ml(px(9.)))
            .child(apps)
            .when(!state.muted.is_empty(), |r| {
                r.child(
                    button("unmute-all")
                        .h(px(31.))
                        .bg(rgb(CARD))
                        .child(label(self.tr("Unmute all"), 12., a))
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.tools.center.muted.clear();
                            cx.notify()
                        })),
                )
            });
        let mut feed = col()
            .id((
                "center-feed",
                if state.timeline {
                    2usize
                } else {
                    usize::from(state.later)
                },
            ))
            .flex_1()
            .min_w_0()
            .min_h_0()
            .gap(px(6.))
            .overflow_y_scroll();
        let mut visible = 0;
        let mut groups = Vec::new();
        if state.timeline {
            let mut rows: Vec<_> = data.iter().filter(|n| state.accepts(n, &query)).collect();
            rows.sort_by_key(|n| std::cmp::Reverse(n.created));
            for n in rows {
                groups.push((n.source(), n.app.clone(), vec![n]))
            }
        } else {
            for (id, (name, _)) in &sources {
                let mut entries: Vec<_> = data
                    .iter()
                    .filter(|n| n.source() == *id && state.accepts(n, &query))
                    .collect();
                entries.sort_by_key(|n| std::cmp::Reverse(n.created));
                if !entries.is_empty() {
                    groups.push((id.clone(), name.clone(), entries))
                }
            }
        }
        for (i, (group, name, items)) in groups.iter().enumerate() {
            let priority = self.prefs.priority_sources.contains(group);
            let ink = if priority {
                0xffcd88
            } else {
                [a, b, IRIS, 0x7cead0]
                    [sources.iter().position(|(id, _)| id == group).unwrap_or(i) % 4]
            };
            let muted = state.muted.contains(group);
            let source = group.clone();
            let collapsed = state.collapsed.contains(group);
            visible += items.len();
            if !state.timeline {
                feed = feed.child(
                    row()
                        .h(px(24.))
                        .flex_shrink_0()
                        .gap(px(8.))
                        .child(
                            button(("collapse-app", i))
                                .h_full()
                                .flex_1()
                                .min_w_0()
                                .justify_start()
                                .gap(px(9.))
                                .px(px(6.))
                                .child(
                                    glyph(if collapsed { "\u{e76c}" } else { "\u{e70d}" })
                                        .text_size(px(11.))
                                        .text_color(rgb(ink)),
                                )
                                .when(priority, |r| {
                                    r.child(
                                        glyph("\u{e735}").text_size(px(11.)).text_color(rgb(ink)),
                                    )
                                })
                                .child(bold(name.clone(), 14., ink).truncate())
                                .child(label(items.len().to_string(), 12., DIM))
                                .on_click(cx.listener(move |s, _, _, cx| {
                                    if !s.tools.center.collapsed.remove(&source) {
                                        s.tools.center.collapsed.insert(source.clone());
                                    }
                                    cx.notify()
                                })),
                        )
                        .when(muted, |r| r.child(label(self.tr("Muted"), 12., DIM))),
                );
                if collapsed && query.is_empty() {
                    continue;
                }
            }
            for &n in items {
                let key = n.identity();
                let id = if state.timeline { i } else { n.id as usize };
                let read = state.read.contains(&key);
                let read_key = key.clone();
                let active = self
                    .tools
                    .notices
                    .iter()
                    .any(|v| v.identity() == key && v.message == n.message);
                let target = n.clone();
                let identity = key.clone();
                let app = n.app_id.clone();
                let source = group.clone();
                let source_label = name
                    .chars()
                    .next()
                    .unwrap_or('?')
                    .to_uppercase()
                    .to_string();
                let wait = state.snoozed.get(&key).map(|until| {
                    until
                        .saturating_duration_since(Instant::now())
                        .as_secs()
                        .div_ceil(60)
                });
                let expanded = state.open.as_ref() == Some(&key);
                let open = key.clone();
                let elapsed = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs() as i64
                    + 11644473600
                    - n.created / 10_000_000;
                let age = match elapsed {
                    ..60 => self.tr("Just now").to_owned(),
                    60..3600 => format!("{} {}", elapsed / 60, self.tr("min")),
                    3600..86400 => format!("{} {}", elapsed / 3600, self.tr("hr")),
                    _ => format!("{} {}", elapsed / 86400, self.tr("day")),
                };
                let mut tile = row()
                    .relative()
                    .gap(px(10.))
                    .px(px(12.))
                    .py(px(if state.timeline { 3. } else { 6. }))
                    .min_h(px(if state.timeline { 47. } else { 53. }))
                    .flex_shrink_0()
                    .rounded(px(14.))
                    .border_1()
                    .border_color(rgba((ink << 8) | if expanded { 140 } else { 46 }))
                    .bg(gradient(
                        if expanded {
                            super::motion::blend(BG, ink, 0.28)
                        } else if read {
                            0x15192c
                        } else {
                            super::motion::blend(BG, ink, 0.15)
                        },
                        0x101421,
                    ))
                    .when(expanded || priority, |r| {
                        r.child(crate::art::contours(ink, i))
                    })
                    .when(state.timeline, |r| {
                        r.child(
                            div()
                                .absolute()
                                .left_0()
                                .top(px(12.))
                                .bottom(px(12.))
                                .rounded_full()
                                .w(px(3.))
                                .bg(rgb(ink)),
                        )
                    })
                    .when(state.timeline, |r| {
                        r.child(
                            col()
                                .w(px(87.))
                                .gap(px(4.))
                                .child(bold(name.clone(), 12., ink).truncate())
                                .child(label(age.clone(), 11., DIM)),
                        )
                    })
                    .child(
                        button(("mark-notice", id))
                            .size(px(17.))
                            .child(
                                div()
                                    .rounded_full()
                                    .size(px(8.))
                                    .border_1()
                                    .border_color(rgb(ink))
                                    .when(!read, |d| d.bg(rgb(ink))),
                            )
                            .on_click(cx.listener(move |s, _, _, cx| {
                                if !s.tools.center.read.remove(&read_key) {
                                    s.tools.center.read.insert(read_key.clone());
                                }
                                cx.notify()
                            })),
                    )
                    .child(
                        row()
                            .size(px(31.))
                            .flex_shrink_0()
                            .justify_center()
                            .rounded(px(12.))
                            .bg(rgba((ink << 8) | 32))
                            .child(bold(source_label, 17., ink)),
                    )
                    .child(
                        div()
                            .id(("expand-notice", id))
                            .cursor_pointer()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(14.))
                            .text_color(rgb(TEXT))
                            .when(!expanded, |d| d.truncate())
                            .child(if expanded {
                                let (title, detail) =
                                    n.message.split_once("  ·  ").unwrap_or((&n.message, ""));
                                col()
                                    .gap(px(5.))
                                    .py(px(5.))
                                    .child(bold(title.to_string(), 16., ink))
                                    .child(detail.to_string())
                                    .into_any_element()
                            } else {
                                div().truncate().child(n.message.clone()).into_any_element()
                            })
                            .on_click(cx.listener(move |s, _, _, cx| {
                                if !s.tools.center.unread_only {
                                    s.tools.center.read.insert(open.clone());
                                }
                                s.tools.center.open =
                                    if expanded { None } else { Some(open.clone()) };
                                cx.notify()
                            })),
                    )
                    .child(label(
                        if n.created > 0 && !state.timeline {
                            age
                        } else {
                            String::new()
                        },
                        11.,
                        DIM,
                    ))
                    .when(expanded && active, |r| {
                        r.child(
                            button(("direct-reply", id))
                                .h(px(29.))
                                .rounded_full()
                                .bg(rgb(ink))
                                .px(px(10.))
                                .child(bold(self.tr("Reply"), 12., BG))
                                .on_click(cx.listener(move |s, _, _, cx| {
                                    s.reply_from_notice(target.clone(), cx)
                                })),
                        )
                    })
                    .when(!state.timeline, |r| {
                        r.child(
                            button(("defer-notice", id))
                                .when_some(wait, |d, m| d.child(label(format!("{m}m"), 11., DIM)))
                                .h(px(29.))
                                .px(px(9.))
                                .gap(px(6.))
                                .bg(rgba((ink << 8) | 24))
                                .child(
                                    glyph(if state.later { "\u{e72c}" } else { "\u{e823}" })
                                        .text_size(px(13.))
                                        .text_color(rgb(ink)),
                                )
                                .child(label(
                                    if state.later {
                                        self.tr("Restore")
                                    } else {
                                        self.tr("15 min")
                                    },
                                    12.,
                                    ink,
                                ))
                                .on_click(cx.listener(move |s, _, _, cx| {
                                    if s.tools.center.later {
                                        s.tools.center.muted.remove(&source);
                                        s.tools.center.snoozed.remove(&key);
                                    } else {
                                        s.tools.center.defer(key.clone(), Instant::now())
                                    }
                                    cx.notify()
                                })),
                        )
                    });
                if active && !app.is_empty() {
                    tile = tile
                        .child(
                            button(("center-open", id))
                                .size(px(28.))
                                .child(glyph("\u{e8a7}"))
                                .on_click(cx.listener(move |s, _, _, cx| {
                                    if crate::integrations::activate(&app) {
                                        s.toggle()
                                    } else {
                                        s.tools.status = s.tr("Could not launch this app").into()
                                    }
                                    cx.notify()
                                })),
                        )
                        .child(
                            button(("center-dismiss", id))
                                .size(px(28.))
                                .child(glyph("\u{e711}").text_color(rgb(DIM)))
                                .on_click(cx.listener(move |s, _, _, cx| {
                                    s.sync_notices(Some(identity.clone()), cx)
                                })),
                        );
                }
                feed = feed.child(if self.motion_allowed() {
                    tile.with_animation(
                        ("notice-tile", id),
                        Animation::new(std::time::Duration::from_millis(440)),
                        |d, t| {
                            let f = crate::dynamics::entrance(t);
                            d.left(px(18. * (1. - f))).opacity(f.clamp(0., 1.))
                        },
                    )
                    .into_any_element()
                } else {
                    tile.into_any_element()
                });
            }
        }
        if !state.timeline && !state.later && !state.unread_only && state.source.is_none() {
            for (time, message) in &self.notifications {
                if !crate::model::normalize(&format!("RustBar {message}")).contains(&query) {
                    continue;
                }
                visible += 1;
                feed = feed.child(
                    row()
                        .flex_shrink_0()
                        .h(px(48.))
                        .gap(px(12.))
                        .px(px(14.))
                        .rounded(px(12.))
                        .bg(rgb(CARD))
                        .child(bold("RustBar", 12., a))
                        .child(label(message.clone(), 13., TEXT).flex_1().truncate())
                        .child(label(time.clone(), 12., DIM)),
                );
            }
        }
        if visible == 0 {
            feed = feed.child(
                col()
                    .items_center()
                    .justify_center()
                    .flex_1()
                    .gap(px(14.))
                    .rounded(px(18.))
                    .bg(gradient(0x201e38, BG))
                    .child(
                        row()
                            .size(px(64.))
                            .justify_center()
                            .rounded_full()
                            .bg(rgb(tint))
                            .child(glyph("\u{e73e}").text_size(px(30.)).text_color(rgb(a))),
                    )
                    .child(bold(
                        self.tr(if query.is_empty() {
                            "All caught up"
                        } else {
                            "No matches"
                        }),
                        20.,
                        TEXT,
                    )),
            )
        }
        col()
            .flex_1()
            .min_h_0()
            .gap(px(13.))
            .child(top)
            .when_some(state.issue, |panel, issue| {
                use crate::center::Issue::*;
                let (color, symbol) = match issue {
                    Denied => (0xffa58d, "\u{e72e}"),
                    Disabled => (0xffcd86, "\u{e7ed}"),
                    Missing => (0x91ceff, "\u{e895}"),
                    Unsupported => (0xcab2ff, "\u{e97a}"),
                };
                let (title, details) = issue.copy();
                panel.child(
                    row()
                        .flex_shrink_0()
                        .gap(px(14.))
                        .px(px(18.))
                        .py(px(12.))
                        .rounded(px(18.))
                        .bg(rgba((color << 8) | 0x15))
                        .border_1()
                        .border_color(rgba((color << 8) | 0x53))
                        .child(
                            row()
                                .justify_center()
                                .size(px(38.))
                                .rounded_full()
                                .bg(rgba((color << 8) | 0x19))
                                .child(glyph(symbol).text_color(rgb(color))),
                        )
                        .child(
                            col()
                                .flex_1()
                                .gap(px(3.))
                                .child(bold(self.tr(title), 14., color))
                                .child(label(self.tr(details), 12., TEXT)),
                        )
                        .when(matches!(issue, Denied | Disabled), |r| {
                            r.child(
                                button("notification-settings")
                                    .h(px(32.))
                                    .gap(px(7.))
                                    .px(px(12.))
                                    .rounded_full()
                                    .bg(rgba((color << 8) | 0x18))
                                    .child(bold(self.tr("Settings"), 12., color))
                                    .child(glyph("\u{e8a7}").text_color(rgb(color)))
                                    .on_click(cx.listener(move |_, _, _, _| {
                                        let uri = if issue == Denied {
                                            "ms-settings:privacy-notifications"
                                        } else {
                                            "ms-settings:notifications"
                                        };
                                        crate::integrations::open(std::path::Path::new(uri));
                                    })),
                            )
                        })
                        .child(
                            button("dismiss-hint")
                                .size(px(32.))
                                .justify_center()
                                .rounded_full()
                                .child(glyph("\u{e711}"))
                                .on_click(cx.listener(|s, _, _, cx| {
                                    s.tools.center.issue = None;
                                    s.tools.status.clear();
                                    cx.notify()
                                })),
                        ),
                )
            })
            .child(
                row()
                    .items_stretch()
                    .gap(px(15.))
                    .flex_1()
                    .min_h_0()
                    .child(rail)
                    .child(
                        col()
                            .flex_1()
                            .min_w_0()
                            .gap(px(7.))
                            .child(
                                row()
                                    .h(px(32.))
                                    .gap(px(8.))
                                    .flex_shrink_0()
                                    .child(
                                        button("filter-unread")
                                            .px(px(12.))
                                            .h_full()
                                            .rounded_full()
                                            .gap(px(7.))
                                            .bg(rgb(if state.unread_only { tint } else { CARD }))
                                            .child(div().size(px(7.)).rounded_full().bg(rgb(a)))
                                            .child(bold(
                                                format!("{}  {unread}", self.tr("Unread")),
                                                12.,
                                                a,
                                            ))
                                            .on_click(cx.listener(|s, _, _, cx| {
                                                s.tools.center.unread_only =
                                                    !s.tools.center.unread_only;
                                                cx.notify()
                                            })),
                                    )
                                    .child(
                                        button("read-all")
                                            .h_full()
                                            .px(px(9.))
                                            .gap(px(5.))
                                            .child(glyph("\u{e73e}").text_color(rgb(DIM)))
                                            .child(label(self.tr("Mark all read"), 12., DIM))
                                            .on_click(cx.listener(|s, _, _, cx| {
                                                let center = &mut s.tools.center;
                                                let data = if center.timeline && center.remember {
                                                    &center.history
                                                } else {
                                                    &s.tools.notices
                                                };
                                                center
                                                    .read
                                                    .extend(data.iter().map(
                                                        crate::integrations::Notice::identity,
                                                    ));
                                                cx.notify()
                                            })),
                                    )
                                    .child(div().flex_1())
                                    .child(
                                        button("session-history")
                                            .rounded_full()
                                            .h_full()
                                            .gap(px(6.))
                                            .px(px(11.))
                                            .bg(rgb(CARD))
                                            .child(
                                                glyph(if state.remember {
                                                    "\u{e73d}"
                                                } else {
                                                    "\u{e739}"
                                                })
                                                .text_color(rgb(if state.remember {
                                                    0x81edcf
                                                } else {
                                                    DIM
                                                })),
                                            )
                                            .child(label(self.tr("Session history"), 12., TEXT))
                                            .on_click(cx.listener(|s, _, _, cx| {
                                                s.tools.center.toggle_history(&s.tools.notices);
                                                s.tools.center.source = None;
                                                cx.notify()
                                            })),
                                    ),
                            )
                            .child(feed),
                    ),
            )
            .child(
                label(
                    self.tr("15 min and mute affect RustBar only · × dismisses a Windows alert"),
                    12.,
                    DIM,
                )
                .truncate(),
            )
    }
}
