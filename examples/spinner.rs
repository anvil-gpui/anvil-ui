#[path = "../src/spinner.rs"]
mod spinner;

use anvil_ui::Theme;
use gpui::{
    App, Bounds, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;
use spinner::{Color, Size, Spinner};

struct Demo;

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_8()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("Spinner"))
            .child(
                div()
                    .flex()
                    .gap_8()
                    .items_end()
                    .child(Spinner::new("sm").size(Size::Sm))
                    .child(Spinner::new("md").size(Size::Md))
                    .child(Spinner::new("lg").size(Size::Lg).label("Loading")),
            )
            .child(
                div()
                    .flex()
                    .gap_8()
                    .items_end()
                    .child(Spinner::new("primary").color(Color::Primary))
                    .child(Spinner::new("default").color(Color::Default))
                    .child(Spinner::new("danger").color(Color::Danger)),
            )
    }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(520.), px(360.)), cx);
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
