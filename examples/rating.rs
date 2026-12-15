//! Rating demo: interactive half-star rating, read-only display, 10-count small.
use anvil_ui::rating::{Rating, RatingEvent, Size};
use anvil_ui::Theme;
use gpui::{
    App, Bounds, Context, Entity, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;

struct Demo {
    live: Entity<Rating>,
    value: f32,
    read_only: Entity<Rating>,
    small: Entity<Rating>,
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_5()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("Rating"))
            .child(self.live.clone())
            .child(div().text_sm().text_color(theme.muted).child(format!("Value: {}", self.value)))
            .child(div().text_lg().child("Read-only 3.5"))
            .child(self.read_only.clone())
            .child(div().text_lg().child("10 stars, small"))
            .child(self.small.clone())
    }
}

fn main() {
    application().run(|cx: &mut App| {
        anvil_ui::init(cx);
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(520.), px(420.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| {
                cx.new(|cx| {
                    let live = cx.new(|cx| Rating::new(cx).fractions(2).size(Size::Lg).value(2.5));
                    cx.subscribe(&live, |this: &mut Demo, _, e: &RatingEvent, cx| {
                        let RatingEvent::Change(v) = e;
                        this.value = *v;
                        cx.notify();
                    })
                    .detach();
                    Demo {
                        live,
                        value: 2.5,
                        read_only: cx.new(|cx| Rating::new(cx).value(3.5).fractions(2).read_only(true)),
                        small: cx.new(|cx| Rating::new(cx).count(10).size(Size::Sm).value(7.)),
                    }
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
