use anvil_ui::divider;

use anvil_ui::Theme;
use divider::Divider;
use gpui::{
    App, Bounds, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;

struct Demo;

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("Divider"))
            .child(div().child("Sign in with your work account."))
            .child(Divider::new())
            .child(div().child("Continue with your email."))
            .child(Divider::horizontal().label("or"))
            .child(div().child("Create an account with a password."))
            .child(
                div()
                    .h(px(40.))
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(div().child("Design"))
                    .child(Divider::vertical())
                    .child(div().child("Build"))
                    .child(Divider::vertical())
                    .child(div().child("Ship")),
            )
    }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(420.), px(380.)), cx);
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
