mod board;
mod studio;
mod surfaces;
use super::Bar;
use crate::{desktop::Task, model::Focus};
use gpui::{prelude::*, *};
use std::time::Instant;

const BG: u32 = 0x10121b;
const CARD: u32 = 0x1a1e2c;
const LINE: u32 = 0x2a3043;
const DIM: u32 = 0xa2abc2;
const TEXT: u32 = 0xf5f6ff;

const IRIS: u32 = 0xb9acff;
const ACTIVE: u32 = 0x34304f;

fn row() -> Div {
    div().flex().items_center()
}
fn col() -> Div {
    div().flex().flex_col()
}
fn label(text: impl Into<SharedString>, size: f32, color: u32) -> Div {
    div()
        .text_size(px(size))
        .text_color(rgb(color))
        .whitespace_nowrap()
        .child(text.into())
}
fn bold(text: impl Into<SharedString>, size: f32, color: u32) -> Div {
    label(text, size, color).font_weight(FontWeight::SEMIBOLD)
}
fn glyph(code: &'static str) -> Div {
    label(code, 15., TEXT).font_family("Segoe Fluent Icons")
}
fn button(id: impl Into<ElementId>) -> Stateful<Div> {
    row()
        .id(id)
        .cursor_pointer()
        .justify_center()
        .rounded(px(9.))
        .hover(|s| s.bg(rgb(LINE)))
}
fn icon(task: &Task) -> AnyElement {
    if let Some(pic) = &task.icon {
        return img(pic.clone()).size(px(26.)).into_any_element();
    }
    row()
        .size(px(26.))
        .justify_center()
        .rounded(px(7.))
        .bg(rgb(ACTIVE))
        .child(bold(
            task.name.chars().take(1).collect::<String>().to_uppercase(),
            15.,
            IRIS,
        ))
        .into_any_element()
}
fn meter(value: u32, color: u32) -> Div {
    div().w_full().h(px(5.)).rounded_full().bg(rgb(LINE)).child(
        div()
            .h_full()
            .rounded_full()
            .w(relative(value as f32 / 100.))
            .bg(rgb(color)),
    )
}
impl Bar {
    fn timer(&self) -> String {
        let d = self.focus.remaining(Instant::now(), self.minutes);
        let s = d.as_secs() + u64::from(d.subsec_nanos() != 0);
        format!("{:02}:{:02}", s / 60, s % 60)
    }

