//! Pagination with flat, bordered and light variants, siblings and boundaries.

use std::rc::Rc;

use gpui::{
    App, ElementId, Hsla, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window,
    div, prelude::*, px, transparent_black,
};

use anvil_ui::Theme;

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

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Variant {
    #[default]
    Flat,
    Bordered,
    Light,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Item {
    Page(usize),
    Gap,
}

/// Pages to show: boundaries at each end plus siblings around `page`; skipped runs become `Gap`
/// (a run of exactly one page is shown as that page instead).
pub fn items(total: usize, page: usize, siblings: usize, boundaries: usize) -> Vec<Item> {
    let mut pages: Vec<usize> = (1..=boundaries.min(total))
        .chain(total.saturating_sub(boundaries) + 1..=total)
        .chain(page.saturating_sub(siblings).max(1)..=(page + siblings).min(total))
        .collect();
    pages.sort_unstable();
    pages.dedup();
    let mut out = Vec::new();
    let mut prev = 0;
    for p in pages {
        match p - prev {
            1 => {}
            2 => out.push(Item::Page(p - 1)),
            _ => out.push(Item::Gap),
        }
        out.push(Item::Page(p));
        prev = p;
    }
    out
}

type ChangeHandler = Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>;

// ponytail: no keyboard navigation, no jump-to-page on ellipsis click, always shows 2*siblings+1 + boundaries (width may vary).
#[derive(IntoElement)]
pub struct Pagination {
    id: ElementId,
    total: usize,
    page: usize,
    siblings: usize,
    boundaries: usize,
    controls: bool,
    variant: Variant,
    color: Color,
    size: Size,
    disabled: bool,
    on_change: Option<ChangeHandler>,
}

impl Pagination {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            total: 1,
            page: 1,
            siblings: 1,
            boundaries: 1,
            controls: true,
            variant: Variant::default(),
            color: Color::default(),
            size: Size::default(),
            disabled: false,
            on_change: None,
        }
    }

    /// Number of pages.
    pub fn total(mut self, total: usize) -> Self {
        self.total = total;
        self
    }

    /// Current page, 1-based (clamped to `1..=total`).
    pub fn page(mut self, page: usize) -> Self {
        self.page = page;
        self
    }

    pub fn siblings(mut self, siblings: usize) -> Self {
        self.siblings = siblings;
        self
    }

    pub fn boundaries(mut self, boundaries: usize) -> Self {
        self.boundaries = boundaries;
        self
    }

    pub fn controls(mut self, controls: bool) -> Self {
        self.controls = controls;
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

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Called with the NEW page.
    pub fn on_change(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Pagination {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let total = self.total.max(1);
        let page = self.page.clamp(1, total);
        let (fill, on_fill): (Hsla, Hsla) = match self.color {
            Color::Default => (theme.foreground, theme.background),
            Color::Primary => (theme.primary, theme.primary_foreground),
            Color::Danger => (theme.danger, theme.danger_foreground),
        };
        let soft = theme.default.opacity(0.3);
        let px_size = match self.size {
            Size::Sm => 32.,
            Size::Md => 36.,
            Size::Lg => 40.,
        };

        // One square cell. `target` Some = clickable (page number or enabled arrow).
        let cell = |id: Option<ElementId>, label: SharedString, current: bool, target: Option<usize>, dim: bool| {
            let mut c = div()
                .flex()
                .items_center()
                .justify_center()
                .flex_none()
                .size(px(px_size))
                .rounded_lg()
                .font_weight(gpui::FontWeight::MEDIUM)
                .child(label);
            c = match self.size {
                Size::Sm => c.text_xs(),
                Size::Md => c.text_sm(),
                Size::Lg => c.text_base(),
            };
            let is_item = id.is_some();
            if current {
                c = c.bg(fill).text_color(on_fill);
            } else if is_item {
                c = match self.variant {
                    Variant::Flat => c.bg(soft),
                    Variant::Bordered => c.border_2().border_color(theme.default).bg(transparent_black()),
                    Variant::Light => c.bg(transparent_black()),
                };
                if target.is_some() && !self.disabled && self.variant == Variant::Light {
                    c = c.hover(move |s| s.bg(soft));
                }
            }
            if dim {
                c = c.opacity(0.5);
            }
            match (id, target, &self.on_change) {
                (Some(id), Some(t), Some(f)) if !self.disabled => {
                    let f = f.clone();
                    c.id(id).cursor_pointer().on_click(move |_, window, cx| f(&t, window, cx)).into_any_element()
                }
                (Some(id), ..) => c.id(id).into_any_element(),
                _ => c.into_any_element(),
            }
        };
        let child_id = |name: String| ElementId::from((self.id.clone(), name));

        let mut row = div().flex().items_center().gap_1();
        if self.controls {
            let at_start = page == 1;
            row = row.child(cell(
                Some(child_id("prev".into())),
                "‹".into(),
                false,
                (!at_start).then(|| page - 1),
                at_start,
            ));
        }
        for item in items(total, page, self.siblings, self.boundaries) {
            row = row.child(match item {
                Item::Page(p) => cell(Some(child_id(p.to_string())), p.to_string().into(), p == page, Some(p), false),
                Item::Gap => cell(None, "…".into(), false, None, false),
            });
        }
        if self.controls {
            let at_end = page == total;
            row = row.child(cell(
                Some(child_id("next".into())),
                "›".into(),
                false,
                (!at_end).then(|| page + 1),
                at_end,
            ));
        }
        if self.disabled {
            row.opacity(0.5).cursor_not_allowed()
        } else {
            row
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Item::{Gap, Page};

    #[test]
    fn ranges() {
        assert_eq!(items(10, 5, 1, 1), [Page(1), Gap, Page(4), Page(5), Page(6), Gap, Page(10)]);
        assert_eq!(items(5, 3, 1, 1), [Page(1), Page(2), Page(3), Page(4), Page(5)]);
        assert_eq!(items(10, 1, 1, 1), [Page(1), Page(2), Gap, Page(10)]);
        assert_eq!(items(10, 10, 1, 1), [Page(1), Gap, Page(9), Page(10)]);
    }
}
