use super::studio::action;
use super::*;
use std::sync::Arc;
const SEA: u32 = 0x75edcf;
const SKY: u32 = 0x8bc4ff;
const GOLD: u32 = 0xffce8a;
const ROSE: u32 = 0xffa5aa;
fn amount(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1048576 {
        format!("{:.1} KiB", bytes as f64 / 1024.)
    } else {
        format!("{:.1} MiB", bytes as f64 / 1048576.)
    }
}
fn qr(code: Arc<qrcode::QrCode>) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, w, _| {
            let width = code.width();
            let step = (f32::from(bounds.size.width) / (width + 8) as f32).floor();
            let margin = (f32::from(bounds.size.width) - step * width as f32) * 0.5;
            w.paint_quad(fill(bounds, rgb(0xffffff)).corner_radii(px(14.)));
            for y in 0..width {
                let mut x = 0;
                while x < width {
                    if code[(x, y)] != qrcode::Color::Dark {
                        x += 1;
                        continue;
                    }
                    let first = x;
                    while x < width && code[(x, y)] == qrcode::Color::Dark {
                        x += 1
                    }
                    w.paint_quad(fill(
                        Bounds::new(
                            bounds.origin
                                + point(
                                    px(margin + first as f32 * step),
                                    px(margin + y as f32 * step),
                                ),
                            size(px((x - first) as f32 * step), px(step)),
                        ),
                        rgb(0x071429),
                    ))
                }
            }
        },
    )
    .size(px(224.))
    .flex_shrink_0()
}
#[derive(Clone)]
pub(super) struct ShelfFile(pub std::path::PathBuf);
impl Render for ShelfFile {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        row()
            .p(px(12.))
            .rounded(px(10.))
            .bg(rgb(ACTIVE))
            .child(bold(
                self.0
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string(),
                13.,
                TEXT,
            ))
    }
}
impl Bar {
    pub(super) fn drop_chip(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let h = &self.tools.drop_link;
        let (done, total) = h.view.progress();
        let text = if let Some(percent) = (done * 100).checked_div(total) {
            format!("{percent}%")
        } else {
            "Drop".to_owned()
        };
        button("drop-chip")
            .w(px(69.))
            .h(px(32.))
            .gap(px(5.))
            .rounded_full()
            .bg(gradient(0x164449, 0x1d2541))
            .child(glyph("\u{e898}").text_color(rgb(SEA)))
            .child(bold(text, 12., TEXT))
            .on_click(cx.listener(|bar, _, _, cx| bar.navigate(19, cx)))
    }
    pub(super) fn drop_summary(&self, cx: &mut Context<Self>) -> Div {
        let view = &self.tools.drop_link.view;
        let (done, total) = view.progress();
        let item = view
            .items
            .iter()
            .find(|i| i.state == "Transferring")
            .or_else(|| view.items.last());
        let mut panel = col().justify_center().gap(px(9.)).flex_1().min_w_0().child(
            row()
                .justify_between()
                .child(bold("RustBar Drop", 16., SEA))
                .child(
                    action("return-drop", self.tr("Open"), SEA)
                        .on_click(cx.listener(|s, _, _, cx| s.navigate(19, cx))),
                ),
        );
        if let Some(item) = item {
            panel = panel
                .child(
                    bold(
                        format!("{}  ·  {}", self.tr(item.state), item.name),
                        14.,
                        TEXT,
                    )
                    .truncate(),
                )
                .child(meter((item.done * 100 / item.size.max(1)) as u32, SEA))
                .child(label(
                    format!("{} / {}", amount(done), amount(total)),
                    12.,
                    DIM,
                ))
                .child(meter((done * 100 / total.max(1)) as u32, SKY))
        }
        panel
    }
    pub(super) fn drop_panel(&self, cx: &mut Context<Self>) -> Div {
        let h = &self.tools.drop_link;
        let v = &h.view;
        let active = h.running();
        let left = h
            .session
            .as_ref()
            .map_or(if v.approved { 792 } else { 105 }, |s| s.remaining());
        let status = if !active {
            "Offline"
        } else if v.approved {
            "Connected"
        } else if !v.peer.is_empty() {
            "Confirm device"
        } else {
            "Ready to pair"
        };
        let ink = if !active {
            SKY
        } else if v.approved {
            SEA
        } else {
            GOLD
        };
        let mut top = self
            .landscape()
            .h(px(93.))
            .flex_shrink_0()
            .child(crate::art::filaments(SEA, SKY))
            .child(
                row()
                    .relative()
                    .size_full()
                    .px(px(20.))
                    .gap(px(13.))
                    .child(
                        row()
                            .size(px(50.))
                            .justify_center()
                            .rounded(px(18.))
                            .bg(rgb(0x142440))
                            .child(glyph("\u{e898}").text_size(px(27.)).text_color(rgb(SEA))),
                    )
                    .child(
                        col()
                            .flex_1()
                            .gap(px(5.))
                            .child(bold("RustBar Drop", 25., TEXT))
                            .child(label(
                                self.tr("Local network · One device · TLS 1.3"),
                                13.,
                                TEXT,
                            )),
                    )
                    .child(
                        row()
                            .rounded_full()
                            .px(px(12.))
                            .h(px(32.))
                            .gap(px(7.))
                            .bg(rgb(BG))
                            .child(div().size(px(7.)).rounded_full().bg(rgb(ink)))
                            .child(bold(self.tr(status), 13., ink))
                            .when(active, |r| {
                                r.child(label(
                                    format!("{:02}:{:02}", left / 60, left % 60),
                                    12.,
                                    TEXT,
                                ))
                            }),
                    )
                    .when(active, |r| {
                        r.child(action("stop-drop", self.tr("Disconnect"), ROSE).on_click(
                            cx.listener(|s, _, _, cx| {
                                s.drop_tick(cx);
                                s.tools.drop_link.stop();
                                cx.notify()
                            }),
                        ))
                    }),
            );
        if h.demo {
            top = top.child(
                label(self.tr("Sample"), 11., GOLD)
                    .absolute()
                    .right(px(24.))
                    .bottom(px(3.)),
            )
        }
        let mut body = row().flex_1().min_h_0().gap(px(12.)).items_stretch();
        if !active {
            let mut setup = card()
                .flex_1()
                .min_w_0()
                .justify_between()
                .bg(gradient(0x142e37, 0x13182d))
                .child(bold(self.tr("Start a local session"), 20., SEA))
                .child(label(self.tr("Private network address"), 13., DIM))
                .child(
                    row().gap(px(8.)).child(
                        button("drop-address")
                            .h(px(38.))
                            .flex_1()
                            .bg(rgb(BG))
                            .child(bold(
                                h.ips.get(h.selected).map_or_else(
                                    || self.tr("Unavailable").to_owned(),
                                    ToString::to_string,
                                ),
                                15.,
                                TEXT,
                            ))
                            .child(glyph("\u{e895}"))
                            .on_click(cx.listener(|s, _, _, cx| {
                                let h = &mut s.tools.drop_link;
                                h.ips = crate::drop_link::addresses();
                                h.selected = (h.selected + 1) % h.ips.len().max(1);
                                cx.notify()
                            })),
                    ),
                )
                .child(label(self.tr("Receive folder"), 13., DIM))
                .child(
                    button("receive-directory")
                        .gap(px(8.))
                        .h(px(39.))
                        .px(px(10.))
                        .bg(rgb(BG))
                        .child(glyph("\u{e8b7}").text_color(rgb(SKY)))
                        .child(
                            label(
                                h.folder.as_ref().map_or_else(
                                    || self.tr("Send only · Choose folder to receive").to_owned(),
                                    |p| p.display().to_string(),
                                ),
                                13.,
                                TEXT,
                            )
                            .flex_1()
                            .truncate(),
                        )
                        .on_click(cx.listener(|s, _, _, cx| s.drop_picker(true, cx))),
                )
                .when(h.folder.is_some(), |d| {
                    d.child(action("forget-folder", self.tr("Send only"), SKY).on_click(
                        cx.listener(|s, _, _, cx| {
                            s.tools.drop_link.folder = None;
                            cx.notify()
                        }),
                    ))
                });
            setup = setup.child(
                button("start-drop")
                    .rounded_full()
                    .h(px(44.))
                    .bg(gradient(SEA, SKY))
                    .child(bold(self.tr("Start session"), 15., BG))
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.tools.drop_link.start();
                        cx.notify()
                    })),
            );
            body = body.child(setup).child(self.drop_guide())
        } else if !v.approved {
            let mut pair = card()
                .w(relative(0.42))
                .justify_center()
                .items_center()
                .gap(px(10.))
                .bg(gradient(0x163746, 0x161b30));
            if v.peer.is_empty() {
                let code = h.session.as_ref().map(|s| s.qr.clone()).unwrap_or_else(|| {
                    Arc::new(
                        qrcode::QrCode::new("https://drop.invalid/#sample-preview-only").unwrap(),
                    )
                });
                pair = pair
                    .child(qr(code))
                    .child(bold(self.tr("Scan with your phone"), 16., TEXT))
                    .child(label(
                        h.session.as_ref().map_or_else(
                            || "192.0.2.8:49442".to_string(),
                            |s| s.address.to_string(),
                        ),
                        12.,
                        SKY,
                    ));
            } else {
                pair =
                    pair.child(glyph("\u{e8ea}").text_size(px(38.)).text_color(rgb(SEA)))
                        .child(bold(v.peer.clone(), 17., TEXT))
                        .child(bold(v.code.clone(), 40., SEA))
                        .child(label(self.tr("Match both codes before approval"), 13., DIM))
                        .child(
                            action("approve-drop", self.tr("Approve device"), SEA).on_click(
                                cx.listener(|s, _, _, cx| {
                                    if let Some(link) = &s.tools.drop_link.session {
                                        link.approve()
                                    }
                                    s.drop_tick(cx);
                                    cx.notify()
                                }),
                            ),
                        )
                        .child(action("decline-drop", self.tr("Decline"), ROSE).on_click(
                            cx.listener(|s, _, _, cx| {
                                s.tools.drop_link.stop();
                                cx.notify()
                            }),
                        ))
            }
            body = body.child(pair).child(self.drop_guide())
        } else {
            body = body.child(self.drop_queue(cx)).child(self.drop_text(cx))
        }
        col().size_full().gap(px(11.)).child(top).child(body).child(
            label(
                self.tr(h.error.unwrap_or(
                    "256 MiB per file · 32 items · Session ends after 15 minutes or on lock",
                )),
                12.,
                if h.error.is_some() { ROSE } else { DIM },
            )
            .truncate(),
        )
    }

    fn drop_guide(&self) -> Div {
        let h = &self.tools.drop_link;
        let mut guide = card()
            .flex_1()
            .min_w_0()
            .justify_between()
            .bg(gradient(0x23233e, 0x101728))
            .child(bold(self.tr("Pair privately"), 19., TEXT));
        for (n, title, desc) in [
            (
                "01",
                "Same network",
                "Use a trusted private network. The QR expires after two minutes.",
            ),
            (
                "02",
                "Verify the certificate",
                "Compare the full SHA-256 fingerprint on your phone. Stop if your browser cannot verify it.",
            ),
            (
                "03",
                "Approve on this PC",
                "Check the six digits. Only selected files and explicitly shared text are available.",
            ),
        ] {
            guide = guide.child(
                row().gap(px(12.)).child(bold(n, 17., SEA)).child(
                    col()
                        .flex_1()
                        .gap(px(3.))
                        .child(bold(self.tr(title), 14., TEXT))
                        .child(
                            div()
                                .text_size(px(13.))
                                .text_color(rgb(DIM))
                                .child(self.tr(desc)),
                        ),
                ),
            )
        }
        if h.running() {
            let fingerprint = h.session.as_ref().map_or_else(
                || crate::extensions::digest(b"RustBar sample certificate"),
                |s| s.fingerprint.clone(),
            );
            guide = guide.child(
                col()
                    .bg(rgb(BG))
                    .rounded(px(9.))
                    .p(px(8.))
                    .child(bold("SHA-256", 11., SEA))
                    .children(fingerprint.as_bytes().chunks(32).map(|part| {
                        label(String::from_utf8_lossy(part).to_uppercase(), 12., SKY)
                            .font_family("Cascadia Mono")
                    })),
            )
        }
        guide
    }
    fn drop_queue(&self, cx: &mut Context<Self>) -> Div {
        let v = &self.tools.drop_link.view;
        let (done, total) = v.progress();
        let mut list = col()
            .id("drop-files")
            .overflow_y_scroll()
            .min_h_0()
            .flex_1()
            .gap(px(7.));
        for (i, item) in v.items.iter().enumerate() {
            let ink = if item.state == "Failed" {
                ROSE
            } else if item.receive {
                SEA
            } else {
                SKY
            };
            let percent = if item.state == "Complete" {
                100
            } else {
                (item.done * 100 / item.size.max(1)) as u32
            };
            list = list.child(
                col()
                    .rounded(px(12.))
                    .bg(rgb(BG))
                    .p(px(11.))
                    .gap(px(7.))
                    .flex_shrink_0()
                    .child(
                        row()
                            .gap(px(7.))
                            .child(
                                glyph(if item.receive { "\u{e896}" } else { "\u{e898}" })
                                    .text_color(rgb(ink)),
                            )
                            .child(bold(item.name.clone(), 14., TEXT).flex_1().truncate())
                            .child(label(self.tr(item.state), 12., ink))
                            .child(label(amount(item.size), 12., DIM))
                            .when(
                                matches!(item.state, "Ready" | "Transferring")
                                    || (!item.receive && item.state != "Cancelled"),
                                |r| {
                                    r.child(
                                        button(("cancel-drop", i))
                                            .size(px(23.))
                                            .child(glyph("\u{e711}"))
                                            .on_click(cx.listener(move |bar, _, _, cx| {
                                                if let Some(link) = &bar.tools.drop_link.session {
                                                    link.cancel(i)
                                                }
                                                cx.notify()
                                            })),
                                    )
                                },
                            ),
                    )
                    .child(meter(percent, ink)),
            )
        }
        card()
            .w(relative(0.61))
            .gap(px(12.))
            .bg(gradient(0x152e39, 0x14192c))
            .child(
                row()
                    .gap(px(8.))
                    .child(bold(self.tr("Transfer queue"), 18., TEXT).flex_1())
                    .child(label(
                        format!("{} / {}", amount(done), amount(total)),
                        13.,
                        SEA,
                    )),
            )
            .child(meter((done * 100 / total.max(1)) as u32, SEA))
            .child(
                button("drop-choose")
                    .h(px(50.))
                    .rounded(px(11.))
                    .gap(px(8.))
                    .border_dashed()
                    .border_1()
                    .border_color(rgb(SEA))
                    .child(glyph("\u{e8b7}").text_color(rgb(SEA)))
                    .child(bold(self.tr("Choose files or drop them here"), 14., SEA))
                    .on_click(cx.listener(|bar, _, _, cx| bar.drop_picker(false, cx))),
            )
            .child(list)
    }
    fn drop_text(&self, cx: &mut Context<Self>) -> Div {
        let v = &self.tools.drop_link.view;
        let incoming = v.incoming.clone();
        card()
            .flex_1()
            .min_w_0()
            .gap(px(12.))
            .bg(gradient(0x282543, 0x15192c))
            .child(bold(v.peer.clone(), 15., SKY).truncate())
            .child(bold(self.tr("Text & links"), 19., TEXT))
            .child(
                col()
                    .id("drop-message")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .rounded(px(12.))
                    .p(px(10.))
                    .bg(rgb(BG))
                    .child(div().text_size(px(14.)).text_color(rgb(TEXT)).child(
                        if incoming.is_empty() {
                            self.tr("Waiting for text").to_owned()
                        } else {
                            incoming.clone()
                        },
                    )),
            )
            .child(
                action("copy-drop-text", self.tr("Copy from phone"), SKY).on_click(cx.listener(
                    move |_, _, _, cx| {
                        if !incoming.is_empty() {
                            cx.write_to_clipboard(ClipboardItem::new_string(incoming.clone()))
                        }
                    },
                )),
            )
            .child(
                action("send-drop-text", self.tr("Send clipboard text"), SEA).on_click(
                    cx.listener(|s, _, _, cx| {
                        let text = cx
                            .read_from_clipboard()
                            .and_then(|b| b.text())
                            .unwrap_or_default();
                        let h = &mut s.tools.drop_link;
                        if text.is_empty() || text.len() > 8192 {
                            h.error = Some("Choose up to 8 KiB of text")
                        } else if let Some(link) = &h.session {
                            link.send_text(text);
                            h.error = None
                        }
                        cx.notify()
                    }),
                ),
            )
            .when(!v.outgoing.is_empty(), |r| {
                r.child(
                    action("clear-drop-text", self.tr("Clear shared text"), GOLD).on_click(
                        cx.listener(|s, _, _, cx| {
                            if let Some(link) = &s.tools.drop_link.session {
                                link.send_text(String::new())
                            }
                            cx.notify()
                        }),
                    ),
                )
            })
            .child(
                action("open-drop-shelf", self.tr("Shelf"), TEXT)
                    .on_click(cx.listener(|bar, _, _, cx| bar.navigate(6, cx))),
            )
    }
}
