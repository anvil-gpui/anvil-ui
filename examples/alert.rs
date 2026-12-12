use anvil_ui::alert;

use alert::{Alert, Color, Variant};
use anvil_ui::{Button, Theme, button};
use gpui::{
    App, Bounds, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;

struct Demo {
    show: bool,
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let entity = cx.entity();
        let variants = [Variant::Flat, Variant::Solid, Variant::Bordered, Variant::Faded];
        let colors = [("Default", Color::Default), ("Primary", Color::Primary), ("Danger", Color::Danger)];

        let mut col = div().flex().flex_col().gap_3();
        for variant in variants {
            for (name, color) in colors {
                col = col.child(
                    Alert::new(format!("{name} alert"))
                        .description("A short description of what happened.")
                        .color(color)
                        .variant(variant),
                );
            }
        }

        div()
            .size_full()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .flex()
            .flex_col()
            .gap_4()
            .child(div().text_xl().child("Alert"))
            .child(col)
            .child(
                Alert::new("Connection lost")
                    .description("Changes are saved locally.")
                    .color(Color::Danger)
                    .variant(Variant::Solid)
                    .end(
                        Button::new("retry", "Retry")
                            .size(button::Size::Sm)
                            .color(button::Color::Danger)
                            .variant(button::Variant::Bordered),
                    ),
            )
            .child(Alert::new("No icon").icon(false).variant(Variant::Bordered).color(Color::Primary))
            .when(self.show, |d| {
                let e = entity.clone();
                d.child(
                    Alert::new("Update available")
                        .description("Restart to apply the new version.")
                        .color(Color::Primary)
                        .variant(Variant::Faded)
                        .id("update-close")
                        .on_close(move |_, cx| {
                            e.update(cx, |this, cx| {
                                this.show = false;
                                cx.notify();
                            })
                        }),
                )
            })
            .when(!self.show, |d| {
                d.child(Button::new("reopen", "Show closable alert").on_click(cx.listener(
                    |this, _, _, cx| {
                        this.show = true;
                        cx.notify();
                    },
                )))
            })
    }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(560.), px(1000.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Demo { show: true }),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
