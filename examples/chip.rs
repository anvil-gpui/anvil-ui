use anvil_ui::chip;

use chip::{Chip, Color, Size, Variant};

use anvil_ui::Theme;
use gpui::{
    App, Bounds, ClickEvent, Context, SharedString, Window, WindowBounds, WindowOptions, div,
    prelude::*, px, size,
};
use gpui_platform::application;

struct Demo {
    filters: Vec<bool>,
    tags: Vec<SharedString>,
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let view = cx.entity();

        let variants = [
            ("Solid", Variant::Solid),
            ("Flat", Variant::Flat),
            ("Bordered", Variant::Bordered),
            ("Dot", Variant::Dot),
        ];
        let colors = [("Default", Color::Default), ("Primary", Color::Primary), ("Danger", Color::Danger)];
        let sizes = [("Small", Size::Sm), ("Medium", Size::Md), ("Large", Size::Lg)];

        let filter_names = ["Rust", "Gaming", "Music"];
        let filters = self.filters.clone();

        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("Chip"))
            .child(
                div().flex().flex_wrap().gap_2().children(variants.into_iter().map(|(label, v)| {
                    Chip::new(label, label).variant(v).color(Color::Primary)
                })),
            )
            .child(
                div().flex().flex_wrap().gap_2().children(colors.into_iter().map(|(label, c)| {
                    Chip::new(label, label).variant(Variant::Flat).color(c)
                })),
            )
            .child(
                div().flex().flex_wrap().items_center().gap_2().children(sizes.into_iter().map(
                    |(label, s)| Chip::new(label, label).color(Color::Primary).size(s),
                )),
            )
            .child(
                div().flex().flex_wrap().gap_2().child(
                    Chip::new("start", "Alice")
                        .color(Color::Primary)
                        .start(div().size_4().rounded_full().bg(theme.background)),
                ),
            )
            .child(div().text_sm().text_color(theme.muted).child("Filters"))
            .child(
                div().flex().flex_wrap().gap_2().children(filter_names.into_iter().enumerate().map(
                    |(i, label)| {
                        Chip::new(("filter", i), label)
                            .variant(Variant::Bordered)
                            .color(Color::Primary)
                            .selected(filters[i])
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.filters[i] = !this.filters[i];
                                cx.notify();
                            }))
                    },
                )),
            )
            .child(div().text_sm().text_color(theme.muted).child("Closable (click × to remove)"))
            .child(
                div().flex().flex_wrap().gap_2().children(self.tags.iter().enumerate().map(
                    |(i, tag)| {
                        let view = view.clone();
                        Chip::new(("tag", i), tag.clone())
                            .color(Color::Primary)
                            .on_close(move |_, cx| {
                                view.update(cx, |this, cx| {
                                    this.tags.remove(i);
                                    cx.notify();
                                });
                            })
                    },
                )),
            )
            .child(div().text_sm().text_color(theme.muted).child("Disabled"))
            .child(
                div().flex().gap_2().child(Chip::new("dis", "Locked").color(Color::Danger).disabled(true)),
            )
    }
}

fn main() {
    application().run(|cx: &mut App| {
        anvil_ui::init(cx);
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(520.), px(560.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| {
                cx.new(|_| Demo {
                    filters: vec![true, false, false],
                    tags: vec!["Rust".into(), "GPUI".into(), "Anvil".into()],
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
