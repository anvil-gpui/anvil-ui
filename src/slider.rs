//! Slider with min, max and step, in three colors and sizes.

use gpui::{
    Bounds, Context, EventEmitter, Hsla, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Pixels, Point, SharedString, Window, canvas, div, prelude::*, px, relative, white,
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

/// Emitted whenever the value changes.
pub enum SliderEvent {
    Change(f32),
}

// ponytail: no keyboard (arrows/home/end) and no focus ring; add actions like input.rs if needed.
pub struct Slider {
    min: f32,
    max: f32,
    step: f32,
    value: f32,
    label: Option<SharedString>,
    show_value: bool,
    color: Color,
    size: Size,
    disabled: bool,
    bounds: Bounds<Pixels>,
    dragging: bool,
}

impl EventEmitter<SliderEvent> for Slider {}

impl Slider {
    /// Create inside `cx.new(|cx| Slider::new(cx).min(0.).max(100.))`.
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            min: 0.,
            max: 100.,
            step: 1.,
            value: 0.,
            label: None,
            show_value: false,
            color: Color::default(),
            size: Size::default(),
            disabled: false,
            bounds: Bounds::default(),
            dragging: false,
        }
    }

    pub fn min(mut self, min: f32) -> Self {
        self.min = min;
        self.value = self.snap(self.value);
        self
    }

    pub fn max(mut self, max: f32) -> Self {
        self.max = max;
        self.value = self.snap(self.value);
        self
    }

    pub fn step(mut self, step: f32) -> Self {
        self.step = step;
        self.value = self.snap(self.value);
        self
    }

    pub fn value(mut self, value: f32) -> Self {
        self.value = self.snap(value);
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn show_value(mut self, show: bool) -> Self {
        self.show_value = show;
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

    pub fn get_value(&self) -> f32 {
        self.value
    }

    pub fn set_value(&mut self, v: f32, cx: &mut Context<Self>) {
        let v = self.snap(v);
        if v != self.value {
            self.value = v;
            cx.emit(SliderEvent::Change(v));
            cx.notify();
        }
    }

    /// Snap to the step grid (anchored at min) and clamp.
    fn snap(&self, v: f32) -> f32 {
        let v = if self.step > 0. { self.min + ((v - self.min) / self.step).round() * self.step } else { v };
        v.clamp(self.min, self.max.max(self.min))
    }

    fn set_from_x(&mut self, p: Point<Pixels>, cx: &mut Context<Self>) {
        let w = f32::from(self.bounds.size.width);
        if w <= 0. {
            return;
        }
        let f = (f32::from(p.x - self.bounds.left()) / w).clamp(0., 1.);
        self.set_value(self.min + f * (self.max - self.min), cx);
    }

    fn fraction(&self) -> f32 {
        if self.max > self.min { (self.value - self.min) / (self.max - self.min) } else { 0. }
    }
}

impl Render for Slider {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let fill: Hsla = match self.color {
            Color::Default => theme.foreground,
            Color::Primary => theme.primary,
            Color::Danger => theme.danger,
        };
        let (track_h, thumb) = match self.size {
            Size::Sm => (4., 16.),
            Size::Md => (6., 20.),
            Size::Lg => (8., 24.),
        };
        let frac = self.fraction();
        let this = cx.entity();

        // Records the track bounds and follows the mouse window-wide while dragging.
        let probe = canvas(
            {
                let this = this.clone();
                move |bounds, _, cx| this.update(cx, |s, _| s.bounds = bounds)
            },
            {
                let this = this.clone();
                move |_, _, window, _| {
                    let t = this.clone();
                    window.on_mouse_event(move |e: &MouseMoveEvent, _, _, cx| {
                        t.update(cx, |s, cx| {
                            if s.dragging {
                                s.set_from_x(e.position, cx);
                            }
                        })
                    });
                    window.on_mouse_event(move |_: &MouseUpEvent, _, _, cx| {
                        this.update(cx, |s, _| s.dragging = false)
                    });
                }
            },
        )
        .absolute()
        .size_full();

        let mut track = div()
            .id("anvil-slider")
            .relative()
            .w_full()
            .h(px(thumb))
            .child(probe)
            .child(
                div()
                    .absolute()
                    .top(px((thumb - track_h) / 2.))
                    .left_0()
                    .right_0()
                    .h(px(track_h))
                    .rounded_full()
                    .bg(theme.default)
                    .child(div().h_full().w(relative(frac)).rounded_full().bg(fill)),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left(relative(frac))
                    .ml(px(-thumb / 2.))
                    .size(px(thumb))
                    .rounded_full()
                    .bg(white())
                    .border_2()
                    .border_color(fill)
                    .shadow_md(),
            );

        if self.disabled {
            track = track.cursor_not_allowed();
        } else {
            track = track.cursor_pointer().on_mouse_down(
                MouseButton::Left,
                cx.listener(|s, e: &MouseDownEvent, _, cx| {
                    s.dragging = true;
                    s.set_from_x(e.position, cx);
                }),
            );
        }

        let header = (self.label.is_some() || self.show_value).then(|| {
            div()
                .flex()
                .justify_between()
                .text_sm()
                .child(div().child(self.label.clone().unwrap_or_default()))
                .children(self.show_value.then(|| {
                    div().text_color(theme.muted).child({
                        // as many decimals as the step has, so 0.1 steps never print 0.30000001
                        let decimals = if self.step > 0. { (-self.step.log10()).ceil().max(0.) as usize } else { 2 };
                        format!("{:.*}", decimals, self.value)
                    })
                }))
        });

        let col = div().flex().flex_col().gap_2().w_full().children(header).child(track);
        if self.disabled { col.opacity(0.5) } else { col }
    }
}
