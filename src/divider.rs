//! Divider: horizontal, vertical or labelled.

use gpui::{
    App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, px,
};

use anvil_ui::Theme;

// ponytail: no dashed/dotted style, no custom thickness or color, no margin control; label is horizontal-only.
#[derive(IntoElement, Default)]
pub struct Divider {
    vertical: bool,
    label: Option<SharedString>,
}

impl Divider {
    /// Same as [`Divider::horizontal`].
    pub fn new() -> Self {
        Self::default()
    }

    pub fn horizontal() -> Self {
        Self { vertical: false, label: None }
    }

    pub fn vertical() -> Self {
        Self { vertical: true, label: None }
    }

    /// Horizontal only: text centred in the line. Ignored when vertical.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl RenderOnce for Divider {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let line = theme.border;

        if self.vertical {
            // Parent must have a definite height (h_full) for this to show.
            return div().h_full().w(px(1.)).flex_none().bg(line);
        }

        let Some(label) = self.label else {
            return div().w_full().h(px(1.)).flex_none().bg(line); // flex_none: never squashed to 0 in a column
        };
        div()
            .w_full()
            .flex()
            .items_center()
            .gap_3()
            .child(div().flex_1().h(px(1.)).bg(line))
            .child(div().text_xs().text_color(theme.muted).child(label))
            .child(div().flex_1().h(px(1.)).bg(line))
    }
}
