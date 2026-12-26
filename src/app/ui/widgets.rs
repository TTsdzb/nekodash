use super::*;
use base64::{Engine, engine::general_purpose::STANDARD};
#[derive(Clone, Copy)]
pub(super) struct Colors {
    pub bg: Rgba,
    pub panel: Rgba,
    pub raised: Rgba,
    pub border: Rgba,
    pub text: Rgba,
    pub muted: Rgba,
    pub accent: Rgba,
    pub selected: Rgba,
    pub success: Rgba,
    pub warning: Rgba,
    pub error: Rgba,
    pub pink: Rgba,
}
impl Colors {
    pub fn new(dark: bool) -> Self {
        let col = |a, b| rgb(if dark { a } else { b });
        Self {
            bg: col(0x101521, 0xf1f5fc),
            panel: col(0x192131, 0xfcfdff),
            raised: col(0x253149, 0xe6edf8),
            border: col(0x3d4d6b, 0xc2cee3),
            text: col(0xedf2fc, 0x24324c),
            muted: col(0xb0bdd4, 0x526582),
            accent: col(0xa8bffa, 0x4665a2),
            selected: col(0x30466e, 0xdde7fa),
            success: col(0x63d7ac, 0x16805e),
            warning: col(0xf0bf75, 0x946017),
            error: col(0xf0a9bc, 0xa54863),
            pink: col(0xd9a6c2, 0x966780),
        }
    }
}
pub(super) fn row(gap: f32) -> View {
    view().flex_row().items_center().gap(px(gap))
}
pub(super) fn line(label: impl Into<SharedString>, size: f32, color: Rgba) -> Text {
    text(label.into())
        .text_size(px(size))
        .text_color(color)
        .number_of_lines(1)
}
pub(super) fn logo(size: f32) -> impl IntoElement {
    image(format!(
        "data:image/png;base64,{}",
        STANDARD.encode(include_bytes!("../../../assets/icons/app-128.png"))
    ))
    .size(px(size))
}
pub(super) fn svg_url(source: &str) -> String {
    format!("data:image/svg+xml;base64,{}", STANDARD.encode(source))
}
pub(super) fn icon(id: usize, color: Rgba, size: f32) -> impl IntoElement {
    macro_rules! icons{($($path:literal),*)=>{[$(include_str!(concat!("../../../ui/icons/",$path,".svg"))),*]}}
    let sources = icons!(
        "home",
        "world",
        "list-details",
        "sitemap",
        "chart-line",
        "file-text",
        "settings",
        "server",
        "arrow-up",
        "arrow-down",
        "refresh",
        "dots",
        "language",
        "chevron-down",
        "chevron-right",
        "arrows-exchange",
        "moon",
        "sun",
        "x",
        "arrows-sort",
        "search",
        "gauge",
        "status",
        "check"
    );
    image(svg_url(sources[id]))
        .tint_color(color)
        .size(px(size))
        .flex_shrink_0()
}
impl Ui {
    pub(super) fn card(self) -> View {
        view()
            .border_1()
            .border_color(self.c.border)
            .rounded(px(12.))
            .bg(self.c.panel)
    }
    pub(super) fn title(self, label: String) -> Text {
        line(label, 17., self.c.text).font_weight(FontWeight::SEMIBOLD)
    }
    pub(super) fn field(self, val: Signal<String>, label: &str) -> Input {
        let c = self.c;
        input()
            .h(px(36.))
            .px(px(11.))
            .rounded(px(6.))
            .border_1()
            .border_color(c.border)
            .bg(c.raised)
            .text_color(c.text)
            .text_size(px(13.))
            .placeholder_color(c.muted)
            .focus(|s| s.border_color(c.accent))
            .label(label.to_owned())
            .auto_correct(false)
            .auto_capitalize(AutoCapitalize::None)
            .value(val)
            .on_change(move |s: &str| val.set(s.to_owned()))
    }
    pub(super) fn control(self, label: String, active: bool, click: impl Fn() + 'static) -> View {
        let c = self.c;
        row(7.)
            .justify_center()
            .h(px(36.))
            .px(px(12.))
            .flex_shrink_0()
            .rounded(px(8.))
            .border_1()
            .border_color(if active { c.accent } else { c.border })
            .bg(if active { c.selected } else { c.panel })
            .hover(|s| s.bg(if active { c.selected } else { c.raised }))
            .focus(|s| s.border_color(c.accent))
            .disabled_style(|s| s.opacity(0.45))
            .role(AccessibilityRole::Button)
            .label(label.clone())
            .tooltip(self.card().p(px(7.)).child(line(label, 12., c.text)))
            .cursor_pointer()
            .focusable(true)
            .on_press(click)
    }
    pub(super) fn button(self, label: String, click: impl Fn() + 'static) -> View {
        self.control(label.clone(), false, click)
            .child(line(label, 13., self.c.text))
    }
    pub(super) fn primary(self, label: String, click: impl Fn() + 'static) -> View {
        self.control(label.clone(), false, click)
            .bg(self.c.accent)
            .hover(|s| s.opacity(0.9).bg(self.c.accent))
            .child(line(label, 13., self.c.bg).font_weight(FontWeight::SEMIBOLD))
    }
    pub(super) fn icon_button(
        self,
        id: usize,
        label: String,
        active: bool,
        click: impl Fn() + 'static,
    ) -> View {
        self.control(label, active, click)
            .w(px(44.))
            .px(px(0.))
            .child(icon(
                id,
                if active { self.c.accent } else { self.c.muted },
                20.,
            ))
    }
}

impl Ui {
    pub(super) fn choice(
        self,
        label: String,
        items: Vec<String>,
        selected: usize,
        width: f32,
        select: impl Fn(usize, &str) + 'static,
    ) -> View {
        let anchor = element_ref();
        let open = signal(false);
        let c = self.c;
        let select = std::rc::Rc::new(select);
        let value = items.get(selected).cloned().unwrap_or_default();
        let trigger = self
            .control(format!("{label} · {value}"), false, move || {
                open.update(|b| *b = !*b)
            })
            .element_ref(&anchor)
            .bg(c.raised)
            .px(px(10.))
            .child(line(value, 13., c.text).flex_1())
            .child(icon(13, c.muted, 16.));
        view()
            .w(px(width))
            .flex_shrink_0()
            .child(trigger)
            .child(when(open, move || {
                let mut menu = self.card().p(px(4.)).gap(px(2.)).w(px(width.max(165.)));
                for (i, item) in items.iter().enumerate() {
                    let cb = select.clone();
                    let item = item.clone();
                    let value = item.clone();
                    menu = menu.child(
                        self.control(item.clone(), i == selected, move || {
                            open.set(false);
                            cb(i, &value)
                        })
                        .justify_start()
                        .child(
                            line(item, 13., if i == selected { c.accent } else { c.text }).flex_1(),
                        ),
                    );
                }
                overlay()
                    .anchor(&anchor)
                    .offset(px(4.))
                    .on_press_outside(move |_: &Point<Points>| open.set(false))
                    .on_cancel(move || open.set(false))
                    .child(
                        scroll()
                            .h(px((items.len() as f32 * 38. + 8.).min(self.height * 0.7)))
                            .child(menu),
                    )
            }))
    }
}
