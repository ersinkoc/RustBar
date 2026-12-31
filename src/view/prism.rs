use super::*;
use crate::{dynamics::Activity, groups::Key};

pub(super) fn orbit(progress: f32, ink: u32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let center = bounds.center();
            let mut segment = PathBuilder::stroke(px(1.7));
            let progress = progress.clamp(0., 1.);
            if progress <= 0. {
                return;
            }
            for step in 0..=32 {
                let angle = std::f32::consts::TAU * progress * step as f32 / 32.;
                let p = center + point(px(12. * angle.sin()), px(-12. * angle.cos()));
                if step == 0 {
                    segment.move_to(p)
                } else {
                    segment.line_to(p)
                }
            }
            if let Ok(path) = segment.build() {
                window.paint_path(path, rgb(ink));
            }
        },
    )
    .absolute()
    .inset_0()
}

pub(super) fn trace(samples: [u8; 40], ink: u32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            for (i, value) in samples[24..].iter().enumerate() {
                let height = px(2. + 0.18 * f32::from(*value));
                window.paint_quad(
                    fill(
                        Bounds::new(
                            bounds.origin + point(px(i as f32 * 3.), px(20.) - height),
                            size(px(2.), height),
                        ),
                        rgba((ink << 8) | (75 + i as u32 * 12)),
                    )
                    .corner_radii(px(1.)),
                );
            }
        },
    )
    .w(px(48.))
    .h(px(20.))
    .flex_shrink_0()
}

// The rail is opaque underneath. Only the light reflected on it is translucent.
pub(super) fn horizon(a: u32, b: u32, pointer: f32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let w = f32::from(bounds.size.width);
            let h = f32::from(bounds.size.height);
            let middle = (w * 0.5 + pointer).clamp(0., w);
            for (x, color) in [(middle, a), (w * 0.87, b), (w * 0.12, b)] {
                for i in 1..=8 {
                    let span = (w * 0.24).min(620.) * i as f32 / 8.;
                    let rise = h * i as f32 / 8.;
                    window.paint_quad(
                        fill(
                            Bounds::new(
                                bounds.origin + point(px(x - span / 2.), px(-rise / 2.)),
                                size(px(span), px(rise)),
                            ),
                            rgba((color << 8) | 5),
                        )
                        .corner_radii(px(rise / 2.)),
                    );
                }
            }
            window.paint_quad(fill(
                Bounds::new(bounds.origin, size(px(w), px(1.))),
                linear_gradient(
                    90.,
                    linear_color_stop(rgba((a << 8) | 115), 0.),
                    linear_color_stop(rgba((b << 8) | 48), 1.),
                ),
            ));
        },
    )
    .absolute()
    .inset_0()
}

