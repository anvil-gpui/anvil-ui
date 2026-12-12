use anvil_ui::card;

use anvil_ui::{
    Button, Theme,
    button::{Color, Variant},
};
use card::Card;
use gpui::{
    App, Bounds, Context, FontWeight, Window, WindowBounds, WindowOptions, div, prelude::*, px,
    size,
};
use gpui_platform::application;

struct Demo;

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);

        let header = div()
            .flex()
            .flex_col()
            .child(div().font_weight(FontWeight::SEMIBOLD).child("Create project"))
            .child(div().text_sm().text_color(theme.muted).child("Deploy in one click."));

        let footer = div()
            .flex()
            .gap_2()
            .child(Button::new("cancel", "Cancel").variant(Variant::Bordered))
            .child(Button::new("save", "Save").color(Color::Primary));

        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_6()
            .items_center()
            .justify_center()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(
                Card::new()
                    .width(px(360.))
                    .header(header)
                    .child(div().text_sm().child("Projects group your services and share settings."))
                    .footer(footer),
            )
            .child(
                Card::new()
                    .width(px(360.))
                    .shadow(false)
                    .bordered(true)
                    .child(div().text_sm().child("A bordered card without shadow.")),
            )
    }
}

fn main() {
    application().run(|cx: &mut App| {
        anvil_ui::init(cx);
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(480.), px(480.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Demo),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