    fn colors(&self) -> (u32, u32, u32) {
        let (a, b, tint) = [
            (0xc4b3ff, 0x68ebcd, 0x39305e),
            (0x76ebdd, 0xa7ceff, 0x123e4b),
            (0xffbd92, 0xff8caf, 0x54283e),
            (0x9bdcff, 0xff9f90, 0x243b62),
        ][self.prefs.theme];
        if let Some(c) = self.prefs.accent {
            (c, b, ((c >> 2) & 0x3f3f3f) + 0x080c16)
        } else {
            (a, b, tint)
        }
    }
    fn tray_slots(&self, width: f32) -> usize {
        let capacity = if self.takeover.is_some() {
            ((width - 945.) / 32.).clamp(0., 32.) as usize
        } else {
            self.tools
                .trays
                .iter()
                .filter(|i| self.prefs.favorites.contains(&i.label()))
                .count()
                .min(3)
        };
        let capacity = if self.auto_tray && self.takeover.is_none() && width > 970. {
            capacity.max(if width >= 1400. { 5 } else { 3 })
        } else {
            capacity
        };
        capacity.min(self.tools.trays.len())
    }
    fn dock(&self, width: f32, cx: &mut Context<Self>) -> Div {
        let (a, b, tint) = self.colors();
        let mut logo = row().gap(px(3.)).w(px(25.)).justify_center();
        for (i, h) in [13., 24., 18., 9.].into_iter().enumerate() {
            logo = logo.child(div().rounded_full().w(px(4.)).h(px(h)).bg(rgb(if i == 3 {
                b
            } else {
                a
            })));
        }
        let count = self.state.tasks.len();
        let slots = self.tray_slots(width);
        let reserve = if self.takeover.is_some() {
            if width > 1400. { 740. } else { 540. }
        } else {
            488.
        };
        let limit = (((width - reserve - 45. - slots as f32 * 32.) / 46.) as usize).max(1);
        let mut apps = row()
            .flex_1()
            .gap(px(4.))
            .justify_center()
            .overflow_hidden();
        let pins = self.prefs.pins.len().min(limit.saturating_sub(2));
        for (i, path) in self.prefs.pins.iter().take(pins).enumerate() {
            let p = path.clone();
            let picture = self.icons[i]
                .as_ref()
                .map(|pic| img(pic.clone()).size(px(26.)).into_any_element())
                .unwrap_or_else(|| glyph("\u{e718}").into_any_element());
            apps = apps.child(
                button(("pinned", i))
                    .on_drag(board::PinDrag(i), |d, _, _, cx| cx.new(|_| d.clone()))
                    .drag_over::<board::PinDrag>(move |s, _, _, _| {
                        s.border_1().border_color(rgb(a))
                    })
                    .on_drop(cx.listener(move |s, d: &board::PinDrag, _, cx| {
                        if d.0 < s.prefs.pins.len() && i < s.prefs.pins.len() {
                            s.prefs.pins.swap(i, d.0);
                            s.icons.swap(i, d.0);
                            s.save();
                            cx.notify()
                        }
                    }))
                    .size(px(42.))
                    .bg(rgb(tint))
                    .child(picture)
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.launch(&p);
                        cx.notify()
                    })),
            );
        }
        if pins > 0 {
            apps = apps.child(div().w(px(1.)).h(px(23.)).mx(px(3.)).bg(rgb(LINE)))
        }
        let visible: Vec<_> = self
            .state
            .tasks
            .iter()
            .filter(|t| !self.prefs.pins[..pins].contains(&t.path))
            .collect();
        let n = limit - pins;
        let shown = n - usize::from(visible.len() > n);
        for t in visible.iter().take(shown) {
            let id = t.id;
            apps = apps.child(
                button(("app", id as usize))
                    .size(px(42.))
                    .relative()
                    .when(t.active, |s| s.bg(rgb(tint)))
                    .child(icon(t))
                    .child(
                        div()
                            .absolute()
                            .bottom(px(1.))
                            .h(px(3.))
                            .rounded_full()
                            .w(px(if t.active { 17. } else { 5. }))
                            .bg(rgb(if t.active {
                                a
                            } else if t.minimized {
                                LINE
                            } else {
                                DIM
                            })),
                    )
                    .on_hover(cx.listener(move |s, over: &bool, _, cx| {
                        if *over && s.expanded {
                            s.selected = Some(id);
                            cx.notify()
                        }
                    }))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.switch(id);
                        cx.notify()
                    })),
            );
        }
        if visible.len() > shown {
            let offset = self
                .state
                .tasks
                .iter()
                .position(|t| t.id == visible[shown].id)
                .unwrap_or_default();
            apps = apps.child(
                button("more")
                    .size(px(42.))
                    .child(bold(format!("+{}", visible.len() - shown), 13., a))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        if !s.expanded {
                            s.toggle()
                        }
                        s.tab = 0;
                        s.query.clear();
                        s.page = offset / 5;
                        cx.notify()
                    })),
            );
        }
        if count == 0 && pins == 0 {
            apps = apps.child(label(self.tr("Desktop"), 13., DIM))
        }
        let plugin = self
            .prefs
            .spotlight
            .as_ref()
            .and_then(|k| self.workspace.catalog.get(k));
        let alert = self.unread && self.last_notice.is_some_and(|t| t.elapsed().as_secs() < 8);
        let status = if alert {
            self.notifications
                .first()
                .map(|n| n.1.clone())
                .unwrap_or_default()
        } else if !matches!(self.focus, Focus::Ready) && self.prefs.widgets[1] {
            self.timer()
        } else if self.track.playing && self.prefs.widgets[2] {
            self.track.title.clone()
        } else if let Some(p) = plugin {
            format!("{}  ·  {}", p.value, p.title)
        } else if self.prefs.widgets[0] {
            format!("CPU  {}%", self.state.usage.unwrap_or(0))
        } else {
            self.tr("Activity").into()
        };
        row()
            .h(px(if let Some(t) = &self.takeover {
                (t.bounds.bottom - t.bounds.top) as f32 / self.screens[0].scale - 2.
            } else {
                66.
            }))
            .flex_shrink_0()
            .px(px(12.))
            .gap(px(8.))
            .child(
                button("home")
                    .h(px(44.))
                    .gap(px(10.))
                    .px(px(11.))
                    .bg(rgb(tint))
                    .child(logo)
                    .child(bold("RustBar", 16., TEXT))
                    .child(glyph(if self.expanded ^ self.top {
                        "\u{e70d}"
                    } else {
                        "\u{e70e}"
                    }))
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.toggle();
                        cx.notify()
                    })),
            )
            .child(apps)
            .child(self.dock_tray(slots, cx))
            .when(self.takeover.is_some(), |dock| {
                dock.child(
                    button("center")
                        .size(px(38.))
                        .child(glyph("\u{e713}"))
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.open_tab(2);
                            cx.notify()
                        })),
                )
            })
            .child(
                button("boards")
                    .size(px(39.))
                    .child(glyph("\u{e80a}"))
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.open_tab(4);
                        cx.notify()
                    })),
            )
            .child(
                button("launch-grid")
                    .size(px(39.))
                    .child(glyph("\u{e721}"))
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.open_tab(3);
                        cx.notify()
                    })),
            )
            .child(
                button("status")
                    .h(px(40.))
                    .max_w(px(if width > 1400. { 280. } else { 157. }))
                    .px(px(11.))
                    .gap(px(8.))
                    .bg(rgb(CARD))
                    .child(
                        div()
                            .size(px(7.))
                            .flex_shrink_0()
                            .rounded_full()
                            .bg(rgb(if self.unread { 0xffb375 } else { b })),
                    )
                    .child(bold(status, 12., b).truncate())
                    .on_click(cx.listener(|s, _, _, cx| {
                        if !s.expanded {
                            s.toggle()
                        }
                        let target = if s.unread {
                            1
                        } else if s.prefs.spotlight.is_some() {
                            4
                        } else {
                            0
                        };
                        s.open_tab(target);
                        cx.notify()
                    })),
            )
            .child(
                button("clock")
                    .h(px(44.))
                    .w(px(74.))
                    .flex_col()
                    .child(bold(self.state.time.clone(), 17., TEXT))
                    .child(label(self.state.date.clone(), 11., DIM))
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.toggle();
                        cx.notify()
                    })),
            )
    }

    fn windows(&self, cx: &mut Context<Self>) -> Div {
        let (a, _, tint) = self.colors();
        let results = self.results();
        let pages = results.len().div_ceil(5).max(1);
        let mut list = col()
            .flex_1()
            .min_w_0()
            .gap(px(7.))
            .child(
                row()
                    .justify_between()
                    .h(px(30.))
                    .child(bold(
                        format!("{}   {}", self.tr("Windows"), results.len()),
                        16.,
                        TEXT,
                    ))
                    .child(
                        row()
                            .gap(px(4.))
                            .child(label(format!("{} / {}", self.page + 1, pages), 12., DIM))
                            .child(
                                button("prev")
                                    .size(px(28.))
                                    .child(glyph("\u{e76b}"))
                                    .on_click(cx.listener(move |s, _, _, cx| {
                                        s.page = (s.page + pages - 1) % pages;
                                        cx.notify()
                                    })),
                            )
                            .child(
                                button("next")
                                    .size(px(28.))
                                    .child(glyph("\u{e76c}"))
                                    .on_click(cx.listener(move |s, _, _, cx| {
                                        s.page = (s.page + 1) % pages;
                                        cx.notify()
                                    })),
                            ),
                    ),
            )
            .child(
                row()
                    .gap(px(10.))
                    .bg(rgb(CARD))
                    .rounded(px(11.))
                    .h(px(37.))
                    .mb(px(4.))
                    .px(px(14.))
                    .child(glyph("\u{e721}"))
                    .child(
                        label(
                            if self.query.is_empty() {
                                self.tr("Find a window").to_owned()
                            } else {
                                self.query.clone()
                            },
                            13.,
                            if self.query.is_empty() { DIM } else { a },
                        )
                        .truncate(),
                    ),
            );
        for &i in results.iter().skip(self.page * 5).take(5) {
            let t = &self.state.tasks[i];
            let id = t.id;
            let path = t.path.clone();
            let pinned = self.prefs.pins.contains(&path);
            let name = if t.minimized {
                format!("{}  ·  {}", t.name, self.tr("Minimized"))
            } else {
                t.name.clone()
            };
            list = list.child(
                row()
                    .h(px(54.))
                    .rounded(px(12.))
                    .bg(rgb(if t.active { tint } else { CARD }))
                    .pr(px(7.))
                    .child(
                        button(("win", id as usize))
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .px(px(12.))
                            .gap(px(12.))
                            .child(icon(t))
                            .child(
                                col()
                                    .flex_1()
                                    .min_w_0()
                                    .child(bold(t.title.clone(), 13., TEXT).truncate())
                                    .child(label(name, 11., DIM).truncate()),
                            )
                            .on_hover(cx.listener(move |s, over: &bool, _, cx| {
                                if *over {
                                    s.selected = Some(id);
                                    cx.notify()
                                }
                            }))
                            .on_click(cx.listener(move |s, _, _, cx| {
                                s.switch(id);
                                cx.notify()
                            })),
                    )
                    .when(!path.is_empty(), |r| {
                        r.child(
                            button(("pin", id as usize))
                                .size(px(31.))
                                .when(pinned, |s| s.bg(rgb(tint)))
                                .child(if pinned {
                                    glyph("\u{e77a}")
                                } else {
                                    glyph("\u{e718}").opacity(0.55)
                                })
                                .on_click(cx.listener(move |s, _, _, cx| {
                                    s.pin(path.clone());
                                    cx.notify()
                                })),
                        )
                    }),
            );
        }
        if results.is_empty() {
            list = list.child(label(self.tr("No windows found"), 14., DIM))
        }
        list
    }
    fn preview_card(&self, cx: &mut Context<Self>) -> Div {
        let (_, b, _) = self.colors();
        let mut card = card().flex_1().gap(px(9.)).child(
            row()
                .justify_between()
                .child(bold(self.tr("Live preview"), 14., TEXT))
                .child(div().size(px(7.)).rounded_full().bg(rgb(b))),
        );
        let tasks = &self.state.tasks;
        let task = tasks
            .iter()
            .find(|t| Some(t.id) == self.selected)
            .or_else(|| tasks.iter().find(|t| t.active))
            .or_else(|| tasks.first());
        if let Some(task) = task {
            let id = task.id;
            let dest = self.id;
            let preview = self.preview.clone();
            let area = canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    preview
                        .borrow_mut()
                        .draw(dest, id, bounds, window.scale_factor());
                },
            )
            .size_full();
            card = card
                .child(
                    button("preview")
                        .flex_1()
                        .w_full()
                        .bg(rgb(0x0c0e17))
                        .child(area)
                        .on_click(cx.listener(move |s, _, _, cx| {
                            s.switch(id);
                            cx.notify()
                        })),
                )
                .child(bold(task.title.clone(), 12., DIM).truncate());
            let mut actions = row().gap(px(4.));
            for (i, name) in ["Snap left", "Fill", "Snap right"].iter().enumerate() {
                actions = actions.child(
                    button(("snap", i))
                        .flex_1()
                        .h(px(31.))
                        .bg(rgb(LINE))
                        .child(bold(self.tr(name), 11., TEXT))
                        .on_click(cx.listener(move |s, _, _, cx| {
                            if let Some(t) = s.state.tasks.iter().find(|t| t.id == id)
                                && !crate::desktop::snap(
                                    t,
                                    s.screens[if s.takeover.is_some() {
                                        0
                                    } else {
                                        s.prefs.screen
                                    }],
                                    if i == 1 { 2 } else { i / 2 },
                                )
                            {
                                s.note(s.tr("Could not move the window").into())
                            }
                            cx.notify()
                        })),
                );
            }
            card.child(actions)
        } else {
            self.preview.borrow_mut().clear();
            card.child(label(self.tr("Select a window"), 13., DIM))
        }
    }
    fn player(&self, cx: &mut Context<Self>) -> Div {
        let (a, b, tint) = self.colors();
        let active = !self.track.title.is_empty();
        let title = if active {
            self.track.title.clone()
        } else {
            self.tr("No active media").into()
        };
        let mut wave = row()
            .justify_center()
            .gap(px(3.))
            .size(px(48.))
            .rounded(px(13.))
            .bg(rgb(tint));
        for (i, h) in [9., 21., 30., 16., 11.].into_iter().enumerate() {
            let bar = div()
                .w(px(3.))
                .h(px(h))
                .rounded_full()
                .bg(rgb(if i < 3 { a } else { b }));
            wave = if self.prefs.motion && self.track.playing {
                wave.child(
                    bar.with_animation(
                        ("wave", i),
                        Animation::new(std::time::Duration::from_millis(460 + i as u64 * 87))
                            .repeat()
                            .with_easing(bounce(ease_in_out)),
                        move |bar, f| bar.h(px(5. + h * f)),
                    ),
                )
            } else {
                wave.child(bar)
            };
        }
        let mut controls = row().gap(px(2.));
        for (i, code) in [
            "\u{e892}",
            if self.track.playing {
                "\u{e769}"
            } else {
                "\u{e768}"
            },
            "\u{e893}",
        ]
        .into_iter()
        .enumerate()
        {
            controls = controls.child(
                button(("media", i))
                    .size(px(34.))
                    .when(i == 1, |s| s.bg(rgb(tint)))
                    .child(glyph(code))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        if s.media.send(i as u8 + 1).is_err() {
                            s.note(s.tr("Media control unavailable").into())
                        }
                        cx.notify()
                    })),
            );
        }
        let art = if let Some(pic) = &self.track.art {
            img(pic.clone())
                .size(px(46.))
                .rounded(px(11.))
                .into_any_element()
        } else {
            wave.into_any_element()
        };
        let duration = self.track.duration;
        let elapsed = self.track.elapsed.min(duration);
        let mut transport = row().items_center();
        if duration > 0 {
            transport = transport.child(
                button("rewind")
                    .h(px(26.))
                    .w(px(25.))
                    .child(label("−10", 11., a))
                    .on_click(cx.listener(|s, _, _, _| {
                        let _ = s.media.send(4);
                    })),
            )
        }
        transport = transport.child(controls);
        if duration > 0 {
            transport = transport.child(
                button("forward")
                    .h(px(26.))
                    .w(px(25.))
                    .child(label("+10", 11., a))
                    .on_click(cx.listener(|s, _, _, _| {
                        let _ = s.media.send(5);
                    })),
            )
        }
        card()
            .h(px(126.))
            .p(px(12.))
            .gap(px(6.))
            .bg(gradient(self.track.accent.unwrap_or(tint), CARD))
            .child(
                row().gap(px(12.)).child(art).child(
                    col()
                        .flex_1()
                        .min_w_0()
                        .child(bold(title, 14., TEXT).truncate())
                        .child(
                            label(
                                if active {
                                    self.track.artist.clone()
                                } else {
                                    self.tr("Open a media player").into()
                                },
                                12.,
                                DIM,
                            )
                            .truncate(),
                        ),
                ),
            )
            .when(duration > 0, |s| {
                s.child(meter((100 * elapsed / duration) as u32, b))
            })
            .child(
                row()
                    .justify_between()
                    .child(label(
                        if duration > 0 {
                            format!(
                                "{}:{:02} / {}:{:02}",
                                elapsed / 60,
                                elapsed % 60,
                                duration / 60,
                                duration % 60
                            )
                        } else {
                            self.tr(if self.track.playing {
                                "Now playing"
                            } else {
                                "Media"
                            })
                            .into()
                        },
                        11.,
                        b,
                    ))
                    .child(transport),
            )
    }
    fn focus_card(&self, cx: &mut Context<Self>) -> Div {
        let (a, _, tint) = self.colors();
        let mut lengths = row().gap(px(4.));
        for n in [15, 25, 50] {
            lengths = lengths.child(
                button(("duration", n as usize))
                    .w(px(32.))
                    .h(px(26.))
                    .when(self.minutes == n, |s| s.bg(rgb(tint)))
                    .child(bold(n.to_string(), 12., a))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.minutes = n;
                        s.focus = Focus::Ready;
                        cx.notify()
                    })),
            );
        }
        let action = match self.focus {
            Focus::Ready => "Start",
            Focus::Paused(_) => "Resume",
            Focus::Running(_) => "Pause",
            Focus::Done => "Restart",
        };
        card()
            .flex_1()
            .justify_between()
            .bg(gradient(tint, BG))
            .child(
                row()
                    .justify_between()
                    .child(bold(self.tr("Focus"), 15., TEXT))
                    .child(lengths),
            )
            .child(
                row()
                    .relative()
                    .h(px(86.))
                    .overflow_hidden()
                    .rounded(px(12.))
                    .bg(gradient(tint, BG))
                    .child(crate::art::horizon(self.prefs.theme))
                    .child(
                        bold(self.timer(), 36., TEXT)
                            .relative()
                            .ml(px(14.))
                            .mt(px(-12.)),
                    ),
            )
            .child(meter(
                (100.
                    * (1.
                        - self
                            .focus
                            .remaining(Instant::now(), self.minutes)
                            .as_secs_f32()
                            / (self.minutes * 60) as f32)) as u32,
                a,
            ))
            .child(
                row()
                    .gap(px(8.))
                    .child(
                        button("reset")
                            .size(px(34.))
                            .child(glyph("\u{e777}"))
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.focus = Focus::Ready;
                                cx.notify()
                            })),
                    )
                    .child(
                        row()
                            .id("start")
                            .cursor_pointer()
                            .justify_center()
                            .rounded(px(11.))
                            .flex_1()
                            .h(px(34.))
                            .bg(rgb(a))
                            .hover(|s| s.opacity(0.85))
                            .child(bold(self.tr(action), 13., BG))
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.focus.toggle(Instant::now(), s.minutes);
                                cx.notify()
                            })),
                    ),
            )
    }
    fn system(&self) -> Div {
        let (a, b, _) = self.colors();
        let chart = crate::art::trace(self.history, b);
        card()
            .h(px(167.))
            .justify_between()
            .child(
                row()
                    .justify_between()
                    .child(bold("CPU", 13., TEXT))
                    .child(bold(format!("{}%", self.state.usage.unwrap_or(0)), 14., b)),
            )
            .child(chart)
            .child(
                row()
                    .justify_between()
                    .child(bold(self.tr("Memory"), 13., TEXT))
                    .child(bold(format!("{}%", self.state.ram), 14., a)),
            )
            .child(meter(self.state.ram, a))
    }
    fn shortcuts(&self, cx: &mut Context<Self>) -> Div {
        let mut grid = card()
            .flex_1()
            .gap(px(5.))
            .child(bold(self.tr("Quick access"), 16., TEXT));
        for (i, (key, code, cmd)) in [
            ("Files", "\u{e8b7}", "explorer.exe"),
            ("Task Manager", "\u{e9d9}", "taskmgr.exe"),
            ("Settings", "\u{e713}", "ms-settings:"),
            ("Audio", "\u{e767}", "ms-settings:sound"),
            ("Network", "\u{e774}", "ms-settings:network"),
            ("Notifications", "\u{e7f4}", "ms-settings:notifications"),
        ]
        .into_iter()
        .enumerate()
        {
            grid = grid.child(
                button(("quick", i))
                    .justify_start()
                    .h(px(39.))
                    .gap(px(10.))
                    .px(px(10.))
                    .child(glyph(code))
                    .child(label(self.tr(key), 13., TEXT))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        let mut process = std::process::Command::new(if cmd.starts_with("ms-") {
                            "explorer.exe"
                        } else {
                            cmd
                        });
                        if cmd.starts_with("ms-") {
                            process.arg(cmd);
                        }
                        if process.spawn().is_ok() {
                            s.toggle()
                        } else {
                            s.note(s.tr("Could not launch this app").into())
                        }
                        cx.notify()
                    })),
            );
        }
        grid
    }
    fn settings(&self, cx: &mut Context<Self>) -> Div {
        let (a, _, tint) = self.colors();
        let mut choices = card().w(relative(0.44)).justify_between().child(bold(
            self.tr("Appearance"),
            18.,
            TEXT,
        ));
        for (index, (name, current, values)) in [
            (
                "Color",
                self.prefs.theme,
                &["Violet", "Lagoon", "Ember", "Metro"][..],
            ),
            (
                "Surface",
                self.prefs.material,
                &["Mica", "Acrylic", "Solid"][..],
            ),
            ("Position", usize::from(!self.top), &["Top", "Bottom"][..]),
            ("Language", self.prefs.language, &["English", "Türkçe"][..]),
            (
                "Motion",
                usize::from(!self.prefs.motion),
                &["On", "Off"][..],
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let mut options = row().gap(px(4.));
            for (i, key) in values.iter().enumerate() {
                options = options.child(
                    button(("choice", index * 4 + i))
                        .h(px(33.))
                        .px(px(11.))
                        .when(i == current, |s| s.bg(rgb(tint)))
                        .child(bold(self.tr(key), 12., if i == current { a } else { DIM }))
                        .on_click(cx.listener(move |s, _, window, cx| {
                            match index {
                                0 => {
                                    s.prefs.theme = i;
                                    s.prefs.accent = None
                                }
                                1 => {
                                    s.prefs.material = i;
                                    window.set_background_appearance(
                                        gpui::WindowBackgroundAppearance::Opaque,
                                    );
                                    window.set_background_appearance(s.prefs.appearance())
                                }
                                2 => {
                                    if s.takeover.is_some() {
                                        s.change_mode()
                                    }
                                    s.top = i == 0;
                                    s.place()
                                }
                                3 => s.prefs.language = i,
                                _ => s.prefs.motion = i == 0,
                            }
                            s.save();
                            cx.notify()
                        })),
                );
            }
            choices = choices.child(
                row()
                    .justify_between()
                    .child(label(self.tr(name), 14., TEXT))
                    .child(options),
            );
        }
        choices = choices.child(
            row()
                .justify_between()
                .child(label(self.tr("Display"), 14., TEXT))
                .child(
                    button("screen")
                        .px(px(12.))
                        .h(px(34.))
                        .bg(rgb(tint))
                        .child(bold(
                            format!("{} / {}   ›", self.prefs.screen + 1, self.screens.len()),
                            13.,
                            a,
                        ))
                        .on_click(cx.listener(|s, _, _, cx| {
                            if s.takeover.is_some() {
                                s.change_mode()
                            }
                            s.prefs.screen = (s.prefs.screen + 1) % s.screens.len();
                            s.place();
                            s.save();
                            cx.notify()
                        })),
                ),
        );
        choices = choices.child(
            button("mode")
                .h(px(34.))
                .bg(rgb(tint))
                .child(bold(
                    self.tr(if self.takeover.is_some() {
                        "Restore Windows taskbar"
                    } else {
                        "Use as taskbar"
                    }),
                    13.,
                    a,
                ))
                .on_click(cx.listener(|s, _, _, cx| {
                    s.change_mode();
                    cx.notify()
                })),
        );
        let mut widgets = card()
            .flex_1()
            .gap(px(12.))
            .child(bold(self.tr("Widgets"), 17., TEXT));
        for (i, key) in ["System", "Focus", "Media", "Live preview"]
            .into_iter()
            .enumerate()
        {
            let on = self.prefs.widgets[i];
            widgets = widgets.child(
                button(("widget", i))
                    .h(px(47.))
                    .px(px(10.))
                    .justify_between()
                    .child(label(self.tr(key), 14., TEXT))
                    .child(
                        row()
                            .w(px(38.))
                            .h(px(22.))
                            .px(px(3.))
                            .rounded_full()
                            .bg(rgb(if on { a } else { LINE }))
                            .when(on, |s| s.justify_end())
                            .child(div().size(px(16.)).rounded_full().bg(rgb(if on {
                                BG
                            } else {
                                DIM
                            }))),
                    )
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.prefs.widgets[i] = !on;
                        s.save();
                        cx.notify()
                    })),
            );
        }
        let mut pins =
            card()
                .flex_1()
                .min_w_0()
                .gap(px(9.))
                .child(bold(self.tr("Pinned apps"), 17., TEXT));
        if self.prefs.pins.is_empty() {
            pins = pins.child(
                div()
                    .text_size(px(13.))
                    .text_color(rgb(DIM))
                    .child(self.tr("Pin apps from the window list")),
            )
        }
        for (i, path) in self.prefs.pins.iter().enumerate() {
            let p = path.clone();
            let name = std::path::Path::new(path)
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            pins = pins.child(
                button(("remove", i))
                    .justify_between()
                    .gap(px(8.))
                    .h(px(41.))
                    .px(px(9.))
                    .child(label(name, 13., TEXT).truncate())
                    .child(glyph("\u{e711}"))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.pin(p.clone());
                        cx.notify()
                    })),
            );
        }
        row()
            .size_full()
            .items_stretch()
            .gap(px(14.))
            .child(choices)
            .child(widgets)
            .child(pins)
    }
    fn launcher(&self, cx: &mut Context<Self>) -> Div {
        let (a, _, tint) = self.colors();
        let results = crate::launcher::matches(&self.apps, &self.query);
        let mut list = col()
            .id(("applications", self.query.len()))
            .overflow_y_scroll()
            .flex_1()
            .gap(px(6.));
        if self.query.starts_with('@') {
            for i in self.results() {
                let t = &self.state.tasks[i];
                let id = t.id;
                list = list.child(
                    button(("jump-window", i))
                        .justify_start()
                        .gap(px(13.))
                        .px(px(15.))
                        .h(px(45.))
                        .flex_shrink_0()
                        .bg(rgb(CARD))
                        .child(icon(t))
                        .child(label(t.title.clone(), 13., TEXT).truncate())
                        .on_click(cx.listener(move |s, _, _, cx| {
                            s.switch(id);
                            cx.notify()
                        })),
                );
            }
        } else if self.query.starts_with('#') {
            for i in crate::launcher::filter_files(&self.prefs.shelf, &self.query) {
                let path = &self.prefs.shelf[i];
                list = list.child(
                    button(("jump-file", i))
                        .justify_start()
                        .gap(px(13.))
                        .px(px(15.))
                        .h(px(45.))
                        .flex_shrink_0()
                        .bg(rgb(CARD))
                        .child(glyph("\u{e8b7}"))
                        .child(label(path.display().to_string(), 13., TEXT).truncate())
                        .on_click(cx.listener(move |s, _, _, cx| {
                            s.open_file(i);
                            cx.notify()
                        })),
                );
            }
        } else if self.query.starts_with('=') {
            list = list
                .child(bold(
                    crate::launcher::calculate(&self.query).unwrap_or_else(|| "…".into()),
                    36.,
                    a,
                ))
                .child(label(self.tr("Enter to copy"), 13., DIM));
        } else if self.query.starts_with('/') {
            for (cmd, tab) in crate::launcher::COMMANDS {
                if cmd.starts_with(&self.query) {
                    list = list.child(
                        button(("cmd", tab))
                            .justify_start()
                            .h(px(44.))
                            .bg(rgb(CARD))
                            .px(px(12.))
                            .child(bold(cmd, 15., a))
                            .on_click(cx.listener(move |s, _, _, cx| s.navigate(tab, cx))),
                    );
                }
            }
        } else if results.is_empty() {
            list = list.child(label(self.tr("No apps found"), 14., DIM))
        }
        for (rank, i) in results.iter().copied().enumerate() {
            let app = &self.apps[i];
            list = list.child(
                button(("launch", i))
                    .flex_shrink_0()
                    .h(px(46.))
                    .px(px(15.))
                    .justify_start()
                    .gap(px(14.))
                    .bg(rgb(if rank == 0 { tint } else { CARD }))
                    .child(
                        bold(
                            app.name.chars().take(1).collect::<String>().to_uppercase(),
                            17.,
                            a,
                        )
                        .w(px(23.)),
                    )
                    .child(label(app.name.clone(), 14., TEXT).flex_1().truncate())
                    .child(glyph(if rank == 0 { "\u{e751}" } else { "\u{e72a}" }))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.run_app(i);
                        cx.notify()
                    })),
            );
        }
        row()
            .size_full()
            .items_stretch()
            .gap(px(15.))
            .child(
                col()
                    .w(relative(0.65))
                    .gap(px(12.))
                    .child(
                        row()
                            .h(px(52.))
                            .px(px(16.))
                            .rounded(px(13.))
                            .gap(px(13.))
                            .bg(rgb(CARD))
                            .child(glyph("\u{e721}"))
                            .child(
                                bold(
                                    if self.query.is_empty() {
                                        self.tr("Apps, @windows, #files, /commands or =math")
                                            .to_owned()
                                    } else {
                                        self.query.clone()
                                    },
                                    16.,
                                    TEXT,
                                )
                                .flex_1()
                                .truncate(),
                            )
                            .when(!self.query.starts_with(['#', '@', '/', '=']), |s| {
                                s.child(label(results.len().to_string(), 13., a))
                            }),
                    )
                    .child(list),
            )
            .child(self.shortcuts(cx))
    }
    fn panel(&self, width: f32, cx: &mut Context<Self>) -> Div {
        let body = match self.tab {
            1 => self.inbox(cx),
            2 => self.settings(cx),
            3 => self.launcher(cx),
            4 => self.board(cx),
            5 => self.home(cx),
            6 => self.shelf(cx),
            7 => self.dev(cx),
            8 => self.terminal(cx),
            9 => self.tray_panel(cx),
            10 => self.studio(cx),
            _ => {
                let [system, focus, media, preview] = self.prefs.widgets;
                let mut body = row()
                    .size_full()
                    .items_stretch()
                    .gap(px(15.))
                    .child(self.windows(cx));
                if preview || media {
                    let mut center = col()
                        .w(relative(if width < 860. { 0.32 } else { 0.33 }))
                        .gap(px(12.));
                    if preview {
                        center = center.child(self.preview_card(cx))
                    }
                    if media {
                        center = center.child(self.player(cx))
                    }
                    body = body.child(center);
                }
                if system || focus {
                    let mut right = col().w(relative(0.265)).gap(px(12.));
                    if focus {
                        right = right.child(self.focus_card(cx))
                    }
                    if system {
                        right = right.child(self.system())
                    }
                    body = body.child(right);
                }
                if !system && !focus && !preview && !media {
                    body = body.child(self.shortcuts(cx))
                }
                body
            }
        };
        let pad = [10., 17., 23.][self.prefs.density.min(2)];
        row()
            .size_full()
            .items_stretch()
            .child(self.nav(cx, width < 1100.))
            .child(div().flex_1().min_w_0().p(px(pad)).child(body))
    }
}
fn gradient(a: u32, b: u32) -> Background {
    linear_gradient(
        135.,
        linear_color_stop(rgb(a), 0.),
        linear_color_stop(rgb(b), 1.),
    )
}
fn card() -> Div {
    col()
        .p(px(16.))
        .rounded(px(18.))
        .border_1()
        .border_color(rgba(0xffffff12))
        .bg(rgb(CARD))
}
impl Render for Bar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let width = f32::from(window.viewport_size().width);
        let visible = if self.expanded && self.tab == 9 {
            self.filtered_tray()
                .len()
                .saturating_sub(self.tools.tray_page * 12)
                .min(12)
        } else {
            0
        };
        for (i, tile) in self.tools.tray_tiles.iter().enumerate() {
            if (i >= visible && i < 12) || i >= 12 + self.tray_slots(width) {
                tile.borrow_mut().clear()
            }
        }
        let dock = self.dock(width, cx);
        let mut root = col()
            .id("shell-root")
            .on_drop(cx.listener(|s, paths: &ExternalPaths, _, cx| s.drop_paths(paths, cx)))
            .track_focus(&self.keyboard)
            .on_key_down(cx.listener(Self::key))
            .size_full()
            .font_family("Segoe UI")
            .text_color(rgb(TEXT))
            .bg(rgba(
                if self.prefs.material == 2 || self.takeover.is_some() {
                    0x0c0f19ff
                } else {
                    0x050611ed
                },
            ))
            .border_1()
            .border_color(rgba(0xffffff22));
        if !self.expanded || self.tab != 0 || !self.prefs.widgets[3] {
            self.preview.borrow_mut().clear()
        }
        if self.expanded {
            let panel = row()
                .justify_center()
                .items_stretch()
                .flex_1()
                .min_h_0()
                .child(
                    div()
                        .w(px(width.min(1220.) - 2.))
                        .flex()
                        .flex_col()
                        .child(self.panel(width.min(1220.), cx)),
                );
            let panel = if self.prefs.motion {
                panel
                    .with_animation(
                        ("reveal", self.tab),
                        Animation::new(std::time::Duration::from_millis(170))
                            .with_easing(ease_in_out),
                        |d, t| d.opacity(0.35 + 0.65 * t),
                    )
                    .into_any_element()
            } else {
                panel.into_any_element()
            };
            let line = div().h(px(1.)).bg(rgb(LINE));
            root = if self.top {
                root.child(dock).child(line).child(panel)
            } else {
                root.child(panel).child(line).child(dock)
            };
        } else {
            root = root.child(dock)
        }
        root
    }
}
