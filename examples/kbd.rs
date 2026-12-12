use anvil_ui::kbd;

use anvil_ui::{Button, Theme};
use gpui::{
    App, Bounds, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;
use kbd::Kbd;

struct Demo {
    presses: u32,
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let shortcuts: Vec<(&str, Kbd)> = vec![
            ("Single key", Kbd::new(["escape"])),
            ("Command palette", Kbd::new(["ctrl", "shift", "p"])),
            ("Arrows", Kbd::new(["up", "down", "left", "right"])),
            ("Confirm", Kbd::new(["enter"])),
            ("Secondary + S (platform modifier)", Kbd::secondary("s")),
            ("Secondary + Z", Kbd::secondary("z")),
        ];
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("Kbd"))
            .children(shortcuts.into_iter().map(|(label, kbd)| {
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(div().text_sm().text_color(theme.muted).child(label))
                    .child(kbd)
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        Button::new("press", "Press save")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.presses += 1;
                                cx.notify();
                            })),
                    )
                    .child(Kbd::secondary("s"))
                    .child(div().text_sm().child(format!("pressed {} times", self.presses))),
            )
    }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(480.), px(420.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Demo { presses: 0 }),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
