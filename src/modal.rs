//! Modal dialog with title, body and footer, in three sizes.

use gpui::{
    AnyElement, App, ElementId, IntoElement, MouseButton, ParentElement, RenderOnce, SharedString,
    Styled, Window, anchored, black, deferred, div, point, prelude::*, px,
};


#[derive(Clone, Copy, Default, PartialEq)]
pub enum Size {
    Sm,
    #[default]
    Md,
    Lg,
}

type CloseHandler = std::rc::Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// Controlled overlay: render it only while the parent's `open` flag is true.
// ponytail: no open/close animation, no focus trap, no Escape key; add with a focus handle when needed.
#[derive(IntoElement)]
pub struct Modal {
    id: ElementId,
    title: Option<SharedString>,
    footer: Option<AnyElement>,
    size: Size,
    on_close: Option<CloseHandler>,
    children: Vec<AnyElement>,
}

impl Modal {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            title: None,
            footer: None,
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

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(std::rc::Rc::new(f));
        self
    }
}

impl ParentElement for Modal {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Modal {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = anvil_ui::Theme::of(cx);
        let max_w = match self.size {
            Size::Sm => px(384.),
            Size::Md => px(448.),
            Size::Lg => px(512.),
        };
        let vp = window.viewport_size();
        let close = self.on_close;

        let header = (self.title.is_some() || close.is_some()).then(|| {
            let close_btn = close.clone().map(|f| {
                div()
                    .id("modal-close")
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
            .w_full()
            .max_w(max_w)
            .bg(theme.surface)
            .text_color(theme.foreground)
            .rounded(px(16.))
            .shadow_lg()
            // Swallow presses inside the panel so the backdrop handler never sees them.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .children(header)
            .child(div().flex().flex_col().gap_3().px_6().py_2().children(self.children))
            .children(
                self.footer
                    .map(|f| div().flex().justify_end().gap_2().px_6().py_4().child(f)),
            );

        let backdrop = div()
            .id("modal-backdrop")
            .w(vp.width)
            .h(vp.height)
            .flex()
            .items_center()
            .justify_center()
            .p_4()
            .bg(black().opacity(0.5))
            .occlude()
            .on_mouse_down(MouseButton::Left, move |_, w, cx| {
                if let Some(f) = &close {
                    f(w, cx);
                }
            })
            .child(panel);

        // anchored() at window (0,0) escapes any nested parent offset; deferred() paints last.
        deferred(anchored().position(point(px(0.), px(0.))).child(backdrop)).with_priority(100)
    }
}
