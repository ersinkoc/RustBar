use super::studio::action;
use super::*;
const MINT: u32 = 0x75edcb;
const PEACH: u32 = 0xffac86;
const BLUE: u32 = 0x85baff;

impl Bar {
    pub(super) fn pull_grip(&self) -> Stateful<Div> {
        let id = self.id;
        let top = self.top;
        button("pull-desktop")
            .relative()
            .cursor_ns_resize()
            .w(px(25.))
            .h(px(38.))
            .rounded_full()
            .flex_shrink_0()
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, w, _| {
                        let scale = w.scale_factor();
                        let at = |v: Pixels| (f32::from(v) * scale).round() as i32;
                        crate::pull::grip(
                            id,
                            windows::Win32::Foundation::RECT {
                                left: at(bounds.origin.x),
                                top: at(bounds.origin.y),
                                right: at(bounds.origin.x + bounds.size.width),
                                bottom: at(bounds.origin.y + bounds.size.height),
                            },
                            top,
                            scale,
                        );
                    },
                )
                .absolute()
                .inset_0(),
            )
            .child(
                col()
                    .gap(px(3.))
                    .items_center()
                    .child(
                        glyph(if top { "\u{e70d}" } else { "\u{e70e}" })
                            .text_size(px(11.))
                            .text_color(rgb(MINT)),
                    )
                    .child(div().rounded_full().w(px(14.)).h(px(2.)).bg(rgb(DIM)))
                    .child(div().rounded_full().w(px(9.)).h(px(2.)).bg(rgb(DIM))),
            )
    }
    pub(super) fn recent_chip(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        button("recent-chip")
            .h(px(32.))
            .gap(px(5.))
            .rounded_full()
            .px(px(9.))
            .bg(rgba(0x71edcd28))
            .child(glyph("\u{e8b7}").text_color(rgb(MINT)))
            .child(bold(self.tools.recent.files.len().to_string(), 12., MINT))
            .on_click(cx.listener(|bar, _, _, cx| {
                bar.navigate(6, cx);
                bar.tools.show_recent = true;
                cx.notify()
            }))
    }
    pub(super) fn recent_panel(&self, cx: &mut Context<Self>) -> Div {
        let shelf = &self.tools.recent;
        let on = self.prefs.dynamic_shelf;
        let header = row()
            .gap(px(12.))
            .h(px(36.))
            .child(
                button("files-back")
                    .rounded_full()
                    .size(px(34.))
                    .bg(rgb(CARD))
                    .child(glyph("\u{e72b}"))
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.tools.show_recent = false;
                        cx.notify()
                    })),
            )
            .child(bold(self.tr("Recent files"), 22., TEXT).flex_1())
            .child(
                action("forget-files", self.tr("Dismiss all"), DIM).on_click(cx.listener(
                    |s, _, _, cx| {
                        s.tools.recent.files.clear();
                        cx.notify()
                    },
                )),
            )
            .child(
                action(
                    "watch-files",
                    self.tr(if on { "Stop watching" } else { "Watch folders" }),
                    if on { PEACH } else { MINT },
                )
                .on_click(cx.listener(|s, _, _, cx| {
                    s.prefs.dynamic_shelf = !s.prefs.dynamic_shelf;
                    s.tools.recent.reset();
                    s.save();
                    s.poll_shelf(cx);
                    cx.notify()
                })),
            );
        let banner=self.landscape().h(px(141.)).flex_shrink_0()
 .child(div().absolute().inset_0().rounded(px(20.)).bg(gradient(0x10172b,0x141d2a)).opacity(0.52))
 .child(row().relative().size_full().p(px(22.)).gap(px(18.))
 .child(row().rounded(px(19.)).size(px(67.)).justify_center().bg(rgba(0x0b1124bd)).child(glyph("\u{e8b7}").text_size(px(31.)).text_color(rgb(MINT))))
 .child(col().gap(px(6.)).flex_1().min_w_0()
 .child(bold(self.tr("Downloads & screenshots"),23.,TEXT))
 .child(label(self.tr("Drag to copy. Cards expire after 10 minutes. Your files stay in place."),13.,TEXT).truncate()))
 .child(col().gap(px(6.)).items_end().child(bold(format!("{} / 12",shelf.files.len()),22.,MINT))
 .child(label(self.tr(if !on{"Off"}else if shelf.busy{"Checking"}else if shelf.sources==2{"Both folders active"}else if shelf.sources==1{"One folder active"}else{"Unavailable"}),12.,TEXT))));
        let mut list = col()
            .id("recent-files")
            .min_h_0()
            .flex_1()
            .overflow_y_scroll()
            .gap(px(9.));
        if shelf.files.is_empty() {
            list = list.child(
                card()
                    .flex_1()
                    .justify_center()
                    .items_center()
                    .gap(px(12.))
                    .child(glyph("\u{e896}").text_size(px(34.)).text_color(rgb(IRIS)))
                    .child(bold(
                        self.tr(if on {
                            "Waiting for new files"
                        } else {
                            "Folder watching is off"
                        }),
                        19.,
                        TEXT,
                    ))
                    .child(label(
                        self.tr("Only new file details are kept in memory."),
                        13.,
                        DIM,
                    )),
            );
        }
        for (i, file) in shelf.files.iter().enumerate() {
            let color = if file.shot { IRIS } else { MINT };
            let seconds = 600_u64.saturating_sub(file.since.elapsed().as_secs());
            let name = file
                .path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            let path = file.path.clone();
            let drag = path.clone();
            let since = file.since;
            list = list.child(
                row()
                    .relative()
                    .h(px(82.))
                    .rounded(px(17.))
                    .border_1()
                    .border_color(rgba((color << 8) | 53))
                    .flex_shrink_0()
                    .gap(px(14.))
                    .px(px(15.))
                    .bg(gradient(motion::blend(BG, color, 0.12), 0x111324))
                    .child(
                        row()
                            .justify_center()
                            .size(px(46.))
                            .rounded(px(14.))
                            .bg(rgba((color << 8) | 31))
                            .child(
                                glyph(if file.shot { "\u{eb9f}" } else { "\u{e896}" })
                                    .text_size(px(22.))
                                    .text_color(rgb(color)),
                            ),
                    )
                    .child(
                        col()
                            .flex_1()
                            .min_w_0()
                            .gap(px(4.))
                            .child(bold(name, 16., TEXT).truncate())
                            .child(label(
                                format!(
                                    "{}   ·   {}",
                                    self.tr(if file.shot { "Screenshot" } else { "Downloads" }),
                                    crate::downloads::bytes(file.bytes)
                                ),
                                12.,
                                color,
                            )),
                    )
                    .child(
                        col()
                            .w(px(87.))
                            .gap(px(6.))
                            .child(
                                label(format!("{:02}:{:02}", seconds / 60, seconds % 60), 12., DIM)
                                    .font_family("Cascadia Mono"),
                            )
                            .child(
                                div().rounded_full().h(px(3.)).bg(rgb(LINE)).child(
                                    div()
                                        .rounded_full()
                                        .h_full()
                                        .bg(rgb(color))
                                        .w(relative(seconds as f32 / 600.)),
                                ),
                            ),
                    )
                    .child(
                        button(("drag-file", i))
                            .cursor_grab()
                            .h(px(36.))
                            .rounded_full()
                            .gap(px(7.))
                            .px(px(13.))
                            .bg(rgba((color << 8) | 33))
                            .child(glyph("\u{e7c2}").text_color(rgb(color)))
                            .child(bold(self.tr("Drag to copy"), 13., color))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |bar, _, _, _| {
                                    crate::pull::start_drag(bar.id, drag.clone())
                                }),
                            ),
                    )
                    .child(
                        button(("dismiss-file", i))
                            .rounded_full()
                            .size(px(34.))
                            .child(glyph("\u{e711}"))
                            .on_click(cx.listener(move |bar, _, _, cx| {
                                bar.tools
                                    .recent
                                    .files
                                    .retain(|v| v.path != path || v.since != since);
                                cx.notify()
                            })),
                    ),
            );
        }
        col()
            .size_full()
            .gap(px(13.))
            .child(header)
            .child(banner)
            .child(list)
    }
    pub(super) fn battery_tiles(&self, tiles: Div) -> Div {
        let state = &self.tools.nearby;
        if state.rows.is_empty() {
            return tiles.justify_center().items_center().child(bold(
                self.tr(if state.busy {
                    "Checking"
                } else if state.available == Some(false) {
                    "Unavailable"
                } else {
                    "No Bluetooth accessories reported"
                }),
                15.,
                DIM,
            ));
        }
        let mut cards = row()
            .id("peripheral-cards")
            .size_full()
            .items_stretch()
            .gap(px(9.))
            .overflow_x_scroll();
        for item in &state.rows {
            let c = match item.level {
                Some(0..=20) => PEACH,
                Some(21..=50) => BLUE,
                Some(_) => MINT,
                None => DIM,
            };
            let icon = match item.kind {
                "Keyboard" => "\u{e765}",
                "Mouse" => "\u{e962}",
                "Controller" => "\u{e7fc}",
                "Headphones" => "\u{e7f6}",
                _ => "\u{e702}",
            };
            let mut cells = row().gap(px(3.));
            for j in 0..12 {
                cells = cells.child(div().flex_1().h(px(9.)).rounded(px(2.)).bg(rgb(
                    if item.level.is_some_and(|p| u32::from(p) * 12 > j * 100) {
                        c
                    } else {
                        0x33394d
                    },
                )))
            }
            cards = cards.child(
                col()
                    .relative()
                    .w(px(188.))
                    .flex_shrink_0()
                    .p(px(13.))
                    .justify_between()
                    .overflow_hidden()
                    .rounded(px(18.))
                    .border_1()
                    .border_color(rgba((c << 8) | 77))
                    .bg(gradient(motion::blend(BG, c, 0.2), BG))
                    .child(crate::art::contours(c, 1))
                    .child(
                        row()
                            .relative()
                            .justify_between()
                            .child(glyph(icon).text_size(px(24.)).text_color(rgb(c)))
                            .child(bold(
                                item.level
                                    .map_or_else(|| self.tr("Unknown").into(), |n| format!("{n}%")),
                                if item.level.is_some() { 22. } else { 13. },
                                c,
                            )),
                    )
                    .child(
                        col()
                            .relative()
                            .gap(px(3.))
                            .child(bold(item.name.clone(), 14., TEXT).truncate())
                            .child(label(self.tr(item.kind), 11., DIM)),
                    )
                    .child(cells.relative()),
            );
        }
        tiles.child(cards)
    }
}
