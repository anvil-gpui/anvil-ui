use anvil_ui::switch;

use anvil_ui::Theme;
use gpui::{
    App, Bounds, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;
use switch::{Color, Size, Switch};

struct Demo {
    on: [bool; 7],
}

impl Demo {
    fn sw(&self, cx: &mut Context<Self>, i: usize, label: &'static str, color: Color, size: Size) -> Switch {
        Switch::new(("sw", i))
            .label(label)
            .checked(self.on[i])
            .color(color)
            .size(size)
            .on_change(cx.listener(move |this, v: &bool, _, cx| {
                this.on[i] = *v;
                cx.notify();
            }))
    }
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        div()
            .size_full()
            .bg(theme.background)
            .text_color(theme.foreground)
            .p_6()
            .flex()
            .flex_col()
            .gap_4()
            .child(self.sw(cx, 0, "Default", Color::Default, Size::Md))
            .child(self.sw(cx, 1, "Primary", Color::Primary, Size::Md))
            .child(self.sw(cx, 2, "Danger", Color::Danger, Size::Md))
            .child(self.sw(cx, 3, "Small", Color::Primary, Size::Sm))
            .child(self.sw(cx, 4, "Medium", Color::Primary, Size::Md))
            .child(self.sw(cx, 5, "Large", Color::Primary, Size::Lg))
            .child(self.sw(cx, 6, "Disabled", Color::Primary, Size::Md).disabled(true))
    }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(360.0), px(420.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Demo { on: [true, true, false, true, false, true, true] }),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
