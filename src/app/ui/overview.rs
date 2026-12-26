use super::*;
impl Ui {
    pub(super) fn overview(self, width: f32) -> Scroll {
        let stats = if width > 1050. {
            6
        } else if width > 620. {
            3
        } else {
            2
        };
        let charts = if width > 1200. {
            3
        } else if width > 760. {
            2
        } else {
            1
        };
        let v = self.v;
        let c = self.c;
        let mut body = view().p(px(2.)).gap(px(16.));
        for start in (0..6).step_by(stats) {
            let mut r = row(12.);
            for i in start..start + stats {
                r = r.child(
                    self.card()
                        .flex_1()
                        .h(px(106.))
                        .p(px(15.))
                        .justify_center()
                        .gap(px(10.))
                        .child(dynamic(move || {
                            let s = v
                                .stats
                                .with(|items| items.get(i).cloned().unwrap_or_default());
                            row(6.)
                                .child(line(s.label, 12., c.muted).flex_1())
                                .child(icon(s.icon as usize, c.accent, 18.))
                        }))
                        .child(
                            text(move || {
                                v.stats.with(|items| {
                                    items.get(i).map(|s| s.value.clone()).unwrap_or_default()
                                })
                            })
                            .text_color(c.text)
                            .font_weight(FontWeight::SEMIBOLD)
                            .number_of_lines(1)
                            .text_size(px(if width < 480. { 20. } else { 24. })),
                        ),
                );
            }
            body = body.child(r);
        }
        body = body.child(
            self.card()
                .h(px(42.))
                .flex_row()
                .items_center()
                .px(px(14.))
                .gap(px(10.))
                .child(icon(7, c.muted, 16.))
                .child(line(v.endpoint_url.get(), 12., c.muted).flex_1())
                .child(
                    text(move || v.version.get())
                        .text_color(c.muted)
                        .text_size(px(11.)),
                ),
        );
        for start in (0..6).step_by(charts) {
            let mut r = row(16.);
            for i in start..start + charts {
                let chart = computed(move || {
                    v.charts
                        .with(|rows| rows.get(i).cloned().unwrap_or_default())
                });
                r = r.child(dynamic(move || self.chart(chart.get())));
            }
            body = body.child(r);
        }
        scroll().flex_1().child(body)
    }
    fn chart(self, chart: ChartRow) -> View {
        let c = self.c;
        let mut paths = String::new();
        let mut legend = view().gap(px(3.));
        let mut plot = view().flex_1().justify_between();
        if chart.kind == 0 {
            for _ in 0..5 {
                plot = plot.child(view().h(px(1.)).bg(c.border).opacity(0.55));
            }
        }
        for s in chart.series {
            let color = [c.accent, c.success, c.warning, c.pink, c.error][s.color_index as usize];
            let hex = color.to_hsla().to_hex();
            let style = if chart.kind == 0 {
                format!(r#"stroke="{hex}" stroke-width="2" fill="none""#)
            } else {
                format!(r#"fill="{hex}""#)
            };
            if !s.path.is_empty() {
                paths.push_str(&format!(r#"<path {style} d="{}"/>"#, s.path));
            }
            legend = legend.child(
                row(6.)
                    .child(view().size(px(10.)).rounded(px(2.)).bg(color))
                    .child(
                        line(s.label.clone(), 11., c.muted)
                            .flex_1()
                            .tooltip(self.card().p(px(6.)).child(line(s.label, 12., c.text))),
                    ),
            );
        }
        let aspect = if chart.kind == 1 {
            "xMidYMid meet"
        } else {
            "none"
        };
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="600" height="160" viewBox="0 0 600 160" preserveAspectRatio="{aspect}">{paths}</svg>"#
        );
        plot = plot.child(
            image(svg_url(&svg))
                .absolute()
                .inset_0()
                .w_full()
                .h_full()
                .object_fit(if chart.kind == 1 {
                    ResizeMode::Contain
                } else {
                    ResizeMode::Stretch
                }),
        );
        self.card()
            .flex_1()
            .h(px(260.))
            .p(px(17.))
            .gap(px(12.))
            .child(self.title(chart.title))
            .child(
                view()
                    .flex_row()
                    .flex_1()
                    .child(line(chart.maximum, 11., c.muted))
                    .child(plot),
            )
            .child(legend)
            .when(!chart.footer.is_empty(), |b| {
                b.child(
                    view()
                        .items_center()
                        .child(line(chart.footer, 11., c.muted)),
                )
            })
    }
}
