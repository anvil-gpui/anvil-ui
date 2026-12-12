use anvil_ui::{
    Button, Theme,
    button::{Color, Size, Variant},
};
use gpui::{
    App, Bounds, Context, SharedString, Window, WindowBounds, WindowOptions, div, prelude::*, px,
    size,
};
use gpui_platform::application;

struct Demo {
    clicks: usize,
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let row = |variant: Variant| {
            div().flex().gap_3().items_center().children(
                [Color::Default, Color::Primary, Color::Danger]
                    .into_iter()
                    .enumerate()
                    .map(move |(i, color)| {
                        let name = ["Default", "Primary", "Danger"][i];
                        Button::new(SharedString::from(format!("{name}-{}", variant as u8)), name)
                            .variant(variant)
                            .color(color)
                    }),
            )
        };

        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("Anvil UI · Button"))
            .child(row(Variant::Solid))
            .child(row(Variant::Bordered))
            .child(row(Variant::Flat))
            .child(row(Variant::Ghost))
            .child(
                div()
                    .flex()
                    .gap_3()
                    .items_center()
                    .child(Button::new("sm", "Small").size(Size::Sm).color(Color::Primary))
                    .child(Button::new("md", "Medium").color(Color::Primary))
                    .child(Button::new("lg", "Large").size(Size::Lg).color(Color::Primary))
                    .child(Button::new("off", "Disabled").disabled(true)),
            )
            .child(
                div().flex().gap_3().items_center().child(
                    Button::new("count", "Click me").color(Color::Primary).on_click(
                        cx.listener(|this, _, _, cx| {
                            this.clicks += 1;
                            cx.notify();
                        }),
                    ),
                )
                .child(format!("Clicked {} times", self.clicks)),
            )
    }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(640.), px(460.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Demo { clicks: 0 }),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
