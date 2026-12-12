use anvil_ui::avatar;

use anvil_ui::Theme;
use avatar::{Avatar, AvatarGroup, Color, Size};
use gpui::{
    App, Bounds, Context, Render, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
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
            .gap_6()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("Avatar"))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(Avatar::new("Ada Lovelace").size(Size::Sm))
                    .child(Avatar::new("Ada Lovelace").size(Size::Md))
                    .child(Avatar::new("Ada Lovelace").size(Size::Lg)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(Avatar::new("Grace Hopper").color(Color::Default))
                    .child(Avatar::new("Grace Hopper").color(Color::Primary))
                    .child(Avatar::new("Grace Hopper").color(Color::Danger)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(Avatar::new("Alan Turing").bordered(true))
                    .child(Avatar::new("Alan Turing").color(Color::Primary).bordered(true))
                    .child(Avatar::new("Alan Turing").color(Color::Danger).bordered(true)),
            )
            .child(
                AvatarGroup::new()
                    .child(Avatar::new("Linus Torvalds"))
                    .child(Avatar::new("Margaret Hamilton").color(Color::Primary))
                    .child(Avatar::new("Donald Knuth").color(Color::Danger))
                    .child(Avatar::new("Barbara Liskov")),
            )
    }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(460.), px(420.)), cx);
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
