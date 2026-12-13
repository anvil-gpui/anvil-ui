//! Card with header, body and footer slots; shadow or bordered.

use gpui::{
    AnyElement, App, IntoElement, ParentElement, Pixels, RenderOnce, Styled, Window, div,
};

use anvil_ui::Theme;

/// A raised container with an optional header, body and footer.
#[derive(IntoElement)]
pub struct Card {
    header: Option<AnyElement>,
    children: Vec<AnyElement>,
    footer: Option<AnyElement>,
    shadow: bool,
    bordered: bool,
    width: Option<Pixels>,
}

impl Default for Card {
    fn default() -> Self {
        Self {
            header: None,
            children: Vec::new(),
            footer: None,
            shadow: true,
            bordered: false,
            width: None,
        }
    }
}

impl Card {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }

    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    pub fn shadow(mut self, shadow: bool) -> Self {
        self.shadow = shadow;
        self
    }

    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    pub fn width(mut self, width: Pixels) -> Self {
        self.width = Some(width);
        self
    }
}

impl ParentElement for Card {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Card {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let card = div()
            .flex()
            .flex_col()
            .bg(theme.surface)
            .rounded_xl()
            .overflow_hidden()
            .text_color(theme.foreground);
        let card = if self.shadow { card.shadow_md() } else { card };
        let card = if self.bordered { card.border_1().border_color(theme.border) } else { card };
        let card = match self.width {
            Some(width) => card.w(width),
            None => card,
        };

        let body = (!self.children.is_empty()).then(|| {
            div().px_4().py_3().flex().flex_col().gap_2().children(self.children)
        });
        let header = self.header.map(|header| {
            div().px_4().py_3().flex().items_center().gap_2().child(header)
        });
        let footer = self.footer.map(|footer| {
            div()
                .px_4()
                .py_3()
                .flex()
                .items_center()
                .gap_2()
                .border_t_1()
                .border_color(theme.border)
                .child(footer)
        });

        card.children(header).children(body).children(footer)
    }
}
