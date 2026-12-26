use super::*;

impl Ui {
    pub(super) fn table(self, width: f32) -> View {
        let v = self.v;
        let c = self.c;
        let columns = v.columns.get();
        let action = v.row_action.get();
        let has_action = !action.is_empty();
        let toggle = v.row_action_icon.get() == 15;
        let table_width = v.table_width.get().max(width - 2.);
        let height = v.table_row_height.get();
        let x = signal(0.);
        let mut head = row(0.)
            .h(px(42.))
            .bg(c.raised)
            .pl(px(if has_action { 72. } else { 0. }));
        for (i, col) in columns.iter().enumerate() {
            let title = col.title.clone();
            let sorted = move || v.sort_index.get() == i as i32;
            let header = element_ref();
            let sort = move || {
                header.focus();
                self.app.with(|a| {
                    a.descending = a.sort == Some(i) && !a.descending;
                    a.sort = Some(i);
                    a.mark_dirty();
                })
            };
            let help = title.clone();
            head = head.child(
                row(6.)
                    .w(px(col.size))
                    .h(px(42.))
                    .pl(px(12.))
                    .pr(px(8.))
                    .role(AccessibilityRole::Button)
                    .label(title.clone())
                    .focusable(true)
                    .cursor_pointer()
                    .hover(|s| s.bg(c.selected))
                    .focus(|s| s.bg(c.selected))
                    .element_ref(&header)
                    .on_press(sort)
                    .tooltip(
                        self.card().p(px(7.)).child(
                            text(move || {
                                format!(
                                    "{help} · {}",
                                    self.tr(if sorted() && !v.sort_descending.get() {
                                        "sortDescending"
                                    } else {
                                        "sortAscending"
                                    })
                                )
                            })
                            .text_color(c.text)
                            .text_size(px(12.)),
                        ),
                    )
                    .child(
                        text(title)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(px(12.))
                            .number_of_lines(1)
                            .flex_1()
                            .text_color(move || if sorted() { c.accent } else { c.muted }),
                    )
                    .child(dynamic(move || {
                        icon(
                            if !sorted() {
                                19
                            } else if v.sort_descending.get() {
                                9
                            } else {
                                8
                            },
                            if sorted() { c.accent } else { c.muted },
                            16.,
                        )
                    })),
            );
        }
        let rows = list(
            move || v.rows.with(Vec::len),
            move |pos| {
                let item = computed(move || {
                    v.rows
                        .with(|rows| rows.get(pos.index()).cloned().unwrap_or_default())
                });
                let background = move || {
                    if pos.index().is_multiple_of(2) {
                        c.panel
                    } else {
                        c.bg
                    }
                };
                let mut cells = row(0.)
                    .h(px(height))
                    .bg(background)
                    .hover(|s| s.bg(c.raised))
                    .cursor_pointer()
                    .pl(px(if has_action { 72. } else { 0. }))
                    .on_press(move |e: &PressEvent| {
                        if e.clicks == 2 {
                            self.invoke("detail", &item.get_untracked().key, "")
                        }
                    });
                for (i, col) in columns.iter().enumerate() {
                    cells = cells.child(
                        view().w(px(col.size)).px(px(12.)).child(
                            text(move || {
                                item.with(|r| r.cells.get(i).cloned().unwrap_or_default())
                            })
                            .number_of_lines(1)
                            .text_size(px(12.))
                            .text_color(move || {
                                item.with(|r| if r.active { c.text } else { c.muted })
                            }),
                        ),
                    );
                }
                let mut cell = view().h(px(height)).child(cells);
                if has_action {
                    let label = action.clone();
                    cell = cell.child(dynamic(move || {
                        let click =
                            move || self.invoke("row-action", &item.get_untracked().key, "");
                        let button = if toggle {
                            self.icon_button(
                                15,
                                self.tr(if item.with(|r| r.active) {
                                    "disableRule"
                                } else {
                                    "enableRule"
                                }),
                                false,
                                click,
                            )
                        } else {
                            self.button(label.clone(), click)
                        };
                        // The fixed action column must cover text scrolled underneath it.
                        view()
                            .absolute()
                            .left(move || px(x.get()))
                            .top(px(0.))
                            .w(px(72.))
                            .h(px(height))
                            .bg(background)
                            .justify_center()
                            .pl(px(8.))
                            .child(button.h(px(32.)).w(px(54.)).px(px(0.)))
                    }));
                }
                cell
            },
        )
        .estimated_item_size(px(height))
        .flex_1();
        let content = scroll()
            .horizontal()
            .flex_1()
            .on_scroll(move |s: &ScrollEvent| x.set(s.offset.x.0))
            .child(view().w(px(table_width)).h_full().child(head).child(rows));
        view()
            .flex_1()
            .gap(px(8.))
            .child(
                self.card()
                    .flex_1()
                    .overflow_hidden()
                    .child(content)
                    .child(when(
                        move || v.rows.with(Vec::is_empty),
                        move || {
                            view()
                                .absolute()
                                .inset_0()
                                .pointer_events(PointerEvents::None)
                                .justify_center()
                                .items_center()
                                .child(line(self.tr("noData"), 14., c.muted))
                        },
                    )),
            )
            .child(
                text(move || v.table_status.get())
                    .text_color(c.muted)
                    .text_size(px(11.)),
            )
    }
}
