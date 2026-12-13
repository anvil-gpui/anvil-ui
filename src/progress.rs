//! Progress bar in three colors and sizes, with optional label and value.

use gpui::{
    App, Hsla, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, px,
    relative,
};

use crate::Theme;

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

// ponytail: no indeterminate/animated state, no aria-style a11y roles; stateless, caller owns the value.
#[derive(IntoElement)]
pub struct Progress {
    value: f32,
    max: f32,
    label: Option<SharedString>,
    show_value: bool,
    color: Color,
    size: Size,
}

impl Progress {
    pub fn new() -> Self {
        Self {
            value: 0.,
            max: 100.,
            label: None,
            show_value: false,
            color: Color::default(),
            size: Size::default(),
        }
    }

    /// Clamped to `0.0..=max` when rendered.
    pub fn value(mut self, value: f32) -> Self {
        self.value = value;
        self
    }

    pub fn max(mut self, max: f32) -> Self {
        self.max = max;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Shows the percentage (e.g. "40%") top-right.
    pub fn show_value(mut self, show: bool) -> Self {
        self.show_value = show;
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

impl Default for Progress {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for Progress {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let fill: Hsla = match self.color {
            Color::Default => theme.foreground,
            Color::Primary => theme.primary,
            Color::Danger => theme.danger,
        };
        let fraction = if self.max > 0. { (self.value / self.max).max(0.).min(1.) /* max/min map NaN to 0 */ } else { 0. };
        let track_h = match self.size {
            Size::Sm => px(4.),
            Size::Md => px(8.),
            Size::Lg => px(12.),
        };

        let mut root = div().flex().flex_col().gap_1p5().w_full();

        if self.label.is_some() || self.show_value {
            let mut header = div().flex().items_center().justify_between().text_sm();
            if let Some(label) = self.label {
                header = header.child(div().child(label));
            }
            if self.show_value {
                let pct = (fraction * 100.).round() as i32;
                header = header.child(div().text_color(theme.muted).child(format!("{pct}%")));
            }
            root = root.child(header);
        }

        root.child(
            div()
                .w_full()
                .h(track_h)
                .rounded_full()
                .bg(theme.default.opacity(0.5))
                .child(div().h_full().w(relative(fraction)).rounded_full().bg(fill)),
        )
    }
}
