use super::*;
use gpui::ObjectFit;

fn action(id: &'static str, text: &'static str, color: u32) -> Stateful<Div> {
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
            .bg(rgba(0x090b15a0))
            .border_r_1()
            .border_color(rgb(LINE))
            .px(px(10.))
            .py(px(14.))
            .gap(px(3.))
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
            (3, "Launcher", "\u{e721}"),
            (4, "Boards", "\u{e80a}"),
            (6, "Shelf", "\u{e8b7}"),
            (1, "Activity", "\u{e7f4}"),
            (9, "System tray", "\u{e74c}"),
            (7, "Developer", "\u{e943}"),
            (8, "Terminal", "\u{e756}"),
            (10, "Studio", "\u{e790}"),
            (2, "Customize", "\u{e713}"),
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
                    .when(i == self.tab, |s| s.bg(rgb(tint)))
                    .child(glyph(code).text_color(rgb(if i == self.tab { a } else { DIM })))
                    .when(!compact, |d| {
                        d.child(bold(
                            self.tr(name),
                            13.,
                            if i == self.tab { a } else { TEXT },
                        ))
                    })
                    .when(i == 1 && self.unread, |s| {
                        s.child(div().size(px(6.)).rounded_full().bg(rgb(b)))
                    })
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.open_tab(i);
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
                    .object_fit(ObjectFit::Cover),
            )
        }
        if self.prefs.motion && self.prefs.wallpaper.is_none() {
            scene = scene.child(crate::art::sky())
        }
        scene.child(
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
    pub(super) fn home(&self, cx: &mut Context<Self>) -> Div {
        let (a, b, tint) = self.colors();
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
        let date = format!(
            "{}  ·  {:02} / {:02} / {}",
            day, now.wDay, now.wMonth, now.wYear
        );
        let hero = self.landscape().flex_1().min_h_0().child(
            col()
                .relative()
                .size_full()
                .p(px(26.))
                .justify_between()
                .child(
                    row()
                        .gap(px(9.))
                        .child(div().size(px(7.)).bg(rgb(b)).rounded_full())
                        .child(bold(date, 14., TEXT)),
                )
                .child(bold(self.state.time.clone(), 67., TEXT).line_height(px(75.)))
                .child(
                    row()
                        .gap(px(9.))
                        .child(
                            button("search")
                                .px(px(15.))
                                .h(px(36.))
                                .gap(px(10.))
                                .rounded_full()
                                .bg(rgba(0x141b32d8))
                                .border_1()
                                .border_color(rgba(0xffffff44))
                                .child(glyph("\u{e721}"))
                                .child(label(self.tr("Search apps and commands"), 13., TEXT))
                                .on_click(cx.listener(|s, _, _, cx| {
                                    s.open_tab(3);
                                    cx.notify()
                                })),
                        )
                        .child(
                            button("style")
                                .size(px(36.))
                                .rounded_full()
                                .bg(rgba(0x141b32d8))
                                .child(glyph("\u{e790}"))
                                .on_click(cx.listener(|s, _, _, cx| {
                                    s.open_tab(10);
                                    cx.notify()
                                })),
                        ),
                ),
        );
        let mut apps = row().gap(px(9.)).h(px(48.));
        for (index, title, code, count) in [
            (0, "Windows", "\u{e737}", self.state.tasks.len()),
            (3, "Launcher", "\u{e721}", self.apps.len()),
            (4, "Boards", "\u{e80a}", self.prefs.boards.len()),
            (6, "Shelf", "\u{e8b7}", self.prefs.shelf.len()),
            (8, "Terminal", "\u{e756}", self.tools.sessions.len()),
        ] {
            apps = apps.child(
                button(("jump", index))
                    .flex_1()
                    .gap(px(10.))
                    .px(px(13.))
                    .h(px(43.))
                    .bg(rgb(CARD))
                    .child(glyph(code).text_color(rgb(a)))
                    .child(bold(self.tr(title), 13., TEXT))
                    .child(div().flex_1())
                    .child(label(count.to_string(), 13., DIM))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.open_tab(index);
                        cx.notify()
                    })),
            );
        }
        let mut cards = row().items_stretch().gap(px(12.)).h(px(169.));
        for (i, name) in ["System", "Focus", "Tasks"].iter().enumerate() {
            let color = [b, a, 0xffac89][i];
            cards = cards.child(
                card()
                    .flex_1()
                    .min_w_0()
                    .gap(px(7.))
                    .bg(gradient([0x153439, tint, 0x38212b][i], BG))
                    .child(
                        row()
                            .justify_between()
                            .child(overline(self.tr(name), color))
                            .child(
                                button(("go", i))
                                    .size(px(24.))
                                    .child(glyph("\u{e8a7}"))
                                    .on_click(cx.listener(move |s, _, _, cx| {
                                        s.open_tab(if i == 2 { 4 } else { 0 });
                                        cx.notify()
                                    })),
                            ),
                    )
                    .child(self.tile_content(name, i, cx)),
            );
        }
        let footer = row()
            .gap(px(10.))
            .h(px(39.))
            .child(glyph("\u{e9d9}"))
            .child(label(
                format!("{}  {}%", self.tr("Memory"), self.state.ram),
                12.,
                DIM,
            ))
            .child(div().w(px(95.)).child(meter(self.state.ram, b)))
            .child(div().flex_1())
            .child(label(
                format!("{}   ×   {}", self.tr("Display"), self.screens.len()),
                12.,
                DIM,
            ))
            .child(
                button("status-feed")
                    .h(px(32.))
                    .gap(px(9.))
                    .px(px(9.))
                    .child(glyph("\u{e7f4}"))
                    .child(label(self.notifications.len().to_string(), 13., a))
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.open_tab(1);
                        cx.notify()
                    })),
            );
        col()
            .size_full()
            .gap(px(11.))
            .child(if self.prefs.motion {
                hero.with_animation(
                    "sunrise",
                    Animation::new(std::time::Duration::from_millis(460)).with_easing(ease_in_out),
                    |d, t| d.opacity(0.63 + 0.37 * t),
                )
                .into_any_element()
            } else {
                hero.into_any_element()
            })
            .child(apps)
            .child(cards)
            .child(footer)
    }

    pub(super) fn shelf(&self, cx: &mut Context<Self>) -> Div {
        let (a, b, _) = self.colors();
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
        let mut clips = col().id("clips").flex_1().gap(px(7.)).overflow_y_scroll();
        for (i, text) in self.tools.clips.iter().enumerate() {
            let item = text.clone();
            clips = clips.child(
                button(("clip", i))
                    .h(px(46.))
                    .flex_shrink_0()
                    .justify_start()
                    .gap(px(10.))
                    .bg(rgb(BG))
                    .px(px(12.))
                    .child(glyph("\u{e8c8}"))
                    .child(
                        label(
                            item.chars()
                                .take(130)
                                .collect::<String>()
                                .replace(['\r', '\n'], " "),
                            13.,
                            TEXT,
                        )
                        .truncate(),
                    )
                    .on_click(move |_, _, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(item.clone()))
                    }),
            );
        }
        row()
            .size_full()
            .items_stretch()
            .gap(px(14.))
            .child(
                card()
                    .flex_1()
                    .min_w_0()
                    .gap(px(12.))
                    .child(bold(self.tr("File shelf"), 19., TEXT))
                    .child(
                        row()
                            .justify_center()
                            .h(px(85.))
                            .gap(px(10.))
                            .border_1()
                            .border_dashed()
                            .border_color(rgb(a))
                            .rounded(px(13.))
                            .child(glyph("\u{e898}"))
                            .child(label(self.tr("Drop files or folders here"), 14., a)),
                    )
                    .child(files),
            )
            .child(
                card()
                    .flex_1()
                    .min_w_0()
                    .gap(px(12.))
                    .child(bold(self.tr("Clipboard history"), 19., TEXT))
                    .child(div().text_size(px(13.)).text_color(rgb(DIM)).child(
                        self.tr("Read Windows history on demand. Select an entry to copy it."),
                    ))
                    .child(
                        row()
                            .gap(px(8.))
                            .child(
                                action("read", self.tr("Load history"), b)
                                    .on_click(cx.listener(|s, _, _, cx| s.load_clips(cx))),
                            )
                            .child(action("hide", self.tr("Hide"), DIM).on_click(cx.listener(
                                |s, _, _, cx| {
                                    s.tools.clips.clear();
                                    s.tools.clip_epoch += 1;
                                    cx.notify()
                                },
                            ))),
                    )
                    .child(clips),
            )
    }

    pub(super) fn dev(&self, cx: &mut Context<Self>) -> Div {
        let (a, b, tint) = self.colors();
        let mut commands = row().gap(px(10.));
        for (i, (name, program)) in [
            ("PowerShell", "powershell.exe"),
            ("CMD", "cmd.exe"),
            ("Codex", "codex.exe"),
            ("Claude", "claude.exe"),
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
        col()
            .size_full()
            .gap(px(15.))
            .child(
                row()
                    .justify_between()
                    .child(bold(self.tr("Developer"), 22., TEXT))
                    .child(
                        action("refresh", self.tr("Refresh"), b)
                            .on_click(cx.listener(|s, _, _, cx| s.inspect(cx))),
                    ),
            )
            .child(
                card()
                    .gap(px(10.))
                    .bg(gradient(tint, BG))
                    .child(
                        row()
                            .gap(px(10.))
                            .child(glyph("\u{e8b7}"))
                            .child(
                                bold(self.tools.project.display().to_string(), 16., TEXT)
                                    .flex_1()
                                    .truncate(),
                            )
                            .child(label(self.tools.branch.clone(), 14., b)),
                    )
                    .child(label(
                        self.tr("Drop a project folder to change directory"),
                        13.,
                        DIM,
                    )),
            )
            .child(commands)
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
        let mut scenes = row().gap(px(8.));
        for (i, title) in ["Twilight", "Aurora"].into_iter().enumerate() {
            scenes = scenes.child(
                button(("scene", i))
                    .px(px(15.))
                    .h(px(33.))
                    .bg(rgb(if self.prefs.aurora == (i == 1) {
                        self.colors().2
                    } else {
                        BG
                    }))
                    .child(bold(self.tr(title), 13., a))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.prefs.aurora = i == 1;
                        s.prefs.wallpaper = None;
                        s.prefs.theme = i;
                        s.prefs.accent = None;
                        if let Some(old) = s.tools.hero.take() {
                            cx.drop_image(old, None)
                        }
                        s.tools.hero = crate::workbench::landscape(None, s.prefs.aurora);
                        s.save();
                        cx.notify()
                    })),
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
                        s.prefs.wallpaper = None;
                        s.prefs.aurora = true;
                        if let Some(old) = s.tools.hero.take() {
                            cx.drop_image(old, None)
                        }
                        s.tools.hero = crate::workbench::landscape(None, true);
                        s.prefs.theme = 1;
                        s.save();
                        cx.notify()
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
                        .child(bold(self.tr("Studio"), 32., TEXT))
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
