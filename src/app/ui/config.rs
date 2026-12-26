use super::*;

impl Ui {
    fn dns(self) -> View {
        let v = self.v;
        let query = move || {
            self.invoke(
                "dns",
                &v.dns_name.get_untracked(),
                &v.dns_type.get_untracked(),
            )
        };
        self.card()
            .p(px(17.))
            .gap(px(16.))
            .child(self.title(self.tr("dnsQuery")))
            .child(
                self.field(v.dns_name, "DNS")
                    .placeholder("example.com")
                    .on_submit(move |_: &str| query()),
            )
            .child(
                row(12.)
                    .child(dynamic(move || {
                        let options = [
                            "A", "AAAA", "CNAME", "MX", "NS", "TXT", "PTR", "SOA", "HTTPS",
                        ];
                        let selected = options
                            .iter()
                            .position(|&s| s == v.dns_type.get())
                            .unwrap_or_default();
                        self.choice(
                            self.tr("type"),
                            options.map(str::to_owned).to_vec(),
                            selected,
                            124.,
                            move |_, s| v.dns_type.set(s.into()),
                        )
                    }))
                    .child(self.primary(self.tr("dnsQuery"), query).disabled(v.busy)),
            )
            .child(
                self.field(v.dns_result, &self.tr("dnsQuery"))
                    .multiline(true)
                    .readonly(true)
                    .h(px(320.))
                    .p(px(12.)),
            )
    }
    pub(super) fn config(self, width: f32, tab: i32) -> Scroll {
        if tab == 2 {
            return scroll().flex_1().child(self.dns());
        }
        let v = self.v;
        let title = if tab == 0 { "coreConfig" } else { "xdConfig" };
        let form = self
            .card()
            .p(px(17.))
            .gap(px(12.))
            .child(self.title(self.tr(title)))
            .child(each(
                v.config_rows,
                |r: &ConfigRow| r.key.clone(),
                move |r, _| dynamic(move || self.setting(r.get(), false, width)),
            ));
        let mut actions = self.card().p(px(17.)).gap(px(12.));
        if tab == 0 {
            actions =
                actions.child(self.title(format!("{} · {}", self.tr(title), self.tr("actions"))));
            for key in [
                "reloadConfig",
                "restartCore",
                "flushFakeIP",
                "flushDNSCache",
                "updateGEODatabases",
                "upgradeCore",
                "upgradeUI",
                "fetchRemoteConfig",
            ] {
                actions = actions.child(
                    self.button(self.tr(key), move || self.invoke("maintenance", key, ""))
                        .disabled(v.busy),
                );
            }
        } else {
            actions = actions.child(self.title(self.tr("settingsBackup")));
            for (key, cmd) in [
                ("exportSettings", "export-settings"),
                ("importSettings", "import-settings"),
                ("switchEndpoint", "endpoints"),
                ("resetSettings", "reset-settings"),
            ] {
                actions = actions.child(self.button(self.tr(key), self.run(cmd)));
            }
        }
        scroll()
            .flex_1()
            .child(view().p(px(2.)).gap(px(16.)).child(form).child(actions))
    }
    fn setting(self, r: ConfigRow, draft: bool, width: f32) -> View {
        let c = self.c;
        let v = self.v;
        let key = r.key;
        let disabled = move || !draft && v.busy.get();
        let update = move |s: &str| self.invoke(if draft { "setting" } else { "config" }, &key, s);
        let available = if draft { width } else { width / 2. };
        let label = r.label;
        let name = text(label.clone()).text_color(c.text).text_size(px(13.));
        let control = match r.kind {
            0 => {
                let checked = signal(r.checked);
                let toggle = move || {
                    let state = !checked.get_untracked();
                    if draft {
                        checked.set(state);
                    }
                    update(if state { "true" } else { "false" });
                };
                view().items_start().child(dynamic(move || {
                    let on = checked.get();
                    self.control(label.clone(), on, toggle.clone())
                        .size(px(25.))
                        .px(px(0.))
                        .rounded(px(6.))
                        .disabled(disabled)
                        .role(AccessibilityRole::Checkbox)
                        .accessibility_state(AccessibilityState {
                            checked: Some(if on {
                                nsh_core::Checked::True
                            } else {
                                nsh_core::Checked::False
                            }),
                            ..Default::default()
                        })
                        .when(on, |b| b.child(icon(23, c.accent, 17.)))
                }))
            }
            1 => {
                let value = signal(r.value.clone());
                let edit = self.field(value, &label).flex_1().readonly(disabled);
                if draft {
                    row(0.).child(edit.on_change(move |s: &str| {
                        value.set(s.into());
                        update(s);
                    }))
                } else {
                    let submit = update.clone();
                    row(6.)
                        .w(px(available.min(290.)))
                        .child(edit.on_submit(move |s: &str| submit(s)))
                        .child(when(
                            move || value.get() != r.value,
                            move || {
                                let save = update.clone();
                                self.button(self.tr("save"), move || save(&value.get_untracked()))
                                    .disabled(disabled)
                            },
                        ))
                }
            }
            _ => {
                let selected = signal(
                    r.options
                        .iter()
                        .position(|s| s == &r.value)
                        .unwrap_or(r.options.len()),
                );
                view().child(dynamic(move || {
                    let save = update.clone();
                    self.choice(
                        label.clone(),
                        r.options.clone(),
                        selected.get(),
                        available.min(if draft { 710. } else { 240. }),
                        move |i, s| {
                            if draft {
                                selected.set(i);
                            }
                            save(s);
                        },
                    )
                    .disabled(disabled)
                }))
            }
        };
        if draft {
            view().gap(px(8.)).child(name).child(control)
        } else {
            row(12.).min_h(px(42.)).child(name.flex_1()).child(control)
        }
    }

