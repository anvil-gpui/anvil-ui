use anvil_ui::{Button, Theme, button::Color};
use gpui::{
    App, Bounds, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;

use anvil_ui::modal;
use modal::Modal;

struct Demo {
    open: bool,
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let close_fn = cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
            this.open = false;
            cx.notify();
        });
        let entity = cx.entity();
        div()
            .size_full()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().child(Button::new("open", "Open modal").color(Color::Primary).on_click(
                cx.listener(|this, _, _, cx| {
                    this.open = true;
                    cx.notify();
                }),
            )))
            .when(self.open, |d| {
                let e1 = entity.clone();
                d.child(
                    Modal::new("m")
                        .size(modal::Size::Lg)
                        .title("Confirm action")
                        .on_close(move |_, cx| {
                            e1.update(cx, |this, cx| {
                                this.open = false;
                                cx.notify();
                            })
                        })
                        .child("Are you sure you want to continue? This dialog sits above everything.")
                        .footer(
                            div()
                                .flex()
                                .gap_2()
                                .child(
                                    Button::new("cancel", "Cancel")
                                        .variant(anvil_ui::button::Variant::Flat)
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.open = false;
                                            cx.notify();
                                        })),
                                )
                                .child(
                                    Button::new("confirm", "Confirm")
                                        .color(Color::Primary)
                                        .on_click(close_fn),
                                ),
                        ),
                )
            })
    }
}

fn main() {
    application().run(|cx: &mut App| {
        anvil_ui::init(cx);
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(800.), px(500.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Demo { open: false }),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
