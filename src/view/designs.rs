use super::*;
use crate::{
    designs::{COLORS, DETAILS, NAMES, SCENES},
    dynamics::Activity,
};
use gpui::ObjectFit;

const ICONS: [&str; 10] = [
    "\u{e737}", "\u{e80a}", "\u{e91b}", "\u{e943}", "\u{e756}", "\u{e790}", "\u{e916}", "\u{e787}",
    "\u{e7fc}", "\u{e9d9}",
];
const COMMANDS: [[&str; 3]; 10] = [
    ["\u{e721}", "\u{e8a9}", "\u{e700}"],
    ["\u{e80a}", "\u{e721}", "\u{e713}"],
    ["\u{e8b7}", "\u{e8d6}", "\u{e713}"],
    ["\u{e8ab}", "\u{e756}", "\u{e7b8}"],
    ["\u{e756}", "\u{e9d9}", "\u{e943}"],
    ["\u{e8d6}", "\u{e790}", "\u{e77f}"],
    ["\u{e768}", "\u{e73a}", "\u{e708}"],
    ["\u{e787}", "\u{e714}", "\u{e715}"],
    ["\u{e9d9}", "\u{e767}", "\u{e916}"],
    ["\u{e9d9}", "\u{e950}", "\u{e945}"],
];
fn miniature(i: usize) -> Div {
    let color = COLORS[i];
    let full = i == 1;
    let shell = || {
        row()
            .h(px(47.))
            .gap(px(7.))
            .px(px(11.))
            .rounded(px(if full { 3. } else { 18. }))
            .border_1()
            .border_color(rgba((color << 8) | 66))
            .bg(rgba(if full { 0x101827ff } else { 0x0b1021e8 }))
    };
    let mut start = shell().child(glyph(ICONS[i]).text_color(rgb(color)));
    if i != 0 {
        for icon in COMMANDS[i] {
            start = start.child(glyph(icon).text_color(rgb(TEXT)).text_size(px(14.)))
        }
    }
    let mut apps = shell().flex_1().justify_center();
    for (j, (symbol, c)) in [
        ("\u{e8b7}", 0xfcd184),
        ("\u{e774}", 0x79dcfc),
        ("\u{e943}", 0xb5abff),
        ("\u{e756}", 0x74edca),
        ("\u{e8d6}", 0xf29dbd),
        ("\u{e713}", 0xe4e9ff),
    ]
    .into_iter()
    .enumerate()
    {
        let big = i == 2 && j == 2;
        apps = apps.child(
            row()
                .relative()
                .justify_center()
                .size(px(if big { 42. } else { 29. }))
                .top(px(if big { -7. } else { 0. }))
                .rounded(px(9.))
                .bg(rgb(c))
                .child(
                    glyph(symbol)
                        .text_size(px(if big { 23. } else { 16. }))
                        .text_color(rgb(BG)),
                ),
        );
    }
    let end = shell()
        .child(glyph("\u{e70e}"))
        .child(glyph("\u{e767}"))
        .child(bold("10:24", 13., TEXT));
    row()
        .relative()
        .w_full()
        .gap(px(if full { 0. } else { 9. }))
        .child(start)
        .child(apps)
        .child(end)
}
impl Bar {
    pub(super) fn design_gallery(&self, i: usize, cx: &mut Context<Self>) -> Div {
        let ink = COLORS[i];
        let mut gallery = col().gap(px(10.)).size_full();
        for line in 0..2 {
            let mut strip = row().gap(px(9.)).flex_1().items_stretch();
            for j in line * 5..line * 5 + 5 {
                let c = COLORS[j];
                strip = strip.child(
                    button(("design", j))
                        .relative()
                        .flex_1()
                        .min_w_0()
                        .flex_col()
                        .items_start()
                        .justify_between()
                        .p(px(12.))
                        .rounded(px(15.))
                        .overflow_hidden()
                        .bg(gradient(
                            motion::blend(BG, c, if i == j { 0.27 } else { 0.11 }),
                            BG,
                        ))
                        .border_1()
                        .border_color(rgba((c << 8) | if i == j { 217 } else { 43 }))
                        .child(crate::art::contours(c, j % 4))
                        .child(
                            row()
                                .relative()
                                .w_full()
                                .justify_between()
                                .child(glyph(ICONS[j]).text_color(rgb(c)).text_size(px(21.)))
                                .when(self.prefs.design == Some(j), |r| {
                                    r.child(glyph("\u{e73e}").text_color(rgb(c)))
                                })
                                .when(self.prefs.design != Some(j), |r| {
                                    r.child(label(format!("{:02}", j + 1), 11., DIM))
                                }),
                        )
                        .child(bold(self.tr(NAMES[j]), 14., TEXT).relative().truncate())
                        .on_click(cx.listener(move |bar, _, _, cx| {
                            bar.tools.design_choice = Some(j);
                            cx.notify()
                        })),
                );
            }
            gallery = gallery.child(strip);
        }
        let scene = SCENES[i];
        let preview = col()
            .relative()
            .h(px(258.))
            .flex_shrink_0()
            .rounded(px(22.))
            .overflow_hidden()
            .justify_between()
            .p(px(24.))
            .bg(gradient(motion::blend(BG, ink, 0.2), BG))
            .when_some(self.workspace.themes.art.get(scene), |r, art| {
                r.child(
                    img(art.clone())
                        .absolute()
                        .inset_0()
                        .size_full()
                        .rounded(px(22.))
                        .object_fit(ObjectFit::Cover),
                )
            })
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(22.))
                    .bg(linear_gradient(
                        90.,
                        linear_color_stop(rgba(0x040717e6), 0.),
                        linear_color_stop(rgba(0x04112324), 1.),
                    )),
            )
            .child(
                col()
                    .relative()
                    .gap(px(6.))
                    .child(label(self.tr("Layout preview"), 13., ink))
                    .child(bold(self.tr(NAMES[i]), 31., TEXT))
                    .child(label(self.tr(DETAILS[i]), 15., TEXT)),
            )
            .child(miniature(i));
        let preview = if self.motion_allowed() {
            preview
                .with_animation(
                    ("design-fade", i),
                    Animation::new(std::time::Duration::from_millis(260)),
                    |d, p| d.opacity(0.65 + 0.35 * p),
                )
                .into_any_element()
        } else {
            preview.into_any_element()
        };
        col()
            .size_full()
            .gap(px(12.))
            .child(
                row()
                    .h(px(36.))
                    .gap(px(11.))
                    .child(
                        button("design-back")
                            .size(px(34.))
                            .rounded_full()
                            .bg(rgb(CARD))
                            .child(glyph("\u{e72b}"))
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.tools.design_choice = None;
                                cx.notify()
                            })),
                    )
                    .child(bold(self.tr("Bar designs"), 22., TEXT).flex_1())
                    .child(
                        super::studio::action("forms", self.tr("Dock shapes"), ink)
                            .on_click(cx.listener(|bar, _, _, cx| bar.open_forms(cx))),
                    )
                    .when(self.prefs.before_design.is_some(), |r| {
                        r.child(
                            super::studio::action("undo-design", self.tr("Undo design"), TEXT)
                                .on_click(cx.listener(|bar, _, _, cx| bar.commit_design(true, cx))),
                        )
                    })
                    .child(
                        button("apply-design")
                            .h(px(35.))
                            .px(px(17.))
                            .rounded_full()
                            .gap(px(7.))
                            .bg(rgb(ink))
                            .child(glyph("\u{e73e}").text_color(rgb(BG)))
                            .child(bold(self.tr("Apply design"), 13., BG))
                            .on_click(cx.listener(|bar, _, _, cx| bar.commit_design(false, cx))),
                    ),
            )
            .child(preview)
            .child(div().flex_1().min_h_0().child(gallery))
            .child(label(
                self.tr("Your pins, boards and saved window layout stay in place."),
                12.,
                DIM,
            ))
    }
    fn shortcut(&mut self, i: usize, j: usize, cx: &mut Context<Self>) {
        match (i, j) {
            (0, 0) => self.navigate(3, cx),
            (0, 1) => self.navigate(13, cx),
            (0, 2) => self.navigate(9, cx),
            (3, 1) => self.navigate(8, cx),
            (3, _) => {
                self.navigate(7, cx);
                self.tools.show_usage = false;
                self.tools.show_actions = false;
                self.tools.show_worktrees = false;
                self.tools.show_docker = j == 2;
                if j == 2 {
                    self.refresh_docker(cx)
                }
            }
            (4, 0) => self.open_activity(Activity::Agents, true),
            (4, 1) => self.show_quota(cx),
            (4, 2) => self.navigate(7, cx),
            (5, 0) => self.open_activity(Activity::Media, true),
            (5, 1) => {
                self.navigate(7, cx);
                self.tools.library.start(true)
            }
            (5, 2) => self.navigate(6, cx),
            (6, 0) => self.focus.toggle(Instant::now(), self.minutes),
            (6, 1) => self.navigate(5, cx),
            (6, 2) => {
                self.tools.center.quiet_until = (!self.tools.center.quiet())
                    .then(|| Instant::now() + std::time::Duration::from_secs(3600));
                self.tools.feed.silence();
                self.last_notice = None;
                self.unread = false
            }
            (7, 0) => {
                self.navigate(11, cx);
                self.tools.agenda = true;
                self.tools.music = false
            }
            (7, 1) => {
                self.open_activity(Activity::Live, true);
                self.tools.island.pane = 3;
                self.poll_meeting(cx)
            }
            (7, 2) => self.navigate(1, cx),
            (8, 1) => self.controls(crate::controls::Change::Mute, cx),
            (8, 2) => {
                self.open_activity(Activity::System, true);
                self.tools.island.meter = Some(crate::frame_meter::Meter::on_display(self.id))
            }
            _ => self.open_activity(Activity::System, true),
        }
        cx.notify()
    }
    pub(super) fn design_strip(&self, i: usize, cx: &mut Context<Self>) -> Div {
        let c = COLORS[i];
        let cpu = self
            .state
            .usage
            .map_or_else(|| "—".into(), |n| format!("{n}%"));
        let rail = row().flex_1().min_w_0().gap(px(4.)).justify_center();
        if i == 9 {
            return rail.child(
                button("telemetry")
                    .gap(px(12.))
                    .h(px(42.))
                    .child(
                        col()
                            .child(bold(format!("CPU {cpu}"), 10., c))
                            .child(prism::trace(self.history, c)),
                    )
                    .child(
                        col()
                            .child(bold(format!("RAM {}%", self.state.ram), 10., IRIS))
                            .child(prism::trace(self.ram_history, IRIS)),
                    )
                    .on_click(cx.listener(|bar, _, _, cx| bar.shortcut(9, 0, cx))),
            );
        }
        let mut rail = rail;
        for (j, mut icon) in COMMANDS[i].into_iter().enumerate() {
            let text = match (i, j) {
                (0, 0) => Some(self.tr("Apps").to_owned()),
                (3, 0) => Some("Git".into()),
                (4, 0) => Some(
                    self.tools
                        .agents
                        .iter()
                        .filter(|a| !a.ended)
                        .count()
                        .to_string(),
                ),
                (4, 1) => Some(self.tr("Quotas").to_owned()),
                (5, 0) => Some(if self.track.playing {
                    self.track.title.clone()
                } else {
                    self.tr("Media").into()
                }),
                (6, 0) => {
                    if matches!(self.focus, Focus::Running(_)) {
                        icon = "\u{e769}"
                    }
                    Some(self.timer())
                }
                (6, 1) => Some(self.prefs.tasks.len().to_string()),
                (7, 2) => Some(self.notifications.len().to_string()),
                (8, 2) => Some(
                    self.tools
                        .island
                        .meter
                        .as_ref()
                        .and_then(|m| m.fps())
                        .map_or_else(|| "UI FPS".into(), |n| format!("{n:.0} FPS")),
                ),
                _ => None,
            };
            let mut key = button(("design-key", j))
                .h(px(36.))
                .min_w(px(31.))
                .gap(px(4.))
                .px(px(6.))
                .rounded(px(11.))
                .bg(rgba(
                    (c << 8)
                        | if i == 6 && j == 2 && self.tools.center.quiet() {
                            85
                        } else {
                            23
                        },
                ));
            if i == 8 && j == 0 {
                let gpu = self
                    .tools
                    .sensors
                    .sample
                    .map_or_else(|| "GPU —  °C —".into(), |(v, t)| format!("GPU {v}% {t}°"));
                key = key.child(col().child(bold(gpu, 10., c)).child(label(
                    format!("CPU {cpu}"),
                    10.,
                    TEXT,
                )));
            } else {
                key = key
                    .child(glyph(icon).text_color(rgb(c)).text_size(px(14.)))
                    .when_some(text, |d, t| {
                        d.child(bold(t, 11., TEXT).max_w(px(65.)).truncate())
                    })
            }
            rail =
                rail.child(key.on_click(cx.listener(move |bar, _, _, cx| bar.shortcut(i, j, cx))));
        }
        if i == 3 {
            rail = rail.child(
                col()
                    .child(label(format!("CPU {cpu}"), 10., c))
                    .child(label(format!("RAM {}%", self.state.ram), 10., DIM)),
            )
        }
        rail
    }
}
