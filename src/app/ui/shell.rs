use super::*;
const PAGES: [&str; 7] = [
    "overview",
    "proxies",
    "rules",
    "connections",
    "traffic",
    "logs",
    "config",
];

impl Ui {
    fn go(self, i: usize) {
        self.more.set(false);
        self.app.with(|a| a.navigate(i));
    }
    fn sidebar(self, expanded: bool, page: usize) -> View {
        let v = self.v;
        let c = self.c;
        let mut bar = view()
            .w(px(if expanded { 192. } else { 64. }))
            .bg(c.panel)
            .p(px(10.))
            .gap(px(8.))
            .child(
                self.control(self.tr("toggleSidebar"), true, move || {
                    v.sidebar_expanded.set(!expanded)
                })
                .px(px(0.))
                .h(px(42.))
                .child(logo(20.))
                .when(expanded, |b| b.child(line("NekoDash", 13., c.accent))),
            );
        for (i, key) in PAGES.iter().enumerate() {
            let label = self.tr(key);
            let color = if i == page { c.accent } else { c.muted };
            bar = bar.child(
                self.control(label.clone(), page == i, move || self.go(i))
                    .h(px(42.))
                    .px(px(0.))
                    .child(icon(i, color, 20.))
                    .when(expanded, |b| b.child(line(label, 13., color))),
            );
        }
        bar.child(view().flex_1())
            .child(
                view().items_center().child(
                    text(move || {
                        v.stats.with(|stats| {
                            stats
                                .iter()
                                .take(2)
                                .map(|s| s.value.clone())
                                .collect::<Vec<_>>()
                                .join("\n")
                        })
                    })
                    .text_size(px(10.))
                    .text_color(c.muted)
                    .number_of_lines(2),
                ),
            )
            .child(
                self.control(self.tr("switchEndpoint"), false, self.run("endpoints"))
                    .px(px(0.))
                    .child(icon(7, c.muted, 20.))
                    .when(expanded, |b| {
                        b.child(line(v.endpoint_label.get(), 13., c.text))
                    }),
            )
            .child(
                self.icon_button(12, self.tr("switchLanguage"), false, self.run("language"))
                    .w_full(),
            )
            .child(
                self.icon_button(
                    if v.dark.get() { 16 } else { 17 },
                    self.tr("switchTheme"),
                    false,
                    self.run("theme"),
                )
                .w_full(),
            )
    }
    fn bottom(self, page: usize) -> View {
        let c = self.c;
        let mut bar = row(6.).h(px(62.)).p(px(6.)).bg(c.panel);
        for i in [0, 1, 7, 2, 3] {
            let label = self.tr(PAGES.get(i).unwrap_or(&"more"));
            let active = page == i;
            let color = if active { c.accent } else { c.muted };
            bar = bar.child(
                self.control(label.clone(), active, move || {
                    if i == 7 {
                        self.more.update(|b| *b = !*b)
                    } else {
                        self.go(i)
                    }
                })
                .flex_1()
                .h(px(50.))
                .flex_col()
                .gap(px(4.))
                .px(px(0.))
                .border_color(c.panel)
                .child(icon(if i == 7 { 11 } else { i }, color, 20.))
                .child(line(label, 11., color)),
            );
        }
        bar
    }
    pub(super) fn shell(self) -> View {
        let v = self.v;
        let c = self.c;
        let page = v.page.get() as usize;
        let mobile = self.width < 720.;
        let expanded = v.sidebar_expanded.get();
        let padding = if mobile { 12. } else { 24. };
        let width = self.width
            - padding * 2.
            - if mobile {
                0.
            } else if expanded {
                192.
            } else {
                64.
            };
        let header = row(if mobile { 6. } else { 12. })
            .h(px(36.))
            .child(self.title(self.tr(PAGES[page])).flex_1())
            .child(
                text(move || v.status.get())
                    .text_size(px(11.))
                    .text_color(c.muted)
                    .number_of_lines(1),
            )
            .child(dynamic(move || {
                self.choice(
                    self.tr("mode"),
                    ["rule", "global", "direct"].map(|k| self.tr(k)).to_vec(),
                    v.mode_index.get() as usize,
                    if mobile { 92. } else { 116. },
                    move |i, _| self.invoke("mode", "", &i.to_string()),
                )
                .disabled(v.busy)
            }))
            .child(
                self.icon_button(10, self.tr("refresh"), false, self.run("refresh"))
                    .disabled(v.busy),
            );
        let body = view()
            .flex_1()
            .p(px(padding))
            .gap(px(16.))
            .child(header)
            .when(page != 0, |b| b.child(self.toolbar(page)))
            .child(dynamic(move || {
                let tab = v.tab.get();
                match page {
                    0 => self.overview(width).into_element(),
                    1 => self.proxies(width, tab).into_element(),
                    6 => self.config(width, tab).into_element(),
                    _ => self.table(width).into_element(),
                }
            }));
        let main = view()
            .flex_1()
            .when(mobile, |b| {
                b.child(
                    row(8.)
                        .h(px(52.))
                        .bg(c.panel)
                        .px(px(12.))
                        .child(logo(24.))
                        .child(
                            line("NekoDash", 14., c.text)
                                .font_weight(FontWeight::SEMIBOLD)
                                .flex_1(),
                        )
                        .child(self.icon_button(
                            7,
                            self.tr("switchEndpoint"),
                            false,
                            self.run("endpoints"),
                        ))
                        .child(self.icon_button(
                            12,
                            self.tr("switchLanguage"),
                            false,
                            self.run("language"),
                        )),
                )
            })
            .child(body)
            .when(mobile, |b| {
                b.child(self.bottom(page)).child(when(self.more, move || {
                    let mut menu = self
                        .card()
                        .absolute()
                        .bottom(px(72.))
                        .left(px(12.))
                        .right(px(12.))
                        .p(px(10.))
                        .flex_row()
                        .gap(px(6.));
                    for i in [4, 5, 6] {
                        let label = self.tr(PAGES[i]);
                        menu = menu.child(
                            self.control(label.clone(), false, move || self.go(i))
                                .px(px(2.))
                                .flex_1()
                                .child(icon(i, c.muted, 18.))
                                .child(line(label, 12., c.text)),
                        );
                    }
                    menu
                }))
            });
        view()
            .flex_row()
            .flex_1()
            .when(!mobile, |b| b.child(self.sidebar(expanded, page)))
            .child(main)
    }
    fn toolbar(self, page: usize) -> View {
        let v = self.v;
        let tabs: &[&str] = match page {
            1 => &["proxies", "proxyProviders"],
            2 => &["rules", "ruleProviders"],
            3 => &["active", "closed"],
            6 => &["coreConfig", "xdConfig", "dnsQuery"],
            _ => &[],
        };
        let mut head = row(6.).h(px(36.));
        for (i, key) in tabs.iter().enumerate() {
            let label = self.tr(key);
            head = head.child(dynamic(move || {
                let active = v.tab.get() == i as i32;
                let name = if page == 6 {
                    label.clone()
                } else {
                    format!(
                        "{}  {}",
                        label,
                        if i == 0 {
                            v.count.get()
                        } else {
                            v.secondary_count.get()
                        }
                    )
                };
                self.control(name.clone(), active, move || {
                    self.app.with(|a| {
                        a.navigate(page);
                        a.tab = i;
                    })
                })
                .when(self.width < 500., |b| b.px(px(7.)))
                .child(line(
                    name,
                    13.,
                    if active { self.c.accent } else { self.c.text },
                ))
            }));
        }
        if page == 6 {
            return head;
        }
        if tabs.is_empty() {
            head = head.child(
                text(move || v.count.get())
                    .text_color(self.c.muted)
                    .text_size(px(14.)),
            );
        }
        let search = self
            .field(v.search, &self.tr("search"))
            .placeholder(self.tr("search"))
            .on_change(move |s: &str| {
                v.search.set(s.to_owned());
                self.app.with(|a| {
                    a.search = s.into();
                    a.mark_dirty();
                });
            });
        view()
            .gap(px(10.))
            .child(head.child(view().flex_1()).child(self.icon_button(
                6,
                self.tr("settings"),
                false,
                self.run("page-settings"),
            )))
            .child(search)
            .child(
                scroll()
                    .horizontal()
                    .h(px(44.))
                    .child(dynamic(move || self.tools(page))),
            )
    }
    fn tools(self, page: usize) -> View {
        let v = self.v;
        let tab = v.tab.get();
        let mut tools = row(8.);
        let action = |key, cmd| self.button(self.tr(key), self.run(cmd));
        if page == 1 {
            tools = tools
                .child(self.choice(
                    self.tr("displayMode"),
                    vec![self.tr("cardMode"), self.tr("listMode")],
                    v.display_mode.get() as usize,
                    124.,
                    move |i, _| self.invoke("display-mode", "", &i.to_string()),
                ))
                .child(action("collapseAll", "collapse-all"))
                .child(self.button(
                    if v.testing.get() {
                        format!("{} {}", self.tr("cancel"), v.progress.get())
                    } else {
                        self.tr("testAll")
                    },
                    self.run("test-all"),
                ));
        }
        if matches!(page, 1 | 2) && tab == 1 {
            tools = tools.child(action("updateAll", "update-all").disabled(v.busy));
        }
        if page == 3 {
            tools = tools
                .child(action("closeAll", "close-all").disabled(move || v.busy.get() || tab == 1));
        }
        if matches!(page, 3 | 5) {
            tools = tools.child(action(
                if v.paused.get() { "resume" } else { "pause" },
                "pause",
            ));
        }
        if page == 5 || page == 3 && tab == 1 {
            tools = tools.child(action("clearAll", "clear"));
        }
        for (key, opts, index) in [
            ("filter", v.filter_options, v.filter_index),
            ("grouping", v.group_options, v.group_index),
        ] {
            let options = opts.get();
            if !options.is_empty() {
                tools = tools.child(self.choice(
                    self.tr(key),
                    options,
                    index.get() as usize,
                    130.,
                    move |i, _| self.invoke(key, "", &i.to_string()),
                ));
            }
        }
        if (3..=5).contains(&page) {
            for format in ["csv", "json"] {
                tools = tools.child(self.button(format.to_uppercase(), move || {
                    self.invoke("export", format, "")
                }));
            }
        }
        tools
    }
}
