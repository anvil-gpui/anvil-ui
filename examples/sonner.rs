use std::time::Duration;

use anvil_ui::{Button, Theme};
use gpui::{
    App, Bounds, Context, Entity, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;

use anvil_ui::sonner;
use sonner::{Kind, Notice, Position, Sonner};

struct Demo {
    sonner: Entity<Sonner>,
}

impl Demo {
    fn push(&self, n: Notice, cx: &mut App) {
        self.sonner.update(cx, |s, cx| s.push(n, cx));
    }
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let positions = [
            ("Top right", Position::TopRight),
            ("Top center", Position::TopCenter),
            ("Bottom right", Position::BottomRight),
            ("Bottom center", Position::BottomCenter),
        ];
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("Sonner"))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .child(Button::new("d", "Default").on_click(cx.listener(|t, _, _, cx| {
                        t.push(Notice::new("Event created").description("Monday, 9:00 AM"), cx)
                    })))
                    .child(Button::new("s", "Success").on_click(cx.listener(|t, _, _, cx| {
                        t.push(Notice::new("Saved").kind(Kind::Success).duration(Duration::from_secs(3)).id("saved"), cx)
                    })))
                    .child(Button::new("e", "Error").on_click(cx.listener(|t, _, _, cx| {
                        { t.sonner.update(cx, |s, cx| s.dismiss("saved", cx)); t.push(Notice::new("Failed").description("Try again").kind(Kind::Error), cx) }
                    })))
                    .child(Button::new("a", "With action (Undo)").on_click(cx.listener(
                        |t, _, _, cx| {
                            t.push(Notice::new("Deleted").action("Undo", |_, _| {}), cx)
                        },
                    )))
                    .child(Button::new("p", "Promise").on_click(cx.listener(|t, _, _, cx| {
                        t.push(Notice::new("Uploading...").kind(Kind::Loading).id("promise"), cx);
                        let sonner = t.sonner.clone();
                        cx.spawn(async move |_, cx| {
                            cx.background_executor().timer(Duration::from_secs(2)).await;
                            sonner
                                .update(cx, |s, cx| {
                                    s.update(
                                        "promise",
                                        Notice::new("Uploaded").kind(Kind::Success),
                                        cx,
                                    )
                                })
                                ;
                        })
                        .detach();
                    }))),
            )
            .child(div().flex().flex_wrap().gap_2().children(positions.into_iter().map(
                |(label, p)| {
                    Button::new(label, label).on_click(cx.listener(move |t, _, _, cx| {
                        t.sonner.update(cx, |s, cx| s.set_position(p, cx))
                    }))
                },
            )))
            .child(self.sonner.clone())
    }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(640.), px(520.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| cx.new(|cx| Demo { sonner: cx.new(|_| Sonner::new().position(Position::BottomRight).max_visible(3)) }),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
