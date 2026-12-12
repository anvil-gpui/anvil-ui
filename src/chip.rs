//! Interactive tag: a pill that can be selected, clicked or closed.

use gpui::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, Hsla, IntoElement, ParentElement,
    RenderOnce, SharedString, Styled, Window, div, prelude::*, transparent_black,
};

use anvil_ui::Theme;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Variant {
    #[default]
    Solid,
    Flat,
    Bordered,
    Dot,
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

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;
type CloseHandler = Box<dyn Fn(&mut Window, &mut App) + 'static>;

/// Stateless interactive tag. Keep the selected/checked state in your view.
#[derive(IntoElement)]
pub struct Chip {
    id: ElementId,
    label: SharedString,
    variant: Variant,
    color: Color,
    size: Size,
    start: Option<AnyElement>,
    selected: bool,
    disabled: bool,
    on_click: Option<ClickHandler>,
    on_close: Option<CloseHandler>,
}

impl Chip {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            variant: Variant::default(),
            color: Color::default(),
            size: Size::default(),
            start: None,
            selected: false,
            disabled: false,
            on_click: None,
            on_close: None,
        }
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

    /// Leading element, e.g. an avatar or a glyph.
    pub fn start(mut self, el: impl IntoElement) -> Self {
        self.start = Some(el.into_any_element());
        self
    }

    /// Selected Flat/Bordered chips render as Solid.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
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

    /// Shows a small "×" at the end; clicking it calls `f` and does not trigger `on_click`.
    pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Box::new(f));
        self
    }
}

impl RenderOnce for Chip {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let (base, on_base): (Hsla, Hsla) = match self.color {
            Color::Default => (theme.default, theme.default_foreground),
            Color::Primary => (theme.primary, theme.primary_foreground),
            Color::Danger => (theme.danger, theme.danger_foreground),
        };
        let text_on_clear = if self.color == Color::Default { theme.foreground } else { base };

        let variant = match (self.selected, self.variant) {
            (true, Variant::Flat | Variant::Bordered) => Variant::Solid,
            (_, v) => v,
        };
        let (bg, fg, border) = match variant {
            Variant::Solid => (base, on_base, transparent_black()),
            Variant::Flat => (base.opacity(0.2), text_on_clear, transparent_black()),
            Variant::Bordered => (transparent_black(), text_on_clear, base),
            Variant::Dot => (transparent_black(), theme.foreground, theme.default),
        };
        let hover_bg = match variant {
            Variant::Solid => base.opacity(0.85),
            Variant::Flat => base.opacity(0.3),
            Variant::Bordered | Variant::Dot => base.opacity(0.15),
        };

        let el = div()
            .id(self.id.clone())
            .flex()
            .items_center()
            .gap_1()
            .rounded_full()
            .border_2()
            .border_color(border)
            .bg(bg)
            .text_color(fg)
            .font_weight(FontWeight::MEDIUM);

        let el = match self.size {
            Size::Sm => el.h_6().px_2().text_xs(),
            Size::Md => el.h_7().px_2p5().text_sm(),
            Size::Lg => el.h_8().px_3().text_base(),
        };

        let disabled = self.disabled;
        let close = self.on_close.map(|f| {
            // ponytail: close button is a plain div with a glyph, no icon set or focus ring.
            let btn = div()
                .id((self.id.clone(), "close"))
                .flex()
                .items_center()
                .justify_center()
                .size_4()
                .rounded_full()
                .child("×");
            if disabled {
                btn.into_any_element()
            } else {
                btn.cursor_pointer()
                    .hover(move |s| s.bg(fg.opacity(0.15)))
                    .on_click(move |_, window, cx| {
                        cx.stop_propagation();
                        f(window, cx);
                    })
                    .into_any_element()
            }
        });

        let el = el
            .children(self.start)
            .children((variant == Variant::Dot).then(|| div().size_2().rounded_full().bg(base)))
            .child(self.label)
            .children(close);

        if disabled {
            return el.opacity(0.5).cursor_not_allowed();
        }

        match self.on_click {
            Some(f) => el.cursor_pointer().hover(move |s| s.bg(hover_bg)).on_click(f),
            None => el,
        }
    }
}
