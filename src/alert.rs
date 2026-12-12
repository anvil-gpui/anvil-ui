//! Inline message box: a title, an optional description, an optional trailing element and a close button.

use gpui::{
    AnyElement, App, ElementId, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString,
    Styled, Window, div, prelude::*, px, transparent_black,
};

use anvil_ui::Theme;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Variant {
    #[default]
    Flat,
    Solid,
    Bordered,
    Faded,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Color {
    #[default]
    Default,
    Primary,
    Danger,
}

type CloseHandler = Box<dyn Fn(&mut Window, &mut App) + 'static>;

/// Stateless: the parent decides whether to render it and what `on_close` does.
// ponytail: no auto-dismiss, no title/description truncation, no ARIA role.
#[derive(IntoElement)]
pub struct Alert {
    title: SharedString,
    description: Option<SharedString>,
    color: Color,
    variant: Variant,
    icon: bool,
    end: Option<AnyElement>,
    close_id: ElementId,
    on_close: Option<CloseHandler>,
}

impl Alert {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            color: Color::default(),
            variant: Variant::default(),
            icon: true,
            end: None,
            close_id: "alert-close".into(),
            on_close: None,
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    pub fn icon(mut self, icon: bool) -> Self {
        self.icon = icon;
        self
    }

    /// Trailing element, e.g. a `Button`.
    pub fn end(mut self, end: impl IntoElement) -> Self {
        self.end = Some(end.into_any_element());
        self
    }

    /// Id of the close button. Only needed when several closable alerts share a view.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.close_id = id.into();
        self
    }

    /// Shows a small "×" at the top-right; called on click.
    pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Box::new(f));
        self
    }
}

impl RenderOnce for Alert {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let (base, on_base) = match self.color {
            Color::Default => (theme.default, theme.default_foreground),
            Color::Primary => (theme.primary, theme.primary_foreground),
            Color::Danger => (theme.danger, theme.danger_foreground),
        };
        let text_on_clear = if self.color == Color::Default { theme.foreground } else { base };

        // (background, border, title colour, description colour, icon badge bg, icon glyph colour)
        let (bg, border, title_c, desc_c, icon_bg, icon_fg) = match self.variant {
            Variant::Flat => (
                base.opacity(0.15),
                transparent_black(),
                text_on_clear,
                theme.muted,
                base.opacity(0.2),
                text_on_clear,
            ),
            Variant::Solid => (
                base,
                transparent_black(),
                on_base,
                on_base.opacity(0.8),
                on_base.opacity(0.2),
                on_base,
            ),
            Variant::Bordered => (
                transparent_black(),
                base,
                text_on_clear,
                theme.muted,
                base.opacity(0.2),
                text_on_clear,
            ),
            Variant::Faded => (
                theme.default.opacity(0.2),
                theme.default,
                text_on_clear,
                theme.muted,
                base.opacity(0.2),
                text_on_clear,
            ),
        };

        let icon = self.icon.then(|| {
            let glyph = if self.color == Color::Danger { "!" } else { "i" };
            div()
                .flex()
                .items_center()
                .justify_center()
                .flex_none()
                .size(px(24.))
                .rounded_full()
                .bg(icon_bg)
                .text_color(icon_fg)
                .text_sm()
                .font_weight(FontWeight::BOLD)
                .child(glyph)
        });

        let text = div()
            .flex_1()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(title_c)
                    .child(self.title),
            )
            .children(self.description.map(|d| div().text_sm().text_color(desc_c).child(d)));

        let close = self.on_close.map(|f| {
            div()
                .id(self.close_id)
                .flex()
                .items_center()
                .justify_center()
                .flex_none()
                .size_6()
                .rounded_full()
                .cursor_pointer()
                .text_color(desc_c)
                .hover(move |s| s.bg(title_c.opacity(0.1)))
                .on_click(move |_, w, cx| f(w, cx))
                .child("×")
        });

        div()
            .flex()
            .items_start()
            .gap_3()
            .p_3()
            .rounded_xl()
            .w_full()
            .border_2()
            .border_color(border)
            .bg(bg)
            .children(icon)
            .child(text)
            .children(self.end)
            .children(close)
    }
}
