use super::*;

impl Ui {
    pub(super) fn proxies(self, width: f32, tab: i32) -> Scroll {
        let groups = self.v.groups;
        let card_width = if width > 980. {
            (width - 16.) / 2.
        } else {
            width
        };
        scroll().flex_1().child(
            view()
                .flex_row()
                .flex_wrap()
                .items_start()
                .gap(px(16.))
                .child(each(
                    groups,
                    |group: &GroupRow| group.name.clone(),
                    move |group, _| self.group(group, card_width, tab),
                ))
                .child(when(
                    move || groups.with(Vec::is_empty),
                    move || line(self.tr("noData"), 14., self.c.muted),
                )),
        )
    }
    fn group(self, group: ReadSignal<GroupRow>, width: f32, tab: i32) -> View {
        let c = self.c;
        let v = self.v;
        let name = group.with_untracked(|g| g.name.clone());
        let action = |cmd: &'static str| {
            let name = name.clone();
            move || self.invoke(cmd, &name, "")
        };
        let open = signal(group.with_untracked(|g| !g.search_query.is_empty()));
        let query = signal(group.with_untracked(|g| g.search_query.clone()));
        let filter = self.tr("filterNodesByName");
        let expand = action("expand");
        let heading = name.clone();
        let mut header = row(if width < 420. { 5. } else { 10. })
            .h(px(36.))
            .child(dynamic(move || {
                let expanded = group.with(|g| g.expanded);
                self.icon_button(
                    if expanded { 13 } else { 14 },
                    format!(
                        "{} · {heading}",
                        self.tr(if expanded { "collapse" } else { "expand" })
                    ),
                    false,
                    expand.clone(),
                )
            }))
            .child(dynamic(move || {
                group.with(|g| {
                    (!g.icon.is_empty()).then(|| {
                        image(g.icon.clone())
                            .size(px(24.))
                            .when(g.tint_icon, |i| i.tint_color(c.accent))
                    })
                })
            }))
            .child(
                line(name.clone(), 16., c.text)
                    .font_weight(FontWeight::SEMIBOLD)
                    .flex_1(),
            )
            .child(
                text(move || group.with(|g| g.count.clone()))
                    .text_color(c.muted)
                    .text_size(px(12.)),
            );
        if tab == 0 {
            let label = format!("{filter} · {name}");
            let key = name.clone();
            header = header.child(dynamic(move || {
                if open.get() {
                    let target = key.clone();
                    let clear = key.clone();
                    row(4.)
                        .child(
                            self.field(query, &label)
                                .w(px(if width > 600. { 160. } else { 96. }))
                                .placeholder(filter.clone())
                                .auto_focus(query.get_untracked().is_empty())
                                .on_change(move |s: &str| {
                                    query.set(s.into());
                                    self.invoke("group-search", &target, s);
                                }),
                        )
                        .child(
                            self.icon_button(
                                18,
                                format!("{} · {key}", self.tr("clear")),
                                false,
                                move || {
                                    query.set(String::new());
                                    open.set(false);
                                    self.invoke("group-search", &clear, "");
                                },
                            )
                            .w(px(24.)),
                        )
                } else {
                    self.icon_button(20, label.clone(), false, move || open.set(true))
                }
            }));
        }
        header = header.child(
            self.icon_button(
                21,
                self.tr("latencyTest"),
                false,
                action(if tab == 0 {
                    "test-group"
                } else {
                    "test-provider"
                }),
            )
            .disabled(move || v.testing.get() || v.busy.get()),
        );
        if tab == 1 {
            header = header.child(
                self.button(self.tr("update"), action("update-provider"))
                    .disabled(v.busy),
            );
        }
        let auto = action("unfix");
        self.card()
            .w(px(width))
            .p(px(13.))
            .gap(px(12.))
            .child(header)
            .child(
                row(8.)
                    .child(
                        text(move || group.with(|g| g.kind.clone()))
                            .text_size(px(12.))
                            .text_color(c.accent),
                    )
                    .child(icon(14, c.accent, 16.))
                    .child(
                        text(move || group.with(|g| g.current.clone()))
                            .flex_1()
                            .number_of_lines(1)
                            .text_size(px(12.))
                            .text_color(c.accent),
                    )
                    .child(when(
                        move || group.with(|g| g.fixed),
                        move || self.button(self.tr("auto"), auto.clone()),
                    )),
            )
            .child(dynamic(move || {
                let list = v.display_mode.get() == 1;
                let cols = if list {
                    1
                } else {
                    (((width - 28.) / 155.) as usize).max(1)
                };
                let w = (width - 28. - (cols - 1) as f32 * 8.) / cols as f32;
                group.with(|g| {
                    if g.nodes.is_empty() && !g.search_query.is_empty() {
                        return Some(view().child(line(self.tr("noData"), 12., c.muted)));
                    }
                    if !g.expanded {
                        return None;
                    }
                    let mut grid = view().flex_row().flex_wrap().gap(px(8.));
                    for node in &g.nodes {
                        grid = grid.child(self.node(&name, node, tab == 0, list).w(px(w)));
                    }
                    Some(grid)
                })
            }))
    }
    fn node(self, group: &str, node: &NodeRow, selectable: bool, list: bool) -> View {
        let c = self.c;
        let v = self.v;
        let (key, name) = (group.to_owned(), node.name.clone());
        let (target, test) = (key.clone(), name.clone());
        let color = match node.latency {
            ..0 => c.muted,
            0 => c.error,
            1..=400 => c.success,
            _ => c.warning,
        };
        let label = line(
            node.name.clone(),
            13.,
            if node.selected { c.accent } else { c.text },
        )
        .flex_1()
        .when(node.selected, |t| t.font_weight(FontWeight::SEMIBOLD));
        let info = format!("{}{}", node.kind, if node.udp { " · UDP" } else { "" });
        let delay = || line(node.delay.clone(), 11., color);
        let card = view()
            .rounded(px(8.))
            .border_1()
            .border_color(if node.selected { c.accent } else { c.border })
            .bg(if node.selected { c.selected } else { c.bg })
            .hover(|s| s.bg(if node.selected { c.selected } else { c.raised }))
            .h(px(if list { 44. } else { 82. }))
            .p(px(9.))
            .justify_between()
            .when(selectable, |b| {
                b.label(node.name.clone())
                    .role(AccessibilityRole::Button)
                    .focusable(true)
                    .cursor_pointer()
                    .on_press(move || {
                        if !v.busy.get_untracked() {
                            self.invoke("select", &key, &name);
                        }
                    })
            })
            .child(
                row(6.)
                    .h(px(24.))
                    .pr(px(28.))
                    .child(label)
                    .when(list, |r| r.child(delay())),
            )
            .when(!list, |b| {
                b.child(
                    row(5.)
                        .child(line(info, 10., c.muted).flex_1())
                        .child(delay()),
                )
            })
            .when(node.latency > 0, |b| {
                b.child(
                    view()
                        .absolute()
                        .bottom(px(1.))
                        .left(px(9.))
                        .right(px(9.))
                        .child(
                            view()
                                .bg(color)
                                .h(px(2.))
                                .w(percentage((node.latency as f32 / 800.).min(1.))),
                        ),
                )
            });
        view().child(card).child(
            self.icon_button(
                21,
                format!("{} · {}", self.tr("latencyTest"), node.name),
                false,
                move || self.invoke("test-node", &target, &test),
            )
            .absolute()
            .top(px(9.))
            .right(px(9.))
            .size(px(24.))
            .disabled(move || v.busy.get() || v.testing.get()),
        )
    }
}
