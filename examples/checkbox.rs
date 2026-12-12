use anvil_ui::checkbox;

use anvil_ui::Theme;
use checkbox::{Checkbox, Color, Size};
use gpui::{
    App, Bounds, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;

struct Demo {
    on: [bool; 8],
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let items = [
            ("Default", Color::Default, Size::Md, false),
            ("Primary", Color::Primary, Size::Md, false),
            ("Danger", Color::Danger, Size::Md, false),
            ("Small", Color::Primary, Size::Sm, false),
            ("Medium", Color::Primary, Size::Md, false),
            ("Large", Color::Primary, Size::Lg, false),
            ("Disabled", Color::Primary, Size::Md, true),
            ("Disabled checked", Color::Primary, Size::Md, true),
        ];
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("Checkbox"))
            .children(items.into_iter().enumerate().map(|(i, (label, color, size, disabled))| {
                Checkbox::new(("cb", i))
                    .label(label)
                    .color(color)
                    .size(size)
                    .disabled(disabled)
                    .checked(self.on[i])
                    .on_change(cx.listener(move |this, v: &bool, _, cx| {
                        this.on[i] = *v;
                        cx.notify();
                    }))
            }))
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
            |_, cx| cx.new(|_| Demo { on: [false, true, true, true, true, true, false, true] }),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
