//! Toggle switch in three colors and sizes.

use gpui::{
    App, ElementId, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div,
    prelude::*, px, rgb,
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

type ChangeHandler = Box<dyn Fn(&bool, &mut Window, &mut App) + 'static>;

#[derive(IntoElement)]
pub struct Switch {
    id: ElementId,
    label: Option<SharedString>,
    checked: bool,
    color: Color,
    size: Size,
    disabled: bool,
    on_change: Option<ChangeHandler>,
}

impl Switch {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            checked: false,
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

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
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

    /// Receives the new value.
    pub fn on_change(mut self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Box::new(f));
        self
    }
}

impl RenderOnce for Switch {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let on_color = match self.color {
            Color::Default => theme.muted, // foreground would hide the white thumb in dark mode
            Color::Primary => theme.primary,
            Color::Danger => theme.danger,
        };
        let off_color = theme.default;
        let (track_bg, hover_bg) = if self.checked {
            (on_color, on_color.opacity(0.9))
        } else {
            (off_color, off_color.opacity(0.8))
        };

        let (w, h) = match self.size {
            Size::Sm => (40.0, 24.0),
            Size::Md => (48.0, 28.0),
            Size::Lg => (56.0, 32.0),
        };

        // ponytail: no thumb slide animation (thumb snaps via justify_start/end)
        let thumb = div().size(px(h - 8.0)).rounded_full().bg(rgb(0xffffff));
        let track = div()
            .w(px(w))
            .h(px(h))
            .p(px(4.0))
            .flex()
            .items_center()
            .map(|d| if self.checked { d.justify_end() } else { d.justify_start() })
            .rounded_full()
            .bg(track_bg)
            .child(thumb);

        let mut row = div()
            .id(self.id)
            .flex()
            .items_center()
            .gap_2()
            .text_color(theme.foreground)
            .child(track.when(!self.disabled, |t| t.hover(move |s| s.bg(hover_bg))));

        if let Some(label) = self.label {
            row = row.child(div().map(|d| match self.size {
                Size::Sm => d.text_xs(),
                Size::Md => d.text_sm(),
                Size::Lg => d.text_base(),
            }).child(label));
        }

        if self.disabled {
            return row.opacity(0.5).cursor_not_allowed();
        }

        let row = row.cursor_pointer();
        match self.on_change {
            Some(f) => {
                let next = !self.checked;
                row.on_click(move |_, window, cx| f(&next, window, cx))
            }
            None => row,
        }
    }
}
