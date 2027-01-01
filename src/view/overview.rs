use super::*;
use crate::groups::Key;

#[derive(Clone)]
struct GroupDrag(Key, String);
impl Render for GroupDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        row()
            .rounded(px(11.))
            .p(px(12.))
            .bg(rgb(ACTIVE))
            .gap(px(8.))
            .child(glyph("\u{e700}"))
            .child(bold(self.1.clone(), 13., TEXT))
    }
}
pub(super) fn counter(n: usize, color: u32) -> Div {
    row()
        .absolute()
        .right_0()
        .top_0()
        .rounded_full()
        .bg(rgb(color))
        .px(px(4.))
        .h(px(16.))
        .child(bold(n.to_string(), 10., BG))
}
impl Bar {
    pub(super) fn running_groups(
        &self,
        mut apps: Div,
        pinned: &[Key],
        limit: usize,
        cx: &mut Context<Self>,
    ) -> Div {
        if self.tools.groups.order.is_empty() {
            return apps;
        }
        let (a, _, tint) = self.colors();
        let groups = &self.tools.groups;
        let mut visible = groups.order.iter().filter(|k| !pinned.contains(k));
        let total = visible.clone().count();
        let shown = limit.saturating_sub(usize::from(total > limit));
        for (i, key) in visible.by_ref().take(shown).enumerate() {
            let slot = pinned.len() + i;
            let ids = &groups.members[key];
            let first = &self.state.tasks[ids[0]];
            let active = ids.iter().any(|&i| self.state.tasks[i].active);
            let minimized = ids.iter().all(|&i| self.state.tasks[i].minimized);
            let id = first.id;
            let (left, right, drop_key) = (key.clone(), key.clone(), key.clone());
            let peek = key.clone();
            let size = self.lens_size(slot);
            let picture = if let Some(pic) = &first.icon {
                img(pic.clone()).size(px(size)).into_any_element()
            } else {
                row()
                    .size(px(size))
                    .justify_center()
                    .rounded(px(9.))
                    .bg(rgb(ACTIVE))
                    .child(bold(
                        first
                            .name
                            .chars()
                            .take(1)
                            .collect::<String>()
                            .to_uppercase(),
                        size * 0.57,
                        IRIS,
                    ))
                    .into_any_element()
            };
            apps = apps.child(
                self.lens_button(
                    button(("running-group", id as usize))
                        .relative()
                        .size(px(42.))
                        .when(active, |r| r.bg(rgb(tint))),
                    slot,
                    picture,
                    key.clone(),
                    cx,
                )
                .child(
                    div()
                        .absolute()
                        .bottom(px(1.))
                        .h(px(3.))
                        .rounded_full()
                        .w(px(if active { 17. } else { 5. }))
                        .bg(rgb(if active {
                            a
                        } else if minimized {
                            LINE
                        } else {
                            DIM
                        })),
                )
                .when(ids.len() > 1, |r| r.child(counter(ids.len(), a)))
                .on_mouse_down(
                    MouseButton::Middle,
                    cx.listener(move |s, _, _, cx| s.peek_group(peek.clone(), cx)),
                )
                .on_drag(GroupDrag(key.clone(), first.name.clone()), |g, _, _, cx| {
                    cx.new(|_| g.clone())
                })
                .drag_over::<GroupDrag>(move |d, _, _, _| d.border_1().border_color(rgb(a)))
                .on_drop(cx.listener(move |s, g: &GroupDrag, _, cx| {
                    s.tools.groups.move_to(&g.0, &drop_key);
                    let monitor = s.dock_screen();
                    let slot = s.prefs.slot(monitor);
                    let order = s.prefs.group_orders.entry(slot).or_default();
                    *order = s.tools.groups.remember(order);
                    s.save();
                    cx.notify()
                }))
                .on_mouse_move(cx.listener(move |s, _: &MouseMoveEvent, _, cx| {
                    if s.expanded && s.tab == 0 && s.selected != Some(id) {
                        s.selected = Some(id);
                        cx.notify()
                    }
                }))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |s, _, _, cx| s.open_group(Some(right.clone()), cx)),
                )
                .on_click(cx.listener(move |s, _, _, cx| s.group_click(&left, cx))),
            );
        }
        if let Some(first) = visible.next().cloned() {
            apps = apps.child(
                button("more")
                    .size(px(42.))
                    .child(bold(format!("+{}", total - shown), 13., a))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.open_group(None, cx);
                        if let Some(position) = s
                            .overview_indices()
                            .iter()
                            .position(|&i| Key::of(&s.state.tasks[i]) == first)
                        {
                            s.tools.groups.cursor = position;
                        }
                        cx.notify()
                    })),
            );
        }
        apps
    }
    pub(super) fn group_click(&mut self, key: &Key, cx: &mut Context<Self>) {
        let Some(ids) = self.tools.groups.members.get(key) else {
            return;
        };
        if ids.len() == 1 {
            self.switch(self.state.tasks[ids[0]].id);
            cx.notify()
        } else {
            self.open_group(Some(key.clone()), cx)
        }
    }
    pub(super) fn open_group(&mut self, key: Option<Key>, cx: &mut Context<Self>) {
        if key
            .as_ref()
            .is_some_and(|k| !self.tools.groups.members.contains_key(k))
        {
            return;
        }
        self.open_tab(13);
        self.tools.groups.selected = key;
        cx.notify()
    }
    pub(crate) fn overview_indices(&self) -> Vec<usize> {
        let g = &self.tools.groups;
        g.order
            .iter()
            .filter(|k| g.selected.as_ref().is_none_or(|v| v == *k))
            .flat_map(|k| g.members[k].iter().copied())
            .filter(|&i| {
                self.tools
                    .overview_pid
                    .is_none_or(|pid| self.state.tasks[i].pid == pid)
            })
            .collect()
    }
    pub(super) fn focus_window(&mut self, id: isize, pid: u32, cx: &mut Context<Self>) {
        if let Some(task) = self.state.tasks.iter().find(|t| t.id == id && t.pid == pid) {
            let mut selected = task.clone();
            selected.active = false;
            if crate::desktop::select(&selected) {
                if self.expanded {
                    self.toggle()
                } else {
                    self.close_island()
                }
            } else {
                self.note(self.tr("Windows blocked the switch").into())
            }
            cx.notify()
        }
    }
    pub(crate) fn overview_key(&mut self, key: &str, cx: &mut Context<Self>) {
        let items = self.overview_indices();
        let n = items.len();
        match key {
            "escape" if self.tools.groups.selected.is_some() => self.open_group(None, cx),
            "escape" => self.toggle(),
            "left" => self.tools.groups.step(-1, n),
            "right" => self.tools.groups.step(1, n),
            "up" => self.tools.groups.step(-3, n),
            "down" => self.tools.groups.step(3, n),
            "pageup" | "pagedown" => {
                let pages = n.div_ceil(6).max(1);
                self.tools.groups.cursor = ((self.tools.groups.cursor / 6
                    + if key == "pageup" { pages - 1 } else { 1 })
                    % pages)
                    * 6;
            }
            "enter" => {
                if let Some(&i) = items.get(self.tools.groups.cursor) {
                    let t = &self.state.tasks[i];
                    self.focus_window(t.id, t.pid, cx);
                }
            }
            _ => return,
        }
        cx.notify()
    }
    pub(super) fn overview(&self, cx: &mut Context<Self>) -> Div {
        let (a, b, tint) = self.colors();
        let g = &self.tools.groups;
        let items = self.overview_indices();
        let page = g.cursor / 6;
        let pages = items.len().div_ceil(6).max(1);
        let title = if let Some(pid) = self.tools.overview_pid {
            format!("{}  /  PID {pid}", self.tr("Overview"))
        } else if g.selected.is_some() {
            items
                .first()
                .map(|&i| self.state.tasks[i].name.clone())
                .unwrap_or_default()
        } else {
            self.tr("Overview").to_owned()
        };
        let top = self
            .landscape()
            .h(px(77.))
            .flex_shrink_0()
            .child(crate::art::contours(b, 1))
            .child(
                row()
                    .relative()
                    .size_full()
                    .gap(px(14.))
                    .px(px(20.))
                    .child(
                        button("overview-back")
                            .size(px(38.))
                            .rounded_full()
                            .bg(rgba(0x080c19d9))
                            .child(glyph("\u{e72b}"))
                            .on_click(cx.listener(|s, _, _, cx| {
                                if s.tools.groups.selected.is_some() {
                                    s.open_group(None, cx)
                                } else {
                                    s.navigate(0, cx)
                                }
                            })),
                    )
                    .child(
                        col()
                            .flex_1()
                            .min_w_0()
                            .gap(px(5.))
                            .child(bold(title, 26., TEXT).truncate())
                            .child(
                                row()
                                    .gap(px(8.))
                                    .child(div().rounded_full().size(px(7.)).bg(rgb(0x7cead0)))
                                    .child(label(
                                        format!(
                                            "{} {}   ·   {} {}",
                                            items.len(),
                                            self.tr("Window count"),
                                            g.order.len(),
                                            self.tr("App groups")
                                        ),
                                        13.,
                                        TEXT,
                                    )),
                            ),
                    )
                    .child(
                        button("overview-sets")
                            .size(px(34.))
                            .rounded_full()
                            .bg(rgba(0x080c19d9))
                            .child(glyph("\u{e8b7}").text_color(rgb(0x81f1cf)))
                            .on_click(cx.listener(|bar, _, _, cx| bar.navigate(16, cx))),
                    )
                    .when(!self.tools.desks.list.is_empty(), |r| {
                        let pinned = self.tools.desks.pinned;
                        r.child(
                            button("pin-bar")
                                .rounded_full()
                                .px(px(12.))
                                .h(px(36.))
                                .gap(px(7.))
                                .bg(rgba(0x080d20df))
                                .child(
                                    glyph(if pinned { "\u{e73d}" } else { "\u{e739}" })
                                        .text_color(rgb(if pinned { 0x82efcb } else { DIM })),
                                )
                                .child(bold(self.tr("RustBar on all desktops"), 12., TEXT))
                                .on_click(cx.listener(move |s, _, _, cx| {
                                    s.desktop_command(
                                        crate::desks::Command::PinBar(s.id, !pinned),
                                        cx,
                                    )
                                })),
                        )
                    })
                    .child(
                        row()
                            .rounded_full()
                            .bg(rgba(0x080d20df))
                            .p(px(6.))
                            .gap(px(9.))
                            .child(
                                button("overview-prev")
                                    .size(px(32.))
                                    .child(glyph("\u{e76b}"))
                                    .on_click(
                                        cx.listener(|s, _, _, cx| s.overview_key("pageup", cx)),
                                    ),
                            )
                            .child(bold(format!("{} / {}", page + 1, pages), 13., TEXT))
                            .child(
                                button("overview-next")
                                    .size(px(32.))
                                    .child(glyph("\u{e76c}"))
                                    .on_click(
                                        cx.listener(|s, _, _, cx| s.overview_key("pagedown", cx)),
                                    ),
                            ),
                    ),
            );
        let mut body = col()
            .size_full()
            .gap(px(10.))
            .child(top)
            .child(self.desktop_strip(cx));
        let on_page = &items[(page * 6).min(items.len())..items.len().min((page + 1) * 6)];
        if on_page.is_empty() {
            body = body.child(row().flex_1().justify_center().child(label(
                self.tr("No open windows"),
                16.,
                DIM,
            )))
        }
        let cols = on_page.len().min(3);
        for y in 0..on_page.len().div_ceil(3) {
            let mut line = row().items_stretch().gap(px(12.)).flex_1().min_h_0();
            for x in 0..cols {
                let slot = y * 3 + x;
                let Some(&i) = on_page.get(slot) else {
                    line = line.child(div().flex_1());
                    continue;
                };
                let t = &self.state.tasks[i];
                let key = Key::of(t);
                let current = g.cursor == page * 6 + slot;
                let (id, pid, dest) = (t.id, t.pid, self.id);
                let preview = self.tools.window_tiles[slot].clone();
                let area = canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        if id != 0 {
                            preview
                                .borrow_mut()
                                .draw(dest, id, bounds, window.scale_factor());
                        }
                    },
                )
                .size_full()
                .into_any_element();
                #[cfg(feature = "visual-tests")]
                let area = if let Some(pic) = self.tools.sample_windows.get(i) {
                    img(pic.clone())
                        .size_full()
                        .object_fit(ObjectFit::Cover)
                        .rounded(px(10.))
                        .into_any_element()
                } else {
                    area
                };
                let indicator = if t.active {
                    a
                } else if t.minimized {
                    DIM
                } else {
                    b
                };
                let caption = if t.active {
                    "Active"
                } else if t.minimized {
                    "Minimized"
                } else {
                    "Live preview"
                };
                let tile = col()
                    .relative()
                    .overflow_hidden()
                    .min_w_0()
                    .flex_1()
                    .p(px(9.))
                    .gap(px(8.))
                    .rounded(px(17.))
                    .border_1()
                    .border_color(rgba((indicator << 8) | if current { 245 } else { 72 }))
                    .bg(gradient(if current { tint } else { CARD }, 0x101421))
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .left(px(22.))
                            .w(px(if current { 72. } else { 26. }))
                            .h(px(2.))
                            .rounded_full()
                            .bg(rgb(indicator)),
                    )
                    .child(
                        row()
                            .gap(px(9.))
                            .h(px(32.))
                            .px(px(3.))
                            .child(icon(t))
                            .child(bold(t.title.clone(), 14., TEXT).flex_1().truncate())
                            .child(
                                button(("group-filter", slot))
                                    .h(px(27.))
                                    .px(px(8.))
                                    .bg(rgba(0xffffff12))
                                    .child(
                                        label(t.name.clone(), 12., TEXT).max_w(px(95.)).truncate(),
                                    )
                                    .on_click(cx.listener(move |s, _, _, cx| {
                                        s.open_group(Some(key.clone()), cx)
                                    })),
                            ),
                    )
                    .child(
                        button(("go-window", slot))
                            .on_drag(
                                super::desks::WindowDrag(id, pid, t.name.clone()),
                                |g, _, _, cx| cx.new(|_| g.clone()),
                            )
                            .flex_1()
                            .min_h_0()
                            .w_full()
                            .overflow_hidden()
                            .bg(rgb(0x080b12))
                            .relative()
                            .child(icon(t))
                            .child(div().absolute().inset_0().child(area))
                            .on_click(cx.listener(move |s, _, _, cx| s.focus_window(id, pid, cx))),
                    )
                    .child(
                        row()
                            .gap(px(7.))
                            .h(px(22.))
                            .px(px(4.))
                            .child(div().size(px(6.)).rounded_full().bg(rgb(indicator)))
                            .child(label(self.tr(caption), 11., indicator))
                            .when(current, |r| {
                                r.child(
                                    div()
                                        .flex_1()
                                        .px(px(6.))
                                        .child(div().h(px(1.)).bg(gradient(tint, indicator))),
                                )
                            })
                            .child(div().flex_1())
                            .child(
                                label(format!("{:02}", page * 6 + slot + 1), 11., DIM)
                                    .font_family("Cascadia Mono"),
                            ),
                    );
                line = line.child(tile)
            }
            body = body.child(line);
        }
        body.child(
            row()
                .gap(px(9.))
                .child(glyph("\u{e765}").text_color(rgb(a)))
                .child(
                    label(
                        self.tr(self.tools.desks.error.unwrap_or(
                            "Drag a preview to another desktop · Enter to focus · Esc to return",
                        )),
                        12.,
                        DIM,
                    )
                    .flex_1()
                    .truncate(),
                )
                .when(
                    g.selected.is_some() || self.tools.overview_pid.is_some(),
                    |r| {
                        r.child(
                            button("all-windows")
                                .px(px(12.))
                                .h(px(26.))
                                .bg(rgb(tint))
                                .child(bold(self.tr("All windows"), 12., a))
                                .on_click(cx.listener(|s, _, _, cx| s.open_group(None, cx))),
                        )
                    },
                ),
        )
    }
}
