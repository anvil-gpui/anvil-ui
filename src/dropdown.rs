//! Dropdown menu with shortcuts, danger items and separators.

use std::rc::Rc;

use gpui::{
    AnyElement, App, Context, FontWeight, IntoElement, ParentElement, Render,
    SharedString, Styled, Window, anchored, deferred, div, prelude::*, px,
};

use anvil_ui::Button;
use anvil_ui::button::{Color, Variant};

type Handler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

enum Entry {
    Item { label: SharedString, shortcut: Option<SharedString>, danger: bool, on_select: Handler },
    Separator,
}

/// Button that opens a menu of actions. Entity because it owns the open state.
// ponytail: no keyboard navigation, no Escape, no submenus, no flip-above when near the bottom edge.
pub struct Dropdown {
    label: SharedString,
    variant: Variant,
    disabled: bool,
    open: bool,
    over_trigger: bool,
    entries: Vec<Entry>,
}

impl Dropdown {
    pub fn new(_cx: &mut Context<Self>, label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            variant: Variant::Bordered,
            disabled: false,
            open: false,
            over_trigger: false,
            entries: Vec::new(),
        }
    }

    pub fn trigger_variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn item(self, label: impl Into<SharedString>, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.push(label, None, false, f)
    }

    pub fn item_with_shortcut(
        self,
        label: impl Into<SharedString>,
        shortcut: impl Into<SharedString>,
        f: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.push(label, Some(shortcut.into()), false, f)
    }

    pub fn danger_item(self, label: impl Into<SharedString>, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.push(label, None, true, f)
    }

    pub fn separator(mut self) -> Self {
        self.entries.push(Entry::Separator);
        self
    }

    fn push(
        mut self,
        label: impl Into<SharedString>,
        shortcut: Option<SharedString>,
        danger: bool,
        f: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.entries.push(Entry::Item { label: label.into(), shortcut, danger, on_select: Rc::new(f) });
        self
    }

    fn menu(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = anvil_ui::Theme::of(cx);
        let rows = self.entries.iter().enumerate().map(|(i, e)| match e {
            Entry::Separator => div().my_1().h_px().bg(theme.border).into_any_element(),
            Entry::Item { label, shortcut, danger, on_select } => {
                let on_select = on_select.clone();
                let (fg, hover) = if *danger {
                    (theme.danger, theme.danger.opacity(0.15))
                } else {
                    (theme.foreground, theme.default.opacity(0.4))
                };
                div()
                    .id(("dropdown-item", i))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_4()
                    .px_2()
                    .py_1p5()
                    .rounded_lg()
                    .text_sm()
                    .text_color(fg)
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.open = false;
                        cx.notify();
                        on_select(window, cx);
                    }))
                    .child(label.clone())
                    .children(shortcut.clone().map(|s| div().text_xs().text_color(theme.muted).child(s)))
                    .into_any_element()
            }
        });
        // Wrapper gives a 4px gap below the trigger (anchored children must not have margin).
        div()
            .pt_1()
            .child(
                div()
                    .id("dropdown-menu")
                    .min_w(px(200.))
                    .p_1()
                    .flex()
                    .flex_col()
                    .bg(theme.surface)
                    .text_color(theme.foreground)
                    .font_weight(FontWeight::MEDIUM)
                    .rounded_xl()
                    .shadow_lg()
                    .border_1()
                    .border_color(theme.border)
                    .occlude()
                    .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                        if !this.over_trigger {
                            this.open = false;
                            cx.notify();
                        }
                    }))
                    .children(rows),
            )
            .into_any_element()
    }
}

impl Render for Dropdown {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let trigger = Button::new("dropdown-trigger", format!("{} ⌄", self.label))
            .variant(self.variant)
            .color(Color::Default)
            .disabled(self.disabled)
            .on_click(cx.listener(|this, _, _, cx| {
                this.open = !this.open;
                cx.notify();
            }));
        let menu = (self.open && !self.disabled)
            .then(|| deferred(anchored().snap_to_window().child(self.menu(cx))).with_priority(10));
        // The trigger is exempt from mouse-down-out (tracked via hover), else its click would re-open.
        div()
            .relative()
            .child(
                div()
                    .id("dropdown-trigger-wrap")
                    .on_hover(cx.listener(|this, h: &bool, _, _| this.over_trigger = *h))
                    .child(trigger),
            )
            // anchored() is absolutely positioned, so pin it to the trigger's bottom edge
            .child(div().absolute().top(gpui::relative(1.)).left_0().children(menu))
    }
}
