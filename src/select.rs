//! Dropdown picker (Entity: owns its open/closed state).

use gpui::{
    Bounds, Context, EventEmitter, FontWeight, Pixels, Render, SharedString, Window,
    anchored, canvas, deferred, div, prelude::*, px, transparent_black,
};

use anvil_ui::Theme;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Variant {
    #[default]
    Flat,
    Bordered,
    Faded,
    Underlined,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Size {
    Sm,
    #[default]
    Md,
    Lg,
}

/// Emitted with the new index when the user picks an option.
pub enum SelectEvent {
    Change(usize),
}

pub struct Select {
    label: Option<SharedString>,
    placeholder: SharedString,
    options: Vec<SharedString>,
    selected: Option<usize>,
    variant: Variant,
    size: Size,
    disabled: bool,
    open: bool,
    trigger_bounds: Bounds<Pixels>,
}

impl EventEmitter<SelectEvent> for Select {}

impl Select {
    /// Create inside `cx.new(|cx| Select::new(cx).options(["A", "B"]))`.
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            label: None,
            placeholder: SharedString::default(),
            options: Vec::new(),
            selected: None,
            variant: Variant::default(),
            size: Size::default(),
            disabled: false,
            open: false,
            trigger_bounds: Bounds::default(),
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn options(mut self, options: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.options = options.into_iter().map(Into::into).collect();
        self
    }

    pub fn selected(mut self, selected: Option<usize>) -> Self {
        self.selected = selected;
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

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn selected_index(&self) -> Option<usize> {
        self.selected
    }

    pub fn selected_label(&self) -> Option<&SharedString> {
        self.selected.and_then(|i| self.options.get(i))
    }

    /// Set programmatically; does not emit `Change`.
    pub fn set_selected(&mut self, selected: Option<usize>, cx: &mut Context<Self>) {
        self.selected = selected;
        cx.notify();
    }
}

impl Render for Select {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let this = cx.entity();

        let (h, text_size, radius) = match self.size {
            Size::Sm => (px(32.), px(12.), px(8.)),
            Size::Md => (px(40.), px(14.), px(12.)),
            Size::Lg => (px(48.), px(16.), px(14.)),
        };
        let (bg, border) = match self.variant {
            Variant::Flat => (theme.default.opacity(if self.open { 0.45 } else { 0.3 }), transparent_black()),
            Variant::Bordered => (transparent_black(), if self.open { theme.foreground } else { theme.default }),
            Variant::Faded => (
                theme.default.opacity(0.15),
                if self.open { theme.foreground } else { theme.default.opacity(0.6) },
            ),
            Variant::Underlined => (transparent_black(), transparent_black()),
        };

        let (text, color) = match self.selected_label() {
            Some(l) => (l.clone(), theme.foreground),
            None => (self.placeholder.clone(), theme.muted),
        };

        let mut trigger = div()
            .id("anvil-select")
            .relative()
            .flex()
            .items_center()
            .justify_between()
            .h(h)
            .px_3()
            .bg(bg)
            .text_size(text_size)
            .text_color(color)
            .child(div().overflow_hidden().child(text))
            .child(div().text_color(theme.muted).child("⌄"))
            // Records the trigger's bounds each frame for popup width and outside-click checks.
            .child(
                canvas(
                    {
                        let this = this.clone();
                        move |b, _, cx| this.update(cx, |s, _| s.trigger_bounds = b)
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            );
        trigger = if self.variant == Variant::Underlined {
            trigger
                .border_b_2()
                .border_color(if self.open { theme.foreground } else { theme.default })
        } else {
            trigger.rounded(radius).border_2().border_color(border)
        };
        trigger = if self.disabled {
            trigger.opacity(0.5).cursor_not_allowed()
        } else {
            trigger.cursor_pointer().on_click(cx.listener(|s, _, _, cx| {
                s.open = !s.open;
                cx.notify();
            }))
        };

        // ponytail: no Escape / arrow-key navigation, no flip-above when near the window bottom
        let popup = (self.open && !self.disabled).then(|| {
            let rows = self.options.iter().enumerate().map(|(i, opt)| {
                let this = this.clone();
                div()
                    .id(("anvil-select-opt", i))
                    .flex()
                    .items_center()
                    .justify_between()
                    .px_2()
                    .py_1p5()
                    .rounded_lg()
                    .text_sm()
                    .cursor_pointer()
                    .hover(move |s| s.bg(theme.default.opacity(0.4)))
                    .on_click(move |_, _, cx| {
                        this.update(cx, |s, cx| {
                            s.selected = Some(i);
                            s.open = false;
                            cx.emit(SelectEvent::Change(i));
                            cx.notify();
                        })
                    })
                    .child(opt.clone())
                    .children((self.selected == Some(i)).then(|| div().text_color(theme.primary).child("✓")))
            });
            let bounds = self.trigger_bounds;
            let out = this.clone();
            deferred(
                anchored().snap_to_window().child(
                    div()
                        .id("anvil-select-popup")
                        .mt_1()
                        .min_w(bounds.size.width)
                        .flex()
                        .flex_col()
                        .p_1()
                        .bg(theme.surface)
                        .text_color(theme.foreground)
                        .border_1()
                        .border_color(theme.border)
                        .rounded_xl()
                        .shadow_lg()
                        .occlude()
                        .on_mouse_down_out(move |e, _, cx| {
                            // a press on the trigger is handled by its own click toggle
                            if !bounds.contains(&e.position) {
                                out.update(cx, |s, cx| {
                                    s.open = false;
                                    cx.notify();
                                });
                            }
                        })
                        .children(rows),
                ),
            )
            .with_priority(100)
        });

        div()
            .flex()
            .flex_col()
            .gap_1p5()
            .w_full()
            .children(self.label.clone().map(|l| {
                div().text_sm().font_weight(FontWeight::MEDIUM).text_color(theme.foreground).child(l)
            }))
            // anchored() is absolutely positioned, so pin it to the trigger's bottom edge
            .child(
                div()
                    .relative()
                    .child(trigger)
                    .child(div().absolute().top(gpui::relative(1.)).left_0().children(popup)),
            )
    }
}
