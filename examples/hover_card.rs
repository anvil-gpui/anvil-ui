//! HoverCard demo: profile card on an @-link, plus a Top card with a short delay.
use std::time::Duration;

use anvil_ui::avatar::{Avatar, Size};
use anvil_ui::hover_card::HoverCard;
use anvil_ui::popover::Placement;
use anvil_ui::Theme;
use gpui::{
    App, Bounds, Context, Entity, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;

struct Demo {
    profile: Entity<HoverCard>,
    quick: Entity<HoverCard>,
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
            .pt(px(160.))
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("HoverCard"))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child("Built by")
                    .child(self.profile.clone()),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child("Top placement, 150ms delay:")
                    .child(self.quick.clone()),
            )
    }
}

fn link(text: &'static str, color: gpui::Hsla) -> gpui::AnyElement {
    div().text_color(color).cursor_pointer().underline().child(text).into_any_element()
}

fn main() {
    application().run(|cx: &mut App| {
        anvil_ui::init(cx);
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(560.), px(480.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| {
                cx.new(|cx| {
                    let primary = Theme::of(cx).primary;
                    let muted = Theme::of(cx).muted;
                    let profile = cx.new(|cx| {
                        HoverCard::new(cx)
                            .trigger(move |_, _| link("@anvil-gpui", primary))
                            .content(move |_, _| {
                                div()
                                    .flex()
                                    .gap_3()
                                    .child(Avatar::new("Anvil UI").size(Size::Lg))
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col().flex_1().min_w_0()
                                            .gap_1()
                                            .child(div().font_weight(gpui::FontWeight::SEMIBOLD).child("@anvil-gpui"))
                                            .child(div().text_sm().child("HeroUI-inspired components for GPUI, in Rust."))
                                            .child(div().text_xs().text_color(muted).child("Joined December 2026")),
                                    )
                                    .into_any_element()
                            })
                    });
                    let quick = cx.new(|cx| {
                        HoverCard::new(cx)
                            .placement(Placement::Top)
                            .open_delay(Duration::from_millis(150))
                            .close_delay(Duration::from_millis(150))
                            .width(px(220.))
                            .trigger(move |_, _| link("hover me", primary))
                            .content(|_, _| div().text_sm().child("Opens fast, above the trigger.").into_any_element())
                    });
                    Demo { profile, quick }
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
