//! Drawer that slides in from any edge, in sm, md, lg or full size.

use gpui::{
    Animation, AnimationExt, AnyElement, App, ElementId, IntoElement, MouseButton, ParentElement,
    RenderOnce, SharedString, Styled, Window, anchored, black, deferred, div, ease_out_quint,
    point, prelude::*, px,
};
use std::time::Duration;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Placement {
    #[default]
    Right,
    Left,
    Top,
    Bottom,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Size {
    Sm,
    #[default]
    Md,
    Lg,
    Full,
}

type CloseHandler = std::rc::Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// Controlled overlay: render it only while the parent's `open` flag is true.
// ponytail: no focus trap, no Escape key, no exit animation (unmounts instantly); body does not scroll.
#[derive(IntoElement)]
pub struct Drawer {
    id: ElementId,
    title: Option<SharedString>,
    footer: Option<AnyElement>,
    placement: Placement,
    size: Size,
    on_close: Option<CloseHandler>,
    children: Vec<AnyElement>,
}

impl Drawer {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            title: None,
            footer: None,
            placement: Placement::default(),
            size: Size::default(),
            on_close: None,
            children: Vec::new(),
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(std::rc::Rc::new(f));
        self
    }
}

impl ParentElement for Drawer {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Drawer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = anvil_ui::Theme::of(cx);
        let vp = window.viewport_size();
        let place = self.placement;
        let horizontal = matches!(place, Placement::Left | Placement::Right);
        // Extent along the sliding axis, in pixels (Full = whole viewport).
        let extent = match (self.size, horizontal) {
            (Size::Sm, true) => px(320.),
            (Size::Md, true) => px(400.),
            (Size::Lg, true) => px(520.),
            (Size::Full, true) => vp.width,
            (Size::Sm, false) => px(240.),
            (Size::Md, false) => px(360.),
            (Size::Lg, false) => px(480.),
            (Size::Full, false) => vp.height,
        };
        let close = self.on_close;

        let header = (self.title.is_some() || close.is_some()).then(|| {
            let close_btn = close.clone().map(|f| {
                div()
                    .id("drawer-close")
                    .flex()
                    .items_center()
                    .justify_center()
                    .size_6()
                    .rounded_full()
                    .cursor_pointer()
                    .text_color(theme.muted)
                    .hover(move |s| s.bg(theme.default.opacity(0.3)))
                    .on_click(move |_, w, cx| f(w, cx))
                    .child("×")
            });
            div()
                .flex()
                .items_center()
                .justify_between()
                .px_6()
                .pt_4()
                .child(
                    div()
                        .text_lg()
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .child(self.title.unwrap_or_default()),
                )
                .children(close_btn)
        });

        let panel = div()
            .id(self.id)
            .flex()
            .flex_col()
            .overflow_hidden()
            .bg(theme.surface)
            .text_color(theme.foreground)
            .shadow_lg()
            // Swallow presses inside the panel so the backdrop handler never sees them.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .children(header)
            .child(div().flex_1().overflow_hidden().flex().flex_col().gap_3().px_6().py_2().children(self.children))
            .children(
                self.footer
                    .map(|f| div().flex().justify_end().gap_2().px_6().py_4().child(f)),
            );
        // Size + rounding on the inner edge only.
        let panel = match place {
            Placement::Right => panel.h_full().w(extent).rounded_l(px(16.)),
            Placement::Left => panel.h_full().w(extent).rounded_r(px(16.)),
            Placement::Top => panel.w_full().h(extent).rounded_b(px(16.)),
            Placement::Bottom => panel.w_full().h(extent).rounded_t(px(16.)),
        };
        // Slide in by animating a negative margin on the edge side (200ms ease-out).
        let panel = panel.with_animation(
            "drawer-slide",
            Animation::new(Duration::from_millis(200)).with_easing(ease_out_quint()),
            move |el, delta| {
                let off = -extent * (1. - delta);
                match place {
                    Placement::Right => el.mr(off),
                    Placement::Left => el.ml(off),
                    Placement::Top => el.mt(off),
                    Placement::Bottom => el.mb(off),
                }
            },
        );

        let backdrop = div()
            .id("drawer-backdrop")
            .w(vp.width)
            .h(vp.height)
            .flex()
            .overflow_hidden()
            .bg(black().opacity(0.5))
            .occlude()
            .on_mouse_down(MouseButton::Left, move |_, w, cx| {
                if let Some(f) = &close {
                    f(w, cx);
                }
            });
        let backdrop = match place {
            Placement::Right => backdrop.justify_end(),
            Placement::Left => backdrop.justify_start(),
            Placement::Top => backdrop.flex_col().justify_start(),
            Placement::Bottom => backdrop.flex_col().justify_end(),
        }
        .child(panel);

        // anchored() at window (0,0) escapes any nested parent offset; deferred() paints last.
        deferred(anchored().position(point(px(0.), px(0.))).child(backdrop)).with_priority(100)
    }
}