pub(super) fn glass(a: u32, b: u32, phase: f32, x: f32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let width = f32::from(bounds.size.width);
            let height = f32::from(bounds.size.height);
            let time = phase * std::f32::consts::TAU;
            let center = (width * 0.52 + x * 0.4).clamp(0., width);
            for (u, y, ink) in [
                (center + time.sin() * width * 0.09, 0.04, a),
                (width * 0.19, height * 0.95, b),
            ] {
                let (steps, opacity) = if height <= 68. { (8, 6) } else { (16, 3) };
                for i in 1..=steps {
                    let r = i as f32 / steps as f32;
                    let w = width * r * 0.78;
                    let h = height.min(240.) * 1.05 * r;
                    window.paint_quad(
                        fill(
                            Bounds::new(
                                bounds.origin + point(px(u - w * 0.5), px(y - h * 0.5)),
                                size(px(w), px(h)),
                            ),
                            rgba((ink << 8) | opacity),
                        )
                        .corner_radii(px(h.min(w) / 2.)),
                    );
                }
            }
            if width > 36. {
                window.paint_quad(fill(
                    Bounds::new(
                        bounds.origin + point(px(18.), px(0.35)),
                        size(px(width - 36.), px(1.3)),
                    ),
                    rgba((a << 8) | 72),
                ));
            }
        },
    )
    .absolute()
    .inset_0()
}
impl Bar {
    pub(super) fn start_pull(&mut self, scale: f32, cx: &mut Context<Self>) {
        use windows::Win32::{
            Foundation::POINT,
            UI::{
                Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON},
                WindowsAndMessaging::GetCursorPos,
            },
        };
        let position = move || {
            let mut cursor = POINT::default();
            unsafe { GetCursorPos(&mut cursor).ok()? };
            Some(cursor.y as f32 / scale)
        };
        self.tools.island.grip = position();
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(12))
                    .await;
                let active = this.update(cx, |bar, cx| {
                    if bar.tools.island.grip.is_none() {
                        return false;
                    }
                    if unsafe { GetAsyncKeyState(VK_LBUTTON.0.into()) } >= 0 {
                        bar.tools.island.grip = None;
                        return false;
                    }
                    if position().is_some_and(|y| bar.tools.island.drag(y, bar.top)) {
                        bar.place();
                        cx.notify();
                        return false;
                    }
                    true
                });
                if !matches!(active, Ok(true)) {
                    break;
                }
            }
        })
        .detach()
    }
    pub(crate) fn size_island(&mut self, wide: bool) {
        if self.tools.island.page.is_none() {
            return;
        }
        if !wide {
            self.tools.meeting.close()
        }
        self.tools.island.resize(wide);
        self.place()
    }
    pub(crate) fn peek_group(&mut self, key: Key, cx: &mut Context<Self>) {
        self.tools.hover = None;
        if !self.tools.groups.members.contains_key(&key) {
            return;
        }
        if self.expanded {
            self.open_group(Some(key), cx);
            return;
        }
        if self.tools.island.wide
            && self.tools.island.group.as_ref() == Some(&key)
            && self.tools.island.pane == 0
        {
            self.close_island()
        } else {
            self.tools.tucked = false;
            if self.tools.island.page.is_none() {
                self.select_live_activity(Activity::Live)
            }
            self.tools.island.group = Some(key);
            self.tools.island.offset = 0;
            self.tools.island.pane = 0;
            self.size_island(true)
        }
        cx.notify()
    }
    pub(super) fn peek_count(&self) -> usize {
        self.tools
            .groups
            .preview_count(self.tools.island.group.as_ref())
    }
    pub(crate) fn page_peek(&mut self, next: bool) {
        if !self.tools.island.wide || self.tools.island.pane != 0 {
            return;
        }
        let pages = self.peek_count().div_ceil(3).max(1);
        let index = &mut self.tools.island.offset;
        *index = (*index + if next { 1 } else { pages - 1 }) % pages;
    }
    pub(super) fn dock_scroll(&mut self, event: &ScrollEvent, cx: &mut Context<Self>) {
        if self.expanded
            || self
                .tools
                .island
                .wheel
                .is_some_and(|t| t.elapsed().as_millis() < 160)
        {
            return;
        }
        let dy = f32::from(event.delta.pixel_delta(px(24.)).y);
        if dy.abs() < 1. {
            return;
        }
        if let Some(page) = self.tools.island.page {
            self.select_live_activity(page.next(dy < 0.))
        } else {
            self.toggle_island()
        }
        self.tools.island.wheel = Some(Instant::now());
        self.tools.island.transient = None;
        cx.notify()
    }
    pub(super) fn deck(&self, ink: u32, cx: &mut Context<Self>) -> Div {
        let state = &self.tools.island;
        let count = if state.pane == 0 {
            self.peek_count()
        } else {
            0
        };
        let pages = count.div_ceil(3).max(1);
        let page = state.offset.min(pages - 1);
        let mut bar = row().h(px(30.)).flex_shrink_0().gap(px(7.));
        for (i, key, code) in [
            (0usize, "Windows", "\u{e737}"),
            (1, "Live", "\u{e8d6}"),
            (2, "Devices", "\u{e772}"),
            (3, "Meeting", "\u{e716}"),
            (6, "Schedule", "\u{e787}"),
        ] {
            let on = i == state.pane || (i == 2 && matches!(state.pane, 4 | 5));
            bar = bar.child(
                button(("shelf-tab", i))
                    .px(px(11.))
                    .gap(px(6.))
                    .h_full()
                    .rounded_full()
                    .bg(rgba(if on { (ink << 8) | 38 } else { 0xffffff0b }))
                    .child(glyph(code).text_color(rgb(if on { ink } else { DIM })))
                    .child(bold(self.tr(key), 12., if on { ink } else { TEXT }))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.tools.island.pane = i;
                        s.tools.island.transient = None;
                        if i == 3 || i == 6 {
                            s.select_live_activity(crate::dynamics::Activity::Live)
                        }
                        s.poll_meeting(cx);
                        cx.notify()
                    })),
            )
        }
        bar = bar.child(div().flex_1());
        if state.pane == 0 {
            if state.group.is_some() {
                bar = bar.child(
                    button("peek-all")
                        .h_full()
                        .px(px(9.))
                        .child(label(self.tr("All windows"), 12., ink))
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.tools.island.group = None;
                            s.tools.island.offset = 0;
                            cx.notify()
                        })),
                );
            }
            if pages > 1 {
                for next in [false, true] {
                    if next {
                        bar = bar.child(label(format!("{} / {}", page + 1, pages), 12., TEXT))
                    }
                    bar = bar.child(
                        button(("peek-step", next as usize))
                            .size(px(27.))
                            .rounded_full()
                            .bg(rgba(0xffffff12))
                            .child(glyph(if next { "\u{e76c}" } else { "\u{e76b}" }))
                            .on_click(cx.listener(move |s, _, _, cx| {
                                s.page_peek(next);
                                cx.notify()
                            })),
                    )
                }
            }
            bar = bar.child(
                button("task-view")
                    .gap(px(7.))
                    .h_full()
                    .px(px(10.))
                    .rounded_full()
                    .bg(rgba(0xffffff12))
                    .child(glyph("\u{e7c4}"))
                    .child(label(self.tr("Task view"), 12., TEXT))
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.navigate(13, cx);
                        cx.notify()
                    })),
            )
        }
        if state.pane == 6 && self.prefs.calendar_file.is_some() {
            bar = bar.child(
                button("disconnect-calendar")
                    .h_full()
                    .px(px(11.))
                    .rounded_full()
                    .bg(rgba(0xffffff12))
                    .child(label(self.tr("Disconnect"), 12., TEXT))
                    .on_click(cx.listener(|s, _, _, cx| s.set_calendar(None, cx))),
            );
        }
        if state.pane == 3 {
            bar = self.call_tabs(bar, cx)
        }
        if matches!(state.pane, 2 | 5) {
            bar = bar.child(
                button("charge-pane")
                    .h_full()
                    .rounded_full()
                    .px(px(11.))
                    .gap(px(7.))
                    .bg(rgba(if state.pane == 5 {
                        0x89edcd32
                    } else {
                        0xffffff12
                    }))
                    .child(glyph("\u{e702}").text_color(rgb(0x89edcd)))
                    .child(bold(self.tr("Batteries"), 12., TEXT))
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.tools.island.pane = if s.tools.island.pane == 5 { 2 } else { 5 };
                        s.tools.island.transient = None;
                        s.poll_accessories(cx);
                        cx.notify()
                    })),
            );
        }
        if state.pane == 2 || state.pane == 4 {
            bar = bar.child(
                button("operation-pane")
                    .h_full()
                    .gap(px(7.))
                    .px(px(11.))
                    .rounded_full()
                    .bg(rgba(if state.pane == 4 {
                        0x89edcd32
                    } else {
                        0xffffff12
                    }))
                    .child(glyph("\u{e8c8}").text_color(rgb(0x89edcd)))
                    .child(bold(self.tr("Files"), 12., TEXT))
                    .child(label(
                        self.tools.operations.rows.len().to_string(),
                        12.,
                        0x89edcd,
                    ))
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.tools.island.pane = if s.tools.island.pane == 4 { 2 } else { 4 };
                        s.tools.island.transient = None;
                        cx.notify()
                    })),
            );
            bar = bar.child(
                button("display-options")
                    .h_full()
                    .px(px(10.))
                    .gap(px(6.))
                    .rounded_full()
                    .bg(rgba(0xffffff12))
                    .child(glyph("\u{e7f4}"))
                    .child(label(self.tr("Display"), 12., TEXT))
                    .on_click(cx.listener(|_, _, _, _| {
                        crate::integrations::open(std::path::Path::new("ms-settings:display"));
                    })),
            )
        }
        let mut tiles = row().flex_1().min_h_0().items_stretch().gap(px(10.));
        if state.pane == 0 {
            for (slot, idx) in self
                .tools
                .groups
                .previews(state.group.as_ref())
                .skip(3 * page)
                .take(3)
                .enumerate()
            {
                let t = &self.state.tasks[idx];
                let (id, pid, host) = (t.id, t.pid, self.id);
                let ready = slot < self.tools.island.previews_ready;
                let preview = self.tools.window_tiles[slot].clone();
                let area = canvas(
                    |_, _, _| (),
                    move |bounds, _, w, _| {
                        if ready && id != 0 {
                            preview
                                .borrow_mut()
                                .draw(host, id, bounds, w.scale_factor())
                        }
                    },
                )
                .size_full()
                .into_any_element();
                #[cfg(feature = "visual-tests")]
                let area = if let Some(pic) = self.tools.sample_windows.get(idx) {
                    img(pic.clone())
                        .size_full()
                        .object_fit(ObjectFit::Cover)
                        .rounded(px(9.))
                        .into_any_element()
                } else {
                    area
                };
                tiles = tiles.child(
                    button(("peek-window", slot))
                        .flex_col()
                        .items_stretch()
                        .flex_1()
                        .min_w_0()
                        .gap(px(6.))
                        .rounded(px(14.))
                        .p(px(7.))
                        .border_1()
                        .border_color(rgba(if t.active {
                            (ink << 8) | 165
                        } else {
                            0xffffff23
                        }))
                        .bg(rgba(0x080c19cd))
                        .hover(move |d| d.border_color(rgb(ink)))
                        .child(
                            row()
                                .gap(px(7.))
                                .h(px(26.))
                                .child(icon(t))
                                .child(bold(t.title.clone(), 12., TEXT).flex_1().truncate())
                                .child(div().rounded_full().size(px(6.)).bg(rgb(if t.active {
                                    ink
                                } else {
                                    DIM
                                }))),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_h_0()
                                .overflow_hidden()
                                .rounded(px(9.))
                                .bg(rgb(0x0b1021))
                                .child(area),
                        )
                        .on_click(cx.listener(move |s, _, _, cx| s.focus_window(id, pid, cx))),
                );
            }
            if count == 0 {
                tiles = tiles
                    .justify_center()
                    .child(label(self.tr("No open windows"), 14., DIM))
            }
        } else if state.pane == 1 {
            let mut list = col()
                .id("live-queue")
                .flex_1()
                .gap(px(4.))
                .overflow_y_scroll();
            let mut rows = Vec::new();
            for (i, t) in self.tools.downloads.items.iter().enumerate() {
                rows.push((
                    Activity::Downloads,
                    i,
                    t.name.clone(),
                    t.percent()
                        .map_or_else(|| crate::downloads::bytes(t.bytes), |p| format!("{p}%")),
                    0x89caff,
                ))
            }
            for (i, a) in self.tools.agents.iter().enumerate() {
                rows.push((
                    Activity::Agents,
                    i,
                    a.name.into(),
                    super::live::duration(a.elapsed),
                    0xd7b5ff,
                ))
            }
            if !self.track.title.is_empty() {
                rows.push((
                    Activity::Media,
                    0,
                    self.track.title.clone(),
                    super::live::duration(self.track.elapsed),
                    0xffb5c8,
                ))
            }
            rows.push((
                Activity::Focus,
                0,
                self.tr("Focus").into(),
                self.timer(),
                0xffc28c,
            ));
            for (i, (page, n, title, value, color)) in rows.into_iter().enumerate() {
                let symbol = match page {
                    Activity::Downloads => "\u{e896}",
                    Activity::Media => "\u{e8d6}",
                    Activity::Agents => "\u{e756}",
                    _ => "\u{e916}",
                };
                let ratio = match page {
                    Activity::Downloads => self.tools.downloads.items[n]
                        .percent()
                        .map(|p| p as f32 / 100.),
                    Activity::Focus => Some(
                        1. - self
                            .focus
                            .remaining(Instant::now(), self.minutes)
                            .as_secs_f32()
                            / (self.minutes * 60) as f32,
                    ),
                    Activity::Media if self.track.duration > 0 => {
                        Some(self.track.elapsed as f32 / self.track.duration as f32)
                    }
                    _ => None,
                };
                let output = (page == Activity::Agents).then(|| self.tools.agents[n].history);
                list = list.child(
                    button(("live-row", i))
                        .h(px(32.))
                        .flex_shrink_0()
                        .gap(px(10.))
                        .px(px(12.))
                        .rounded(px(11.))
                        .border_1()
                        .border_color(rgba((color << 8) | 36))
                        .bg(gradient(super::motion::blend(BG, color, 0.12), 0x111526))
                        .hover(move |d| d.border_color(rgb(color)))
                        .child(glyph(symbol).text_size(px(14.)).text_color(rgb(color)))
                        .child(bold(title, 13., TEXT).flex_1().truncate())
                        .when(ratio.is_some() || output.is_some(), |d| {
                            d.child(
                                canvas(
                                    |_, _, _| (),
                                    move |bounds, _, window, _| {
                                        let pitch = bounds.size.width / 24.;
                                        for k in 0..24 {
                                            let v = output
                                                .map_or(0.0, |data| data[k].min(100) as f32 / 100.);
                                            let alpha = ratio.map_or(80 + k as u32 * 7, |r| {
                                                if (k as f32) < r * 24. { 228 } else { 38 }
                                            });
                                            let h = px(if output.is_some() {
                                                2. + v * 13.
                                            } else {
                                                5.
                                            });
                                            window.paint_quad(
                                                fill(
                                                    Bounds::new(
                                                        point(
                                                            bounds.origin.x + pitch * k as f32,
                                                            bounds.center().y - h * 0.5,
                                                        ),
                                                        size(pitch - px(1.7), h),
                                                    ),
                                                    rgba((color << 8) | alpha),
                                                )
                                                .corner_radii(px(1.5)),
                                            );
                                        }
                                    },
                                )
                                .w(px(108.))
                                .h(px(18.)),
                            )
                        })
                        .child(
                            label(value, 13., color)
                                .font_family("Cascadia Mono")
                                .w(px(66.))
                                .text_right(),
                        )
                        .child(glyph("\u{e76c}").text_size(px(11.)))
                        .on_click(cx.listener(move |s, _, _, cx| {
                            s.select_live_activity(page);
                            if page == Activity::Agents {
                                s.tools.island.agent = n
                            }
                            if page == Activity::Downloads {
                                s.tools.island.transfer = n
                            }
                            cx.notify()
                        })),
                )
            }
            tiles = tiles.child(list)
        } else if state.pane == 4 {
            let mut list = row()
                .id("shell-transfers")
                .size_full()
                .gap(px(10.))
                .items_stretch()
                .overflow_x_scroll();
            if self.tools.operations.rows.is_empty() {
                list = list.child(
                    row()
                        .size_full()
                        .justify_center()
                        .gap(px(12.))
                        .child(glyph("\u{e8c8}").text_color(rgb(ink)))
                        .child(label(self.tr("No file operations"), 14., DIM)),
                );
            }
            for (serial, op) in &self.tools.operations.rows {
                let color = [0x88e9d4, 0xffcb93, 0xb7b0ff, 0x83ccff][serial.wrapping_sub(1) % 4];
                let percent = op.progress.min(100);
                let mut segments = row().w_full().h(px(9.)).gap(px(2.));
                for k in 0..28 {
                    segments = segments.child(div().flex_1().h_full().rounded(px(1.5)).bg(rgba(
                        (color << 8) | if k * 100 < percent * 28 { 238 } else { 44 },
                    )));
                }
                list = list.child(
                    col()
                        .relative()
                        .flex_1()
                        .min_w(px(238.))
                        .h_full()
                        .overflow_hidden()
                        .rounded(px(17.))
                        .p(px(13.))
                        .border_1()
                        .border_color(rgba((color << 8) | if op.foreground { 210 } else { 76 }))
                        .justify_between()
                        .bg(rgb(CARD))
                        .child(self.landscape_tile(serial % 4, color))
                        .child(
                            div()
                                .absolute()
                                .inset_0()
                                .rounded(px(17.))
                                .bg(linear_gradient(
                                    180.,
                                    linear_color_stop(rgba(0x0306199c), 0.),
                                    linear_color_stop(rgba(0x040a1800), 0.52),
                                )),
                        )
                        .child(
                            row()
                                .gap(px(8.))
                                .child(
                                    row()
                                        .rounded_full()
                                        .justify_center()
                                        .size(px(25.))
                                        .bg(rgb(color))
                                        .child(
                                            glyph("\u{e8c8}")
                                                .text_color(rgb(BG))
                                                .text_size(px(13.)),
                                        ),
                                )
                                .child(
                                    bold(
                                        format!("{}  {:02}", self.tr("File operation"), serial),
                                        13.,
                                        TEXT,
                                    )
                                    .truncate(),
                                )
                                .child(div().flex_1())
                                .when(op.foreground, |r| {
                                    r.child(div().rounded_full().size(px(7.)).bg(rgb(color)))
                                }),
                        )
                        .child(
                            row()
                                .gap(px(9.))
                                .items_end()
                                .child(
                                    bold(format!("{percent}%"), 26., TEXT)
                                        .font_family("Cascadia Mono"),
                                )
                                .child(
                                    label(
                                        self.tr(if percent == 100 {
                                            "Complete"
                                        } else if op.foreground {
                                            "Foreground"
                                        } else {
                                            "In progress"
                                        }),
                                        12.,
                                        color,
                                    )
                                    .mb(px(4.)),
                                ),
                        )
                        .child(segments),
                );
            }
            tiles = tiles.child(list);
        } else if state.pane == 6 {
            tiles = self.schedule_tiles(tiles, cx)
        } else if state.pane == 5 {
            tiles = self.battery_tiles(tiles)
        } else if state.pane == 3 {
            tiles = self.call_tiles(tiles, cx)
        } else {
            let status = &self.tools.signals;
            let value = |used: Option<bool>| {
                self.tr(match used {
                    Some(true) => "In use",
                    Some(false) => "No activity",
                    None => "Unavailable",
                })
                .to_string()
            };
            for (i, (title, code, data, link, color)) in [
                (
                    "Microphone",
                    "\u{e720}",
                    value(status.mic),
                    "ms-settings:privacy-microphone",
                    0xffcb8b,
                ),
                (
                    "Camera",
                    "\u{e722}",
                    value(status.camera),
                    "ms-settings:privacy-webcam",
                    0xfaafcb,
                ),
                (
                    "Bluetooth",
                    "\u{e702}",
                    if status.sampled {
                        format!(
                            "{}  ·  {} LE",
                            status.connected,
                            status.ble.map_or_else(|| "—".into(), |n| n.to_string())
                        )
                    } else {
                        "—".into()
                    },
                    "ms-settings:bluetooth",
                    0x91caff,
                ),
                (
                    "File operation",
                    "\u{e8c8}",
                    self.tools
                        .operations
                        .primary()
                        .map_or_else(|| "—".into(), |v| format!("{v}%")),
                    "",
                    0x89edcd,
                ),
            ]
            .into_iter()
            .enumerate()
            {
                tiles = tiles.child(
                    button(("device", i))
                        .relative()
                        .overflow_hidden()
                        .flex_col()
                        .items_start()
                        .justify_between()
                        .p(px(13.))
                        .min_w_0()
                        .flex_1()
                        .rounded(px(18.))
                        .border_1()
                        .border_color(rgba((color << 8) | 62))
                        .bg(gradient(super::motion::blend(BG, color, 0.19), 0x0b1021))
                        .when(!link.is_empty(), |r| {
                            r.hover(move |d| d.border_color(rgb(color)))
                        })
                        .child(self.landscape_tile(i, color))
                        .child(
                            row()
                                .w_full()
                                .justify_between()
                                .child(
                                    row()
                                        .rounded(px(12.))
                                        .size(px(38.))
                                        .justify_center()
                                        .bg(rgba(0x070d20d9))
                                        .border_1()
                                        .border_color(rgba((color << 8) | 90))
                                        .child(
                                            glyph(code).text_size(px(21.)).text_color(rgb(color)),
                                        ),
                                )
                                .when(i == 3, |r| {
                                    let value = usize::try_from(
                                        self.tools.operations.primary().unwrap_or_default(),
                                    )
                                    .unwrap_or_default()
                                    .min(100);
                                    r.child(div().relative().size(px(56.)).child(
                                        crate::art::source_ring(
                                            [value, 100 - value, 0],
                                            [color, LINE, DIM],
                                        ),
                                    ))
                                })
                                .when(i == 2, |r| {
                                    r.child(div().relative().size(px(56.)).child(
                                        crate::art::source_ring(
                                            [
                                                status.connected,
                                                status.ble.unwrap_or(0),
                                                usize::from(
                                                    status.connected == 0
                                                        && status.ble.unwrap_or(0) == 0,
                                                ),
                                            ],
                                            [color, 0x86efd2, LINE],
                                        ),
                                    ))
                                })
                                .when(i < 2, |r| {
                                    r.child(div().rounded_full().size(px(10.)).bg(rgb(
                                        if [status.mic, status.camera][i] == Some(true) {
                                            color
                                        } else {
                                            DIM
                                        },
                                    )))
                                }),
                        )
                        .child(
                            col()
                                .gap(px(4.))
                                .w_full()
                                .child(bold(self.tr(title), 14., TEXT).truncate())
                                .child(label(data, 13., color).truncate()),
                        )
                        .when(link.is_empty(), |r| {
                            r.on_click(cx.listener(|s, _, _, cx| {
                                s.tools.island.pane = 4;
                                s.tools.island.transient = None;
                                cx.notify()
                            }))
                        })
                        .when(!link.is_empty(), |r| {
                            r.on_click(cx.listener(move |_, _, _, _| {
                                crate::integrations::open(std::path::Path::new(link));
                            }))
                        }),
                )
            }
        }
        col()
            .h(px(179.))
            .flex_shrink_0()
            .gap(px(8.))
            .child(bar)
            .child(tiles)
    }
}
