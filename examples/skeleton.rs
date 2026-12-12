use anvil_ui::skeleton;

use anvil_ui::button::{Color, Variant};
use anvil_ui::{Button, Theme};
use gpui::{
    App, Bounds, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;
use skeleton::Skeleton;

struct Demo {
    loaded: bool,
}

impl Demo {
    /// Placeholder shaped like the real card below it, so swapping them does not shift layout.
    fn card_placeholder(&self) -> impl IntoElement {
        div()
            .flex()
            .gap_3()
            .child(Skeleton::new("avatar").size(px(40.)).rounded_full())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(Skeleton::new("line-1").w(px(200.)).h(px(14.)).rounded_md())
                    .child(Skeleton::new("line-2").w(px(140.)).h(px(14.)).rounded_md()),
            )
    }
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let card = if self.loaded {
            div()
                .flex()
                .gap_3()
                .child(div().size(px(40.)).rounded_full().bg(theme.primary))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(div().font_weight(gpui::FontWeight::MEDIUM).child("Ada Lovelace"))
                        .child(div().text_sm().text_color(theme.muted).child("Analyst at Engines")),
                )
                .into_any_element()
        } else {
            self.card_placeholder().into_any_element()
        };

        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_6()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("Skeleton"))
            .child(card)
            .child(
                Skeleton::new("paragraph")
                    .loaded(self.loaded)
                    .w(px(320.))
                    .child(div().child("Real text that replaces the placeholder once loaded.")),
            )
            .child(Skeleton::new("block").w(px(320.)).h(px(120.)).rounded_xl())
            .child(
                Button::new("toggle", if self.loaded { "Reset" } else { "Load content" })
                    .variant(Variant::Solid)
                    .color(Color::Primary)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.loaded = !this.loaded;
                        cx.notify();
                    })),
            )
    }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(420.), px(520.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Demo { loaded: false }),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
