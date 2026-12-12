use anvil_ui::progress;

use anvil_ui::{Button, Theme};
use gpui::{
    App, Bounds, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;
use progress::{Color, Progress, Size};

struct Demo {
    value: f32,
}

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
            .child(div().text_xl().child("Progress"))
            .child(
                Progress::new()
                    .label("Uploading")
                    .show_value(true)
                    .value(self.value),
            )
            .child(Progress::new().value(25.).color(Color::Default).size(Size::Sm))
            .child(Progress::new().value(100.).max(200.).show_value(true).label("Out of 200"))
            .child(Progress::new().value(60.).color(Color::Primary).size(Size::Md))
            .child(Progress::new().value(85.).color(Color::Danger).size(Size::Lg))
            .child(
                Button::new("add", "Add 10")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.value = (this.value + 10.) % 100.;
                        cx.notify();
                    })),
            )
    }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(420.), px(320.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Demo { value: 40. }),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
