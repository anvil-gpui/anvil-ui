use anvil_ui::popover;

use anvil_ui::{Button, Theme};
use gpui::{
    App, Bounds, Context, Entity, WeakEntity, Window, WindowBounds, WindowOptions, div,
    prelude::*, px, size,
};
use gpui_platform::application;
use popover::{Placement, Popover};

struct Demo {
    popovers: Vec<Entity<Popover>>,
}

fn info(title: &'static str) -> impl Fn(&mut Window, &mut App) -> gpui::AnyElement {
    move |_, cx| {
        let theme = Theme::of(cx);
        div()
            .w(px(200.))
            .flex()
            .flex_col()
            .gap_1()
            .child(div().font_weight(gpui::FontWeight::SEMIBOLD).child(title))
            .child(div().text_sm().text_color(theme.muted).child("Popovers hold arbitrary content."))
            .into_any_element()
    }
}

impl Demo {
    fn new(cx: &mut Context<Self>) -> Self {
        let mut popovers = Vec::new();
        for (i, (label, placement)) in
            [("Bottom", Placement::Bottom), ("Top", Placement::Top), ("Right", Placement::Right)]
                .into_iter()
                .enumerate()
        {
            popovers.push(cx.new(|cx| {
                Popover::new(cx)
                    .placement(placement)
                    .trigger(move |_, _| Button::new(("t", i), label).into_any_element())
                    .content(info(label))
            }));
        }
        // content with a button that closes the popover through a weak handle
        let closer = cx.new(|cx| {
            let weak: WeakEntity<Popover> = cx.weak_entity();
            Popover::new(cx)
                .trigger(|_, _| Button::new("t-close", "With close button").into_any_element())
                .content(move |_, _| {
                    let weak = weak.clone();
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child("Click to dismiss")
                        .child(Button::new("close", "Close").on_click(move |_, _, cx| {
                            weak.update(cx, |p, cx| p.set_open(false, cx)).ok();
                        }))
                        .into_any_element()
                })
        });
        popovers.push(closer);
        Self { popovers }
    }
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
            .child(div().text_xl().child("Popover"))
            .child(div().pt_16().flex().gap_4().children(self.popovers.clone()))
    }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(720.), px(420.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(Demo::new),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
