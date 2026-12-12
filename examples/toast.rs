#[path = "../src/toast.rs"]
mod toast;

use anvil_ui::{Button, Theme};
use gpui::{
    App, Bounds, Context, Entity, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;
use toast::{Color, Toast, Toaster};

struct Demo {
    toaster: Entity<Toaster>,
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let btn = |id: &'static str, label: &'static str, color: Color, cx: &mut Context<Self>| {
            Button::new(id, label).on_click(cx.listener(move |this, _, _, cx| {
                this.toaster.update(cx, |t, cx| {
                    t.push(Toast::new(label).description("Your changes are live.").color(color), cx)
                });
            }))
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("Toast"))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(btn("t-default", "Default", Color::Default, cx))
                    .child(btn("t-primary", "Primary", Color::Primary, cx))
                    .child(btn("t-danger", "Danger", Color::Danger, cx)),
            )
            .child(self.toaster.clone())
    }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(520.), px(420.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|cx| Demo { toaster: cx.new(|_| Toaster::new()) }),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
