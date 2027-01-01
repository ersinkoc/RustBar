use super::*;
use crate::surfaces::{Identity, Item};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Lane {
    Pinned,
    Automatic,
    Hidden,
}

#[derive(Clone)]
struct IconDrag {
    key: Identity,
    native: bool,
    title: String,
    generation: u64,
}
impl Render for IconDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        row()
            .rounded(px(11.))
            .p(px(12.))
            .gap(px(9.))
            .bg(rgb(ACTIVE))
            .child(glyph("\u{e700}"))
            .child(bold(self.title.clone(), 13., TEXT))
    }
}
fn badge(item: &Item, ink: u32, d: f32) -> Div {
    row()
        .justify_center()
        .size(px(d))
        .flex_shrink_0()
        .rounded(px(d * 0.32))
        .bg(rgba((ink << 8) | 30))
        .border_1()
        .border_color(rgba((ink << 8) | 52))
        .child(if let Some(p) = &item.picture {
            img(p.clone()).size(px(d * 0.67)).into_any_element()
        } else {
            glyph(item.code)
                .text_size(px(d * 0.5))
                .text_color(rgb(ink))
                .into_any_element()
        })
}
impl Bar {
    fn lane(&self, i: &Item) -> Lane {
        if !self.on_dock(i) {
            Lane::Hidden
        } else if self.prefs.favorites.contains(&i.label()) {
            Lane::Pinned
        } else {
            Lane::Automatic
        }
    }

    fn arrange_icon(&mut self, drag: &IconDrag, lane: Lane, cx: &mut Context<Self>) {
        if !self.tools.arranging
            || self.tools.catalog.generation != drag.generation
            || !self.tools.trays.iter().any(|i| {
                i.key == drag.key
                    && i.native == drag.native
                    && i.label() == drag.title
                    && self.visible_icon(i)
            })
        {
            return;
        }
        let title = &drag.title;
        if lane == Lane::Pinned
            && !self.prefs.favorites.contains(title)
            && self.prefs.favorites.len() >= 12
        {
            self.note(self.tr("Unpin an icon first").into());
            cx.notify();
            return;
        }
        if drag.native
            && !self
                .host
                .as_ref()
                .is_some_and(|h| h.set_overflow(&drag.key, lane == Lane::Hidden))
        {
            return;
        }
        if lane == Lane::Pinned {
            self.prefs.prioritize(title);
        } else {
            self.prefs.favorites.retain(|v| v != title);
            if !drag.native {
                self.prefs.set_dock_hidden(title, lane == Lane::Hidden)
            }
        }
        if !(cfg!(feature = "visual-tests") && std::env::args().any(|arg| arg == "--visual-test")) {
            self.save();
        }
        self.reconcile_tray(cx);
        cx.notify()
    }

    #[cfg(feature = "visual-tests")]
    pub(crate) fn preview_arrangement(&mut self, frame: usize, cx: &mut Context<Self>) {
        let (title, lane) = match frame {
            24 => ("Cloud", Lane::Pinned),
            51 => ("Capture", Lane::Hidden),
            80 => ("Capture", Lane::Automatic),
            110 => ("Cloud", Lane::Hidden),
            _ => return,
        };
        let Some(item) = self
            .tools
            .trays
            .iter()
            .find(|i| i.name == title && !i.native && i.key.source == 0)
        else {
            return;
        };
        let drag = IconDrag {
            key: item.key.clone(),
            native: false,
            title: title.into(),
            generation: self.tools.catalog.generation,
        };
        self.arrange_icon(&drag, lane, cx);
        let placed = self.tools.trays.iter().find(|i| i.key == drag.key).unwrap();
        assert!(self.lane(placed) == lane);
    }

    pub(super) fn home_tray(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let mut strip = button("home-arrange")
            .gap(px(5.))
            .rounded_full()
            .px(px(11.))
            .h(px(39.))
            .bg(rgba(0x0d152cee))
            .border_1()
            .border_color(rgba(0xffffff29));
        for v in self.tools.trays.iter().filter(|v| self.on_dock(v)).take(4) {
            strip = strip.child(badge(v, if v.native { 0x85eacf } else { 0xbfd9ff }, 24.))
        }
        strip
            .child(glyph("\u{e8a9}").mx(px(3.)))
            .on_click(cx.listener(|s, _, _, cx| {
                s.navigate(9, cx);
                s.tools.arranging = true;
                cx.notify()
            }))
    }

