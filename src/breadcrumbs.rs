//! Breadcrumbs with light, solid and bordered variants; collapses past a max item count.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString,
    Styled, Window, div, prelude::*,
};

use anvil_ui::Theme;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Variant {
    #[default]
    Light,
    Solid,
    Bordered,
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

type ClickHandler = Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>;

// ponytail: no ellipsis click-to-expand, no ARIA/keyboard nav; collapsing is a fixed first + tail split.
#[derive(IntoElement)]
pub struct Breadcrumbs {
    id: ElementId,
    items: Vec<SharedString>,
    separator: SharedString,
    variant: Variant,
    size: Size,
    color: Color,
    max_items: Option<usize>,
    on_click: Option<ClickHandler>,
}

impl Breadcrumbs {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            separator: "/".into(),
            variant: Variant::default(),
            size: Size::default(),
            color: Color::default(),
            max_items: None,
            on_click: None,
        }
    }

    /// Appends a crumb. The last one is the current page.
    pub fn item(mut self, label: impl Into<SharedString>) -> Self {
        self.items.push(label.into());
        self
    }

    pub fn separator(mut self, separator: impl Into<SharedString>) -> Self {
        self.separator = separator.into();
        self
    }

    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Colour of the current (last) item.
    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// Shows at most `max` crumbs: the first one, an "…", then the last `max - 1`.
    pub fn max_items(mut self, max: usize) -> Self {
        self.max_items = Some(max);
        self
    }

    /// Called with the clicked item's index. Not called for the current (last) item.
    pub fn on_click(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Breadcrumbs {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let n = self.items.len();
        let current = match self.color {
            Color::Default => theme.foreground,
            Color::Primary => theme.primary,
            Color::Danger => theme.danger,
        };
        // Some(i) is a crumb, None is the collapsed "…".
        let shown: Vec<Option<usize>> = match self.max_items {
            Some(max) if max >= 2 && n > max => std::iter::once(Some(0))
                .chain(std::iter::once(None))
                .chain((n - (max - 1)..n).map(Some))
                .collect(),
            _ => (0..n).map(Some).collect(),
        };

        let mut row = div().flex().items_center().gap_1();
        for (pos, entry) in shown.into_iter().enumerate() {
            if pos > 0 {
                row = row.child(
                    div().px_1().text_color(theme.muted).child(self.separator.clone()),
                );
            }
            let crumb: AnyElement = match entry {
                None => div().text_color(theme.muted).child("…").into_any_element(),
                Some(i) if i + 1 == n => div()
                    .text_color(current)
                    .font_weight(FontWeight::MEDIUM)
                    .child(self.items[i].clone())
                    .into_any_element(),
                Some(i) => {
                    let fg = theme.foreground;
                    let el = div()
                        .id((self.id.clone(), format!("crumb-{i}")))
                        .cursor_pointer()
                        .text_color(theme.muted)
                        .hover(move |s| s.text_color(fg))
                        .child(self.items[i].clone());
                    match &self.on_click {
                        Some(f) => {
                            let f = f.clone();
                            el.on_click(move |_, window, cx| f(&i, window, cx)).into_any_element()
                        }
                        None => el.into_any_element(),
                    }
                }
            };
            row = row.child(crumb);
        }

        let el = match self.variant {
            Variant::Light => row,
            Variant::Solid => div()
                .rounded_lg()
                .bg(theme.default.opacity(0.4))
                .px_2()
                .py_1()
                .child(row),
            Variant::Bordered => div()
                .rounded_lg()
                .border_2()
                .border_color(theme.default)
                .px_2()
                .py_1()
                .child(row),
        };
        match self.size {
            Size::Sm => el.text_xs(),
            Size::Md => el.text_sm(),
            Size::Lg => el.text_base(),
        }
    }
}
