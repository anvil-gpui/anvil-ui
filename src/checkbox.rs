//! Checkbox in default, primary and danger colors and three sizes.

use gpui::{
    App, ElementId, Hsla, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window,
    div, prelude::*, px, transparent_black,
};

use anvil_ui::Theme;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Color {
    Default,
    #[default]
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

type ChangeHandler = Box<dyn Fn(&bool, &mut Window, &mut App) + 'static>;

// ponytail: no indeterminate state, no keyboard focus/space-to-toggle; check is a text glyph.
#[derive(IntoElement)]
pub struct Checkbox {
    id: ElementId,
    label: Option<SharedString>,
    checked: bool,
    color: Color,
    size: Size,
    disabled: bool,
    on_change: Option<ChangeHandler>,
}

impl Checkbox {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            checked: false,
            color: Color::default(),
            size: Size::default(),
            disabled: false,
            on_change: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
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

    /// Called with the NEW checked value.
    pub fn on_change(mut self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Box::new(f));
        self
    }
}

impl RenderOnce for Checkbox {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let (fill, on_fill): (Hsla, Hsla) = match self.color {
            Color::Default => (theme.foreground, theme.background),
            Color::Primary => (theme.primary, theme.primary_foreground),
            Color::Danger => (theme.danger, theme.danger_foreground),
        };
        let (bg, border) = if self.checked { (fill, fill) } else { (transparent_black(), theme.default) };

        let mut check = div()
            .flex()
            .items_center()
            .justify_center()
            .flex_none()
            .border_2()
            .border_color(border)
            .bg(bg)
            .text_color(on_fill)
            .child(if self.checked { "✓" } else { "" });
        check = match self.size {
            Size::Sm => check.size(px(16.)).text_size(px(10.)).rounded(px(4.)),
            Size::Md => check.size(px(20.)).text_size(px(13.)).rounded(px(6.)),
            Size::Lg => check.size(px(24.)).text_size(px(16.)).rounded(px(7.)),
        };
        if !self.checked && !self.disabled {
            let hover = theme.muted; // stronger than the resting border
            check = check.hover(move |s| s.border_color(hover));
        }

        let mut row = div().id(self.id).flex().items_center().gap_2().child(check);
        if let Some(label) = self.label {
            let text = div().child(label);
            row = row.child(match self.size {
                Size::Sm => text.text_xs(),
                Size::Md => text.text_sm(),
                Size::Lg => text.text_base(),
            });
        }

        if self.disabled {
            return row.opacity(0.5).cursor_not_allowed();
        }
        let row = row.cursor_pointer();
        match self.on_change {
            Some(f) => {
                let next = !self.checked;
                row.on_click(move |_, window, cx| f(&next, window, cx))
            }
            None => row,
        }
    }
}
