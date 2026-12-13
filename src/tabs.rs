//! Tabs with solid, bordered, light and underlined variants, three sizes and full width.

use std::rc::Rc;

use gpui::{
    App, ElementId, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div,
    prelude::*, px, transparent_black,
};

use anvil_ui::Theme;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Variant {
    #[default]
    Solid,
    Bordered,
    Light,
    Underlined,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Color {
    #[default]
    Default,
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

type ChangeHandler = Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>;

// ponytail: no keyboard arrow navigation/focus ring, no vertical orientation, no icons, no animated cursor.
#[derive(IntoElement)]
pub struct Tabs {
    id: ElementId,
    tabs: Vec<SharedString>,
    selected: usize,
    variant: Variant,
    color: Color,
    size: Size,
    full_width: bool,
    disabled: bool,
    on_change: Option<ChangeHandler>,
}

impl Tabs {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            tabs: Vec::new(),
            selected: 0,
            variant: Variant::default(),
            color: Color::default(),
            size: Size::default(),
            full_width: false,
            disabled: false,
            on_change: None,
        }
    }

    pub fn tab(mut self, label: impl Into<SharedString>) -> Self {
        self.tabs.push(label.into());
        self
    }

    pub fn selected(mut self, selected: usize) -> Self {
        self.selected = selected;
        self
    }

    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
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

    pub fn full_width(mut self, full_width: bool) -> Self {
        self.full_width = full_width;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Called with the NEW selected index.
    pub fn on_change(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Tabs {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let (fill, on_fill) = match self.color {
            Color::Default => (theme.default, theme.foreground),
            Color::Primary => (theme.primary, theme.primary_foreground),
            Color::Danger => (theme.danger, theme.danger_foreground),
        };
        let solid_default = self.variant == Variant::Solid && self.color == Color::Default;
        let underlined = self.variant == Variant::Underlined;

        let mut bar = div().id(self.id.clone()).flex().items_center().gap_1();
        bar = if self.full_width { bar.w_full() } else { bar.flex_none().self_start() };
        bar = match self.variant {
            Variant::Solid => bar.p_1().rounded_xl().bg(theme.default.opacity(0.4)),
            Variant::Bordered => bar.p_1().rounded_xl().border_2().border_color(theme.default),
            Variant::Light => bar,
            Variant::Underlined => bar.border_b_1().border_color(theme.border),
        };
        if self.disabled {
            bar = bar.opacity(0.5).cursor_not_allowed();
        }

        for (i, label) in self.tabs.into_iter().enumerate() {
            let active = i == self.selected;
            let mut tab = div()
                .id((self.id.clone(), format!("tab-{i}")))
                .flex()
                .items_center()
                .justify_center()
                .px_3()
                .font_weight(gpui::FontWeight::MEDIUM)
                .child(label);
            tab = match self.size {
                Size::Sm => tab.h(px(28.)).text_xs(),
                Size::Md => tab.h(px(32.)).text_sm(),
                Size::Lg => tab.h(px(40.)).text_base(),
            };
            if self.full_width {
                tab = tab.flex_1();
            }
            tab = if underlined { tab.border_b_2() } else { tab.rounded_lg() };
            if active {
                tab = if underlined {
                    tab.border_color(if self.color == Color::Default { theme.foreground } else { fill })
                        .text_color(theme.foreground)
                } else if solid_default {
                    tab.bg(theme.default).shadow_sm() /* surface vanished against the bar in dark mode */.text_color(theme.foreground)
                } else {
                    tab.bg(fill).text_color(on_fill)
                };
            } else {
                tab = tab.text_color(theme.muted);
                tab = if underlined { tab.border_color(transparent_black()) } else { tab };
                if !self.disabled {
                    let fg = theme.foreground;
                    tab = tab.hover(move |s| s.text_color(fg));
                }
            }
            if !self.disabled {
                tab = tab.cursor_pointer();
                if let Some(f) = self.on_change.clone() {
                    tab = tab.on_click(move |_, window, cx| f(&i, window, cx));
                }
            }
            bar = bar.child(tab);
        }
        bar
    }
}
