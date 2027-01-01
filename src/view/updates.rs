use super::*;

// Draw the channel emblem in the compositor. Motion is confined to an active check.
fn emblem(primary: u32, phase: f32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let center = bounds.center();
            let at = |angle: f32, r: f32| center + point(px(angle.cos() * r), px(angle.sin() * r));
            for (r, ink) in [
                (86., 0x06081765),
                (71., 0x13182daa),
                (54., 0x070b1bd9),
                (39., (primary << 8) | 225),
            ] {
                window.paint_quad(
                    fill(
                        Bounds::new(center - point(px(r), px(r)), size(px(r * 2.), px(r * 2.))),
                        rgba(ink),
                    )
                    .corner_radii(px(r)),
                );
            }
            let tau = std::f32::consts::TAU;
            for (index, color) in [primary, 0x93f6df, 0xe9ccff].into_iter().enumerate() {
                let mut path = PathBuilder::stroke(px(1.7));
                for i in 0..28 {
                    let angle = (phase + (index * 28 + i) as f32 / 84.) * tau;
                    path.move_to(at(angle, 61.));
                    path.line_to(at(angle, if i % 7 == 0 { 76. } else { 67. }));
                }
                if let Ok(p) = path.build() {
                    window.paint_path(p, rgb(color))
                }
                let pos = at((phase + index as f32 / 3.) * tau, 82.);
                window.paint_quad(
                    fill(
                        Bounds::new(pos - point(px(3.), px(3.)), size(px(6.), px(6.))),
                        rgb(color),
                    )
                    .corner_radii(px(3.)),
                );
            }
        },
    )
    .absolute()
    .inset_0()
}
impl Bar {
    pub(super) fn updates(&self, cx: &mut Context<Self>) -> Div {
        let (a, b, tint) = self.colors();
        let u = &self.tools.update;
        let auto = self.prefs.app_updates;
        let pending = u.available.is_some();
        let title = self.tr(if u.busy {
            "Checking for updates"
        } else {
            u.message.unwrap_or("Application updates")
        });
        let ring = div().absolute().inset_0();
        let ring = if u.busy && self.motion_allowed() {
            ring.with_animation(
                "release-wait",
                Animation::new(std::time::Duration::from_secs(3)).repeat(),
                move |d, t| d.child(emblem(a, t)),
            )
            .into_any_element()
        } else {
            ring.child(emblem(a, 0.12)).into_any_element()
        };
        let hero = self
            .landscape()
            .h(px(208.))
            .flex_shrink_0()
            .child(crate::art::filaments(a, b))
            .child(
                row()
                    .size_full()
                    .relative()
                    .px(px(27.))
                    .gap(px(18.))
                    .child(
                        col()
                            .flex_1()
                            .min_w_0()
                            .gap(px(10.))
                            .child(
                                row()
                                    .gap(px(8.))
                                    .child(div().rounded_full().size(px(7.)).bg(rgb(0x87f4c9)))
                                    .child(
                                        bold(self.tr("Stable channel").to_uppercase(), 12., TEXT)
                                            .font_family("Cascadia Mono"),
                                    ),
                            )
                            .child(bold(
                                format!("RustBar  {}", env!("CARGO_PKG_VERSION")),
                                34.,
                                TEXT,
                            ))
                            .child(bold(title, 16., a).truncate())
                            .when_some(u.available.as_ref(), |d, v| {
                                d.child(label(
                                    format!("v{v}    /    {:.1} MiB", u.size as f64 / 1048576.),
                                    13.,
                                    TEXT,
                                ))
                            }),
                    )
                    .child(
                        row()
                            .size(px(178.))
                            .relative()
                            .justify_center()
                            .child(ring)
                            .child(
                                glyph(if pending { "\u{e73e}" } else { "\u{e895}" })
                                    .text_size(px(33.))
                                    .text_color(rgb(BG)),
                            ),
                    ),
            );
        let mut panel=card().relative().overflow_hidden().flex_1().gap(px(12.)).bg(gradient(tint,0x111627))
            .child(crate::art::contours(a,0))
            .child(row().gap(px(10.)).child(glyph("\u{e777}").text_color(rgb(a))).child(bold(self.tr("Automatic updates"),18.,TEXT)))
            .child(div().text_size(px(14.)).text_color(rgb(TEXT)).child(self.tr("Download verified releases in the background. Install on the next normal launch.")))
            .child(button("auto-release").justify_between().px(px(13.)).h(px(44.)).rounded(px(12.)).bg(rgba(0x080c1988))
                .child(bold(self.tr(if auto{"On"}else{"Off"}),14.,TEXT))
                .child(row().w(px(42.)).h(px(24.)).rounded_full().px(px(3.)).bg(rgb(if auto{a}else{LINE})).when(auto,|r|r.justify_end()).child(div().size(px(18.)).rounded_full().bg(rgb(TEXT))))
                .on_click(cx.listener(|s,_,_,cx|{
                    s.prefs.app_updates = !s.prefs.app_updates;
                    s.save();
                    if s.prefs.app_updates{s.check_update(cx)}
                    cx.notify()
                })))
            .child(div().flex_1());
        panel = panel.child(
            button("check-release")
                .rounded_full()
                .gap(px(9.))
                .h(px(43.))
                .bg(rgb(a))
                .opacity(if u.busy { 0.6 } else { 1. })
                .child(glyph(if pending { "\u{e777}" } else { "\u{e72c}" }).text_color(rgb(BG)))
                .child(bold(
                    self.tr(if pending {
                        "Restart and install"
                    } else if u.busy {
                        "Checking for updates"
                    } else {
                        "Check for updates"
                    }),
                    14.,
                    BG,
                ))
                .on_click(cx.listener(move |s, _, _, cx| {
                    if pending {
                        s.restart_update(false, cx)
                    } else {
                        s.check_update(cx)
                    }
                })),
        );
        let security=card().flex_1().gap(px(12.)).child(row().gap(px(10.)).child(glyph("\u{e72e}").text_color(rgb(b))).child(bold(self.tr("Release protection"),18.,TEXT)))
            .child(row().gap(px(8.)).child(bold("ECDSA P-256",13.,b)).child(label(" /  SHA-256",13.,DIM)))
            .child(div().text_size(px(14.)).text_color(rgb(TEXT)).child(self.tr("RustBar verifies the signed release and checks the downloaded file before replacing the app.")))
            .child(div().flex_1())
            .when_some(u.back.as_ref(),|d,v|d.child(button("rollback-release").h(px(42.)).rounded_full().bg(rgb(if u.confirmation{0xffbe88}else{LINE}))
               .child(bold(format!("{}  v{v}", self.tr(if u.confirmation{"Confirm rollback"}else{"Roll back"})),13.,if u.confirmation{BG}else{TEXT}))
               .on_click(cx.listener(|s,_,_,cx|s.restart_update(true,cx)))))
            .child(button("release-notes").h(px(40.)).gap(px(8.)).rounded_full().bg(rgb(LINE))
                .child(label(self.tr("Release notes"),14.,TEXT)).child(glyph("\u{e8a7}"))
                .on_click(|_,_,_|{crate::integrations::open(std::path::Path::new("https://github.com/ersinkoc/RustBar/releases/latest"));}));
        col().size_full().gap(px(14.)).child(hero).child(
            row()
                .items_stretch()
                .gap(px(14.))
                .flex_1()
                .child(panel)
                .child(security),
        )
    }
}