    pub(super) fn arrange_tray(&self, width: f32, cx: &mut Context<Self>) -> Div {
        let (a, _, _) = self.colors();
        let all: Vec<_> = self
            .tools
            .trays
            .iter()
            .filter(|v| self.visible_icon(v))
            .collect();
        let slots = self.tray_slots(width);
        let mut preview = row()
            .px(px(12.))
            .gap(px(6.))
            .h(px(54.))
            .rounded(px(18.))
            .border_1()
            .border_color(rgba(0xffffff3c))
            .bg(rgba(0x080e21ec));
        let limit = if width < 1050. { 4 } else { 8 };
        for i in all
            .iter()
            .filter(|v| self.on_dock(v))
            .take(slots.min(limit))
        {
            preview = preview.child(badge(i, if i.native { 0x81edc7 } else { 0xb4ddff }, 32.))
        }
        if slots > limit {
            preview = preview.child(bold(format!("+{}", slots - limit), 12., TEXT))
        }
        preview = preview
            .child(glyph("\u{e70e}"))
            .child(div().w(px(1.)).h(px(21.)).bg(rgb(LINE)))
            .child(bold(self.state.time.clone(), 14., TEXT).font_family("Cascadia Mono"));
        let top = self.landscape().h(px(130.)).flex_shrink_0().child(
            row()
                .relative()
                .size_full()
                .gap(px(16.))
                .px(px(20.))
                .child(
                    button("arrange-back")
                        .size(px(38.))
                        .rounded_full()
                        .bg(rgba(0x080c19d9))
                        .child(glyph("\u{e72b}"))
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.tools.arranging = false;
                            cx.notify()
                        })),
                )
                .child(
                    col()
                        .flex_1()
                        .min_w_0()
                        .gap(px(7.))
                        .child(bold(self.tr("Arrange tray"), 27., TEXT).truncate())
                        .child(
                            row()
                                .gap(px(8.))
                                .child(div().size(px(7.)).rounded_full().bg(rgb(0x7aebc8)))
                                .child(bold(
                                    format!(
                                        "{} / {}  ·  {}",
                                        slots,
                                        all.len(),
                                        self.tr("Visible on dock")
                                    ),
                                    13.,
                                    TEXT,
                                )),
                        ),
                )
                .child(preview),
        );
        let mut columns = row().gap(px(12.)).items_stretch().flex_1().min_h_0();
        for (index, (lane, title, icon, ink, base)) in [
            (Lane::Pinned, "Pinned", "\u{e718}", 0xffc28c, 0x3e2732),
            (Lane::Automatic, "Automatic", "\u{e9d9}", 0x7aebcb, 0x12363c),
            (Lane::Hidden, "Off dock", "\u{e7ed}", 0xc2b3ff, 0x2d2550),
        ]
        .into_iter()
        .enumerate()
        {
            let entries: Vec<_> = all
                .iter()
                .enumerate()
                .filter(|(_, v)| self.lane(v) == lane)
                .collect();
            let header = row()
                .relative()
                .gap(px(10.))
                .h(px(49.))
                .px(px(13.))
                .flex_shrink_0()
                .child(glyph(icon).text_color(rgb(ink)))
                .child(bold(self.tr(title), 15., TEXT).flex_1().truncate())
                .child(
                    row()
                        .rounded_full()
                        .h(px(24.))
                        .px(px(10.))
                        .bg(rgba((ink << 8) | 32))
                        .child(bold(entries.len().to_string(), 13., ink)),
                );
            let mut list = col()
                .id(("arrange-scroll", index))
                .overflow_y_scroll()
                .min_h_0()
                .flex_1()
                .px(px(9.))
                .pb(px(10.))
                .gap(px(7.));
            if entries.is_empty() {
                list = list.child(
                    col()
                        .items_center()
                        .justify_center()
                        .gap(px(15.))
                        .flex_1()
                        .child(
                            row()
                                .size(px(52.))
                                .justify_center()
                                .rounded_full()
                                .bg(rgba((ink << 8) | 22))
                                .child(glyph("\u{e710}").text_size(px(20.)).text_color(rgb(ink))),
                        )
                        .child(label(self.tr("Drop icons here"), 13., DIM)),
                );
            }
            for (slot, item) in entries {
                let drag = IconDrag {
                    key: item.key.clone(),
                    native: item.native,
                    title: item.label(),
                    generation: self.tools.catalog.generation,
                };
                let mut tile = row()
                    .h(px(54.))
                    .flex_shrink_0()
                    .rounded(px(12.))
                    .pl(px(10.))
                    .pr(px(6.))
                    .gap(px(4.))
                    .bg(rgba(0x0a1021bf))
                    .border_1()
                    .border_color(rgba((ink << 8) | 32))
                    .child(
                        row()
                            .id(("tray-grip", slot))
                            .cursor_move()
                            .h_full()
                            .gap(px(8.))
                            .flex_1()
                            .min_w_0()
                            .child(glyph("\u{e700}").text_color(rgb(DIM)).text_size(px(11.)))
                            .child(badge(item, ink, 33.))
                            .child(
                                col()
                                    .flex_1()
                                    .min_w_0()
                                    .gap(px(2.))
                                    .child(bold(item.label(), 13., TEXT).truncate())
                                    .child(
                                        label(
                                            self.tr(if item.native {
                                                "Native host"
                                            } else if item.confirmed {
                                                "Windows verified"
                                            } else if item.snapshot.is_some() {
                                                "Cached icon"
                                            } else {
                                                "Explorer"
                                            }),
                                            11.,
                                            ink,
                                        )
                                        .truncate(),
                                    ),
                            )
                            .on_drag(drag.clone(), |d, _, _, cx| cx.new(|_| d.clone())),
                    );
                for (j, (dest, code)) in [
                    (Lane::Pinned, "\u{e718}"),
                    (Lane::Automatic, "\u{e72c}"),
                    (Lane::Hidden, "\u{e7ed}"),
                ]
                .into_iter()
                .enumerate()
                {
                    if dest == lane && lane != Lane::Pinned {
                        continue;
                    }
                    let drag = drag.clone();
                    tile = tile.child(
                        button(("move-to-lane", slot * 3 + j))
                            .size(px(25.))
                            .child(
                                glyph(if dest == lane { "\u{e74a}" } else { code })
                                    .text_size(px(13.))
                                    .text_color(rgb(if dest == lane { ink } else { DIM })),
                            )
                            .on_click(
                                cx.listener(move |s, _, _, cx| s.arrange_icon(&drag, dest, cx)),
                            ),
                    );
                }
                let id = (index * 1024) + slot;
                list = list.child(if self.motion_allowed() {
                    tile.with_animation(
                        ("arrange-entry", id),
                        Animation::new(std::time::Duration::from_millis(330)),
                        move |d, t| {
                            let f = (1. - t).powi(3);
                            d.relative()
                                .left(px((index as f32 - 1.) * 20. * f))
                                .top(px(9. * f))
                                .opacity(1. - f)
                        },
                    )
                    .into_any_element()
                } else {
                    tile.into_any_element()
                });
            }
            columns = columns.child(
                col()
                    .id(("tray-lane", index))
                    .relative()
                    .overflow_hidden()
                    .flex_1()
                    .min_w_0()
                    .rounded(px(19.))
                    .bg(gradient(base, 0x101421))
                    .border_1()
                    .border_color(rgba((ink << 8) | 67))
                    .child(crate::art::contours(ink, index))
                    .child(header)
                    .child(list)
                    .drag_over::<IconDrag>(move |d, _, _, _| d.border_color(rgb(ink)).bg(rgb(base)))
                    .on_drop(
                        cx.listener(move |s, drag: &IconDrag, _, cx| {
                            s.arrange_icon(drag, lane, cx)
                        }),
                    ),
            );
        }
        col().size_full().gap(px(13.)).child(top).child(columns)
            .child(row().gap(px(10.)).child(glyph("\u{e946}").text_color(rgb(a)))
                .child(label(self.tr("Drag between columns. Pinning moves an icon to the front. Windows settings stay unchanged."),12.,DIM).flex_1().truncate()))
    }
}
