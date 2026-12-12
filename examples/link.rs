use anvil_ui::link;

use anvil_ui::Theme;
use gpui::{
    AnyElement, App, Bounds, ClickEvent, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px,
    size,
};
use gpui_platform::application;
use link::{Color, Link, Size, Underline};

struct Demo {
    clicks: u32,
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let colours: Vec<AnyElement> = [("Default", Color::Default), ("Primary", Color::Primary), ("Danger", Color::Danger)]
            .into_iter()
            .enumerate()
            .map(|(i, (label, c))| Link::new(("colour", i), label).color(c).into_any_element())
            .collect();
        let sizes: Vec<AnyElement> = [("Small", Size::Sm), ("Medium", Size::Md), ("Large", Size::Lg)]
            .into_iter()
            .enumerate()
            .map(|(i, (label, s))| Link::new(("size", i), label).size(s).into_any_element())
            .collect();
        let unders: Vec<AnyElement> = [("No underline", Underline::None), ("Underline on hover", Underline::Hover), ("Always underlined", Underline::Always)]
            .into_iter()
            .enumerate()
            .map(|(i, (label, u))| Link::new(("under", i), label).underline(u).into_any_element())
            .collect();
        let others = vec![
            Link::new("github", "anvil-ui on GitHub")
                .href("https://github.com/anvil-gpui/anvil-ui")
                .external(true)
                .into_any_element(),
            Link::new("counter", format!("Clicked {} times", self.clicks))
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.clicks += 1;
                    cx.notify();
                }))
                .into_any_element(),
            Link::new("disabled", "Disabled").disabled(true).into_any_element(),
        ];

        let section = |title: &'static str| div().text_sm().text_color(theme.muted).child(title);
        let row = |items: Vec<AnyElement>| div().flex().flex_wrap().gap_4().children(items);

        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("Link"))
            .child(section("Colour"))
            .child(row(colours))
            .child(section("Size"))
            .child(row(sizes))
            .child(section("Underline"))
            .child(row(unders))
            .child(section("Other"))
            .child(row(others))
    }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(560.), px(480.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Demo { clicks: 0 }),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
