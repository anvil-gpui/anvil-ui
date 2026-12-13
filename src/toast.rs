//! Simple toasts (default, primary, danger) with auto-dismiss.

use std::time::Duration;

use gpui::{
    Context, FontWeight, IntoElement, ParentElement, Render, SharedString, Styled, Window,
    anchored, deferred, div, point, prelude::*, px,
};

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Color {
    #[default]
    Default,
    Primary,
    Danger,
}

#[derive(Clone)]
pub struct Toast {
    pub id: usize,
    pub title: SharedString,
    pub description: Option<SharedString>,
    pub color: Color,
}

impl Toast {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self { id: 0, title: title.into(), description: None, color: Color::default() }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }
}

/// Create once with `cx.new(|_| Toaster::new())`, render it as a child of the root view,
/// and call `toaster.update(cx, |t, cx| t.push(Toast::new("Saved"), cx))`.
// ponytail: no enter/exit animation, fixed 4 s lifetime, no pause on hover; add a duration field when needed.
pub struct Toaster {
    toasts: Vec<Toast>,
    next_id: usize,
}

const MAX_SHOWN: usize = 4;

impl Toaster {
    pub fn new() -> Self {
        Self { toasts: Vec::new(), next_id: 0 }
    }

    pub fn push(&mut self, mut toast: Toast, cx: &mut Context<Self>) {
        let id = self.next_id;
        self.next_id += 1;
        toast.id = id;
        self.toasts.push(toast);
        if self.toasts.len() > MAX_SHOWN {
            self.toasts.remove(0);
        }
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(4)).await;
            this.update(cx, |t, cx| t.dismiss(id, cx)).ok();
        })
        .detach();
        cx.notify();
    }

    pub fn dismiss(&mut self, id: usize, cx: &mut Context<Self>) {
        self.toasts.retain(|t| t.id != id);
        cx.notify();
    }
}

impl Default for Toaster {
    fn default() -> Self {
        Self::new()
    }
}

impl Render for Toaster {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.toasts.is_empty() {
            return div().into_any_element();
        }
        let theme = anvil_ui::Theme::of(cx);
        let vp = window.viewport_size();

        let items: Vec<_> = self
            .toasts
            .iter()
            .map(|t| {
                let id = t.id;
                let accent = match t.color {
                    Color::Default => theme.muted,
                    Color::Primary => theme.primary,
                    Color::Danger => theme.danger,
                };
                div()
                    .flex()
                    .flex_row() // default align stretch: the accent bar spans the toast height
                    .gap_3()
                    .w(px(320.))
                    .p_3()
                    .bg(theme.surface)
                    .text_color(theme.foreground)
                    .border_1()
                    .border_color(theme.border)
                    .rounded_xl()
                    .shadow_lg()
                    // Only the toast itself blocks the mouse; the full-window layer stays click-through.
                    .occlude()
                    .child(div().flex_none().w(px(4.)).rounded_full().bg(accent))
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap_0p5()
                            .child(div().text_sm().font_weight(FontWeight::MEDIUM).child(t.title.clone()))
                            .children(t.description.clone().map(|d| {
                                div().text_xs().text_color(theme.muted).child(d)
                            })),
                    )
                    .child(
                        div()
                            .id(("toast-close", id))
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .size_5()
                            .rounded_full()
                            .cursor_pointer()
                            .text_color(theme.muted)
                            .hover(move |s| s.bg(theme.default.opacity(0.3)))
                            .on_click(cx.listener(move |this, _, _, cx| this.dismiss(id, cx)))
                            .child("×"),
                    )
            })
            .collect();

        let layer = div()
            .w(vp.width)
            .h(vp.height)
            .flex()
            .flex_col()
            .justify_end()
            .items_end()
            .gap_2()
            .p_4()
            .children(items);

        // anchored() at window (0,0) escapes any parent offset; deferred() paints on top.
        deferred(anchored().position(point(px(0.), px(0.))).child(layer))
            .with_priority(200)
            .into_any_element()
    }
}
