use anvil_ui::radio;

use anvil_ui::Theme;
use gpui::{
    App, Bounds, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;
use radio::{Color, Orientation, RadioGroup, Size};

struct Demo {
    plan: Option<usize>,
    size: Option<usize>,
}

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
            .child(div().text_xl().child("Radio"))
            .child(
                RadioGroup::new("plan")
                    .label("Plan")
                    .option_with_description("Free", "For hobby projects")
                    .option_with_description("Pro", "For small teams")
                    .option_with_description("Enterprise", "Custom limits")
                    .selected(self.plan)
                    .on_change(cx.listener(|this, i: &usize, _, cx| {
                        this.plan = Some(*i);
                        cx.notify();
                    })),
            )
            .child(
                RadioGroup::new("size")
                    .label("Size (horizontal, danger)")
                    .orientation(Orientation::Horizontal)
                    .color(Color::Danger)
                    .size(Size::Lg)
                    .option("S")
                    .option("M")
                    .option("L")
                    .selected(self.size)
                    .on_change(cx.listener(|this, i: &usize, _, cx| {
                        this.size = Some(*i);
                        cx.notify();
                    })),
            )
            .child(
                RadioGroup::new("off")
                    .color(Color::Default)
                    .label("Disabled")
                    .size(Size::Sm)
                    .option("One")
                    .option("Two")
                    .selected(Some(1))
                    .disabled(true),
            )
    }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(420.), px(560.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Demo { plan: Some(1), size: None }),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
