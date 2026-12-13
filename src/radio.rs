//! Radio group, vertical or horizontal, in three colors and sizes.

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
pub enum Orientation {
    #[default]
    Vertical,
    Horizontal,
}

type ChangeHandler = Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>;

// ponytail: no arrow-key navigation / focus ring between options; no per-option disabled.
#[derive(IntoElement)]
pub struct RadioGroup {
    id: ElementId,
    label: Option<SharedString>,
    options: Vec<(SharedString, Option<SharedString>)>,
    selected: Option<usize>,
    orientation: Orientation,
    color: Color,
    size: Size,
    disabled: bool,
    on_change: Option<ChangeHandler>,
}

impl RadioGroup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            options: Vec::new(),
            selected: None,
            orientation: Orientation::default(),
            color: Color::default(),
            size: Size::default(),
            disabled: false,
            on_change: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn option(mut self, label: impl Into<SharedString>) -> Self {
        self.options.push((label.into(), None));
        self
    }

    pub fn option_with_description(
        mut self,
        label: impl Into<SharedString>,
        description: impl Into<SharedString>,
    ) -> Self {
        self.options.push((label.into(), Some(description.into())));
        self
    }

    pub fn selected(mut self, selected: Option<usize>) -> Self {
        self.selected = selected;
        self
    }

    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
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

    /// Called with the clicked option's index.
    pub fn on_change(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for RadioGroup {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let accent: Hsla = match self.color {
            Color::Default => theme.foreground,
            Color::Primary => theme.primary,
            Color::Danger => theme.danger,
        };
        let (circle, dot) = match self.size {
            Size::Sm => (16., 7.),
            Size::Md => (20., 9.),
            Size::Lg => (24., 11.),
        };

        let rows = self.options.into_iter().enumerate().map(|(i, (label, desc))| {
            let selected = self.selected == Some(i);
            let mut ring = div()
                .flex()
                .items_center()
                .justify_center()
                .flex_none()
                .size(px(circle))
                .rounded_full()
                .border_2()
                .border_color(if selected { accent } else { theme.default })
                .bg(transparent_black());
            if selected {
                ring = ring.child(div().size(px(dot)).rounded_full().bg(accent));
            } else if !self.disabled {
                let hover = theme.muted;
                ring = ring.hover(move |s| s.border_color(hover));
            }

            let text = div().flex().flex_col().child(match self.size {
                Size::Sm => div().text_xs().child(label),
                Size::Md => div().text_sm().child(label),
                Size::Lg => div().text_base().child(label),
            });
            let text = match desc {
                Some(d) => text.child(div().text_xs().text_color(theme.muted).child(d)),
                None => text,
            };

            let mut row = div()
                .id((self.id.clone(), i.to_string()))
                .flex()
                .items_center()
                .gap_2()
                .child(ring)
                .child(text);
            if self.disabled {
                return row.cursor_not_allowed();
            }
            row = row.cursor_pointer();
            match &self.on_change {
                Some(f) => {
                    let f = f.clone();
                    row.on_click(move |_, window, cx| f(&i, window, cx))
                }
                None => row,
            }
        });

        let list = div().flex().gap_2();
        let list = match self.orientation {
            Orientation::Vertical => list.flex_col(),
            Orientation::Horizontal => list.flex_row().gap_4(),
        };

        let mut group = div().id(self.id.clone()).flex().flex_col().gap_2();
        if let Some(label) = self.label {
            group = group.child(div().text_sm().text_color(theme.muted).child(label));
        }
        let group = group.child(list.children(rows));
        if self.disabled { group.opacity(0.5) } else { group }
    }
}
