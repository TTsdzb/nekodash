use super::{App, model::*, settings};
use nsh_core::{element::input, prelude::*};
use std::time::Duration;
mod config;
mod overview;
mod proxies;
mod shell;
mod table;
mod widgets;
use widgets::*;

#[component]
pub fn Dashboard() -> impl IntoElement {
    nsh_core::element::desktop::window()
        .id("main")
        .attributes({
            let mut attributes = nsh_core::desktop::WindowAttributes::default();
            attributes.min_size = Some(Some(size(px(340.), px(480.))));
            attributes
        })
        .content(|| match start() {
            Ok(root) => root.into_element(),
            Err(err) => text(format!("NekoDash: {err}")).into_element(),
        })
}

fn start() -> settings::AppResult<View> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()?;
    let v = ViewData::default();
    let app = stored(App::new(v, runtime.handle(), settings::data_dir()?)?);
    set_interval(Duration::from_millis(50), move || {
        batch(|| app.with(App::tick))
    });
    cleanup(move || {
        if let Err(error) = app.with(|a| a.shutdown(&runtime)) {
            eprintln!("NekoDash: {error}");
        }
        runtime.shutdown_timeout(Duration::from_secs(2));
    });
    let more = signal(false);
    #[cfg(target_os = "android")]
    {
        // Android chooses the system bar foreground from the host appearance.
        effect(move || {
            set_color_scheme(if v.dark.get() {
                Appearance::Dark
            } else {
                Appearance::Light
            })
        });
        on_back_press(move || {
            if more.get_untracked() {
                more.set(false);
            } else if v.show_connect.get_untracked() && v.connected.get_untracked() {
                v.show_connect.set(false);
            } else {
                return false;
            }
            true
        });
    }
    on_key("escape", move |_| {
        v.dialog_visible.set(false);
        v.settings_visible.set(false);
        more.set(false);
    });
    on_key("mod+r", move |_| {
        if v.connected.get_untracked() {
            app.with(|a| a.invoke("refresh", "", ""))
        }
    });
    Ok(view().flex_1().child(dynamic(move || {
        let safe = safe_area();
        let width = window().width.0 - safe.left.0 - safe.right.0;
        let height = window().height.0 - safe.top.0 - safe.bottom.0;
        let ui = Ui {
            app,
            v,
            more,
            width,
            height,
            c: Colors::new(v.dark.get()),
        };
        v.language.get();
        view()
            .flex_1()
            .bg(ui.c.bg)
            .pt(safe.top)
            .pb(safe.bottom)
            .pl(safe.left)
            .pr(safe.right)
            .child(
                view()
                    .flex_1()
                    .child(dynamic(move || {
                        if !v.connected.get() || v.show_connect.get() {
                            ui.connect().into_element()
                        } else {
                            ui.shell().into_element()
                        }
                    }))
                    .child(dynamic(move || ui.dialog()))
                    .child(dynamic(move || {
                        if v.dialog_visible.get() || v.settings_visible.get() {
                            None
                        } else {
                            ui.toast()
                        }
                    })),
            )
    })))
}

