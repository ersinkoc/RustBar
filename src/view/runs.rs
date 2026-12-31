use super::*;
impl Bar {
    pub(super) fn actions_panel(&self, _cx: &mut Context<Self>) -> Div {
        let d = &self.tools.actions;
        let (a, b, _) = self.colors();
        let mut panel = col().flex_1().min_h_0().gap(px(10.));
        let runs = match &d.result {
            Some(Ok(runs)) if !runs.is_empty() => runs,
            other => {
                let message = match other {
                    Some(Err(e)) => *e,
                    Some(Ok(_)) => "No workflow runs",
                    _ if d.loading => "Reading workflow runs",
                    _ if d.repo.is_none() => "Select a project with a GitHub origin",
                    _ => "Use your signed-in GitHub CLI to read the latest 12 runs.",
                };
                return panel.child(
                    card()
                        .flex_1()
                        .justify_center()
                        .items_center()
                        .gap(px(12.))
                        .child(glyph("\u{e9d9}").text_color(rgb(b)))
                        .child(bold("GitHub Actions", 22., TEXT))
                        .child(label(self.tr(message), 14., DIM)),
                );
            }
        };
        let passed = runs.iter().filter(|r| r.state().0 == "Passed").count();
        let mut bars = row().gap(px(5.)).items_end().h(px(38.));
        for r in runs.iter().rev() {
            let (state, ink) = r.state();
            bars = bars.child(
                col()
                    .w(px(18.))
                    .h(px(38.))
                    .justify_end()
                    .rounded(px(5.))
                    .bg(rgba((ink << 8) | 22))
                    .child(
                        div()
                            .w_full()
                            .h(px(match state {
                                "Passed" => 38.,
                                "Running" => 26.,
                                "Failed" => 13.,
                                _ => 7.,
                            }))
                            .rounded(px(5.))
                            .bg(gradient(ink, super::motion::blend(CARD, ink, 0.52))),
                    ),
            );
        }
        panel = panel.child(
            row()
                .h(px(68.))
                .px(px(18.))
                .gap(px(12.))
                .rounded(px(17.))
                .flex_shrink_0()
                .bg(gradient(
                    super::motion::blend(CARD, a, 0.16),
                    super::motion::blend(CARD, b, 0.09),
                ))
                .child(bold(format!("{passed}/{}", runs.len()), 27., b))
                .child(
                    col()
                        .flex_1()
                        .gap(px(3.))
                        .child(bold(self.tr("Passed"), 14., TEXT))
                        .child(label(self.tr("Recent workflow runs"), 12., DIM)),
                )
                .child(bars),
        );
        let mut list = col()
            .id("actions-list")
            .min_h_0()
            .flex_1()
            .overflow_y_scroll()
            .gap(px(6.));
        for (i, r) in runs.iter().enumerate() {
            let (state, ink) = r.state();
            let url = format!(
                "https://github.com/{}/actions/runs/{}",
                d.repo.as_deref().unwrap_or_default(),
                r.database_id
            );
            list = list.child(
                button(("workflow", i))
                    .w_full()
                    .h(px(51.))
                    .gap(px(13.))
                    .px(px(15.))
                    .rounded(px(14.))
                    .flex_shrink_0()
                    .bg(gradient(super::motion::blend(CARD, ink, 0.07), CARD))
                    .child(div().h(px(23.)).w(px(4.)).rounded_full().bg(rgb(ink)))
                    .child(
                        bold(r.workflow_name.clone().unwrap_or_default(), 14., TEXT)
                            .flex_1()
                            .truncate(),
                    )
                    .child(label(format!("#{}", r.number), 13., DIM).font_family("Cascadia Mono"))
                    .child(glyph("\u{e8ab}").text_color(rgb(DIM)))
                    .child(
                        label(r.head_branch.clone().unwrap_or_default(), 13., TEXT)
                            .w(px(170.))
                            .truncate(),
                    )
                    .child(
                        row()
                            .w(px(99.))
                            .justify_center()
                            .h(px(26.))
                            .rounded_full()
                            .bg(rgba((ink << 8) | 27))
                            .child(bold(self.tr(state), 12., ink)),
                    )
                    .child(glyph("\u{e8a7}").text_color(rgb(DIM)))
                    .when(r.database_id > 0, |el| {
                        el.on_click(move |_, _, _| {
                            crate::integrations::open(std::path::Path::new(&url));
                        })
                    }),
            );
        }
        panel.child(list)
    }
}
