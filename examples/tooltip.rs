use anvil_ui::tooltip;

use anvil_ui::{Button, Theme, button};
use gpui::{
    App, Bounds, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;
use tooltip::{Color, tooltip, tooltip_colored};

struct Demo;

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .gap_4()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().id("a").tooltip(tooltip("Copy to clipboard")).child(Button::new("copy", "Copy")))
            .child(
                div()
                    .id("b")
                    .tooltip(tooltip_colored("Save your work", Color::Primary))
                    .child(Button::new("save", "Save").color(button::Color::Primary)),
            )
            .child(
                div()
                    .id("c")
                    .tooltip(tooltip_colored("This cannot be undone", Color::Danger))
                    .child(Button::new("del", "Delete").color(button::Color::Danger)),
            )
    }
}

fn main() {
    application().run(|cx: &mut App| {
        anvil_ui::init(cx);
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(480.), px(240.)), cx);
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
