//! Loading spinner in three colors and sizes.

use std::{f32::consts::TAU, time::Duration};

use gpui::{
    Animation, AnimationExt, App, ElementId, IntoElement, ParentElement, RenderOnce,
    SharedString, Styled, Window, div, px,
};

use crate::Theme;

#[derive(Clone, Copy, PartialEq, Default)]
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

/// A looping loading indicator: a faint ring with a dot orbiting it.
#[derive(IntoElement)]
pub struct Spinner {
    id: ElementId,
    label: Option<SharedString>,
    color: Color,
    size: Size,
}

impl Spinner {
    /// The id names the animation, so it must be unique per window.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self { id: id.into(), label: None, color: Color::default(), size: Size::default() }
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Muted text shown under the ring.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl RenderOnce for Spinner {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let base = match self.color {
            Color::Default => theme.foreground,
            Color::Primary => theme.primary,
            Color::Danger => theme.danger,
        };
        let (dim, stroke) = match self.size {
            Size::Sm => (20., 2.),
            Size::Md => (32., 3.),
            Size::Lg => (40., 3.),
        };

        // ponytail: GPUI 0.3 has no per-side border colour and only svg() can rotate,
        // so the "arc" is a dot orbiting a faint ring. No arc length or easing control.
        let dot = stroke * 2.5;
        let inner = dim - 2. * stroke; // padding box, where absolute children are placed
        let center = inner / 2.;
        let radius = inner / 2. + stroke / 2.; // dot path runs along the border centre line

        let orbit = div()
            .absolute()
            .w(px(dot))
            .h(px(dot))
            .rounded_full()
            .bg(base)
            .with_animation(
                self.id.clone(),
                Animation::new(Duration::from_millis(900)).repeat(),
                move |el, delta| {
                    let a = delta * TAU;
                    el.left(px(center + radius * a.cos() - dot / 2.))
                        .top(px(center + radius * a.sin() - dot / 2.))
                },
            );

        let ring = div().relative().size(px(dim)).rounded_full().border_color(base.opacity(0.2));
        let ring = if self.size == Size::Sm { ring.border_2() } else { ring.border_3() };
        let ring = ring.child(orbit);

        let mut el = div().flex().flex_col().items_center().gap_2().child(ring);
        if let Some(label) = self.label {
            el = el.child(div().text_sm().text_color(theme.muted).child(label));
        }
        el
    }
}
