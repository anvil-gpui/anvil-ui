//! Small non-interactive label pill.

use gpui::{
    App, FontWeight, Hsla, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window,
    div, transparent_black,
};

use anvil_ui::Theme;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Variant {
    #[default]
    Solid,
    Flat,
    Bordered,
    Dot,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Color {
    #[default]
    Default,
    Primary,
    Danger,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Size {
    Sm,
    #[default]
    Md,
    Lg,
}

#[derive(IntoElement)]
pub struct Badge {
    label: SharedString,
    variant: Variant,
    color: Color,
    size: Size,
}

impl Badge {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            variant: Variant::default(),
            color: Color::default(),
            size: Size::default(),
        }
    }

    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for Badge {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let (base, on_base): (Hsla, Hsla) = match self.color {
            Color::Default => (theme.default, theme.default_foreground),
            Color::Primary => (theme.primary, theme.primary_foreground),
            Color::Danger => (theme.danger, theme.danger_foreground),
        };
        let text_on_clear = if self.color == Color::Default { theme.foreground } else { base };

        let (bg, fg, border) = match self.variant {
            Variant::Solid => (base, on_base, transparent_black()),
            Variant::Flat => (base.opacity(0.2), text_on_clear, transparent_black()),
            Variant::Bordered => (transparent_black(), text_on_clear, base),
            Variant::Dot => (transparent_black(), theme.foreground, theme.default),
        };

        let el = div()
            .flex()
            .items_center()
            .gap_1()
            .rounded_full()
            .border_2()
            .border_color(border)
            .bg(bg)
            .text_color(fg)
            .font_weight(FontWeight::MEDIUM);

        let el = match self.size {
            Size::Sm => el.h_5().px_1p5().text_xs(),
            Size::Md => el.h_6().px_2().text_xs(),
            Size::Lg => el.h_7().px_2p5().text_sm(),
        };

        let el = if self.variant == Variant::Dot {
            el.child(div().size_2().rounded_full().bg(base))
        } else {
            el
        };
        el.child(self.label)
    }
}
