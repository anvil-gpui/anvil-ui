//! Skeleton loading placeholder with pulse, swapped for content once loaded.

use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, App, Div, ElementId, IntoElement, ParentElement,
    RenderOnce, StyleRefinement, Styled, Window, div, pulsating_between,
};

use anvil_ui::Theme;

/// A pulsing loading placeholder. Size and round it like any element:
/// `Skeleton::new("name").w(px(200.)).h(px(16.)).rounded_md()`.
/// Set `.loaded(true)` to render the children instead of the placeholder.
// ponytail: no shimmer gradient (GPUI has no gradient fill), no preset shapes; the caller sizes it.
#[derive(IntoElement)]
pub struct Skeleton {
    id: ElementId,
    base: Div,
    loaded: bool,
    children: Vec<AnyElement>,
}

impl Skeleton {
    /// The id keys the pulse animation, so it must be stable across frames.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self { id: id.into(), base: div().rounded_lg(), loaded: false, children: Vec::new() }
    }

    /// When true, the children are shown and the placeholder pulse stops.
    pub fn loaded(mut self, loaded: bool) -> Self {
        self.loaded = loaded;
        self
    }
}

impl Styled for Skeleton {
    fn style(&mut self) -> &mut StyleRefinement {
        self.base.style()
    }
}

impl ParentElement for Skeleton {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Skeleton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.loaded {
            return self.base.children(self.children).into_any_element();
        }
        // ponytail: the placeholder colour is fixed here, so a caller's `.bg()` is overwritten.
        let theme = Theme::of(cx);
        self.base
            .bg(theme.default.opacity(0.5))
            .with_animation(
                self.id,
                Animation::new(Duration::from_millis(1500))
                    .repeat()
                    .with_easing(pulsating_between(0.5, 1.0)),
                |el, delta| el.opacity(delta),
            )
            .into_any_element()
    }
}
