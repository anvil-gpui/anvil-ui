use anvil_ui::carousel;

use std::time::Duration;

use anvil_ui::Theme;
use carousel::{Carousel, CarouselEvent};
use gpui::{
    App, Bounds, Context, Entity, Window, WindowBounds, WindowOptions, div, linear_color_stop,
    linear_gradient, prelude::*, px, rgb, size,
};
use gpui_platform::application;

struct Demo {
    hero: Entity<Carousel>,
    tiles: Entity<Carousel>,
    shown: usize,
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
            .child(div().text_xl().child("Carousel"))
            .child(div().text_sm().text_color(theme.muted).child(format!("Hero slide {} (shown {})", self.hero.read(cx).index() + 1, self.shown + 1)))
            .child(self.hero.clone())
            .child(div().text_sm().text_color(theme.muted).child("2.5 per view"))
            .child(self.tiles.clone())
    }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(760.), px(720.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| {
                cx.new(|cx| {
                    let palette = [
                        (0x006fee, 0x7828c8),
                        (0xf31260, 0xf5a524),
                        (0x17c964, 0x006fee),
                        (0x7828c8, 0xf31260),
                        (0xf5a524, 0x17c964),
                    ];
                    let hero = cx.new(|cx| {
                        let mut c = Carousel::new(cx)
                            .height(px(220.))
                            .loop_(true)
                            .autoplay(Some(Duration::from_secs(4)));
                        for (i, (a, b)) in palette.into_iter().enumerate() {
                            c = c.slide(move |_, _| {
                                div()
                                    .size_full()
                                    .rounded_xl()
                                    .bg(linear_gradient(135., linear_color_stop(rgb(a), 0.), linear_color_stop(rgb(b), 1.)))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_3xl()
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(rgb(0xffffff))
                                    .child(format!("Card {}", i + 1))
                                    .into_any_element()
                            });
                        }
                        c
                    });
                    cx.subscribe(&hero, |this: &mut Demo, _, e: &CarouselEvent, cx| {
                        let CarouselEvent::Change(i) = e;
                        this.shown = *i;
                        cx.notify();
                    })
                    .detach();
                    let tiles = cx.new(|cx| {
                        let mut c = Carousel::new(cx).slides_per_view(2.5).gap(px(12.)).height(px(120.));
                        for i in 0..8 {
                            c = c.slide(move |_, _| {
                                div()
                                    .size_full()
                                    .rounded_xl()
                                    .bg(rgb(0x18181b))
                                    .border_1()
                                    .border_color(rgb(0x27272a))
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .justify_center()
                                    .gap_1()
                                    .child(div().text_lg().child(format!("Product {}", i + 1)))
                                    .child(div().text_sm().text_color(rgb(0xa1a1aa)).child(format!("${}.00", 10 + i * 5)))
                                    .into_any_element()
                            });
                        }
                        c
                    });
                    Demo { hero, tiles, shown: 0 }
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
