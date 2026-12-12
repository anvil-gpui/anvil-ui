//! Selectable list of rows (stateless, controlled).

use std::collections::HashSet;

use gpui::{
    App, ElementId, Hsla, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window,
    div, prelude::*, transparent_black,
};

use anvil_ui::Theme;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Color {
    #[default]
    Default,
    Primary,
    Danger,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Variant {
    #[default]
    Flat,
    Solid,
    Bordered,
    Light,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Selection {
    #[default]
    None,
    Single,
    Multiple,
}

enum Entry {
    Item { label: SharedString, description: Option<SharedString> },
    Section(SharedString),
}

type ActionHandler = std::rc::Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>;

// ponytail: no keyboard navigation / typeahead; Single vs Multiple look identical (the caller
// owns selection state), Selection::None just hides the check.
#[derive(IntoElement)]
pub struct Listbox {
    id: ElementId,
    entries: Vec<Entry>,
    selection: Selection,
    selected: HashSet<usize>,
    disabled: HashSet<usize>,
    variant: Variant,
    color: Color,
    bordered: bool,
    on_action: Option<ActionHandler>,
}

impl Listbox {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            entries: Vec::new(),
            selection: Selection::default(),
            selected: HashSet::new(),
            disabled: HashSet::new(),
            variant: Variant::default(),
            color: Color::default(),
            bordered: false,
            on_action: None,
        }
    }

    pub fn item(mut self, label: impl Into<SharedString>) -> Self {
        self.entries.push(Entry::Item { label: label.into(), description: None });
        self
    }

    pub fn item_with_description(
        mut self,
        label: impl Into<SharedString>,
        description: impl Into<SharedString>,
    ) -> Self {
        self.entries.push(Entry::Item { label: label.into(), description: Some(description.into()) });
        self
    }

    /// Starts a titled group; items added afterwards belong to it.
    pub fn section(mut self, title: impl Into<SharedString>) -> Self {
        self.entries.push(Entry::Section(title.into()));
        self
    }

    pub fn selection(mut self, selection: Selection) -> Self {
        self.selection = selection;
        self
    }

    /// Selected item indices (sections are not counted).
    pub fn selected(mut self, selected: impl IntoIterator<Item = usize>) -> Self {
        self.selected = selected.into_iter().collect();
        self
    }

    pub fn disabled_items(mut self, disabled: impl IntoIterator<Item = usize>) -> Self {
        self.disabled = disabled.into_iter().collect();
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

    pub fn bordered_container(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Called with the clicked item index; the caller updates the selection.
    pub fn on_action(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_action = Some(std::rc::Rc::new(f));
        self
    }
}

impl RenderOnce for Listbox {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let (accent, on_accent): (Hsla, Hsla) = match self.color {
            Color::Default => (theme.default, theme.default_foreground),
            Color::Primary => (theme.primary, theme.primary_foreground),
            Color::Danger => (theme.danger, theme.danger_foreground),
        };
        // text/check colour for the coloured states: plain foreground for Default
        let tint = if self.color == Color::Default { theme.foreground } else { accent };
        let prefix: SharedString = self.id.to_string().into();

        let mut root = div().flex().flex_col().p_1().gap_0p5().w_full().text_color(theme.foreground);
        if self.bordered {
            root = root.bg(theme.surface).border_1().border_color(theme.border).rounded_xl();
        }
        let mut root = root.id(self.id);

        let (mut idx, mut first_section) = (0usize, true);
        for entry in self.entries {
            match entry {
                Entry::Section(title) => {
                    if !first_section {
                        root = root.child(div().h(gpui::px(1.)).mt_1().bg(theme.border));
                    }
                    root = root.child(
                        div().px_2().pt_2().pb_1().text_xs().text_color(theme.muted).child(title),
                    );
                    first_section = false;
                }
                Entry::Item { label, description } => {
                    let i = idx;
                    idx += 1;
                    let off = self.disabled.contains(&i);
                    let on = self.selection != Selection::None && self.selected.contains(&i);
                    let variant = self.variant;
                    let mut row = div()
                        .id(ElementId::from((prefix.clone(), i)))
                        .flex()
                        .items_center()
                        .justify_between()
                        .px_2()
                        .py_1p5()
                        .rounded_lg()
                        .text_sm()
                        .border_2()
                        .border_color(transparent_black())
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .child(label)
                                .children(description.map(|d| div().text_xs().text_color(theme.muted).child(d))),
                        )
                        .children(on.then(|| div().text_color(tint).child("✓")));
                    row = if off {
                        row.opacity(0.5).cursor_not_allowed()
                    } else {
                        let row = row.cursor_pointer().hover(move |s| match variant {
                            Variant::Flat => s.bg(theme.default.opacity(0.4)),
                            Variant::Solid => s.bg(accent).text_color(on_accent),
                            Variant::Bordered => s.border_color(accent),
                            Variant::Light => s.text_color(tint),
                        });
                        match &self.on_action {
                            Some(f) => {
                                let f = f.clone();
                                row.on_click(move |_, window, cx| f(&i, window, cx))
                            }
                            None => row,
                        }
                    };
                    root = root.child(row);
                }
            }
        }
        root
    }
}
