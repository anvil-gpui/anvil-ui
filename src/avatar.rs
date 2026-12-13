//! Avatar (initials or image) and overlapping avatar group.

use gpui::{
    AnyElement, App, FontWeight, Hsla, IntoElement, ObjectFit, ParentElement, RenderOnce,
    SharedString, Styled, Window, div, img, prelude::*, px,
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
pub enum Size {
    Sm,
    #[default]
    Md,
    Lg,
}

/// Initials of the first two words, e.g. "Ada Lovelace" -> "AL".
fn initials(name: &str) -> String {
    name.split_whitespace()
        .take(2)
        .filter_map(|word| word.chars().next())
        .flat_map(|c| c.to_uppercase())
        .collect()
}

// ponytail: no loading state; the initials simply stay visible behind the image until it draws.
#[derive(IntoElement)]
pub struct Avatar {
    name: SharedString,
    src: Option<SharedString>,
    size: Size,
    color: Color,
    bordered: bool,
}

impl Avatar {
    pub fn new(name: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            src: None,
            size: Size::default(),
            color: Color::default(),
            bordered: false,
        }
    }

    /// Image path or URL, drawn over the initials.
    pub fn src(mut self, src: impl Into<SharedString>) -> Self {
        self.src = Some(src.into());
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }
}

impl RenderOnce for Avatar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let (base, on_base): (Hsla, Hsla) = match self.color {
            Color::Default => (theme.default, theme.default_foreground),
            Color::Primary => (theme.primary, theme.primary_foreground),
            Color::Danger => (theme.danger, theme.danger_foreground),
        };

        let circle = div()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .flex_none()
            .rounded_full()
            .overflow_hidden()
            .bg(base)
            .text_color(on_base)
            .font_weight(FontWeight::MEDIUM)
            .child(initials(&self.name));
        let circle = match self.size {
            Size::Sm => circle.size(px(32.)).text_xs(),
            Size::Md => circle.size(px(40.)).text_sm(),
            Size::Lg => circle.size(px(56.)).text_lg(),
        };
        let circle = match self.src {
            Some(src) => circle.child(
                img(src)
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .object_fit(ObjectFit::Cover),
            ),
            None => circle,
        };

        // ponytail: ring is a padded border wrapper, so a bordered avatar is 4px larger per side.
        if self.bordered {
            div()
                .flex_none()
                .rounded_full()
                .border_2()
                .border_color(base)
                .p(px(2.))
                .child(circle)
        } else {
            circle
        }
    }
}

/// Avatars in a row, each overlapping the previous by 8px.
#[derive(IntoElement, Default)]
pub struct AvatarGroup {
    children: Vec<AnyElement>,
}

impl AvatarGroup {
    pub fn new() -> Self {
        Self::default()
    }
}

impl ParentElement for AvatarGroup {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for AvatarGroup {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        div().flex().flex_row().items_center().children(
            self.children.into_iter().enumerate().map(|(i, child)| {
                div()
                    .rounded_full()
                    .border_2()
                    .border_color(theme.background)
                    .when(i > 0, |d| d.ml(px(-8.)))
                    .child(child)
            }),
        )
    }
}
