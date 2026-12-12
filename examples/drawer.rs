use anvil_ui::{Button, Theme};
use gpui::{App, Bounds, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px, size};
use gpui_platform::application;

use anvil_ui::drawer;
use drawer::{Drawer, Placement, Size};

struct Demo {
    open: Option<Placement>,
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
            .child(div().text_xl().child("Drawer"))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(Button::new("r", "Open right").on_click(cx.listener(|t, _, _, cx| {
                        t.open = Some(Placement::Right);
                        cx.notify();
                    })))
                    .child(Button::new("l", "Open left").on_click(cx.listener(|t, _, _, cx| {
                        t.open = Some(Placement::Left);
                        cx.notify();
                    })))
                    .child(Button::new("t", "Open top (lg)").on_click(cx.listener(|t, _, _, cx| {
                        t.open = Some(Placement::Top);
                        cx.notify();
                    })))
                    .child(Button::new("b", "Open bottom (full)").on_click(cx.listener(|t, _, _, cx| {
                        t.open = Some(Placement::Bottom);
                        cx.notify();
                    }))),
            )
            .children(self.open.map(|p| {
                let close = cx.listener(|t, _, _, cx| {
                    t.open = None;
                    cx.notify();
                });
                let entity = cx.entity();
                Drawer::new("drawer")
                    .placement(p)
                    .size(match p {
                        Placement::Left => Size::Sm,
                        Placement::Top => Size::Lg,
                        Placement::Bottom => Size::Full,
                        Placement::Right => Size::Md,
                    })
                    .title("Settings")
                    .on_close(move |_, cx| {
                        entity.update(cx, |t, cx| {
                            t.open = None;
                            cx.notify();
                        })
                    })
                    .child("Drawer body text goes here.")
                    .footer(Button::new("done", "Close").on_click(close))
            }))
    }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(720.), px(480.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Demo { open: None }),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
