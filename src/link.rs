//! Link in three colors and sizes, with underline and external options.

use anvil_ui::Theme;
use gpui::{
    App, ClickEvent, ElementId, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, div, prelude::*,
};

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
pub enum Underline {
    None,
    #[default]
    Hover,
    Always,
}

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

// ponytail: no visited state, no keyboard focus ring, no URL validation; external is a text glyph.
#[derive(IntoElement)]
pub struct Link {
    id: ElementId,
    label: SharedString,
    href: Option<SharedString>,
    color: Color,
    size: Size,
    underline: Underline,
    external: bool,
    disabled: bool,
    on_click: Option<ClickHandler>,
}

impl Link {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            href: None,
            color: Color::default(),
            size: Size::default(),
            underline: Underline::default(),
            external: false,
            disabled: false,
            on_click: None,
        }
    }

    /// Opens this URL in the default browser on click (runs before `on_click`).
    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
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

    pub fn underline(mut self, underline: Underline) -> Self {
        self.underline = underline;
        self
    }

    /// Appends " ↗" to the label to flag a link that leaves the app.
    pub fn external(mut self, external: bool) -> Self {
        self.external = external;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }
}

impl RenderOnce for Link {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let color = match self.color {
            Color::Default => theme.foreground,
            Color::Primary => theme.primary,
            Color::Danger => theme.danger,
        };
        let label: SharedString = if self.external {
            format!("{} ↗", self.label).into()
        } else {
            self.label
        };

        let el = div().id(self.id).text_color(color).child(label);
        let el = match self.size {
            Size::Sm => el.text_sm(),
            Size::Md => el.text_base(),
            Size::Lg => el.text_lg(),
        };
        let el = match self.underline {
            Underline::Always => el.underline(),
            Underline::Hover | Underline::None => el,
        };

        if self.disabled {
            return el.opacity(0.5).cursor_not_allowed();
        }

        let hover_underline = self.underline == Underline::Hover;
        let el = el.cursor_pointer().hover(move |s| {
            let s = s.opacity(0.8);
            if hover_underline { s.underline() } else { s }
        });

        let href = self.href;
        let on_click = self.on_click;
        if href.is_none() && on_click.is_none() {
            return el;
        }
        el.on_click(move |ev, window, cx| {
            if let Some(href) = &href {
                cx.open_url(href);
            }
            if let Some(f) = &on_click {
                f(ev, window, cx);
            }
        })
    }
}
