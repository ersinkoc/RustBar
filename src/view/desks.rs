use super::*;
use crate::desks::Command;

#[derive(Clone)]
pub(super) struct WindowDrag(pub isize, pub u32, pub String);
impl Render for WindowDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        row()
            .rounded(px(11.))
            .p(px(12.))
            .bg(rgb(ACTIVE))
            .gap(px(8.))
            .child(glyph("\u{e737}"))
            .child(bold(self.2.clone(), 13., TEXT).max_w(px(210.)).truncate())
    }
}
impl Bar {
    pub(super) fn desktop_strip(&self, cx: &mut Context<Self>) -> Div {
        let d = &self.tools.desks;
        let (a, _, tint) = self.colors();
        let mut line = row().gap(px(9.)).h(px(83.)).flex_shrink_0().items_stretch();
        if d.list.is_empty() {
            return line
                .h(px(36.))
                .child(label(
                    self.tr(if d.busy {
                        "Loading"
                    } else {
                        "Desktop action unavailable"
                    }),
                    13.,
                    DIM,
                ))
                .child(
                    button("native-view")
                        .px(px(12.))
                        .bg(rgb(tint))
                        .child(bold(self.tr("Task view"), 12., a))
                        .on_click(cx.listener(|_, _, _, _| {
                            crate::integrations::open(std::path::Path::new(
                                "shell:::{3080F90E-D7AD-11D9-BD98-0000947B0257}",
                            ));
                        })),
                );
        }
        let current = d.list.iter().find(|item| item.current).unwrap().id;
        let pages = d.list.len().div_ceil(4);
        let selected = self
            .overview_indices()
            .get(self.tools.groups.cursor)
            .map(|&i| (self.state.tasks[i].id, self.state.tasks[i].pid));
        for (i, item) in d.list.iter().enumerate().skip(d.page * 4).take(4) {
            let id = item.id;
            let name = if item.name.is_empty() {
                format!("{} {}", self.tr("Desktop"), i + 1)
            } else {
                item.name.clone()
            };
            let editing = d.rename.as_ref().filter(|(k, _)| *k == id);
            let confirm = d.remove == Some(id);
            let ink = [0xd5baff, 0x79f6dc, 0xffbc8e, 0x94ccff, 0xa2e9cf, 0xffacda][i % 6];
            let base = [0x3e276e, 0x104459, 0x6a2f46, 0x203568, 0x164849, 0x51294e][i % 6];
            let mut tile = col()
                .id(("desktop", i))
                .relative()
                .overflow_hidden()
                .rounded(px(15.))
                .border_1()
                .border_color(rgba((ink << 8) | if item.current { 245 } else { 52 }))
                .min_w_0()
                .flex_1()
                .bg(gradient(base, 0x161727))
                .when_some(d.art.get(i % 4), |r, pic| {
                    r.child(
                        img(pic.clone())
                            .absolute()
                            .inset_0()
                            .size_full()
                            .object_fit(ObjectFit::Cover),
                    )
                })
                .when(d.art.is_empty(), |r| r.child(crate::art::horizon(i % 6)))
                .child(div().absolute().inset_0().bg(linear_gradient(
                    90.,
                    linear_color_stop(rgba(0x080c1ad4), 0.),
                    linear_color_stop(rgba(0x080c1a20), 1.),
                )))
                .child(
                    div()
                        .absolute()
                        .bottom_0()
                        .w_full()
                        .h(px(45.))
                        .bg(linear_gradient(
                            180.,
                            linear_color_stop(rgba(0x090d1f00), 0.),
                            linear_color_stop(rgba(0x090d1fd8), 1.),
                        )),
                )
                .drag_over::<WindowDrag>(move |r, _, _, _| r.border_2().border_color(rgb(ink)))
                .on_drop(cx.listener(move |s, t: &WindowDrag, _, cx| {
                    if id != current {
                        s.desktop_command(Command::Move(id, t.0, t.1), cx)
                    }
                }));
            if let Some((_, value)) = editing {
                tile = tile.child(
                    col()
                        .relative()
                        .size_full()
                        .p(px(10.))
                        .gap(px(8.))
                        .bg(rgba(0x101523e5))
                        .child(label(self.tr("Enter to save · Esc to cancel"), 11., ink).truncate())
                        .child(bold(format!("{value}│"), 15., TEXT).truncate()),
                );
            } else if confirm {
                tile = tile.child(
                    col()
                        .relative()
                        .size_full()
                        .p(px(8.))
                        .gap(px(5.))
                        .bg(rgba(0x351e2de8))
                        .child(label(self.tr("Move windows here and close?"), 12., TEXT).truncate())
                        .child(
                            row()
                                .gap(px(6.))
                                .child(
                                    button(("remove-desk", i))
                                        .px(px(9.))
                                        .h(px(29.))
                                        .bg(rgb(0xffb3a5))
                                        .child(bold(self.tr("Close"), 12., BG))
                                        .on_click(cx.listener(move |s, _, _, cx| {
                                            s.desktop_command(Command::Remove(id, current), cx)
                                        })),
                                )
                                .child(
                                    button(("cancel-desk", i))
                                        .px(px(8.))
                                        .h(px(29.))
                                        .child(label(self.tr("Cancel"), 12., TEXT))
                                        .on_click(cx.listener(|s, _, _, cx| {
                                            s.tools.desks.remove = None;
                                            cx.notify()
                                        })),
                                ),
                        ),
                );
            } else {
                let title = name.clone();
                tile = tile
                    .child(
                        row()
                            .relative()
                            .px(px(9.))
                            .pt(px(6.))
                            .gap(px(5.))
                            .child(
                                row()
                                    .rounded_full()
                                    .px(px(7.))
                                    .h(px(22.))
                                    .bg(rgba(0x080a19bd))
                                    .child(
                                        bold(format!("{:02}", i + 1), 12., ink)
                                            .font_family("Cascadia Mono"),
                                    ),
                            )
                            .when(item.current, |r| {
                                r.child(div().rounded_full().size(px(6.)).bg(rgb(ink)))
                                    .child(bold(self.tr("Active"), 11., ink))
                            })
                            .child(div().flex_1())
                            .when_some(selected.filter(|_| !item.current), |r, (handle, pid)| {
                                r.child(
                                    button(("send-preview", i))
                                        .rounded_full()
                                        .h(px(24.))
                                        .px(px(8.))
                                        .gap(px(4.))
                                        .bg(rgba(0x080a19dd))
                                        .child(
                                            glyph("\u{e72a}")
                                                .text_size(px(11.))
                                                .text_color(rgb(ink)),
                                        )
                                        .child(bold(self.tr("Move"), 11., ink))
                                        .on_click(cx.listener(move |s, _, _, cx| {
                                            s.desktop_command(Command::Move(id, handle, pid), cx)
                                        })),
                                )
                            })
                            .child(
                                button(("desk-rename", i))
                                    .size(px(24.))
                                    .rounded_full()
                                    .bg(rgba(0x080a19bb))
                                    .child(glyph("\u{e70f}").text_size(px(12.)))
                                    .on_click(cx.listener(move |s, _, _, cx| {
                                        s.tools.desks.remove = None;
                                        s.tools.desks.rename = Some((id, title.clone()));
                                        cx.notify()
                                    })),
                            )
                            .when(!item.current, |r| {
                                r.child(
                                    button(("desk-close", i))
                                        .size(px(24.))
                                        .rounded_full()
                                        .bg(rgba(0x080a19bb))
                                        .child(glyph("\u{e711}").text_size(px(11.)))
                                        .on_click(cx.listener(move |s, _, _, cx| {
                                            s.tools.desks.rename = None;
                                            s.tools.desks.remove = Some(id);
                                            cx.notify()
                                        })),
                                )
                            }),
                    )
                    .child(
                        button(("desk-go", i))
                            .relative()
                            .flex_1()
                            .px(px(11.))
                            .justify_start()
                            .child(bold(name, 15., TEXT).truncate())
                            .when(item.current, |r| {
                                r.child(
                                    div()
                                        .absolute()
                                        .bottom(px(3.))
                                        .left(px(12.))
                                        .h(px(3.))
                                        .w(relative(0.55))
                                        .rounded_full()
                                        .bg(gradient(ink, a)),
                                )
                            })
                            .on_click(cx.listener(move |s, _, _, cx| {
                                if id != current {
                                    s.desktop_command(Command::Switch(id), cx)
                                }
                            })),
                    );
            }
            line = line.child(tile)
        }
        line.child(
            col()
                .gap(px(5.))
                .w(px(90.))
                .child(
                    button("create-desktop")
                        .flex_1()
                        .flex_col()
                        .gap(px(4.))
                        .bg(rgb(tint))
                        .child(glyph("\u{e710}").text_color(rgb(a)))
                        .child(bold(self.tr("New desktop"), 11., TEXT))
                        .on_click(
                            cx.listener(|s, _, _, cx| s.desktop_command(Command::Create, cx)),
                        ),
                )
                .when(pages > 1, |r| {
                    r.child(
                        button("desktop-pages")
                            .h(px(23.))
                            .bg(rgb(CARD))
                            .child(label(format!("{} / {}  ›", d.page + 1, pages), 12., TEXT))
                            .on_click(cx.listener(move |s, _, _, cx| {
                                let state = &mut s.tools.desks;
                                state.page = (state.page + 1) % pages;
                                state.remove = None;
                                state.rename = None;
                                cx.notify()
                            })),
                    )
                }),
        )
    }
}
