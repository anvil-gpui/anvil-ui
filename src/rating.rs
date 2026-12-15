//! Star rating (Mantine style) with half-star support, hover preview and keyboard control.

use gpui::{
    App, Bounds, Context, EventEmitter, FocusHandle, Focusable, Hsla, IntoElement, KeyBinding,
    MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, Render, Window, actions, canvas, div,
    hsla, prelude::*, px, relative,
};

use crate::Theme;

actions!(anvil_rating, [Decrease, Increase]);

const CONTEXT: &str = "AnvilRating";

/// Register key bindings (left/right); call once at startup.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("left", Decrease, Some(CONTEXT)),
        KeyBinding::new("right", Increase, Some(CONTEXT)),
    ]);
}

/// Star size.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Size {
    Sm,
    Md,
    Lg,
}

/// Emitted when the user changes the value.
pub enum RatingEvent {
    /// The new value (0 = cleared).
    Change(f32),
}

/// Rating value for a pointer at `x` over the star with index `index` spanning `left..left + width`.
/// Whole stars give `index + 1`; with `fractions = 2` the left half gives `index + 0.5`.
pub fn value_at(index: usize, x: f32, left: f32, width: f32, fractions: u32) -> f32 {
    let f = if width > 0. { ((x - left) / width).clamp(0., 1.) } else { 1. };
    let fr = fractions.max(1) as f32;
    index as f32 + (f * fr).ceil().max(1.) / fr
}

/// Star rating entity.
pub struct Rating {
    count: usize,
    value: f32,
    fractions: u32,
    read_only: bool,
    size: Size,
    color: Hsla,
    hover: Option<f32>,
    bounds: Vec<Bounds<Pixels>>,
    focus: FocusHandle,
}

impl EventEmitter<RatingEvent> for Rating {}

impl Focusable for Rating {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Rating {
    /// A 5-star, whole-star, editable rating at 0.
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            count: 5,
            value: 0.,
            fractions: 1,
            read_only: false,
            size: Size::Md,
            // ponytail: Theme has no warning token, so amber is hard-coded; move to Theme once one exists
            color: hsla(43. / 360., 0.96, 0.56, 1.),
            hover: None,
            bounds: vec![Bounds::default(); 5],
            focus: cx.focus_handle(),
        }
    }

    /// Number of stars.
    pub fn count(mut self, count: usize) -> Self {
        self.count = count.max(1);
        self.bounds = vec![Bounds::default(); self.count];
        self.value = self.value.min(self.count as f32);
        self
    }

    /// Initial value (clamped to `0..=count`).
    pub fn value(mut self, value: f32) -> Self {
        self.value = value.clamp(0., self.count as f32);
        self
    }

    /// Steps per star: 1 = whole stars, 2 = half stars.
    pub fn fractions(mut self, fractions: u32) -> Self {
        self.fractions = fractions.max(1);
        self
    }

    /// Display only: no hover, click or keyboard.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// Star size.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Filled star color.
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = color;
        self
    }

    /// Current value.
    pub fn get(&self) -> f32 {
        self.value
    }

    /// Sets the value (clamped) and emits `Change` if it differs.
    pub fn set_value(&mut self, v: f32, cx: &mut Context<Self>) {
        let v = v.clamp(0., self.count as f32);
        if (v - self.value).abs() > f32::EPSILON {
            self.value = v;
            cx.emit(RatingEvent::Change(v));
        }
        cx.notify();
    }

    /// Value under pointer x, using the recorded star bounds.
    fn value_for_x(&self, x: f32) -> Option<f32> {
        let i = self.bounds.iter().position(|b| x <= f32::from(b.right())).unwrap_or(self.count - 1);
        let b = self.bounds[i];
        (f32::from(b.size.width) > 0.)
            .then(|| value_at(i, x, f32::from(b.left()), f32::from(b.size.width), self.fractions))
    }

    fn step(&mut self, dir: f32, cx: &mut Context<Self>) {
        if !self.read_only {
            self.set_value(self.value + dir / self.fractions as f32, cx);
        }
    }
}

impl Render for Rating {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let px_size = match self.size {
            Size::Sm => 16.,
            Size::Md => 24.,
            Size::Lg => 32.,
        };
        let shown = self.hover.unwrap_or(self.value);
        let this = cx.entity();
        let glyph = move |c: Hsla| {
            // ponytail: "★" is a font glyph, not a drawn icon; swap for svg() if a font lacks it
            div().w(px(px_size)).h(px(px_size)).flex_none().flex().items_center().justify_center()
                .text_size(px(px_size * 0.9)).text_color(c).child("★")
        };

        let mut row = div().id("anvil-rating").flex().gap_1().key_context(CONTEXT).track_focus(&self.focus);
        for i in 0..self.count {
            let filled = (shown - i as f32).clamp(0., 1.);
            let this = this.clone();
            let probe = canvas(
                move |b, _, cx| this.update(cx, |s, _| s.bounds[i] = b),
                |_, _, _, _| {},
            )
            .absolute()
            .size_full();
            let mut star = div().relative().size(px(px_size)).flex_none().child(probe).child(glyph(theme.default));
            if filled > 0. {
                star = star.child(
                    div().absolute().top_0().left_0().h_full().w(relative(filled)).overflow_hidden()
                        .child(glyph(self.color)),
                );
            }
            row = row.child(star);
        }

        if !self.read_only {
            row = row
                .cursor_pointer()
                .on_mouse_move(cx.listener(|s, e: &MouseMoveEvent, _, cx| {
                    s.hover = s.value_for_x(f32::from(e.position.x));
                    cx.notify();
                }))
                .on_hover(cx.listener(|s, over: &bool, _, cx| {
                    if !over && s.hover.take().is_some() {
                        cx.notify();
                    }
                }))
                .on_mouse_down(MouseButton::Left, cx.listener(|s, e: &MouseDownEvent, window, cx| {
                    window.focus(&s.focus, cx);
                    if let Some(v) = s.value_for_x(f32::from(e.position.x)) {
                        // clicking the current value again clears it (Mantine)
                        s.set_value(if (v - s.value).abs() < f32::EPSILON { 0. } else { v }, cx);
                    }
                }))
                .on_action(cx.listener(|s, _: &Decrease, _, cx| s.step(-1., cx)))
                .on_action(cx.listener(|s, _: &Increase, _, cx| s.step(1., cx)));
        }
        row
    }
}

#[cfg(test)]
mod tests {
    use super::value_at;

    #[test]
    fn whole_stars() {
        assert_eq!(value_at(0, 0., 0., 20., 1), 1.);
        assert_eq!(value_at(2, 5., 0., 20., 1), 3.);
        assert_eq!(value_at(2, 99., 0., 20., 1), 3.); // past the right edge clamps
        assert_eq!(value_at(2, -9., 0., 20., 1), 3.);
    }

    #[test]
    fn half_stars() {
        assert_eq!(value_at(0, 0., 0., 20., 2), 0.5); // left edge
        assert_eq!(value_at(0, 10., 0., 20., 2), 0.5); // exactly mid
        assert_eq!(value_at(0, 10.1, 0., 20., 2), 1.);
        assert_eq!(value_at(3, 50., 40., 20., 2), 3.5);
        assert_eq!(value_at(3, 60., 40., 20., 2), 4.); // right edge
    }
}
