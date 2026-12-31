use super::*;

// Sixteen spokes by sixteen rings. The digest is read most significant bit first.
// This is an illustration, never a substitute for checking the complete hex value.
fn constellation(hex: &str, ink: u32) -> impl IntoElement {
    let digits: Vec<_> = hex.chars().filter_map(|c| c.to_digit(16)).collect();
    canvas(
        |_, _, _| (),
        move |bounds, _, w, _| {
            let c = bounds.center();
            let radius = f32::from(bounds.size.width.min(bounds.size.height)) * 0.48;
            let pos = |turn: f32, r: f32| {
                let (s, k) = (turn * std::f32::consts::TAU).sin_cos();
                c + point(px(s * r * radius), px(-k * r * radius))
            };
            for i in [0.26, 0.51, 0.76, 1.] {
                let mut arc = PathBuilder::stroke(px(0.8));
                arc.move_to(pos(0., i));
                for j in 1..=128 {
                    arc.line_to(pos(j as f32 / 128., i));
                }
                if let Ok(path) = arc.build() {
                    w.paint_path(path, rgba((ink << 8) | 42))
                }
            }
            for (i, d) in digits.iter().enumerate() {
                for j in 0..4 {
                    let n = i * 4 + j;
                    let ring = (n / 16) as f32;
                    let angle = (n % 16) as f32 / 16. + ring * 0.012;
                    let at = pos(angle, 0.3 + ring * 0.044);
                    let on = d & (8 >> j) != 0;
                    let tone = super::motion::blend(ink, 0x939dff, ring / 16.);
                    let mut dot = |r: f32, alpha: u32| {
                        let size_px = px(r * 2.);
                        w.paint_quad(
                            fill(
                                Bounds::new(at - point(px(r), px(r)), size(size_px, size_px)),
                                rgba((tone << 8) | alpha),
                            )
                            .corner_radii(px(r)),
                        );
                    };
                    if on {
                        dot(4.5, 26);
                        dot(2.1, 252)
                    } else {
                        dot(1.15, 66)
                    }
                }
            }
        },
    )
    .size(px(204.))
}

fn digest_block(title: &'static str, hash: &str, ink: u32) -> Div {
    let mut block = col()
        .min_w_0()
        .flex_1()
        .gap(px(6.))
        .justify_center()
        .rounded(px(18.))
        .px(px(20.))
        .bg(gradient(super::motion::blend(CARD, ink, 0.11), CARD))
        .border_1()
        .border_color(rgba((ink << 8) | 45))
        .child(
            row()
                .gap(px(8.))
                .child(div().rounded_full().size(px(7.)).bg(rgb(ink)))
                .child(bold(title, 13., ink)),
        );
    for part in hash.as_bytes().chunks(32) {
        let text = part
            .chunks(8)
            .map(|p| String::from_utf8_lossy(p))
            .collect::<Vec<_>>()
            .join(" ");
        block = block.child(label(text, 14., TEXT).font_family("Cascadia Mono"));
    }
    block
}
impl Bar {
    pub(super) fn publisher_proof(
        &self,
        review: &crate::store::Review,
        signer: &str,
        revision: u64,
        cx: &mut Context<Self>,
    ) -> Div {
        let ink = 0x70efd1;
        let file = crate::extensions::digest(&review.data);
        col().size_full().gap(px(14.))
 .child(self.landscape().h(px(134.)).flex_shrink_0()
 .child(crate::art::filaments(ink,0x98a2ff))
 .child(div().absolute().inset_0().rounded(px(20.)).bg(linear_gradient(90.,linear_color_stop(rgba(0x040a1de9),0.),linear_color_stop(rgba(0x09132633),1.))))
 .child(row().relative().size_full().px(px(26.)).gap(px(16.))
 .child(col().flex_1().min_w_0().gap(px(6.))
 .child(bold(self.tr("Publisher verification"),13.,ink))
 .child(bold(review.source.clone(),27.,TEXT).truncate())
 .child(label(format!("{}    /    {} {}",review.id,self.tr("Catalog revision"),revision),13.,TEXT).truncate()))
 .child(row().gap(px(7.)).rounded_full().px(px(18.)).h(px(37.)).bg(rgb(ink)).child(glyph("\u{e73e}").text_color(rgb(BG))).child(bold(self.tr("Signature verified"),13.,BG)))))
 .child(row().items_stretch().gap(px(14.)).flex_1().min_h_0()
 .child(col().relative().overflow_hidden().w(px(294.)).rounded(px(20.)).items_center().justify_center().gap(px(10.)).bg(gradient(0x132942,0x0d1022))
 .child(row().relative().justify_center().child(constellation(signer,ink))
 .child(row().absolute().inset_0().justify_center().child(glyph("\u{e72e}").text_size(px(23.)).text_color(rgb(ink)))))
 .child(bold("P-256   /   SHA-256",13.,ink).font_family("Cascadia Mono"))
 .child(label(self.tr("Public key fingerprint"),12.,DIM)))
 .child(col().flex_1().min_w_0().gap(px(10.))
 .child(digest_block(self.tr("Publisher key · SHA-256"),signer,ink))
 .child(digest_block(self.tr("Downloaded file · SHA-256"),&file,0xc0adff))
 .child(div().text_size(px(12.)).text_color(rgb(DIM)).child(self.tr("The catalog signature and file hash match. Review permissions before installing.")))))
 .child(row().h(px(41.)).flex_shrink_0().justify_between()
 .child(button("proof-back").px(px(18.)).h_full().gap(px(9.)).rounded_full().bg(rgb(CARD)).child(glyph("\u{e76b}")).child(bold(self.tr("Details"),13.,TEXT))
 .on_click(cx.listener(|s,_,_,cx|{if let Some(d)=s.workspace.store.review.as_mut().and_then(|r|r.details.as_mut()){d.proof=false;cx.notify()}})))
 .child(label(format!("{}  ·  {} B",if review.wasm{"WebAssembly"}else{"JSON"},review.data.len()),13.,DIM)))
    }
}
