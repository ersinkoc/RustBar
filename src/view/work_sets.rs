use super::*;
use crate::work_sets::{self, Set};
const MINT: u32 = 0x81f1cf;
const SKY: u32 = 0x90caff;
const TONES: [u32; 5] = [MINT, IRIS, SKY, 0xffb594, 0xffa4c4];

fn map(set: &Set, monitor: usize) -> Div {
    let mut layer = div()
        .relative()
        .flex_1()
        .h_full()
        .rounded(px(11.))
        .border_1()
        .border_color(rgba(0xffffff42))
        .bg(rgba(0x080c1cdf))
        .overflow_hidden();
    for (i, s) in set
        .seats
        .iter()
        .enumerate()
        .rev()
        .filter(|(_, s)| s.monitor == monitor)
    {
        let [l, t, r, b] = s.rect.map(|n| n.clamp(0., 1.));
        let ink = TONES[i % TONES.len()];
        layer =
            layer.child(
                div()
                    .absolute()
                    .left(relative(l))
                    .top(relative(t))
                    .w(relative((r - l).max(0.)))
                    .h(relative((b - t).max(0.)))
                    .p(px(3.))
                    .child(
                        col()
                            .size_full()
                            .overflow_hidden()
                            .rounded(px(7.))
                            .border_1()
                            .border_color(rgba((ink << 8) | 143))
                            .bg(gradient(
                                super::motion::blend(BG, ink, 0.44),
                                super::motion::blend(BG, ink, 0.12),
                            ))
                            .child(
                                row()
                                    .h(px(15.))
                                    .gap(px(3.))
                                    .px(px(6.))
                                    .bg(rgba((ink << 8) | 22))
                                    .children((0..3).map(move |_| {
                                        div().rounded_full().size(px(4.)).bg(rgb(ink))
                                    })),
                            )
                            .child(row().flex_1().justify_center().child(bold(
                                format!("{:02}", i + 1),
                                12.,
                                ink,
                            ))),
                    ),
            )
    }
    layer
}
impl Bar {
    pub(super) fn work_sets_panel(&self, cx: &mut Context<Self>) -> Div {
        let lib = &self.tools.sets;
        let sets = &self.prefs.work_sets;
        let editing = lib.editing.is_some();
        let active = sets.get(lib.selected);
        let color = TONES[lib.selected % TONES.len()];
        let header = row()
            .gap(px(10.))
            .h(px(43.))
            .flex_shrink_0()
            .child(bold(self.tr("Work Sets"), 25., TEXT))
            .child(label(
                format!("{} / {}", sets.len(), work_sets::LIMIT),
                13.,
                DIM,
            ))
            .child(div().flex_1())
            .child(
                button("set-overview")
                    .px(px(12.))
                    .h(px(34.))
                    .gap(px(7.))
                    .bg(rgb(LINE))
                    .child(glyph("\u{e8a9}"))
                    .child(label(self.tr("Overview"), 13., TEXT))
                    .on_click(cx.listener(|bar, _, _, cx| bar.navigate(13, cx))),
            )
            .when(
                !lib.restoring && !editing && sets.len() < work_sets::LIMIT,
                |r| {
                    r.child(
                        button("new-set")
                            .gap(px(6.))
                            .rounded(px(12.))
                            .h(px(36.))
                            .px(px(14.))
                            .bg(gradient(MINT, SKY))
                            .child(glyph("\u{e710}").text_color(rgb(BG)))
                            .child(bold(self.tr("New set"), 13., BG))
                            .on_click(cx.listener(|s, _, _, cx| s.edit_set(true, cx))),
                    )
                },
            );
        let mut rail = col()
            .id("set-rail")
            .w(relative(0.27))
            .h_full()
            .overflow_y_scroll()
            .gap(px(10.));
        for (i, set) in sets.iter().enumerate() {
            let ink = TONES[i % 5];
            let on = i == lib.selected;
            rail = rail.child(
                button(("work-slot", i))
                    .relative()
                    .w_full()
                    .h(px(115.))
                    .flex_shrink_0()
                    .flex_col()
                    .items_stretch()
                    .justify_between()
                    .p(px(14.))
                    .rounded(px(16.))
                    .overflow_hidden()
                    .border_1()
                    .border_color(rgba((ink << 8) | if on { 220 } else { 65 }))
                    .bg(rgb(0x151b33))
                    .child(self.landscape_tile(i, ink))
                    .child(
                        row()
                            .relative()
                            .justify_between()
                            .child(
                                row()
                                    .rounded_full()
                                    .bg(rgba(0x101426de))
                                    .h(px(24.))
                                    .px(px(9.))
                                    .child(bold(format!("{:02}", i + 1), 12., ink)),
                            )
                            .when(on, |r| r.child(glyph("\u{e73e}").text_color(rgb(ink)))),
                    )
                    .child(
                        col()
                            .relative()
                            .gap(px(2.))
                            .child(bold(set.name.clone(), 17., TEXT).truncate())
                            .child(
                                label(
                                    format!(
                                        "{} {}   ·   {} {}",
                                        set.paths().len(),
                                        self.tr("apps"),
                                        set.seats.len(),
                                        self.tr("windows")
                                    ),
                                    12.,
                                    ink,
                                )
                                .truncate(),
                            ),
                    )
                    .on_click(cx.listener(move |bar, _, _, cx| {
                        if !bar.tools.sets.restoring && !editing {
                            bar.tools.sets.choose(i);
                            cx.notify()
                        }
                    })),
            )
        }
        let body = if editing {
            self.set_editor(cx)
        } else if let Some(set) = active {
            self.set_detail(set, color, cx)
        } else {
            self.landscape().flex_1().child(
                col()
                    .relative()
                    .size_full()
                    .p(px(32.))
                    .justify_center()
                    .gap(px(14.))
                    .child(glyph("\u{e8b7}").text_size(px(40.)).text_color(rgb(MINT)))
                    .child(bold(self.tr("Save your workspace"), 28., TEXT))
                    .child(label(
                        self.tr("Choose visible windows and return to their layout later."),
                        14.,
                        TEXT,
                    ))
                    .child(
                        button("capture-first")
                            .w(px(150.))
                            .h(px(39.))
                            .rounded_full()
                            .bg(rgb(MINT))
                            .child(bold(self.tr("New set"), 14., BG))
                            .on_click(cx.listener(|bar, _, _, cx| bar.edit_set(true, cx))),
                    ),
            )
        };
        col().size_full().gap(px(13.)).child(header).child(
            row()
                .flex_1()
                .min_h_0()
                .gap(px(15.))
                .items_stretch()
                .when(!sets.is_empty(), |r| r.child(rail))
                .child(body),
        )
    }
    fn set_editor(&self, cx: &mut Context<Self>) -> Div {
        let lib = &self.tools.sets;
        let name = lib.editing.clone().unwrap_or_default();
        let new = lib.selected >= self.prefs.work_sets.len();
        let mut list = col()
            .id("visible-list")
            .overflow_y_scroll()
            .min_h_0()
            .flex_1()
            .gap(px(5.));
        let mut count = 0;
        for t in self.state.tasks.iter().filter(|t| work_sets::eligible(t)) {
            let id = (t.id, t.pid);
            let on = !lib.omit.contains(&id);
            count += usize::from(on);
            list =
                list.child(
                    button(("work-select", t.id as usize))
                        .h(px(43.))
                        .flex_shrink_0()
                        .gap(px(10.))
                        .px(px(12.))
                        .justify_start()
                        .bg(rgba(if on { 0x77edc817 } else { 0xffffff08 }))
                        .child(
                            glyph(if on { "\u{e73a}" } else { "\u{e739}" })
                                .text_color(rgb(if on { MINT } else { DIM })),
                        )
                        .child(bold(t.name.clone(), 13., TEXT))
                        .child(label(t.title.clone(), 12., DIM).flex_1().truncate())
                        .on_click(cx.listener(move |bar, _, _, cx| {
                            let omit = &mut bar.tools.sets.omit;
                            if !omit.remove(&id) {
                                omit.insert(id);
                            }
                            cx.notify()
                        })),
                )
        }

        col()
            .flex_1()
            .min_w_0()
            .gap(px(12.))
            .child(
                row()
                    .gap(px(8.))
                    .h(px(50.))
                    .rounded(px(13.))
                    .border_1()
                    .border_color(rgb(MINT))
                    .px(px(15.))
                    .bg(rgb(CARD))
                    .child(glyph("\u{e70f}"))
                    .child(
                        bold(
                            if name.is_empty() {
                                self.tr("Type a set name").to_owned()
                            } else {
                                format!("{name}│")
                            },
                            17.,
                            TEXT,
                        )
                        .flex_1()
                        .truncate(),
                    )
                    .child(label(format!("{count} / 24"), 13., MINT)),
            )
            .child(
                row()
                    .gap(px(12.))
                    .child(label(self.tr("Visible windows"), 14., DIM).flex_1())
                    .child(
                        button("select-all")
                            .h(px(28.))
                            .px(px(10.))
                            .child(bold(self.tr("Select all"), 12., SKY))
                            .on_click(cx.listener(|bar, _, _, cx| {
                                bar.tools.sets.omit.clear();
                                cx.notify()
                            })),
                    )
                    .child(
                        button("clear-all")
                            .h(px(28.))
                            .px(px(10.))
                            .child(bold(self.tr("Clear"), 12., SKY))
                            .on_click(cx.listener(|bar, _, _, cx| {
                                bar.tools.sets.omit =
                                    bar.state.tasks.iter().map(|t| (t.id, t.pid)).collect();
                                cx.notify()
                            })),
                    ),
            )
            .child(list)
            .child(
                row()
                    .gap(px(8.))
                    .child(
                        button("cancel-set")
                            .h(px(36.))
                            .px(px(12.))
                            .child(label(self.tr("Cancel"), 13., TEXT))
                            .on_click(cx.listener(|bar, _, _, cx| {
                                let i = bar
                                    .tools
                                    .sets
                                    .selected
                                    .min(bar.prefs.work_sets.len().saturating_sub(1));
                                bar.tools.sets.choose(i);
                                cx.notify()
                            })),
                    )
                    .child(div().flex_1())
                    .when(!new, |r| {
                        r.child(
                            button("rename-set")
                                .px(px(11.))
                                .h(px(36.))
                                .bg(rgb(LINE))
                                .child(label(self.tr("Rename only"), 13., TEXT))
                                .on_click(cx.listener(|bar, _, _, cx| bar.save_set(false, cx))),
                        )
                    })
                    .child(
                        button("save-set")
                            .px(px(14.))
                            .h(px(36.))
                            .bg(rgb(MINT))
                            .child(bold(
                                self.tr(if new { "Save set" } else { "Replace layout" }),
                                13.,
                                BG,
                            ))
                            .on_click(cx.listener(|bar, _, _, cx| bar.save_set(true, cx))),
                    ),
            )
    }
    fn set_detail(&self, set: &Set, color: u32, cx: &mut Context<Self>) -> Div {
        let lib = &self.tools.sets;
        let monitors = set.monitors();
        let mut screens = row()
            .id("map-strip")
            .w_full()
            .h(px(132.))
            .gap(px(14.))
            .overflow_x_scroll();
        for &n in &monitors {
            screens = screens.child(
                col()
                    .flex_1()
                    .min_w(px(144.))
                    .h_full()
                    .gap(px(5.))
                    .child(map(set, n).min_h_0())
                    .child(
                        row()
                            .justify_center()
                            .gap(px(7.))
                            .child(glyph("\u{e7f4}").text_size(px(12.)).text_color(rgb(DIM)))
                            .child(label(
                                format!("{} {}", self.tr("Display"), n.saturating_add(1)),
                                12.,
                                TEXT,
                            )),
                    ),
            )
        }
        let banner = col()
            .relative()
            .flex_shrink_0()
            .rounded(px(18.))
            .overflow_hidden()
            .bg(rgb(CARD))
            .p(px(18.))
            .gap(px(14.))
            .child(self.panorama(lib.selected % 4))
            .child(
                row()
                    .relative()
                    .h(px(42.))
                    .gap(px(8.))
                    .child(bold(set.name.clone(), 24., TEXT).flex_1().truncate())
                    .child(
                        button("edit-work-set")
                            .size(px(35.))
                            .rounded_full()
                            .bg(rgba(0x0b1021c9))
                            .child(glyph("\u{e70f}"))
                            .on_click(cx.listener(|bar, _, _, cx| bar.edit_set(false, cx))),
                    )
                    .child(
                        button("restore-work-set")
                            .h(px(38.))
                            .px(px(16.))
                            .rounded_full()
                            .gap(px(7.))
                            .bg(gradient(color, SKY))
                            .child(
                                glyph(if lib.restoring {
                                    "\u{e711}"
                                } else {
                                    "\u{e768}"
                                })
                                .text_color(rgb(BG)),
                            )
                            .child(bold(
                                self.tr(if lib.restoring {
                                    "Cancel"
                                } else {
                                    "Restore set"
                                }),
                                13.,
                                BG,
                            ))
                            .on_click(cx.listener(|bar, _, _, cx| {
                                if bar.tools.sets.restoring {
                                    bar.tools.sets.cancel();
                                    cx.notify()
                                } else {
                                    bar.restore_set(cx)
                                }
                            })),
                    ),
            )
            .child(screens.relative());
        let missing = set.missing(&self.state.tasks);
        let mut list = col()
            .id("set-windows")
            .flex_1()
            .min_h_0()
            .gap(px(5.))
            .overflow_y_scroll();
        for (i, seat) in set.seats.iter().enumerate() {
            let ink = TONES[i % 5];
            let absent = if lib.demo {
                work_sets::label(&seat.path) == "Gallery"
            } else {
                missing.contains(&seat.path.as_str())
            };
            let name = work_sets::label(&seat.path);
            list = list.child(
                row()
                    .h(px(43.))
                    .flex_shrink_0()
                    .rounded(px(12.))
                    .gap(px(12.))
                    .px(px(12.))
                    .bg(rgba(0xffffff0b))
                    .child(bold(format!("{:02}", i + 1), 13., ink).font_family("Cascadia Mono"))
                    .child(
                        bold(name.to_owned(), 14., TEXT)
                            .min_w_0()
                            .flex_1()
                            .truncate(),
                    )
                    .child(label(
                        format!("{} {}", self.tr("Display"), seat.monitor.saturating_add(1)),
                        12.,
                        DIM,
                    ))
                    .child(
                        row()
                            .w(px(108.))
                            .gap(px(6.))
                            .justify_center()
                            .child(div().rounded_full().size(px(6.)).bg(rgb(if absent {
                                0xffbf89
                            } else {
                                MINT
                            })))
                            .child(label(
                                self.tr(if absent { "Will launch" } else { "Running" }),
                                12.,
                                if absent { 0xffbf89 } else { MINT },
                            )),
                    ),
            )
        }
        let status = if lib.restoring {
            self.tr("Waiting for windows").to_owned()
        } else if let Some((placed, started, missing)) = lib.result {
            format!(
                "{} {placed}   ·   {} {started}   ·   {} {missing}",
                self.tr("Windows matched"),
                self.tr("Started"),
                self.tr("Unmatched")
            )
        } else {
            self.tr("Only missing apps will start.").to_owned()
        };
        col()
            .flex_1()
            .min_w_0()
            .gap(px(10.))
            .child(banner)
            .child(list)
            .child(
                row()
                    .h(px(32.))
                    .gap(px(8.))
                    .child(label(status, 13., DIM).flex_1().truncate())
                    .child(
                        button("remove-set")
                            .h_full()
                            .gap(px(7.))
                            .px(px(9.))
                            .child(glyph("\u{e74d}").text_color(rgb(0xffadbc)))
                            .child(label(
                                self.tr(if lib.removing {
                                    "Confirm removal"
                                } else {
                                    "Remove set"
                                }),
                                12.,
                                0xffadbc,
                            ))
                            .on_click(cx.listener(|bar, _, _, cx| bar.remove_set(cx))),
                    ),
            )
    }
}
