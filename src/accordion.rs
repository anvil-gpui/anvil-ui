//! Accordion with light, shadow, bordered and splitted variants.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, div, prelude::*,
};

use anvil_ui::Theme;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Variant {
    #[default]
    Light,
    Shadow,
    Bordered,
    Splitted,
}

type ToggleHandler = Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>;

struct Item {
    title: SharedString,
    subtitle: Option<SharedString>,
    content: AnyElement,
}

// ponytail: no open/close animation, no keyboard focus/arrow navigation, no per-item disabled; chevron is a glyph swap.
#[derive(IntoElement)]
pub struct Accordion {
    id: ElementId,
    items: Vec<Item>,
    expanded: Vec<usize>,
    variant: Variant,
    on_toggle: Option<ToggleHandler>,
}

impl Accordion {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            expanded: Vec::new(),
            variant: Variant::default(),
            on_toggle: None,
        }
    }

    pub fn item(mut self, title: impl Into<SharedString>, content: impl IntoElement) -> Self {
        self.items.push(Item { title: title.into(), subtitle: None, content: content.into_any_element() });
        self
    }

    pub fn item_with_subtitle(
        mut self,
        title: impl Into<SharedString>,
        subtitle: impl Into<SharedString>,
        content: impl IntoElement,
    ) -> Self {
        self.items.push(Item {
            title: title.into(),
            subtitle: Some(subtitle.into()),
            content: content.into_any_element(),
        });
        self
    }

    /// Indices of the open items.
    pub fn expanded(mut self, expanded: impl IntoIterator<Item = usize>) -> Self {
        self.expanded = expanded.into_iter().collect();
        self
    }

    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    /// Called with the index of the clicked item; the caller decides single vs multiple open.
    pub fn on_toggle(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Accordion {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let variant = self.variant;
        let last = self.items.len().saturating_sub(1);

        let rows = self.items.into_iter().enumerate().map(|(i, item)| {
            let open = self.expanded.contains(&i);
            let mut header = div()
                .id(ElementId::from((self.id.clone(), format!("{i}"))))
                .flex()
                .items_center()
                .justify_between()
                .py_4()
                .cursor_pointer()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(div().text_base().font_weight(gpui::FontWeight::MEDIUM).child(item.title))
                        .children(
                            item.subtitle.map(|s| div().text_sm().text_color(theme.muted).child(s)),
                        ),
                )
                .child(div().text_color(theme.muted).child(if open { "⌄" } else { "›" }));
            if let Some(f) = self.on_toggle.clone() {
                header = header.on_click(move |_, window, cx| f(&i, window, cx));
            }

            let mut row = div().flex().flex_col().child(header);
            if open {
                row = row.child(div().pb_4().text_sm().text_color(theme.muted).child(item.content));
            }
            match variant {
                Variant::Light | Variant::Shadow | Variant::Bordered if i != last => row.border_b_1().border_color(theme.border),
                Variant::Splitted => row.px_4().rounded_xl().bg(theme.surface).shadow_sm(),
                _ => row,
            }
        });

        let list = div().flex().flex_col().w_full().children(rows);
        match variant {
            Variant::Light => list,
            Variant::Shadow => list.px_4().rounded_xl().bg(theme.surface).shadow_md(),
            Variant::Bordered => list.px_4().rounded_xl().border_2().border_color(theme.default),
            Variant::Splitted => list.gap_2(),
        }
    }
}
