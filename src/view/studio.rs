use super::*;
use gpui::ObjectFit;

fn dashboard_control(id: &'static str, _index: usize) -> Stateful<Div> {
    let control = button(id).relative().flex_shrink_0();
    #[cfg(feature = "visual-tests")]
    if crate::perf::dashboard_scale().is_some() {
        return control.child(
            canvas(
                |_, _, _| (),
                move |bounds, _, w, _| {
                    crate::perf::record_control(_index, bounds, w);
                },
            )
            .absolute()
            .inset_0()
            .size_full(),
        );
    }
    control
}
pub(super) fn action(id: &'static str, text: &'static str, color: u32) -> Stateful<Div> {
    button(id)
        .gap(px(8.))
        .h(px(34.))
        .px(px(13.))
        .bg(rgb(LINE))
        .child(bold(text, 13., color))
}
fn overline(text: &'static str, color: u32) -> Div {
    bold(text.to_uppercase(), 11., color).font_family("Cascadia Mono")
}
impl Bar {
    pub(super) fn nav(&self, cx: &mut Context<Self>, compact: bool) -> Div {
        let (a, b, tint) = self.colors();
        let mut logo = row().gap(px(3.)).w(px(25.)).justify_center();
        for (i, h) in [14., 26., 20., 10.].into_iter().enumerate() {
            logo = logo.child(div().rounded_full().w(px(4.)).h(px(h)).bg(rgb(if i == 3 {
                b
            } else {
                a
            })))
        }
        let mut side = col()
            .w(px(if compact { 62. } else { 175. }))
            .flex_shrink_0()
            .h_full()
            .bg(if self.prefs.orbit {
                gradient(0x231e40, 0x100d22)
            } else if self.prefs.beacon {
                gradient(0x0d2932, 0x07121a)
            } else {
                gradient(0x11192b, 0x080a13)
            })
            .border_r_1()
            .border_color(rgb(LINE))
            .px(px(10.))
            .py(px(11.))
            .gap(px(1.))
            .child(
                row()
                    .h(px(40.))
                    .gap(px(10.))
                    .px(px(9.))
                    .child(logo)
                    .when(!compact, |s| s.child(bold("RustBar", 20., TEXT))),
            );
        for (i, name, code) in [
            (5, "Home", "\u{e80f}"),
            (0, "Windows", "\u{e737}"),
            (17, "Screen Time", "\u{e9d9}"),
            (16, "Work Sets", "\u{e8b7}"),
            (13, "Overview", "\u{e8a9}"),
            (3, "Launcher", "\u{e721}"),
            (4, "Boards", "\u{e80a}"),
            (14, "Plugins", "\u{e74c}"),
            (19, "Drop", "\u{e898}"),
            (6, "Shelf", "\u{e8b7}"),
            (1, "Activity", "\u{e7f4}"),
            (9, "System tray", "\u{e74c}"),
            (7, "Developer", "\u{e943}"),
            (8, "Terminal", "\u{e756}"),
            (10, "Studio", "\u{e790}"),
            (18, "Performance", "\u{e9d9}"),
            (2, "Customize", "\u{e713}"),
            (15, "Updates", "\u{e895}"),
        ] {
            if i == 7 || i == 10 {
                side = side.child(div().h(px(1.)).bg(rgb(LINE)).my(px(6.)))
            }
            side = side.child(
                button(("nav", i))
                    .flex_1()
                    .max_h(px(39.))
                    .justify_start()
                    .gap(px(12.))
                    .px(px(12.))
                    .when(i == self.tab, |s| {
                        s.bg(gradient(tint, 0x172137))
                            .border_l_2()
                            .border_color(rgb(a))
                    })
                    .child(glyph(code).text_color(rgb(if i == self.tab { a } else { DIM })))
                    .when(!compact, |d| {
                        d.child(bold(
                            self.tr(name),
                            13.,
                            if i == self.tab { a } else { TEXT },
                        ))
                    })
                    .when(
                        i == 1 && self.unread || i == 15 && self.tools.update.available.is_some(),
                        |s| s.child(div().size(px(6.)).rounded_full().bg(rgb(b))),
                    )
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.open_tab(i);
                        if i == 3 {
                            s.launcher_icons(cx)
                        }
                        if i == 7 {
                            s.inspect(cx)
                        }
                        if i == 9 {
                            s.read_tray(None, cx)
                        }
                        cx.notify()
                    })),
            );
        }
        side.child(div().flex_1()).child(
            button("quit")
                .h(px(35.))
                .gap(px(12.))
                .px(px(12.))
                .justify_start()
                .child(glyph("\u{e7e8}"))
                .when(!compact, |d| d.child(label(self.tr("Quit"), 13., DIM)))
                .on_click(|_, _, cx| cx.quit()),
        )
    }

    pub(super) fn landscape(&self) -> Div {
        let mut scene = div()
            .relative()
            .w_full()
            .rounded(px(20.))
            .overflow_hidden()
            .bg(rgb(BG));
        if let Some(pic) = &self.tools.hero {
            scene = scene.child(
                img(pic.clone())
                    .absolute()
                    .inset_0()
                    .size_full()
                    .rounded(px(20.))
                    .object_fit(ObjectFit::Cover)
                    .when(self.motion_allowed() && self.tab == 5, |d| {
                        let dx = (self.tools.light.x() / 600.).clamp(-1., 1.);
                        d.w(relative(1.05)).left(relative(-0.025 + dx * 0.02))
                    }),
            )
        }
        if self.motion_allowed() && self.prefs.wallpaper.is_none() {
            scene = if self.prefs.orbit {
                scene
                    .child(crate::art::sky())
                    .child(crate::art::orbital_signal())
            } else if self.prefs.beacon {
                scene.child(crate::art::beacon())
            } else if self.prefs.coast {
                scene.child(crate::art::reflections())
            } else {
                scene.child(crate::art::sky())
            }
        }
        let (a, b, _) = self.colors();
        scene
            .when(self.tab == 5 && self.motion_allowed(), |r| {
                r.child(super::prism::glass(a, b, 0., self.tools.light.x()))
            })
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(20.))
                    .bg(linear_gradient(
                        90.,
                        linear_color_stop(rgba(0x030615bb), 0.),
                        linear_color_stop(rgba(0x05080a05), 0.78),
                    )),
            )
    }
    pub(super) fn home(&self, width: f32, cx: &mut Context<Self>) -> Div {
        let compact = width < 960.;
        let slim = width < 820.;
        let (a, signal, tint) = self.colors();
        let now = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
        let day = self.tr([
            "Sunday",
            "Monday",
            "Tuesday",
            "Wednesday",
            "Thursday",
            "Friday",
            "Saturday",
        ][now.wDayOfWeek as usize]);
        let month = self.tr([
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ][now.wMonth as usize - 1]);
        let date = format!("{day}   ·   {} {month}", now.wDay);
        let colors = [a, 0xd3c2ff, 0xffca93, 0x86e5dc, 0xffa4af];
        let phase = now.wSecond as f32 / 60.;
        let offset = crate::desktop::utc_offset();
        let mut scenes = row()
            .gap(px(7.))
            .h(px(32.))
            .px(px(11.))
            .rounded_full()
            .bg(rgba(0x0d152cbb))
            .when(self.prefs.wallpaper.is_none(), |r| {
                r.child(
                    bold(
                        self.tr(["Twilight", "Aurora", "Coast", "Metro", "Beacon", "Orbit"]
                            [self.prefs.scene()]),
                        12.,
                        TEXT,
                    )
                    .mr(px(4.)),
                )
            });
        for n in 0..6 {
            let active = self.prefs.wallpaper.is_none() && self.prefs.scene() == n;
            scenes = scenes.child(
                row()
                    .cursor_pointer()
                    .id(("hero-scene", n))
                    .h(px(25.))
                    .child(
                        div()
                            .rounded_full()
                            .w(px(if active { 23. } else { 7. }))
                            .h(px(7.))
                            .bg(rgba(if active { 0xffffffff } else { 0xffffff66 })),
                    )
                    .on_click(cx.listener(move |s, _, _, cx| s.select_scene(n, cx))),
            );
        }
        let hero = self.landscape().flex_1().min_h_0().child(
            col()
                .relative()
                .size_full()
                .p(px(if compact { 16. } else { 22. }))
                .justify_between()
                .child(
                    row()
                        .justify_between()
                        .child(
                            row()
                                .gap(px(10.))
                                .child(glyph("\u{e787}").text_color(rgb(a)))
                                .child(bold(date, 15., TEXT)),
                        )
                        .child(
                            row().gap(px(10.)).child(scenes).child(
                                dashboard_control("dismiss", 2)
                                    .size(px(36.))
                                    .rounded_full()
                                    .bg(rgba(0x101222d9))
                                    .border_1()
                                    .border_color(rgba(0xffffff44))
                                    .child(glyph("\u{e711}"))
                                    .on_click(cx.listener(|s, _, _, cx| {
                                        s.toggle();
                                        cx.notify()
                                    })),
                            ),
                        ),
                )
                .child(
                    row()
                        .gap(px(18.))
                        .child(crate::art::station_clock(
                            now.wHour,
                            now.wMinute,
                            now.wSecond,
                            a,
                            signal,
                        ))
                        .child(
                            col()
                                .justify_center()
                                .child(
                                    row()
                                        .items_end()
                                        .gap(px(8.))
                                        .child(
                                            bold(self.state.time.clone(), 68., TEXT)
                                                .line_height(px(74.)),
                                        )
                                        .child(
                                            bold(format!("{:02}", now.wSecond), 21., signal)
                                                .font_family("Cascadia Mono")
                                                .mb(px(8.)),
                                        ),
                                )
                                .child(
                                    row()
                                        .gap(px(8.))
                                        .child(div().rounded_full().size(px(6.)).bg(rgb(0x78edc6)))
                                        .child(overline(self.tr("Local time"), a))
                                        .child(
                                            label(
                                                format!(
                                                    "  UTC{}{:02}:{:02}",
                                                    if offset < 0 { "-" } else { "+" },
                                                    offset.abs() / 60,
                                                    offset.abs() % 60
                                                ),
                                                11.,
                                                TEXT,
                                            )
                                            .font_family("Cascadia Mono"),
                                        ),
                                ),
                        ),
                )
                .child(
                    row()
                        .gap(px(9.))
                        .child(
                            dashboard_control("search", 0)
                                .px(px(17.))
                                .h(px(40.))
                                .gap(px(12.))
                                .rounded_full()
                                .bg(rgba(0x101222d9))
                                .border_1()
                                .border_color(rgba(0xffffff44))
                                .child(glyph("\u{e721}"))
                                .when(!slim, |d| {
                                    d.child(label(self.tr("Search apps and commands"), 14., TEXT))
                                })
                                .child(label("/", 14., DIM))
                                .on_click(cx.listener(|s, _, _, cx| s.navigate(3, cx))),
                        )
                        .child(
                            dashboard_control("style", 1)
                                .size(px(40.))
                                .rounded_full()
                                .border_1()
                                .border_color(rgba(0xffffff44))
                                .bg(rgba(0x101222d9))
                                .child(glyph("\u{e790}"))
                                .on_click(cx.listener(|s, _, _, cx| s.navigate(10, cx))),
                        )
                        .child(div().flex_1().min_w_0().when(!compact, |d| {
                            d.px(px(14.)).child(crate::art::daylight(
                                now.wHour,
                                now.wMinute,
                                signal,
                            ))
                        }))
                        .when(!slim, |d| d.child(self.home_tray(cx)))
                        .child(
                            button("hero-activity")
                                .h(px(39.))
                                .rounded_full()
                                .gap(px(9.))
                                .px(px(15.))
                                .bg(rgba(0x0d152ce8))
                                .child(glyph("\u{e7f4}"))
                                .child(bold(self.tr("Activity"), 13., TEXT))
                                .when(self.unread, |s| {
                                    s.child(div().size(px(7.)).rounded_full().bg(rgb(a)))
                                })
                                .on_click(cx.listener(|s, _, _, cx| s.navigate(1, cx))),
                        ),
                ),
        );
        let mut ribbon = row().gap(px(5.)).h(px(42.)).flex_shrink_0();
        for (i, title, code, count) in [
            (0, "Windows", "\u{e737}", self.state.tasks.len()),
            (4, "Boards", "\u{e80a}", self.prefs.boards.len()),
            (6, "Shelf", "\u{e8b7}", self.prefs.shelf.len()),
            (9, "System tray", "\u{e74c}", self.live_count()),
            (8, "Terminal", "\u{e756}", self.tools.sessions.len()),
        ] {
            let hue = match i {
                4 => 0xd3c2ff,
                6 => 0xffca93,
                9 => 0x86e5dc,
                8 => 0xffa4af,
                _ => a,
            };
            ribbon = ribbon.child(
                button(("jump", i))
                    .flex_1()
                    .min_w_0()
                    .gap(px(8.))
                    .px(px(10.))
                    .h_full()
                    .rounded(px(14.))
                    .border_1()
                    .border_color(rgba((hue << 8) | 22))
                    .bg(if self.prefs.orbit {
                        gradient(0x28213f, 0x151527)
                    } else {
                        rgb(0x141926).into()
                    })
                    .child(
                        row()
                            .size(px(28.))
                            .justify_center()
                            .rounded(px(9.))
                            .bg(rgba((hue << 8) | 26))
                            .child(glyph(code).text_color(rgb(hue))),
                    )
                    .when(!slim, |d| d.child(bold(self.tr(title), 13., TEXT)))
                    .child(div().flex_1())
                    .child(label(
                        if i == 9 && count == 0 {
                            "›".into()
                        } else {
                            count.to_string()
                        },
                        13.,
                        DIM,
                    ))
                    .on_click(cx.listener(move |s, _, _, cx| s.navigate(i, cx))),
            );
        }
        let mut cards = row()
            .items_stretch()
            .gap(px(13.))
            .h(px(197.))
            .flex_shrink_0();
        for (i, name) in ["System", "Focus", "Tasks"].iter().enumerate() {
            let color = [
                0x86e5dc,
                a,
                if self.prefs.beacon {
                    0xffb29c
                } else {
                    0xd3c2ff
                },
            ][i];
            let mut tile = card()
                .when(compact, |d| d.p(px(10.)))
                .flex_1()
                .min_w_0()
                .gap(px(9.))
                .border_color(rgba((color << 8) | 55))
                .relative()
                .overflow_hidden()
                .when(!compact, |tile| tile.child(crate::art::contours(color, i)))
                .bg(gradient(
                    [
                        0x12383e,
                        tint,
                        if self.prefs.beacon {
                            0x422d34
                        } else {
                            0x2d2447
                        },
                    ][i],
                    0x111521,
                ))
                .child(
                    row()
                        .gap(px(9.))
                        .child(
                            glyph(["\u{e9d9}", "\u{e916}", "\u{e9d5}"][i]).text_color(rgb(color)),
                        )
                        .child(bold(self.tr(name), 15., TEXT))
                        .child(div().flex_1())
                        .child(
                            button(("go", i))
                                .size(px(24.))
                                .child(glyph("\u{e8a7}").text_color(rgb(color)))
                                .on_click(cx.listener(move |s, _, _, cx| {
                                    s.navigate(if i == 2 { 4 } else { 0 }, cx)
                                })),
                        ),
                );
            if i == 0 {
                tile = tile
                    .child(
                        row()
                            .justify_between()
                            .child(bold(
                                format!("{}%", self.state.usage.unwrap_or(0)),
                                28.,
                                color,
                            ))
                            .child(label("CPU   /   40 s", 12., DIM)),
                    )
                    .child(crate::art::telemetry(
                        self.history,
                        self.sample_count,
                        color,
                    ))
                    .child(
                        row()
                            .gap(px(12.))
                            .child(label(self.tr("Memory"), 12., DIM))
                            .child(div().flex_1().child(meter(self.state.ram, color)))
                            .child(bold(format!("{}%", self.state.ram), 12., TEXT)),
                    );
            } else if i == 1 {
                let mut times = row().gap(px(4.));
                for minutes in [15, 25, 50] {
                    times = times.child(
                        button(("preset", minutes as usize))
                            .h(px(26.))
                            .flex_1()
                            .rounded_full()
                            .bg(rgba(0xffffff0d))
                            .when(self.minutes == minutes, |s| s.bg(rgb(color)))
                            .child(bold(
                                if slim {
                                    minutes.to_string()
                                } else {
                                    format!("{minutes} min")
                                },
                                12.,
                                if self.minutes == minutes { BG } else { DIM },
                            ))
                            .on_click(cx.listener(move |s, _, _, cx| {
                                if s.minutes != minutes {
                                    s.minutes = minutes;
                                    s.focus = Focus::Ready;
                                    cx.notify()
                                }
                            })),
                    );
                }
                tile = tile.child(self.tile_content(name, i, cx)).child(times);
            } else {
                tile = tile.child(self.tile_content(name, i, cx))
            }
            cards = cards.child(tile);
        }
        col()
            .size_full()
            .gap(px(13.))
            .child(if self.motion_allowed() {
                hero.with_animation(
                    "scene-entrance",
                    Animation::new(std::time::Duration::from_millis(450)).with_easing(ease_in_out),
                    |d, t| d.opacity(0.5 + 0.5 * t),
                )
                .into_any_element()
            } else {
                hero.into_any_element()
            })
            .child(
                col()
                    .gap(px(4.))
                    .flex_shrink_0()
                    .child(crate::art::transit_line(colors, phase))
                    .child(ribbon),
            )
            .child(cards)
    }
    pub(super) fn select_scene(&mut self, n: usize, cx: &mut Context<Self>) {
        self.prefs.choose_scene(n);
        self.save();
        cx.spawn(async move |this, cx| {
            let hero = cx
                .background_executor()
                .spawn(async move { crate::workbench::landscape(None, n) })
                .await;
            let _ = this.update(cx, |s, cx| {
                if s.prefs.wallpaper.is_none() && s.prefs.scene() == n {
                    if let Some(old) = s.tools.hero.take() {
                        cx.drop_image(old, None)
                    }
                    s.tools.hero = hero;
                    cx.notify();
                }
            });
        })
        .detach()
    }

    pub(super) fn shelf(&self, cx: &mut Context<Self>) -> Div {
        if self.tools.show_recent {
            return self.recent_panel(cx);
        }

        let (a, _, _) = self.colors();
        let mut files = col().id("files").flex_1().gap(px(6.)).overflow_y_scroll();
        for (i, p) in self.prefs.shelf.iter().enumerate() {
            let path = p.clone();
            files = files.child(
                row()
                    .gap(px(5.))
                    .h(px(52.))
                    .flex_shrink_0()
                    .child(
                        button(("file", i))
                            .on_drag(super::drop_panel::ShelfFile(p.clone()), |file, _, _, cx| {
                                cx.new(|_| file.clone())
                            })
                            .flex_1()
                            .min_w_0()
                            .justify_start()
                            .px(px(12.))
                            .gap(px(12.))
                            .bg(rgb(BG))
                            .h_full()
                            .child(glyph("\u{e8b7}"))
                            .child(
                                label(
                                    p.file_name()
                                        .unwrap_or_default()
                                        .to_string_lossy()
                                        .to_string(),
                                    13.,
                                    TEXT,
                                )
                                .truncate(),
                            )
                            .on_click(cx.listener(move |s, _, _, cx| {
                                if !crate::integrations::open(&path) {
                                    s.note(s.tr("Could not launch this app").into())
                                }
                                cx.notify()
                            })),
                    )
                    .child(
                        button(("forget", i))
                            .size(px(30.))
                            .child(glyph("\u{e711}"))
                            .on_click(cx.listener(move |s, _, _, cx| {
                                s.prefs.shelf.remove(i);
                                s.save();
                                cx.notify()
                            })),
                    ),
            );
        }
        row()
            .size_full()
            .items_stretch()
            .gap(px(14.))
            .child(
                card()
                    .w(px(288.))
                    .flex_shrink_0()
                    .min_w_0()
                    .gap(px(12.))
                    .child(
                        row()
                            .justify_between()
                            .child(bold(self.tr("File shelf"), 18., TEXT))
                            .child(
                                action("show-recent", self.tr("Recent files"), 0x75edcb).on_click(
                                    cx.listener(|bar, _, _, cx| {
                                        bar.tools.show_recent = true;
                                        bar.tools.clips.clear();
                                        bar.tools.clip_epoch += 1;
                                        cx.notify()
                                    }),
                                ),
                            ),
                    )
                    .child(
                        row()
                            .justify_center()
                            .h(px(85.))
                            .gap(px(10.))
                            .border_1()
                            .bg(gradient(0x1e3540, 0x151c30))
                            .border_dashed()
                            .border_color(rgb(a))
                            .rounded(px(13.))
                            .child(glyph("\u{e898}"))
                            .child(label(self.tr("Drop files or folders here"), 14., a)),
                    )
                    .child(files)
                    .child(
                        button("shelf-drop")
                            .h(px(37.))
                            .rounded(px(11.))
                            .bg(gradient(0x134344, 0x1e284a))
                            .child(bold(
                                self.tr(if self.tools.drop_link.view.approved {
                                    "Drag here to share"
                                } else {
                                    "RustBar Drop"
                                }),
                                13.,
                                0x75edcf,
                            ))
                            .on_drop(cx.listener(
                                |bar, file: &super::drop_panel::ShelfFile, _, cx| {
                                    bar.tools.drop_link.offer(&file.0);
                                    bar.navigate(19, cx)
                                },
                            ))
                            .on_click(cx.listener(|bar, _, _, cx| bar.navigate(19, cx))),
                    )
                    .children(
                        [
                            ("Camera", self.tools.signals.camera, "\u{e722}"),
                            ("Microphone", self.tools.signals.mic, "\u{e720}"),
                        ]
                        .map(|(name, state, icon)| {
                            let (status, color) = match state {
                                Some(true) => ("Active", 0xffac91),
                                Some(false) => ("Idle", 0x7be4cc),
                                None => ("Unknown", DIM),
                            };
                            row()
                                .gap(px(8.))
                                .child(glyph(icon).text_color(rgb(color)))
                                .child(label(self.tr(name), 13., TEXT).flex_1())
                                .child(label(self.tr(status), 12., color))
                        }),
                    ),
            )
            .child(self.clip_panel(cx))
    }

    pub(super) fn dev(&self, cx: &mut Context<Self>) -> Div {
        let (a, b, tint) = self.colors();
        if self.tools.library.open {
            return self.library_panel(cx);
        }
        if self.tools.insights.open {
            return self.insights_panel(cx);
        }
        let mut commands = row().gap(px(10.));
        for (i, (name, program)) in [
            ("PowerShell", "powershell.exe"),
            ("CMD", "cmd.exe"),
            ("Codex", "codex.exe"),
            ("Claude", "claude.exe"),
            ("Gemini", "gemini.exe"),
        ]
        .into_iter()
        .enumerate()
        {
            commands = commands.child(
                button(("program", i))
                    .flex_1()
                    .border_1()
                    .border_color(rgba(0xffffff16))
                    .px(px(15.))
                    .h(px(38.))
                    .gap(px(10.))
                    .bg(rgb(if i < 2 { LINE } else { tint }))
                    .child(glyph(if i < 2 { "\u{e756}" } else { "\u{e945}" }))
                    .child(bold(name, 13., a))
                    .when(
                        program == "gemini.exe" && self.tools.gemini_available == Some(false),
                        |d| d.child(label(self.tr("Missing"), 11., 0xffbd91)),
                    )
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.start_console(program);
                        cx.notify()
                    })),
            );
        }
        let mut panes = row().gap(px(13.)).items_stretch().flex_1().min_h_0();
        for (i, (name, text)) in [
            ("Working tree", &self.tools.git),
            ("Recent commits", &self.tools.commits),
        ]
        .into_iter()
        .enumerate()
        {
            panes = panes.child(
                card()
                    .flex_1()
                    .min_w_0()
                    .gap(px(14.))
                    .child(overline(self.tr(name), if i == 0 { b } else { a }))
                    .child(
                        col()
                            .id(("git", i))
                            .flex_1()
                            .overflow_y_scroll()
                            .gap(px(8.))
                            .children(text.lines().map(|line| {
                                div()
                                    .text_size(px(12.))
                                    .text_color(rgb(TEXT))
                                    .font_family("Cascadia Mono")
                                    .child(line.to_string())
                            })),
                    ),
            );
        }
        let trees = self.tools.show_worktrees;
        let docker = self.tools.show_docker;
        let actions = self.tools.show_actions;
        let usage = self.tools.show_usage;
        if usage {
            panes = self.usage_panel();
        } else if actions {
            panes = self.actions_panel(cx);
        } else if docker {
            panes = self.containers();
        } else if trees {
            let mut list = col()
                .id("trees")
                .gap(px(8.))
                .overflow_y_scroll()
                .flex_1()
                .min_h_0();
            if self.tools.worktrees.is_empty() {
                list = list.child(card().child(label(self.tr("No worktrees found"), 14., DIM)));
            }
            for (i, tree) in self.tools.worktrees.iter().enumerate() {
                let ink = [b, a, 0xffbd91, 0x93bdff][i % 4];
                let path = tree.path.clone();
                let epoch = self.tools.worktree_epoch;
                let locked = tree.locked;
                let missing = tree.prunable;
                list = list.child(
                    row()
                        .h(px(70.))
                        .flex_shrink_0()
                        .gap(px(13.))
                        .px(px(15.))
                        .rounded(px(16.))
                        .bg(gradient(super::motion::blend(CARD, ink, 0.085), CARD))
                        .border_1()
                        .border_color(rgba((ink << 8) | 42))
                        .child(
                            row()
                                .size(px(38.))
                                .rounded(px(13.))
                                .justify_center()
                                .bg(rgba((ink << 8) | 30))
                                .child(glyph("\u{e8b7}").text_color(rgb(ink))),
                        )
                        .child(
                            col()
                                .flex_1()
                                .min_w_0()
                                .gap(px(4.))
                                .child(bold(tree.reference.clone(), 15., ink).truncate())
                                .child(
                                    label(path.display().to_string(), 12., DIM)
                                        .font_family("Cascadia Mono")
                                        .truncate(),
                                ),
                        )
                        .when(locked, |d| d.child(label(self.tr("Locked"), 12., DIM)))
                        .when(missing, |d| {
                            d.child(label(self.tr("Folder unavailable"), 12., 0xffbd91))
                        })
                        .when(!missing, |d| {
                            d.child(
                                button(("worktree", i))
                                    .rounded_full()
                                    .px(px(13.))
                                    .h(px(34.))
                                    .gap(px(7.))
                                    .bg(rgba((ink << 8) | 25))
                                    .child(glyph("\u{e756}").text_color(rgb(ink)))
                                    .child(bold(self.tr("Open PowerShell"), 12., TEXT))
                                    .on_click(cx.listener(move |s, _, _, cx| {
                                        if epoch == s.tools.worktree_epoch {
                                            s.console_at("powershell.exe", &path);
                                            cx.notify()
                                        }
                                    })),
                            )
                        }),
                );
            }
            panes = row().items_stretch().flex_1().min_h_0().child(list);
        }
        let mut switch = row().gap(px(6.)).p(px(4.)).rounded_full().bg(rgb(CARD));
        for (i, name) in [
            "Changes",
            "Worktrees",
            "Docker",
            "Actions",
            "Usage",
            "Insights",
            "Snippets",
        ]
        .into_iter()
        .enumerate()
        {
            let on = if usage {
                i == 4
            } else if actions {
                i == 3
            } else if docker {
                i == 2
            } else {
                trees == (i == 1) && i < 2
            };
            switch = switch.child(
                button(("repo-view", i))
                    .h(px(30.))
                    .rounded_full()
                    .px(px(14.))
                    .when(on, |d| d.bg(rgb(a)))
                    .child(bold(self.tr(name), 13., if on { BG } else { DIM }))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        if i == 6 {
                            s.tools.clear_usage();
                            s.tools.library.start(false);
                            cx.notify();
                            return;
                        }
                        if i == 5 {
                            s.tools.clear_usage();
                            s.tools.insights.enter();
                            cx.notify();
                            return;
                        }
                        s.tools.show_worktrees = i == 1;
                        if i != 4 {
                            s.tools.clear_usage()
                        }
                        s.tools.show_usage = i == 4;
                        s.tools.show_actions = i == 3;
                        s.tools.show_docker = i == 2;
                        if i == 2 {
                            s.refresh_docker(cx)
                        }
                        cx.notify()
                    })),
            );
        }
        let project = self
            .tools
            .project
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        col()
            .size_full()
            .gap(px(12.))
            .child(
                self.landscape()
                    .h(px(143.))
                    .flex_shrink_0()
                    .child(crate::art::filaments(a, b))
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .rounded(px(20.))
                            .bg(linear_gradient(
                                90.,
                                linear_color_stop(rgba(0x030615cd), 0.),
                                linear_color_stop(rgba(0x04061b2a), 1.),
                            )),
                    )
                    .child(
                        row()
                            .relative()
                            .size_full()
                            .px(px(23.))
                            .gap(px(15.))
                            .child(
                                col()
                                    .flex_1()
                                    .min_w_0()
                                    .gap(px(6.))
                                    .child(
                                        row()
                                            .gap(px(8.))
                                            .child(div().size(px(7.)).rounded_full().bg(rgb(b)))
                                            .child(overline(self.tr("Developer"), TEXT)),
                                    )
                                    .child(bold(project, 27., TEXT).truncate())
                                    .child(
                                        label(self.tools.project.display().to_string(), 13., TEXT)
                                            .font_family("Cascadia Mono")
                                            .truncate(),
                                    )
                                    .child(label(
                                        self.tr(if usage {
                                            "Drop one JSON or JSONL usage report"
                                        } else {
                                            "Drop a project folder to change directory"
                                        }),
                                        12.,
                                        DIM,
                                    )),
                            )
                            .child(
                                col()
                                    .items_end()
                                    .gap(px(9.))
                                    .when(!self.tools.branch.is_empty(), |d| {
                                        d.child(
                                            row()
                                                .max_w(px(210.))
                                                .h(px(32.))
                                                .gap(px(8.))
                                                .px(px(14.))
                                                .rounded_full()
                                                .bg(rgba(0x080c19ee))
                                                .child(glyph("\u{e8ab}").text_color(rgb(b)))
                                                .child(
                                                    bold(self.tools.branch.clone(), 14., b)
                                                        .truncate(),
                                                ),
                                        )
                                    })
                                    .child(
                                        action("refresh", self.tr("Refresh"), TEXT)
                                            .rounded_full()
                                            .bg(rgba(0x080c19ee))
                                            .child(glyph("\u{e72c}"))
                                            .on_click(cx.listener(|s, _, _, cx| {
                                                s.inspect(cx);
                                                if s.tools.show_docker {
                                                    s.refresh_docker(cx)
                                                }
                                            })),
                                    ),
                            ),
                    ),
            )
            .child(commands)
            .child(
                row()
                    .justify_between()
                    .child(switch)
                    .when(actions, |r| {
                        r.when_some(self.tools.actions.repo.clone(), |r, repo| {
                            r.child(
                                row()
                                    .gap(px(10.))
                                    .child(label(repo, 12., DIM).max_w(px(192.)).truncate())
                                    .child(
                                        action(
                                            "load-runs",
                                            self.tr(if self.tools.actions.result.is_some() {
                                                "Refresh runs"
                                            } else {
                                                "Read via gh"
                                            }),
                                            b,
                                        )
                                        .on_click(cx.listener(|s, _, _, cx| s.load_actions(cx))),
                                    ),
                            )
                        })
                    })
                    .when(usage, |r| {
                        r.when(self.tools.usage.is_some(), |r| {
                            r.child(action("clear-usage", self.tr("Clear report"), b).on_click(
                                cx.listener(|s, _, _, cx| {
                                    s.tools.clear_usage();
                                    cx.notify()
                                }),
                            ))
                        })
                    })
                    .when(!docker && !actions && !usage, |r| {
                        r.child(label(
                            format!("{}  {}", self.tools.worktrees.len(), self.tr("Worktrees")),
                            13.,
                            DIM,
                        ))
                    })
                    .when(docker, |r| {
                        r.child(
                            button("docker-filter")
                                .h(px(30.))
                                .rounded_full()
                                .px(px(11.))
                                .gap(px(7.))
                                .bg(rgb(CARD))
                                .child(glyph("\u{e71c}").text_color(rgb(b)))
                                .child(label(
                                    self.tr(if self.tools.docker.running_only {
                                        "Running only"
                                    } else {
                                        "All containers"
                                    }),
                                    12.,
                                    TEXT,
                                ))
                                .on_click(cx.listener(|s, _, _, cx| {
                                    s.tools.docker.running_only = !s.tools.docker.running_only;
                                    cx.notify()
                                })),
                        )
                    }),
            )
            .child(panes)
    }
    pub(super) fn terminal(&self, cx: &mut Context<Self>) -> Div {
        let (a, b, tint) = self.colors();
        let mut sessions = row().gap(px(6.));
        for (i, t) in self.tools.sessions.iter().enumerate() {
            sessions = sessions.child(
                button(("session", i))
                    .h(px(33.))
                    .px(px(10.))
                    .when(i == self.tools.active, |d| d.bg(rgb(tint)))
                    .gap(px(7.))
                    .child(
                        div()
                            .size(px(6.))
                            .rounded_full()
                            .bg(rgb(if i == self.tools.active { b } else { DIM })),
                    )
                    .child(label(t.title.clone(), 13., TEXT))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.tools.active = i;
                        cx.notify()
                    })),
            );
        }
        sessions = sessions
            .child(div().flex_1())
            .child(
                action("shell", "+ PowerShell", a).on_click(cx.listener(|s, _, _, cx| {
                    s.start_console("powershell.exe");
                    cx.notify()
                })),
            )
            .child(
                action("end", self.tr("End session"), 0xffa48a).on_click(cx.listener(
                    |s, _, _, cx| {
                        if !s.tools.sessions.is_empty() {
                            s.tools.sessions.remove(s.tools.active);
                            s.tools.active = s.tools.sessions.len().saturating_sub(1);
                            cx.notify()
                        }
                    },
                )),
            );
        let output = self
            .tools
            .sessions
            .get(self.tools.active)
            .map(|t| t.frame())
            .unwrap_or_else(|| {
                self.tr("Start a shell or open Developer to run an agent")
                    .into()
            });
        col()
            .size_full()
            .gap(px(12.))
            .child(sessions)
            .child(
                col()
                    .id("console")
                    .overflow_scroll()
                    .flex_1()
                    .bg(rgb(0x070b12))
                    .rounded(px(15.))
                    .p(px(15.))
                    .children(output.split('\n').map(|line| {
                        label(line.to_owned(), 14., 0xc3ebd2)
                            .font_family("Consolas")
                            .line_height(px(18.))
                            .h(px(18.))
                            .flex_shrink_0()
                    })),
            )
            .child(
                row()
                    .justify_between()
                    .child(label("ConPTY   /   94 × 23", 12., b))
                    .child(label("PgUp   PgDn    ·    Ctrl + Shift + V", 12., DIM)),
            )
    }
    pub(super) fn studio(&self, cx: &mut Context<Self>) -> Div {
        if let Some(d) = self.tools.form {
            return self.form_panel(d, cx);
        }
        if let Some(i) = self.tools.design_choice {
            return self.design_gallery(i, cx);
        }

        let (a, b, _) = self.colors();
        let mut colors = row().gap(px(11.));
        for (i, color) in [
            0xc4b3ff, 0x68ebcd, 0x8ac6ff, 0xffac89, 0xff8db7, 0xf6d074, 0xc0e77a, 0xfafaff,
        ]
        .into_iter()
        .enumerate()
        {
            colors = colors.child(
                row()
                    .id(("swatch", i))
                    .cursor_pointer()
                    .size(px(31.))
                    .justify_center()
                    .rounded_full()
                    .bg(rgb(color))
                    .when(a == color, |s| {
                        s.child(div().size(px(12.)).rounded_full().bg(rgb(BG)))
                    })
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.prefs.pack = None;
                        s.prefs.accent = Some(color);
                        s.save();
                        cx.notify()
                    })),
            );
        }
        let mut density = row().gap(px(6.));
        for (i, name) in ["Compact", "Regular", "Spacious"].into_iter().enumerate() {
            density = density.child(
                button(("space", i))
                    .px(px(11.))
                    .h(px(34.))
                    .when(self.prefs.density == i, |d| d.bg(rgb(LINE)))
                    .child(label(self.tr(name), 13., a))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.prefs.density = i;
                        s.save();
                        cx.notify()
                    })),
            );
        }
        let folder = button("services-folder")
            .h(px(36.))
            .child(label(self.tr("Open services folder"), 13., a))
            .on_click(cx.listener(|_, _, _, _| {
                if let Some(dir) =
                    crate::boards::folder().and_then(|p| p.parent().map(|p| p.join("services")))
                    && std::fs::create_dir_all(&dir).is_ok()
                {
                    crate::integrations::open(&dir);
                }
            }));
        let mut scenes = row().gap(px(4.));
        for (i, title) in ["Twilight", "Aurora", "Coast", "Metro", "Beacon", "Orbit"]
            .into_iter()
            .enumerate()
        {
            scenes = scenes.child(
                button(("scene", i))
                    .px(px(5.))
                    .h(px(33.))
                    .bg(rgb(
                        if self.prefs.wallpaper.is_none() && self.prefs.scene() == i {
                            self.colors().2
                        } else {
                            BG
                        },
                    ))
                    .child(bold(self.tr(title), 13., a))
                    .on_click(cx.listener(move |s, _, _, cx| s.select_scene(i, cx))),
            );
        }
        let options = card()
            .child(scenes)
            .flex_1()
            .justify_between()
            .child(overline(self.tr("Accent"), a))
            .child(colors)
            .child(overline(self.tr("Spacing"), a))
            .child(density)
            .child(
                action("reset-style", self.tr("Reset appearance"), TEXT).on_click(cx.listener(
                    |s, _, _, cx| {
                        s.prefs.accent = None;
                        s.prefs.density = 1;
                        s.select_scene(5, cx)
                    },
                )),
            );
        let services = card()
            .flex_1()
            .justify_between()
            .child(bold(self.tr("Connected services"), 18., TEXT))
            .child(label(
                format!(
                    "{} {}   ·   {} {}",
                    self.tools.feeds.len(),
                    self.tr("Plugins"),
                    self.tools.failures,
                    self.tr("Invalid")
                ),
                13.,
                DIM,
            ))
            .child(folder)
            .child(
                row()
                    .gap(px(12.))
                    .child(
                        action(
                            "enable-service",
                            self.tr(if self.prefs.services {
                                "Disable HTTPS"
                            } else {
                                "Enable HTTPS"
                            }),
                            b,
                        )
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.prefs.services = !s.prefs.services;
                            if s.prefs.services {
                                s.refresh_services(cx)
                            } else {
                                s.tools.feeds.clear();
                                s.tools.failures = 0
                            }
                            s.save();
                            cx.notify()
                        })),
                    )
                    .child(
                        action(
                            "fetch",
                            self.tr(if self.tools.loading {
                                "Loading"
                            } else {
                                "Refresh"
                            }),
                            a,
                        )
                        .on_click(cx.listener(|s, _, _, cx| s.refresh_services(cx))),
                    ),
            );
        col()
            .size_full()
            .gap(px(14.))
            .child(
                self.landscape().flex_1().child(
                    col()
                        .relative()
                        .size_full()
                        .p(px(25.))
                        .justify_end()
                        .child(
                            row()
                                .gap(px(18.))
                                .child(bold(self.tr("Studio"), 32., TEXT))
                                .child(
                                    action("forms", self.tr("Dock shapes"), b)
                                        .on_click(cx.listener(|bar, _, _, cx| bar.open_forms(cx))),
                                )
                                .child(
                                    action("designs", self.tr("Bar designs"), a)
                                        .on_click(cx.listener(|bar, _, _, cx| bar.designs(cx))),
                                ),
                        )
                        .child(label(
                            self.tr("Drop a PNG or JPEG to change the landscape"),
                            14.,
                            TEXT,
                        )),
                ),
            )
            .child(
                row()
                    .h(px(243.))
                    .items_stretch()
                    .gap(px(13.))
                    .child(options)
                    .child(services),
            )
    }
}
