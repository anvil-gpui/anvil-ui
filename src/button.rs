//! Button with solid, bordered, flat and ghost variants, three colors, three sizes and an optional tooltip.

use gpui::{
    AnyView, App, ClickEvent, ElementId, Hsla, IntoElement, ParentElement, RenderOnce, SharedString,
    Styled, Window, div, prelude::*, transparent_black,
};

use crate::Theme;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Variant {
    #[default]
    Solid,
    Bordered,
    Flat,
    Ghost,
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

type TooltipBuilder = Box<dyn Fn(&mut Window, &mut App) -> AnyView + 'static>;
type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    variant: Variant,
    color: Color,
    size: Size,
    disabled: bool,
    on_click: Option<ClickHandler>,
    tooltip: Option<TooltipBuilder>,
}

impl Button {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            variant: Variant::default(),
            color: Color::default(),
            size: Size::default(),
            disabled: false,
            on_click: None,
            tooltip: None,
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

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Show a tooltip on hover, e.g. `.tooltip(anvil_ui::tooltip::tooltip("Save"))`.
    pub fn tooltip(mut self, f: impl Fn(&mut Window, &mut App) -> AnyView + 'static) -> Self {
        self.tooltip = Some(Box::new(f));
        self
    }

    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }
}

impl RenderOnce for Button {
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
            Variant::Bordered => (transparent_black(), text_on_clear, base),
            Variant::Flat => (base.opacity(0.2), text_on_clear, transparent_black()),
            Variant::Ghost => (transparent_black(), text_on_clear, transparent_black()),
        };
        let hover_bg = match self.variant {
            Variant::Solid => base.opacity(0.85),
            Variant::Flat => base.opacity(0.3),
            Variant::Bordered | Variant::Ghost => base.opacity(0.15),
        };

        let el = div()
            .id(self.id)
            .flex()
            .items_center()
            .justify_center()
            .border_2()
            .border_color(border)
            .bg(bg)
            .text_color(fg)
            .font_weight(gpui::FontWeight::MEDIUM)
            .child(self.label);

        let el = match self.size {
            Size::Sm => el.h_8().px_3().text_xs().rounded_lg(),
            Size::Md => el.h_10().px_4().text_sm().rounded_xl(),
            Size::Lg => el.h_12().px_6().text_base().rounded_xl(),
        };

        let el = match self.tooltip {
            Some(t) => el.tooltip(t),
            None => el,
        };

        if self.disabled {
            return el.opacity(0.5).cursor_not_allowed();
        }

        let el = el.cursor_pointer().hover(move |s| s.bg(hover_bg));
        match self.on_click {
            Some(f) => el.on_click(f),
            None => el,
        }
    }
}
