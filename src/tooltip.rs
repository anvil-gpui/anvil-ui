//! Tooltip in default, primary and danger colors.

use gpui::{
    AnyView, App, Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div,
    prelude::*,
};

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Color {
    #[default]
    Default,
    Primary,
    Danger,
}

/// The view GPUI shows on hover. Use `tooltip()` / `tooltip_colored()` instead of building it.
pub struct Tooltip {
    text: SharedString,
    color: Color,
}

impl Render for Tooltip {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = anvil_ui::Theme::of(cx);
        let (bg, fg, border) = match self.color {
            Color::Default => (theme.surface, theme.foreground, theme.border),
            Color::Primary => (theme.primary, theme.primary_foreground, theme.primary),
            Color::Danger => (theme.danger, theme.danger_foreground, theme.danger),
        };
        div()
            .px_2()
            .py_1()
            .rounded_lg()
            .border_1()
            .border_color(border)
            .bg(bg)
            .text_color(fg)
            .text_xs()
            .shadow_md()
            .child(self.text.clone())
    }
}

/// Builder for `.tooltip(...)` on any `Stateful<Div>` (needs `.id(..)`).
pub fn tooltip_colored(
    text: impl Into<SharedString>,
    color: Color,
) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let text = text.into();
    move |_, cx| cx.new(|_| Tooltip { text: text.clone(), color }).into()
}

/// Default-coloured tooltip builder.
pub fn tooltip(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    tooltip_colored(text, Color::Default)
}
