#[path = "../src/slider.rs"]
mod slider;

use anvil_ui::Theme;
use gpui::{App, Bounds, Context, Entity, Window, WindowBounds, WindowOptions, div, prelude::*, px, size};
use gpui_platform::application;
use slider::{Color, Size, Slider, SliderEvent};

struct Demo {
    a: Entity<Slider>,
    b: Entity<Slider>,
    c: Entity<Slider>,
    text: String,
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
            .child(div().text_xl().child("Slider"))
            .child(self.a.clone())
            .child(self.b.clone())
            .child(self.c.clone())
            .child(div().text_sm().text_color(theme.muted).child(self.text.clone()))
    }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(420.), px(380.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| {
                let a = cx.new(|cx| Slider::new(cx).min(0.).max(100.).step(1.).value(40.).label("Volume").show_value(true));
                let b = cx.new(|cx| {
                    Slider::new(cx).step(10.).value(30.).color(Color::Danger).size(Size::Lg).label("Danger (step 10)").show_value(true)
                });
                let c = cx.new(|cx| Slider::new(cx).color(Color::Default).value(60.).size(Size::Sm).disabled(true).label("Disabled"));
                cx.new(|cx| {
                    cx.subscribe(&a, |this: &mut Demo, _, SliderEvent::Change(v), cx| {
                        this.text = format!("Volume {}, danger {}", v, this.b.read(cx).get_value());
                        cx.notify();
                    })
                    .detach();
                    cx.subscribe(&b, |this: &mut Demo, _, SliderEvent::Change(v), cx| {
                        this.text = format!("Volume {}, danger {}", this.a.read(cx).get_value(), v);
                        cx.notify();
                    })
                    .detach();
                    Demo { a, b, c, text: "Volume 40, danger 30".into() }
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
