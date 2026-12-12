use anvil_ui::badge;

use anvil_ui::Theme;
use badge::{Badge, Color, Size, Variant};
use gpui::{App, Bounds, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px, size};
use gpui_platform::application;

struct Showcase;

impl Render for Showcase {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let variants = [
            ("Solid", Variant::Solid),
            ("Flat", Variant::Flat),
            ("Bordered", Variant::Bordered),
            ("Dot", Variant::Dot),
        ];
        let colors = [
            ("Default", Color::Default),
            ("Primary", Color::Primary),
            ("Danger", Color::Danger),
        ];

        let rows = variants.into_iter().map(|(name, variant)| {
            div()
                .flex()
                .items_center()
                .gap_4()
                .child(div().w(px(80.)).text_sm().text_color(theme.muted).child(name))
                .children(
                    colors
                        .into_iter()
                        .map(move |(label, color)| Badge::new(label).variant(variant).color(color)),
                )
        });

        let sizes = div()
            .flex()
            .items_center()
            .gap_4()
            .child(Badge::new("Small").size(Size::Sm).color(Color::Primary))
            .child(Badge::new("Medium").size(Size::Md).color(Color::Primary))
            .child(Badge::new("Large").size(Size::Lg).color(Color::Primary));

        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("Badge"))
            .children(rows)
            .child(sizes)
    }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(640.), px(400.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Showcase),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
