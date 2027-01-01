use super::*;
use crate::feed::Summary;

impl Bar {
    fn open_unread(&mut self, source: Option<String>, cx: &mut Context<Self>) {
        self.tools.feed.silence();
        self.open_tab(1);
        self.tools.center.unread_only = true;
        self.tools.center.source = source;
        self.read_center(None, false, cx);
    }
    pub(super) fn dock_feed(&self, data: Summary, width: f32, cx: &mut Context<Self>) -> Div {
        let mut rail = row()
            .w(px(width))
            .h(px(38.))
            .flex_shrink_0()
            .gap(px(4.))
            .justify_center();
        let colors = [0x86efd2, 0xccafff, 0xffbb95, 0x9ec9ff];
        if let Some(left) = data.remaining {
            let first = &data.counts[0];
            let source = first.source.clone();
            let name = if first.label.is_empty() {
                self.tr("Notifications").to_string()
            } else {
                first.label.clone()
            };
            let mint = colors[0];
            let reveal = if self.motion_allowed() {
                1. - (1. - ((1. - left) * 16.).clamp(0., 1.)).powi(3)
            } else {
                1.
            };
            return rail.child(
                button("feed-latest")
                    .relative()
                    .size_full()
                    .overflow_hidden()
                    .rounded(px(15.))
                    .gap(px(8.))
                    .px(px(7.))
                    .bg(gradient(0x1e4949, 0x272745))
                    .border_1()
                    .border_color(rgba(0x8fffd557))
                    .child(
                        row()
                            .relative()
                            .left(px(-12. * (1. - reveal)))
                            .rounded_full()
                            .justify_center()
                            .size(px(25.))
                            .bg(rgb(mint))
                            .child(glyph("\u{e715}").text_size(px(14.)).text_color(rgb(BG))),
                    )
                    .child(
                        bold(name, 13., TEXT)
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .opacity(reveal),
                    )
                    .child(
                        row()
                            .rounded_full()
                            .bg(rgba(0x080f21bb))
                            .px(px(7.))
                            .h(px(22.))
                            .child(bold(first.total.to_string(), 12., mint)),
                    )
                    .child(
                        div()
                            .absolute()
                            .bottom(px(1.))
                            .left(px(14.))
                            .h(px(2.))
                            .rounded_full()
                            .w(px((width - 28.) * left))
                            .bg(gradient(mint, colors[1])),
                    )
                    .on_click(
                        cx.listener(move |s, _, _, cx| s.open_unread(Some(source.clone()), cx)),
                    ),
            );
        }
        let slots = (width / 49.).floor() as usize;
        let visible = if data.counts.len() > slots {
            slots.saturating_sub(1)
        } else {
            data.counts.len()
        };
        for (i, c) in data.counts.iter().take(visible).enumerate() {
            let color = colors[i % 4];
            let source = c.source.clone();
            let letter = c.label.trim().chars().next().unwrap_or('•').to_string();
            let name = if visible == 1 && data.counts.len() == 1 && !c.label.is_empty() {
                c.label.clone()
            } else {
                letter
            };
            rail = rail.child(
                button(("feed-count", i))
                    .h(px(34.))
                    .flex_1()
                    .min_w_0()
                    .gap(px(5.))
                    .rounded(px(13.))
                    .px(px(4.))
                    .bg(gradient(motion::blend(BG, color, 0.19), 0x151b29))
                    .border_1()
                    .border_color(rgba((color << 8) | 66))
                    .child(bold(name, 13., color).min_w_0().truncate())
                    .child(
                        row()
                            .rounded_full()
                            .justify_center()
                            .bg(rgb(color))
                            .h(px(20.))
                            .min_w(px(20.))
                            .px(px(4.))
                            .child(bold(c.total.to_string(), 12., BG)),
                    )
                    .on_click(
                        cx.listener(move |s, _, _, cx| s.open_unread(Some(source.clone()), cx)),
                    ),
            );
        }
        if visible < data.counts.len() {
            let other: usize = data.counts[visible..].iter().map(|c| c.total).sum();
            rail = rail.child(
                button("feed-overflow")
                    .rounded_full()
                    .h(px(32.))
                    .w(px(43.))
                    .bg(rgb(LINE))
                    .child(bold(format!("+{other}"), 12., TEXT))
                    .on_click(cx.listener(|s, _, _, cx| s.open_unread(None, cx))),
            );
        }
        rail
    }
}
