mod activity_tools;
mod arrange;
mod board;
mod center;
mod chat;
mod clips;
mod containers;
mod designs;
mod desks;
mod displays;
mod drop_panel;
mod feed;
mod forms;
mod gallery;
mod glance;
mod insights;
mod inspector;
mod island;
mod launch;
mod library;
mod live;
mod markets;
mod materials;
mod meeting;
mod motion;
mod overview;
mod pacing;
mod performance;
mod planner;
mod pocket;
mod prism;
mod proof;
mod pulse;
mod quick_center;
mod quota_panel;
mod reminders;
mod remove;
mod runs;
mod schedule;
mod screen_time;
mod store;
mod studio;
mod surfaces;
mod themes;
mod turntable;
mod updates;
mod usage_panel;
mod utilities;
mod versions;
mod work_sets;
mod world;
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
        let (a, b, tint) = crate::forms::PALETTE[self.prefs.theme];
        if let Some(pack) = &self.prefs.pack {
            return (pack.colors[0], pack.colors[1], pack.colors[2]);
        }
        if let Some(c) = self.prefs.accent {
            (c, b, ((c >> 2) & 0x3f3f3f) + 0x080c16)
        } else {
            (a, b, tint)
        }
    }
    fn tray_slots(&self, width: f32) -> usize {
        if matches!(self.tab, 11 | 12)
            || self.tools.trays.is_empty()
            || (self.takeover.is_none()
                && !self.auto_tray
                && !self.local_icons
                && self.prefs.favorites.is_empty())
        {
            return 0;
        }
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
        let capacity =
            if (self.auto_tray || self.local_icons) && self.takeover.is_none() && width > 970. {
                capacity.max(if width >= 1400. { 5 } else { 3 })
            } else {
                capacity
            };
        self.tools
            .trays
            .iter()
            .filter(|v| self.on_dock(v))
            .take(capacity)
            .count()
    }
    // Pointer and spring updates share one pending request per window.
    // Always consume the newest target when the compositor is ready.
    fn request_motion(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.tools.motion_pending {
            return;
        }
        self.tools.motion_pending = true;
        let bar = cx.weak_entity();
        window.on_next_frame(move |_, cx| {
            let _ = bar.update(cx, |bar, cx| {
                bar.tools.motion_pending = false;
                cx.notify()
            });
        });
    }
    fn lens_button(
        &self,
        item: Stateful<Div>,
        slot: usize,
        picture: AnyElement,
        key: crate::groups::Key,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let zoom = self.tools.lens.get(slot);
        let (a, b, _) = self.colors();
        let center = std::rc::Rc::new(std::cell::Cell::new(0.));
        let capture = center.clone();
        let area = canvas(
            move |bounds, _, _| capture.set(f32::from(bounds.center().x)),
            move |bounds, _, window, _| {
                if zoom <= 0.01 {
                    return;
                }
                // Reuse the hit target's canvas. The rim and reflection stay
                // anchored even while the icon moves independently.
                let center = bounds.center();
                let glow = |width: f32, height: f32, y: f32, color: u32| {
                    let half = point(px(width * 0.5), px(height * 0.5));
                    fill(
                        Bounds::new(
                            center - half + point(px(0.), px(y)),
                            size(px(width), px(height)),
                        ),
                        rgba(color),
                    )
                    .corner_radii(px(height * 0.5))
                };
                for i in [0., 1., 2., 3.] {
                    window.paint_quad(glow(
                        (28. + i * 10.) * zoom,
                        (12. + i * 9.) * zoom,
                        9. * zoom,
                        (a << 8) | (19. * zoom) as u32,
                    ));
                }
                let surface = linear_gradient(
                    145.,
                    linear_color_stop(rgba((a << 8) | (zoom * 88.) as u32), 0.),
                    linear_color_stop(rgba((b << 8) | (zoom * 38.) as u32), 1.),
                );
                window.paint_quad(quad(
                    bounds,
                    px(14.),
                    surface,
                    px(1.),
                    rgba((a << 8) | (zoom * 136.) as u32),
                    BorderStyle::default(),
                ));
                // The two arcs are antipodal. Rotate one precomputed unit arc
                // instead of evaluating 26 trigonometric pairs for every icon.
                static ARC: std::sync::LazyLock<[(f32, f32); 13]> =
                    std::sync::LazyLock::new(|| {
                        std::array::from_fn(|i| (i as f32 * 0.16).sin_cos())
                    });
                let (s, c) = (zoom * 1.1).sin_cos();
                let mut arcs = [PathBuilder::stroke(px(1.3)), PathBuilder::stroke(px(1.3))];
                for (i, &(y, x)) in ARC.iter().enumerate() {
                    let delta = point(
                        px((c * x - s * y) * (16. + 9. * zoom)),
                        px((s * x + c * y) * (13. + 9. * zoom)),
                    );
                    if i == 0 {
                        arcs[0].move_to(center + delta);
                        arcs[1].move_to(center - delta);
                    } else {
                        arcs[0].line_to(center + delta);
                        arcs[1].line_to(center - delta);
                    }
                }
                for (arc, color) in arcs.into_iter().zip([a, b]) {
                    if let Ok(path) = arc.build() {
                        window.paint_path(path, rgba((color << 8) | (zoom * 172.) as u32))
                    }
                }
                window.paint_quad(glow(
                    26. * zoom,
                    2.,
                    25. * zoom,
                    (a << 8) | (234. * zoom) as u32,
                ));
            },
        )
        .absolute()
        .inset_0();
        let lift = if self.takeover.is_some() {
            0.
        } else if self.top {
            6.
        } else {
            -6.
        };
        item.child(area)
            .child(
                row()
                    .relative()
                    .justify_center()
                    .flex_shrink_0()
                    .top(px(lift * zoom))
                    .child(picture),
            )
            .on_mouse_move(cx.listener(move |s, event: &MouseMoveEvent, window, cx| {
                if s.motion_allowed()
                    && s.tools
                        .lens
                        .point(slot, (f32::from(event.position.x) - center.get()) / 46.)
                {
                    s.request_motion(window, cx)
                }
            }))
            .on_hover(cx.listener(move |s, over: &bool, window, cx| {
                if *over
                    && s.prefs.hover_peek
                    && !s.expanded
                    && s.tools.groups.members.contains_key(&key)
                {
                    s.tools.hover = Some((key.clone(), Instant::now()))
                }
                if !*over {
                    if s.tools.hover.as_ref().is_some_and(|(k, _)| *k == key) {
                        s.tools.hover = None
                    }
                    s.tools.lens.leave(slot);
                    s.request_motion(window, cx)
                }
            }))
    }
    fn lens_size(&self, slot: usize) -> f32 {
        26. + self.tools.lens.get(slot)
            * if self.takeover.is_some() {
                8.
            } else if self.prefs.design == Some(2) {
                21.
            } else {
                16.
            }
    }
    fn update_badge(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        button("dock-update")
            .size(px(34.))
            .flex_shrink_0()
            .rounded_full()
            .bg(gradient(0x96ffdb, 0x72bbff))
            .child(glyph("\u{e896}").text_color(rgb(BG)))
            .on_click(cx.listener(|s, _, _, cx| s.navigate(15, cx)))
    }
    fn dock(&self, width: f32, slots: usize, cx: &mut Context<Self>) -> Div {
        let (a, b, tint) = self.colors();
        let a = if self.track.playing && self.prefs.accent.is_none() {
            self.track
                .accent
                .map_or(a, |c| motion::blend(c, 0xffffff, 0.56))
        } else {
            a
        };
        let mut logo = row().gap(px(3.)).w(px(25.)).justify_center();
        for (i, h) in [13., 24., 18., 9.].into_iter().enumerate() {
            logo = logo.child(div().rounded_full().w(px(4.)).h(px(h)).bg(rgb(if i == 3 {
                b
            } else {
                a
            })));
        }
        let count = self.state.tasks.len();

        let islands = !self.expanded && self.takeover.is_none() && width >= 850.;
        let reserve = if islands {
            crate::desktop::LEFT + crate::desktop::RIGHT + 2. * crate::desktop::GAP + 12.
                - slots as f32 * 32.
        } else if self.takeover.is_some() {
            if width > 1400. { 740. } else { 540. }
        } else {
            488.
        };
        let feed = self.tools.feed.summary(
            &self.tools.center,
            matches!(self.focus, Focus::Running(_)),
            Instant::now(),
        );
        let feed_width = if islands {
            149.
        } else if width >= 1200. {
            218.
        } else {
            124.
        };
        let reserve = reserve
            + if !islands && feed.is_some() {
                feed_width + 8.
            } else {
                0.
            };
        let quota = if width >= 1040. {
            self.tools.quota.strongest(crate::quota::now())
        } else {
            None
        };
        let reserve = reserve + if islands { 0. } else { 38. };
        let reserve = reserve + if quota.is_some() { 152. } else { 0. };
        let grip = !self.expanded;
        let agenda = &self.tools.schedule;
        let meeting = if grip && width >= 1040. && !agenda.rows.is_empty() {
            let now = agenda.time();
            agenda
                .current(now)
                .next()
                .filter(|s| s.start - now < 3600)
                .map(|s| {
                    if s.start <= now {
                        self.tr("Live").to_owned()
                    } else {
                        s.countdown(now)
                    }
                })
        } else {
            None
        };
        let drop_on = grip && self.tools.drop_link.running();
        let reserve = reserve + if drop_on { 74. } else { 0. };
        let awake = grip && self.tools.utilities.left() > 0;
        let reserve = reserve + if awake { 84. } else { 0. };
        let reserve = reserve + if meeting.is_some() { 96. } else { 0. };
        let recent = grip && !self.tools.recent.files.is_empty() && width >= 970.;
        let reserve = reserve + if grip { 32. } else { 0. } + if recent { 56. } else { 0. };
        let update = self.tools.update.available.is_some();
        let reserve = reserve + if update { 40. } else { 0. };
        let limit = (((width - reserve - 45. - slots as f32 * 32.) / 46.) as usize).max(1);
        let mut apps = row()
            .h_full()
            .flex_1()
            .gap(px(4.))
            .justify_center()
            .overflow_hidden();
        let pins = self.prefs.pins.len().min(limit.saturating_sub(2));
        let keys = &self.tools.pins.keys[..pins];
        for (i, (path, key)) in self
            .tools
            .pins
            .paths
            .iter()
            .zip(keys.iter().cloned())
            .enumerate()
        {
            let p = path.clone();
            let running = self.tools.groups.members.get(&key).map_or(0, Vec::len);
            let right = key.clone();
            let peek = key.clone();
            let size = self.lens_size(i);
            let picture = self.icons[i]
                .as_ref()
                .map(|pic| img(pic.clone()).size(px(size)).into_any_element())
                .unwrap_or_else(|| {
                    glyph("\u{e718}")
                        .text_size(px(size * 0.68))
                        .into_any_element()
                });
            apps = apps.child(
                self.lens_button(
                    button(("pinned", i))
                        .on_mouse_down(
                            MouseButton::Middle,
                            cx.listener(move |s, _, _, cx| s.peek_group(peek.clone(), cx)),
                        )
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
                        .bg(rgba((a << 8) | 25))
                        .relative(),
                    i,
                    picture,
                    key.clone(),
                    cx,
                )
                .when(running > 0, |r| {
                    r.child(
                        div()
                            .absolute()
                            .bottom(px(1.))
                            .h(px(3.))
                            .w(px(14.))
                            .rounded_full()
                            .bg(rgb(a)),
                    )
                })
                .when(running > 1, |r| r.child(overview::counter(running, a)))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |s, _, _, cx| s.open_group(Some(right.clone()), cx)),
                )
                .on_click(cx.listener(move |s, _, _, cx| {
                    if s.tools.groups.members.contains_key(&key) {
                        s.group_click(&key, cx)
                    } else {
                        s.launch(&p);
                    }
                    cx.notify()
                })),
            );
        }
        if pins > 0 {
            apps = apps.child(div().w(px(1.)).h(px(23.)).mx(px(3.)).bg(rgb(LINE)))
        }
        apps = self.running_groups(apps, keys, limit - pins, cx);
        if count == 0 && pins == 0 {
            apps = apps.child(label(self.tr("Desktop"), 13., DIM))
        }
        let plugin = self
            .prefs
            .spotlight
            .as_ref()
            .filter(|k| !self.prefs.disabled_plugins.contains(k))
            .and_then(|k| self.workspace.catalog.get(k));
        let alert = self.unread && self.last_notice.is_some_and(|t| t.elapsed().as_secs() < 8);
        let live = self.live_count_island();
        let transfer = self.tools.downloads.items.iter().find(|t| t.active());
        let agent = self.tools.agents.iter().find(|a| !a.ended);
        let status = if alert {
            self.notifications
                .first()
                .map(|n| n.1.clone())
                .unwrap_or_default()
        } else if let Some(t) = transfer {
            t.percent()
                .map(|n| format!("↓ {n}%"))
                .unwrap_or_else(|| format!("↓ {}/s", crate::downloads::bytes(t.rate as u64)))
        } else if !matches!(self.focus, Focus::Ready) && self.prefs.widgets[1] {
            self.timer()
        } else if self.track.playing && self.prefs.widgets[2] {
            self.track.title.clone()
        } else if let Some(session) = agent {
            format!("{} · {}", session.name, live::duration(session.elapsed))
        } else if self.tools.controls.charging {
            self.tools
                .controls
                .battery
                .map(|n| format!("{n}%"))
                .unwrap_or_else(|| self.tr("Charging").into())
        } else if let Some(p) = plugin {
            format!("{}  ·  {}", p.value, p.title)
        } else if self.prefs.widgets[0] {
            format!("CPU  {}%", self.state.usage.unwrap_or(0))
        } else {
            self.tr("Activity").into()
        };

        if islands {
            let light = self.tools.light.x();
            let form = self.prefs.form;
            let peak = self.tools.lens.peak();
            let shell = || row().h(px(50.)).relative();
            let surfaces = crate::forms::pieces(form, width).map(|p| {
                let color = if self.prefs.design.is_some() || form != 0 {
                    motion::blend(0x171b28, a, 0.12)
                } else {
                    0x171b28
                };
                div()
                    .absolute()
                    .left(px(p.left - 1.))
                    .top(px(p.top() - 1.))
                    .w(px(p.right - p.left))
                    .h(px(p.height))
                    .rounded(px(p.radius))
                    .overflow_hidden()
                    .border_1()
                    .border_color(rgba((a << 8) | (49 + (95. * peak) as u32)))
                    .bg(gradient(color, 0x080b12))
                    .child(prism::glass(a, b, 0., light))
            });
            let (volume, muted) = self.tools.controls.audio.unwrap_or((0, false));
            let mut action = button("pulse")
                .on_scroll(cx.listener(|s, e: &ScrollEvent, _, cx| s.dock_scroll(e, cx)))
                .flex_1()
                .min_w_0()
                .h(px(40.))
                .rounded_full()
                .px(px(8.))
                .gap(px(9.))
                .on_click(cx.listener(|s, _, _, cx| {
                    s.toggle_island();
                    cx.notify()
                }))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |s, _, _, cx| {
                        if alert {
                            s.navigate(1, cx)
                        } else {
                            s.tools.music = s.track.playing
                                && s.prefs.widgets[2]
                                && matches!(s.focus, Focus::Ready);
                            s.navigate(11, cx)
                        }
                    }),
                );
            if !alert
                && transfer.is_none()
                && matches!(self.focus, Focus::Ready)
                && self.prefs.widgets[2]
                && self.track.playing
                && let Some(pic) = &self.track.art
            {
                action = action.child(img(pic.clone()).size(px(32.)).rounded_full());
            } else {
                action = action.child(
                    row()
                        .size(px(31.))
                        .justify_center()
                        .rounded_full()
                        .bg(rgb(tint))
                        .child(
                            glyph(if alert {
                                "\u{e715}"
                            } else if transfer.is_some() {
                                "\u{e896}"
                            } else if matches!(self.focus, Focus::Ready)
                                && !self.track.playing
                                && agent.is_some()
                            {
                                "\u{e756}"
                            } else if matches!(self.focus, Focus::Ready)
                                && !self.track.playing
                                && self.tools.controls.charging
                            {
                                "\u{e945}"
                            } else if !matches!(self.focus, Focus::Ready) {
                                "\u{e916}"
                            } else {
                                "\u{e9d9}"
                            })
                            .text_color(rgb(a)),
                        ),
                );
            }
            let mut bars = row().gap(px(2.));
            let peaks = self.levels();
            for j in 0..10 {
                let h = if self.track.playing
                    && self.prefs.widgets[2]
                    && !alert
                    && matches!(self.focus, Focus::Ready)
                {
                    3. + peaks.0[38 + j] * 21.
                } else {
                    4. + self.history[30 + j] as f32 * 0.19
                };
                bars = bars.child(div().rounded_full().w(px(2.)).h(px(h)).bg(rgb(if j < 7 {
                    a
                } else {
                    b
                })));
            }
            let start = shell()
                .w(px(crate::desktop::LEFT - 1.))
                .px(px(6.))
                .child(
                    button("home")
                        .size(px(40.))
                        .rounded_full()
                        .child(logo)
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener(|s, _, _, cx| {
                                s.toggle_island();
                                cx.notify()
                            }),
                        )
                        .on_click(cx.listener(|s, _, _, cx| s.navigate(5, cx))),
                )
                .child(div().w(px(1.)).h(px(21.)).bg(rgb(LINE)))
                .map(|r| {
                    if let Some(data) = feed {
                        r.child(
                            button("feed-island")
                                .size(px(34.))
                                .rounded_full()
                                .child(bars)
                                .on_scroll(
                                    cx.listener(|s, e: &ScrollEvent, _, cx| s.dock_scroll(e, cx)),
                                )
                                .on_click(cx.listener(|s, _, _, cx| {
                                    s.toggle_island();
                                    cx.notify()
                                })),
                        )
                        .child(self.dock_feed(data, feed_width, cx))
                    } else if let Some(i @ (0 | 3..=9)) = self.prefs.design {
                        r.child(self.design_strip(i, cx))
                    } else {
                        r.child(
                            action
                                .child(bold(status, 13., TEXT).flex_1().truncate())
                                .child(if live > 1 {
                                    row()
                                        .rounded_full()
                                        .px(px(8.))
                                        .h(px(23.))
                                        .gap(px(5.))
                                        .bg(rgba(0x84f6d523))
                                        .child(div().rounded_full().size(px(5.)).bg(rgb(0x84f6d5)))
                                        .child(bold(live.to_string(), 12., 0x84f6d5))
                                } else {
                                    bars
                                }),
                        )
                    }
                });
            let center = shell()
                .h(px(60.))
                .flex_1()
                .min_w_0()
                .px(px(6.))
                .child(
                    button("launch-grid")
                        .rounded_full()
                        .size(px(36.))
                        .child(glyph("\u{e721}"))
                        .on_click(cx.listener(|s, _, _, cx| s.navigate(3, cx))),
                )
                .when(grip, |r| r.child(self.pull_grip()))
                .when(recent, |r| r.child(self.recent_chip(cx)))
                .when(drop_on, |r| r.child(self.drop_chip(cx)))
                .when(awake, |r| r.child(self.awake_chip(cx)))
                .when_some(meeting, |r, text| r.child(self.meeting_chip(text, cx)))
                .when(update, |r| r.child(self.update_badge(cx)))
                .when_some(quota, |r, (i, l)| r.child(self.quota_chip(i, l, cx)))
                .child(apps);
            let end =
                shell()
                    .w(px(crate::desktop::RIGHT - 1.))
                    .px(px(8.))
                    .gap(px(4.))
                    .justify_between()
                    .child(self.dock_tray(slots, cx))
                    .child(
                        button("volume")
                            .on_mouse_down(
                                MouseButton::Right,
                                cx.listener(|bar, _, _, cx| bar.open_quick(cx)),
                            )
                            .gap(px(5.))
                            .rounded_full()
                            .h(px(36.))
                            .px(px(7.))
                            .child(glyph(if muted { "\u{e74f}" } else { "\u{e767}" }))
                            .child(label(
                                if self.tools.controls.audio.is_none() {
                                    "—".to_owned()
                                } else {
                                    volume.to_string()
                                },
                                12.,
                                TEXT,
                            ))
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.controls(crate::controls::Change::Mute, cx)
                            })),
                    )
                    .child(
                        button("clock")
                            .h(px(41.))
                            .rounded_full()
                            .w(px(72.))
                            .flex_col()
                            .child(bold(self.state.time.clone(), 16., TEXT))
                            .child(label(self.state.date.clone(), 10., DIM))
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.tools.music = false;
                                s.navigate(11, cx)
                            })),
                    );
            return row()
                .h(px(66.))
                .flex_shrink_0()
                .gap(px(crate::desktop::GAP))
                .relative()
                .children(surfaces)
                .child(start)
                .child(center)
                .child(end);
        }
        let focus_active = !matches!(self.focus, Focus::Ready) && self.prefs.widgets[1];
        let (symbol, ink, progress) = if alert {
            ("\u{e715}", 0xffbc8c, None)
        } else if let Some(t) = transfer {
            ("\u{e896}", 0x83ddff, t.percent().map(|n| n as f32 / 100.))
        } else if focus_active {
            (
                "\u{e916}",
                0xffc18c,
                Some(
                    1. - self
                        .focus
                        .remaining(Instant::now(), self.minutes)
                        .as_secs_f32()
                        / (self.minutes.max(1) * 60) as f32,
                ),
            )
        } else if self.track.playing && self.prefs.widgets[2] {
            ("\u{e8d6}", a, None)
        } else if agent.is_some() {
            ("\u{e756}", 0xcdbbff, None)
        } else if self.tools.controls.charging {
            (
                "\u{e945}",
                0x84f6d5,
                self.tools.controls.battery.map(|n| n as f32 / 100.),
            )
        } else {
            ("\u{e9d9}", b, None)
        };
        let expanded_status = width > 1400. && self.takeover.is_some();
        row()
            .h(px(if let Some(t) = &self.takeover {
                (t.bounds.bottom - t.bounds.top) as f32 / self.screens[0].scale
            } else {
                66.
            }))
            .flex_shrink_0()
            .px(px(12.))
            .gap(px(8.))
            .relative()
            .when(self.takeover.is_some(), |bar| {
                bar.bg(rgb(motion::blend(0x090d17, a, 0.055)))
                    .child(prism::horizon(a, b, self.tools.light.x()))
            })
            .when(self.takeover.is_none(), |dock| {
                if self.prefs.material >= 3 {
                    return dock
                        .rounded(px(16.))
                        .bg(rgba(self.glass_color()))
                        .when(self.tools.glass.enabled, |d| {
                            d.when_some(self.tools.glass.dock(), |d, img| {
                                d.child(materials::layer(img, 16.))
                            })
                        })
                        .when(self.tools.glass.enabled, |d| d.child(self.rim(16.)));
                }
                dock.rounded(px(16.)).bg(rgba(if self.prefs.material == 2 {
                    0x101521ff
                } else {
                    0x101521bf
                }))
            })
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
            .when(grip, |r| r.child(self.pull_grip()))
            .when(recent, |r| r.child(self.recent_chip(cx)))
            .when(drop_on, |r| r.child(self.drop_chip(cx)))
            .when(awake, |r| r.child(self.awake_chip(cx)))
            .when_some(meeting, |r, text| r.child(self.meeting_chip(text, cx)))
            .when(update, |r| r.child(self.update_badge(cx)))
            .when_some(feed, |r, data| {
                r.child(self.dock_feed(data, feed_width, cx))
            })
            .when_some(quota, |r, (i, l)| r.child(self.quota_chip(i, l, cx)))
            .child(apps)
            .child(self.dock_tray(slots, cx))
            .child(
                button("quick-dock")
                    .size(px(34.))
                    .child(glyph("\u{e9e9}"))
                    .on_click(cx.listener(|bar, _, _, cx| bar.open_quick(cx))),
            )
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
                        s.navigate(3, cx);
                        cx.notify()
                    })),
            )
            .child(
                button("status")
                    .on_scroll(cx.listener(|s, e: &ScrollEvent, _, cx| s.dock_scroll(e, cx)))
                    .h(px(40.))
                    .max_w(px(if width > 1400. { 280. } else { 157. }))
                    .px(px(11.))
                    .gap(px(8.))
                    .rounded_full()
                    .border_1()
                    .border_color(rgba((ink << 8) | 53))
                    .bg(gradient(motion::blend(CARD, ink, 0.12), CARD))
                    .child(
                        row()
                            .relative()
                            .flex_shrink_0()
                            .size(px(25.))
                            .rounded_full()
                            .justify_center()
                            .bg(rgba((ink << 8) | 22))
                            .when_some(progress, |d, p| d.child(prism::orbit(p, ink)))
                            .child(glyph(symbol).text_size(px(13.)).text_color(rgb(ink))),
                    )
                    .child(bold(status, 12., ink).truncate())
                    .when(expanded_status && live > 1, |r| {
                        r.child(
                            row()
                                .h(px(20.))
                                .px(px(7.))
                                .rounded_full()
                                .bg(rgba((ink << 8) | 27))
                                .child(bold(live.to_string(), 11., ink)),
                        )
                    })
                    .when(
                        expanded_status
                            && live == 0
                            && plugin.is_none()
                            && self.prefs.widgets[0]
                            && !alert,
                        |r| r.child(prism::trace(self.history, ink)),
                    )
                    .on_click(cx.listener(|s, _, _, cx| {
                        if !s.expanded {
                            s.toggle_island();
                            cx.notify();
                            return;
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
                        s.tools.music = false;
                        s.navigate(11, cx);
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
                    .child(
                        button("overview-grid")
                            .size(px(28.))
                            .bg(rgb(tint))
                            .child(glyph("\u{e80a}"))
                            .on_click(cx.listener(|s, _, _, cx| s.open_group(None, cx))),
                    )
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
            wave = if self.motion_allowed() && self.track.playing {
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
                        if s.media
                            .send(crate::media::Command::Transport(i as u8 + 1))
                            .is_err()
                        {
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
                        let _ = s.media.send(crate::media::Command::Transport(4));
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
                        let _ = s.media.send(crate::media::Command::Transport(5));
                    })),
            )
        }
        card()
            .h(px(138.))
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
            .when(active, |s| {
                s.child(
                    div()
                        .h(px(13.))
                        .child(motion::spectrum(self.levels(), a, b)),
                )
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
        let chart = crate::art::trace(self.history, self.sample_count, b);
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
            ("Files", "\u{e8b7}", "shelf"),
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
                        if cmd == "shelf" {
                            s.navigate(6, cx);
                            return;
                        }
                        let started = if cmd.starts_with("ms-") {
                            crate::integrations::open(std::path::Path::new(cmd))
                        } else {
                            std::process::Command::new(cmd).spawn().is_ok()
                        };
                        if started {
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
                &["Violet", "Lagoon", "Ember", "Metro", "Beacon", "Orbit"][..],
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
            (
                "Auto-hide",
                self.prefs.hide_mode,
                &["Off", "Maximized", "Always"][..],
            ),
            (
                "Extra taskbars",
                usize::from(self.prefs.all_displays),
                &["Off", "On"][..],
            ),
            (
                "Island alerts",
                usize::from(self.prefs.island_popups),
                &["Off", "On"][..],
            ),
            (
                "Hover previews",
                usize::from(self.prefs.hover_peek),
                &["Off", "On"][..],
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let mut options = row().gap(px(4.));
            if index == 1 {
                options = options.child(
                    button("material-picker")
                        .h(px(33.))
                        .px(px(12.))
                        .bg(rgb(tint))
                        .gap(px(8.))
                        .child(bold(self.tr(materials::NAMES[current]), 12., a))
                        .child(label(self.tr("Material studio"), 12., TEXT))
                        .child(glyph("\u{e76c}"))
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.tools.materials = true;
                            cx.notify()
                        })),
                );
            }
            for (i, key) in values.iter().enumerate().filter(|_| index != 1) {
                options = options.child(
                    button(("choice", index * 6 + i))
                        .h(px(33.))
                        .px(px(if index == 0 { 5. } else { 11. }))
                        .when(i == current, |s| s.bg(rgb(tint)))
                        .child(bold(self.tr(key), 12., if i == current { a } else { DIM }))
                        .on_click(cx.listener(move |s, _, _window, cx| {
                            match index {
                                0 => {
                                    s.prefs.pack = None;
                                    s.prefs.theme = i;
                                    s.prefs.accent = None
                                }
                                1 => {
                                    s.prefs.material = i;
                                }
                                2 => {
                                    if s.takeover.is_some() {
                                        s.change_mode()
                                    }
                                    s.top = i == 0;
                                    s.place()
                                }
                                3 => s.prefs.language = i,
                                4 => s.prefs.motion = i == 0,
                                5 => s.prefs.hide_mode = i,
                                6 => s.prefs.all_displays = i == 1,
                                7 => s.prefs.island_popups = i == 1,
                                _ => s.prefs.hover_peek = i == 1,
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
                            s.prefs
                                .select_display((s.prefs.screen + 1) % s.screens.len());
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
        widgets = widgets.child(
            button("smart-performance")
                .h(px(64.))
                .px(px(12.))
                .gap(px(8.))
                .bg(gradient(0x134344, 0x1e284a))
                .child(glyph("\u{e9d9}").text_color(rgb(0x76efd2)))
                .child(
                    bold(self.tr("Smart performance"), 13., 0x91f3d9)
                        .flex_1()
                        .truncate(),
                )
                .child(glyph("\u{e76c}"))
                .on_click(cx.listener(|bar, _, _, cx| bar.navigate(18, cx))),
        );
        widgets = widgets.child(div().flex_1()).child(
            button("app-updates")
                .h(px(42.))
                .gap(px(8.))
                .bg(rgb(tint))
                .child(glyph("\u{e895}"))
                .child(bold(self.tr("Updates"), 14., a))
                .on_click(cx.listener(|s, _, _, cx| s.navigate(15, cx))),
        );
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
            let name = crate::packaged::name(path)
                .map(str::to_owned)
                .unwrap_or_else(|| {
                    std::path::Path::new(path)
                        .file_stem()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_string()
                });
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
    fn panel(&self, width: f32, cx: &mut Context<Self>) -> Div {
        let body = match self.tab {
            18 => self.performance(cx),
            19 => self.drop_panel(cx),
            13 => self.overview(cx),
            16 => self.work_sets_panel(cx),
            17 => self.screen_time_panel(cx),
            1 => self.inbox(cx),
            2 if self.tools.materials => self.material_lab(cx),
            2 => self.settings(cx),
            3 => self.launcher(width, cx),
            4 => self.board(width, cx),
            14 => self.gallery(width, cx),
            15 => self.updates(cx),
            5 => self.home(width, cx),
            6 => self.shelf(cx),
            7 => self.dev(cx),
            8 => self.terminal(cx),
            9 if self.tools.arranging => self.arrange_tray(width, cx),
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
            .child(div().flex_1().min_w_0().overflow_hidden().p(px(pad)).child(
                if self.motion_allowed() {
                    let sign = if self.top { -1. } else { 1. };
                    body.with_animation(
                        ("page", self.tab),
                        Animation::new(std::time::Duration::from_millis(460)),
                        move |d, t| {
                            let remain = 1. - crate::dynamics::entrance(t);
                            d.relative()
                                .top(px(sign * 29. * remain))
                                .opacity((1. - 0.68 * remain).clamp(0., 1.))
                        },
                    )
                    .into_any_element()
                } else {
                    body.into_any_element()
                },
            ))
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
        if self.tools.fullscreen {
            return col().id("shell-root");
        }
        #[cfg(feature = "visual-tests")]
        let started = Instant::now();
        self.tools.smart.painted();
        self.update_glass(cx);
        let backdrop = if self.takeover.is_some() || !self.expanded || self.prefs.material >= 3 {
            gpui::WindowBackgroundAppearance::Transparent
        } else {
            self.prefs.appearance()
        };
        if self.tools.backdrop != Some(backdrop) {
            window.set_background_appearance(backdrop);
            self.tools.backdrop = Some(backdrop);
        }
        let width = f32::from(window.viewport_size().width);
        #[cfg(feature = "visual-tests")]
        let width = crate::perf::dashboard_scale().map_or(width, |s| 1360. - s * 320.);
        let enabled = self.motion_allowed() && !self.tools.tucked && !matches!(self.tab, 11 | 12);
        let now = Instant::now();
        self.schedule_meter(window, cx);
        let visual = self
            .tools
            .motion_clock
            .sample(now, enabled && !self.expanded);
        let light = self.tools.light.tick(visual, enabled);
        let moving = self.tools.lens.tick(visual, enabled) || light;

        // Prioritize interactive rendering only while frames arrive in a burst.
        // Leave externally configured priorities alone and release at rest.
        let interval = self
            .tools
            .last_draw
            .replace(now)
            .map(|t| now.saturating_duration_since(t));
        let continuous = interval.is_some_and(|d| d < std::time::Duration::from_millis(32));
        let active = enabled && (moving || (continuous && !self.expanded));
        if active {
            self.tools
                .motion_priority
                .get_or_insert_with(crate::workbench::MotionPriority::acquire)
                .observe(
                    !self.expanded
                        && interval.is_some_and(|d| (1000..12000).contains(&d.as_micros())),
                );
        } else {
            self.tools.motion_priority = None;
        }
        if enabled && (moving || self.tools.feed.animating(now)) {
            self.request_motion(window, cx)
        }

        let visible = if self.expanded
            && matches!(self.tab, 9 | 12)
            && !self.tools.audit_visible
            && !self.tools.arranging
        {
            self.filtered_tray()
                .len()
                .saturating_sub(self.tools.tray_page * 12)
                .min(12)
        } else {
            0
        };
        let slots = self.tray_slots(width);
        for (i, tile) in self.tools.tray_tiles.iter().enumerate() {
            if self.tools.tucked || (i >= visible && i < 12) || i >= 12 + slots {
                tile.borrow_mut().clear()
            }
        }
        // A wide Live opening also registers native previews. Keep the controls
        // interactive immediately and spread the three scene uploads across frames.
        let island = &mut self.tools.island;
        if self.expanded || !island.wide || island.page != Some(crate::dynamics::Activity::Live) {
            island.artwork_ready = 0;
        } else if enabled && island.artwork_ready < 3 && !island.artwork_pending {
            island.artwork_pending = true;
            let bar = cx.weak_entity();
            window.on_next_frame(move |_, cx| {
                let _ = bar.update(cx, |bar, cx| {
                    let island = &mut bar.tools.island;
                    island.artwork_pending = false;
                    if island.wide && island.page == Some(crate::dynamics::Activity::Live) {
                        island.artwork_ready = (island.artwork_ready + 1).min(3);
                        cx.notify()
                    }
                });
            });
        }
        let visible_windows = if self.expanded && self.tab == 13 {
            self.overview_indices()
                .len()
                .saturating_sub(self.tools.groups.cursor / 6 * 6)
                .min(6)
        } else if !self.expanded
            && self.tools.island.wide
            && !self.tools.island.quotas
            && self.tools.island.pane == 0
        {
            let n = self.peek_count();
            let start = self
                .tools
                .island
                .offset
                .min(n.div_ceil(3).saturating_sub(1))
                * 3;
            (n - start).min(3)
        } else {
            0
        };
        // A wide Island can need three DWM registrations. Show the controls
        // immediately, then register at most one new thumbnail per frame.
        let visible_windows = if self.expanded {
            visible_windows
        } else {
            let island = &mut self.tools.island;
            island.previews_ready = island.previews_ready.min(visible_windows);
            // One upload budget for the wide Live scene. The artwork callback
            // schedules a redraw, so a thumbnail will be scheduled when it drains.
            if island.previews_ready < visible_windows
                && !island.preview_pending
                && !island.artwork_pending
            {
                island.preview_pending = true;
                let bar = cx.weak_entity();
                window.on_next_frame(move |_, cx| {
                    let _ = bar.update(cx, |bar, cx| {
                        let island = &mut bar.tools.island;
                        if island.preview_pending {
                            island.preview_pending = false;
                            if island.wide && island.pane == 0 && !island.quotas {
                                island.previews_ready = (island.previews_ready + 1).min(3);
                                cx.notify()
                            }
                        }
                    });
                });
            }
            island.previews_ready
        };
        for tile in &self.tools.window_tiles[visible_windows..] {
            tile.borrow_mut().clear()
        }
        crate::pull::clear_grip();
        let dock = if self.tools.tucked && !self.expanded && self.takeover.is_none() {
            let (a, b, _) = self.colors();
            row().size_full().justify_center().child(
                row()
                    .w(px(136.))
                    .h(px(16.))
                    .rounded_full()
                    .bg(rgb(BG))
                    .justify_center()
                    .gap(px(5.))
                    .child(div().rounded_full().h(px(4.)).w(px(64.)).bg(gradient(a, b)))
                    .child(div().rounded_full().size(px(5.)).bg(rgb(if self.unread {
                        a
                    } else {
                        DIM
                    }))),
            )
        } else {
            self.tools.pins.sync(&self.prefs.pins);
            self.dock(width, slots, cx)
        };
        let mut root = col()
            .id("shell-root")
            .on_mouse_move(cx.listener(move |s, e: &MouseMoveEvent, window, cx| {
                s.wake_dock(cx);
                if s.motion_allowed()
                    && (!s.expanded
                        || s.tab == 5
                        || s.tools.materials && s.tab == 2
                        || s.prefs.material >= 3)
                {
                    let x = f32::from(e.position.x) - width / 2.;
                    if (s.tools.light.target - x).abs() > 3. {
                        s.tools.light.target = x;
                        s.request_motion(window, cx)
                    }
                }
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|s, _, _, _| s.tools.hover = None),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|s, _, _, _| s.tools.island.grip = None),
            )
            .on_drop(cx.listener(|s, paths: &ExternalPaths, _, cx| s.drop_paths(paths, cx)))
            .track_focus(&self.keyboard)
            .on_key_down(cx.listener(Self::key))
            .size_full()
            .font_family("Segoe UI")
            .text_color(rgb(TEXT))
            .when(
                self.takeover.is_none() || matches!(self.tab, 11 | 12) && self.expanded,
                |d| d.border_1().border_color(rgba(0)),
            );
        let surface = rgba(if self.prefs.material >= 3 {
            self.glass_color()
        } else if self.prefs.material == 2 {
            0x0c0f19ff
        } else if self.prefs.orbit {
            0x0d0c20ed
        } else if self.prefs.beacon {
            0x04141bea
        } else {
            0x080a16e8
        });
        #[cfg(feature = "visual-tests")]
        if crate::perf::dashboard_scale().is_some() {
            root = root.w(px(width)).h(px(650.));
        }
        if !self.expanded || self.tab != 0 || !self.prefs.widgets[3] {
            self.preview.borrow_mut().clear()
        }
        if self.expanded && matches!(self.tab, 11 | 12) {
            root = root.bg(surface).rounded(px(21.)).relative().when(
                self.prefs.material >= 3 && self.tools.glass.enabled,
                |p| {
                    p.when_some(self.tools.glass.panel(), |d, image| {
                        d.child(materials::layer(image, 21.))
                    })
                    .child(self.rim(21.))
                },
            );
            let layer = if self.tab == 12 && self.tools.quick.open {
                self.quick_center(cx)
            } else if self.tab == 12 {
                self.pocket_tray(cx)
            } else if self.tools.music {
                self.music_panel(cx)
            } else {
                self.glance(cx)
            };
            let page = if self.tab == 12 && self.tools.quick.open {
                4usize
            } else if self.tab == 12 {
                3usize
            } else if self.tools.music {
                2usize
            } else {
                usize::from(self.tools.agenda)
            };
            root = if !self.motion_allowed() {
                root.child(layer)
            } else {
                root.overflow_hidden().child(layer.with_animation(
                    ("compact-page", page),
                    Animation::new(std::time::Duration::from_millis(460)),
                    move |d, t| {
                        let remain = 1. - crate::dynamics::entrance(t);
                        d.relative()
                            .left(px(if page == 0 {
                                -20. * remain
                            } else {
                                20. * remain
                            }))
                            .opacity((1. - 0.65 * remain).clamp(0., 1.))
                    },
                ))
            };
        } else if self.expanded {
            let panel = row()
                .justify_center()
                .items_stretch()
                .flex_1()
                .min_h_0()
                .child(
                    div()
                        .w(px(width.min(1220.) - 2.))
                        .bg(surface)
                        .rounded(px(21.))
                        .overflow_hidden()
                        .flex()
                        .flex_col()
                        .relative()
                        .when(self.prefs.material >= 3 && self.tools.glass.enabled, |p| {
                            p.when_some(self.tools.glass.panel(), |p, img| {
                                p.child(materials::layer(img, 21.))
                            })
                            .child(self.rim(21.))
                        })
                        .child(self.panel(width.min(1220.), cx)),
                );
            let line = div().h(px(if self.takeover.is_some() { 0. } else { 1. }));
            root = if self.top {
                root.child(dock).child(line).child(panel)
            } else {
                root.child(panel).child(line).child(dock)
            };
        } else if let Some(page) = self.tools.island.page {
            let island = self.activity_island(page, cx);
            let unused = div().flex_shrink_0().h(px(
                crate::desktop::ISLAND_SURFACE - crate::desktop::island_height()
            ));
            root = if self.top {
                root.child(dock).child(island).child(unused)
            } else {
                root.child(unused).child(island).child(dock)
            };
        } else {
            root = root.when(!self.top, |r| r.justify_end()).child(dock)
        }
        if self.expanded
            && !matches!(self.tab, 1 | 13)
            && self.unread
            && self.last_notice.is_some_and(|t| t.elapsed().as_secs() < 5)
        {
            root = root.relative().child(
                div()
                    .absolute()
                    .right(px(if matches!(self.tab, 11 | 12) {
                        (width - 344.) / 2.
                    } else {
                        24. + (width - 1220.).max(0.) / 2.
                    }))
                    .when(matches!(self.tab, 11 | 12), |d| d.top(px(12.)))
                    .when(!matches!(self.tab, 11 | 12) && self.top, |d| d.top(px(80.)))
                    .when(!matches!(self.tab, 11 | 12) && !self.top, |d| {
                        d.bottom(px(80.))
                    })
                    .child(self.notice_banner(cx)),
            )
        }
        #[cfg(feature = "visual-tests")]
        {
            if let Some(marker) = crate::perf::output_marker() {
                root = root.relative().child(marker);
            }
            crate::perf::frame(started, self.tools.tucked);
        }
        root
    }
}
