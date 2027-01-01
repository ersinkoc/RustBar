use super::*;
use crate::markets::{self, COINS, FX};
use jiff::Timestamp;
const TEAL: u32 = 0x75edce;
const GOLD: u32 = 0xffbf79;
const SKY: u32 = 0x86c8ff;
const PURPLE: u32 = 0xc6aaff;
fn hm(m: u16) -> String {
    format!("{:02}:{:02}", m / 60, m % 60)
}
impl Bar {
    pub(super) fn market_card(&self, id: usize, crypto: bool, cx: &mut Context<Self>) -> Div {
        let watch = self.prefs.watch;
        let session = &self.tools.markets;
        let panel = &session.panels[crypto as usize];
        let ink = if crypto { GOLD } else { TEAL };
        let now = Timestamp::now().as_second();
        let base = if crypto { "USD" } else { FX[watch.fx[0]] };
        let mut title = row().gap(px(6.)).child(
            label(
                if crypto {
                    "Coinbase · UTC"
                } else {
                    "Frankfurter"
                },
                12.,
                DIM,
            )
            .flex_1()
            .truncate(),
        );
        if crypto {
            title = title.child(bold(base, 12., ink))
        } else {
            title = title.child(
                button(("fx-base", id))
                    .h(px(26.))
                    .rounded_full()
                    .px(px(8.))
                    .bg(rgba(0xffffff12))
                    .child(bold(format!("1 {base} ↻"), 12., ink))
                    .on_click(cx.listener(|bar, _, _, cx| bar.market_cycle(false, 0, cx))),
            )
        }
        title = title.child(
            button(("market-refresh", id))
                .h(px(27.))
                .rounded_full()
                .px(px(10.))
                .bg(rgb(ink))
                .child(bold(
                    if session.demo {
                        self.tr("Sample")
                    } else if panel.busy {
                        "…"
                    } else {
                        self.tr("Refresh")
                    },
                    12.,
                    BG,
                ))
                .on_click(cx.listener(move |bar, _, _, cx| bar.market_refresh(crypto, cx))),
        );
        let mut body = col()
            .flex_1()
            .rounded(px(14.))
            .p(px(9.))
            .justify_between()
            .bg(if crypto {
                gradient(0x39263e, 0x15182c)
            } else {
                gradient(0x103843, 0x101c32)
            })
            .child(title);
        for (j, q) in panel.rows.iter().enumerate() {
            let i = if crypto { j } else { j + 1 };
            let symbol = if crypto {
                COINS[watch.coins[i]]
            } else {
                FX[watch.fx[i]]
            };
            let color = if crypto {
                [GOLD, PURPLE, TEAL][j]
            } else {
                [TEAL, SKY, PURPLE][j]
            };
            let mut line = row()
                .gap(px(7.))
                .h(px(39.))
                .rounded(px(10.))
                .bg(rgba(0x060b1e77))
                .px(px(7.))
                .child(
                    button(("market-symbol", id * 4 + j))
                        .h(px(29.))
                        .w(px(76.))
                        .rounded(px(8.))
                        .bg(rgba((color << 8) | 26))
                        .gap(px(5.))
                        .child(div().size(px(6.)).rounded_full().bg(rgb(color)))
                        .child(bold(symbol, 13., color))
                        .child(glyph("\u{e895}").text_size(px(10.)).text_color(rgb(color)))
                        .on_click(
                            cx.listener(move |bar, _, _, cx| bar.market_cycle(crypto, i, cx)),
                        ),
                );
            if let Some(q) = q {
                let n = q.value;
                let price = if crypto && n >= 1. {
                    format!("{}{n:.2}", '$')
                } else if crypto {
                    format!("{}{n:.6}", '$')
                } else if n < 0.01 {
                    format!("{n:.7}")
                } else {
                    format!("{n:.4}")
                };
                let age = now.saturating_sub(q.epoch);
                let stale = !session.demo
                    && (age > if crypto { 900 } else { 4 * 86400 }
                        || age < if crypto { -300 } else { -86400 });
                line = line
                    .child(bold(price, 16., TEXT).flex_1().truncate())
                    .child(
                        col()
                            .items_end()
                            .when(stale, |r| r.child(label(self.tr("Stale"), 10., GOLD)))
                            .child(label(q.stamp.clone(), 11., if stale { GOLD } else { DIM })),
                    )
            } else {
                line = line.child(
                    label(
                        if panel.busy {
                            "…"
                        } else if panel.queried {
                            self.tr("Unavailable")
                        } else {
                            self.tr("Refresh to load")
                        },
                        12.,
                        DIM,
                    )
                    .truncate(),
                )
            }
            body = body.child(line)
        }
        body
    }
    pub(super) fn sessions(&self) -> Div {
        let t = if self.tools.markets.demo {
            "2027-03-16T14:25:00Z".parse().unwrap()
        } else {
            Timestamp::now()
        };
        let mut body = col()
            .flex_1()
            .rounded(px(14.))
            .bg(gradient(0x152642, 0x17142e))
            .p(px(12.))
            .justify_between()
            .child(
                row()
                    .gap(px(7.))
                    .child(glyph("\u{e774}").text_color(rgb(SKY)))
                    .child(
                        bold(self.tr("Exchange local time"), 13., SKY)
                            .flex_1()
                            .truncate(),
                    )
                    .child(label(t.strftime("%H:%M UTC").to_string(), 12., DIM)),
            );
        for ny in [true, false] {
            let Some(h) = markets::hours(t, ny) else {
                continue;
            };
            let ink = if ny { TEAL } else { PURPLE };
            let mut track = row().gap(px(2.)).flex_1().h(px(23.));
            for j in 0..48 {
                let on = h.windows.iter().any(|&(a, b)| (a..b).contains(&(j * 30)));
                let cursor = h.minute / 30 == j;
                track = track.child(
                    div()
                        .flex_1()
                        .h(px(if cursor {
                            23.
                        } else if on {
                            16.
                        } else if j % 6 == 0 {
                            10.
                        } else {
                            6.
                        }))
                        .rounded_full()
                        .bg(rgb(if cursor {
                            TEXT
                        } else if on {
                            ink
                        } else {
                            0x3e4766
                        })),
                )
            }
            let spans = h
                .windows
                .iter()
                .map(|&(a, b)| format!("{}–{}", hm(a), hm(b)))
                .collect::<Vec<_>>()
                .join("  /  ");
            body = body.child(
                col()
                    .gap(px(4.))
                    .child(
                        row()
                            .gap(px(8.))
                            .child(bold(if ny { "NYSE" } else { "Tokyo" }, 15., ink))
                            .child(label(format!("{}  {}", h.day, hm(h.minute)), 12., TEXT))
                            .child(label(spans, 12., DIM).flex_1().truncate())
                            .child(bold(
                                self.tr(h.status),
                                12.,
                                if h.status == "In session" { TEAL } else { GOLD },
                            )),
                    )
                    .child(
                        row()
                            .gap(px(7.))
                            .child(label("00", 10., DIM))
                            .child(track)
                            .child(label("24", 10., DIM)),
                    ),
            )
        }
        body
    }
}