#[derive(Clone, Copy)]
struct Ui {
    app: Stored<App>,
    v: ViewData,
    more: Signal<bool>,
    width: f32,
    height: f32,
    c: Colors,
}
impl Ui {
    fn tr(self, key: &str) -> String {
        self.app.with(|app| app.tr(key))
    }
    fn invoke(self, action: &str, key: &str, value: &str) {
        self.app.with(|app| app.invoke(action, key, value))
    }
    fn run(self, action: &'static str) -> impl Fn() {
        move || self.invoke(action, "", "")
    }
    fn toast(self) -> Option<View> {
        let v = self.v;
        let msg = v.message.get();
        if msg.is_empty() {
            return None;
        }
        Some(
            view()
                .absolute()
                .top(px(12.))
                .left(px(((self.width - 640.) / 2.).max(16.)))
                .w(px((self.width - 32.).min(640.)))
                .child(
                    self.card()
                        .flex_row()
                        .items_center()
                        .gap(px(12.))
                        .p(px(12.))
                        .border_color(if v.message_error.get() {
                            self.c.error
                        } else {
                            self.c.success
                        })
                        .child(
                            text(msg)
                                .text_size(px(13.))
                                .text_color(self.c.text)
                                .flex_1(),
                        )
                        .child(self.icon_button(18, self.tr("close"), false, move || {
                            v.message.set(String::new())
                        })),
                ),
        )
    }
    fn submit(self) {
        let v = self.v;
        if !v.connecting.get_untracked() {
            self.app.with(|a| {
                a.connect(
                    &v.edit_id.get_untracked(),
                    &v.edit_label.get_untracked(),
                    &v.edit_url.get_untracked(),
                    &v.edit_secret.get_untracked(),
                )
            });
        }
    }
    fn connect(self) -> Scroll {
        let v = self.v;
        let c = self.c;
        let field = |label: String, data: Signal<String>, secret: bool| {
            view()
                .gap(px(8.))
                .child(line(label.clone(), 13., c.text))
                .child(
                    self.field(data, &label)
                        .masked(secret)
                        .placeholder(if secret { String::new() } else { label })
                        .on_submit(move |_: &str| self.submit()),
                )
        };
        let form = self
            .card()
            .p(px(25.))
            .gap(px(16.))
            .child(
                row(8.)
                    .h(px(18.))
                    .child(icon(
                        22,
                        if v.connected.get() {
                            c.success
                        } else {
                            c.muted
                        },
                        8.,
                    ))
                    .child(
                        text(move || v.status.get())
                            .text_color(c.muted)
                            .text_size(px(12.)),
                    ),
            )
            .child(field(self.tr("name"), v.edit_label, false))
            .child(field("URL".into(), v.edit_url, false))
            .child(field("Secret".into(), v.edit_secret, true))
            .child(dynamic(move || {
                let busy = v.connecting.get();
                view()
                    .gap(px(10.))
                    .child(
                        self.primary(
                            self.tr(if busy { "connecting" } else { "connect" }),
                            move || self.submit(),
                        )
                        .disabled(busy),
                    )
                    .when(busy, |b| {
                        b.child(self.button(self.tr("cancel"), self.run("cancel-connect")))
                    })
                    .when(v.connected.get(), |b| {
                        b.child(self.button(self.tr("back"), move || v.show_connect.set(false)))
                    })
            }));
        scroll().flex_1().child(
            view()
                .items_center()
                .pt(px(((self.height - 620.) / 2.).max(24.)))
                .pb(px(32.))
                .child(
                    view()
                        .w(px((self.width - 32.).min(448.)))
                        .gap(px(18.))
                        .child(
                            row(12.)
                                .justify_center()
                                .h(px(44.))
                                .child(logo(40.))
                                .child(line("NekoDash", 28., c.text).font_weight(FontWeight::BOLD)),
                        )
                        .child(
                            view().items_center().child(
                                text(self.tr("setupDescription"))
                                    .text_size(px(13.))
                                    .text_color(c.muted),
                            ),
                        )
                        .child(form)
                        .child(each(
                            v.endpoints,
                            |e: &EndpointRow| e.id.clone(),
                            move |e, _| {
                                dynamic(move || {
                                    let e = e.get();
                                    let id = e.id;
                                    let edit = id.clone();
                                    let remove = id.clone();
                                    self.card()
                                        .h(px(78.))
                                        .p(px(12.))
                                        .flex_row()
                                        .items_center()
                                        .gap(px(8.))
                                        .child(
                                            view()
                                                .flex_1()
                                                .gap(px(6.))
                                                .child(line(e.label, 14., c.text))
                                                .child(line(e.url, 11., c.muted)),
                                        )
                                        .child(self.icon_button(
                                            7,
                                            self.tr("connect"),
                                            e.selected,
                                            move || self.invoke("switch", &id, ""),
                                        ))
                                        .child(self.button(self.tr("edit"), move || {
                                            self.invoke("edit-endpoint", &edit, "")
                                        }))
                                        .child(self.icon_button(
                                            18,
                                            self.tr("delete"),
                                            false,
                                            move || self.invoke("remove-endpoint", &remove, ""),
                                        ))
                                })
                            },
                        )),
                ),
        )
    }
}