    pub(super) fn dialog(self) -> Option<Dialog> {
        let v = self.v;
        let draft = v.settings_visible.get();
        if !draft && !v.dialog_visible.get() {
            return None;
        }
        let close = move || {
            v.dialog_visible.set(false);
            v.settings_visible.set(false);
        };
        let width = (self.width - 32.).min(760.);
        let edit = v.dialog_edit.get();
        let show_input = edit || !v.dialog_value.get_untracked().is_empty();
        let height = (self.height - 32.).min(if draft {
            (134. + v.setting_rows.with(Vec::len) as f32 * 82.).min(620.)
        } else if show_input {
            620.
        } else {
            240.
        });
        let title = if draft {
            self.tr("settings")
        } else {
            v.dialog_title.get()
        };
        let mut panel = self
            .card()
            .p(px(21.))
            .w(px(width))
            .h(px(height))
            .gap(px(14.))
            .child(self.title(title.clone()));
        if draft {
            let mut rows = view().gap(px(14.)).p(px(2.));
            for setting in v.setting_rows.get() {
                rows = rows.child(self.setting(setting, true, width - 48.));
            }
            panel = panel.child(scroll().flex_1().child(rows));
        } else {
            panel = panel.child(
                text(v.dialog_body.get())
                    .text_color(self.c.muted)
                    .text_size(px(14.)),
            );
            panel = if show_input {
                panel.child(
                    self.field(v.dialog_value, &title)
                        .multiline(true)
                        .readonly(!edit)
                        .p(px(12.))
                        .flex_1(),
                )
            } else {
                panel.child(view().flex_1())
            };
        }
        let mut footer = row(10.)
            .justify_end()
            .child(self.button(self.tr("cancel"), close));
        if draft || v.dialog_confirm.get() {
            footer = footer.child(self.primary(self.tr("confirm"), move || {
                self.invoke(
                    if draft {
                        "save-page-settings"
                    } else {
                        "confirm"
                    },
                    "",
                    &v.dialog_value.get_untracked(),
                )
            }));
        }
        Some(
            nsh_core::element::modal().on_cancel(close).child(
                view()
                    .flex_1()
                    .bg(rgba(0x00000099))
                    .items_center()
                    .justify_center()
                    .child(panel.child(footer))
                    .child(dynamic(move || self.toast())),
            ),
        )
    }
}
