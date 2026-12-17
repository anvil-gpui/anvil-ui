//! Numeric input with stepper buttons, min/max clamping and precision (HeroUI/Mantine NumberInput).
//!
//! Composes an [`Input`] entity; the host configures label/placeholder/size on it.

use gpui::{
    App, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, KeyBinding, Render,
    SharedString, Window, actions, div, prelude::*, px,
};

use crate::{Input, Theme};

actions!(anvil_number_input, [Increment, Decrement, Commit]);

const CONTEXT: &str = "AnvilNumberInput";

/// Binds ArrowUp / ArrowDown / Enter for focused number inputs. Call once at startup.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("up", Increment, Some(CONTEXT)),
        KeyBinding::new("down", Decrement, Some(CONTEXT)),
        KeyBinding::new("enter", Commit, Some(CONTEXT)),
    ]);
}

/// Emitted when the committed value changes (step, enter, blur or `set_value`).
pub enum NumberInputEvent {
    /// The new value; `None` when the field was cleared.
    Change(Option<f64>),
}

/// Pure core: parse `text`, move it by `dir` steps (-1, 0, 1), clamp and round.
///
/// Empty text commits as `None` (steps start from 0); unparseable text falls back to `fallback`.
pub fn resolve(
    text: &str,
    fallback: Option<f64>,
    dir: i32,
    min: f64,
    max: f64,
    step: f64,
    precision: usize,
) -> Option<f64> {
    let t = text.trim();
    let base = if t.is_empty() {
        (dir != 0).then_some(0.0)
    } else {
        t.parse::<f64>().ok().filter(|v| v.is_finite()).or(fallback)
    }?;
    let scale = 10f64.powi(precision as i32);
    let v = (base + f64::from(dir) * step).clamp(min, max);
    Some((v * scale).round() / scale)
}

/// Renders a value with a fixed number of decimals.
pub fn format_value(v: Option<f64>, precision: usize) -> String {
    v.map(|v| format!("{v:.precision$}")).unwrap_or_default()
}

/// A numeric field with − / + buttons, ArrowUp/Down stepping and clamped commit on blur/enter.
pub struct NumberInput {
    input: Entity<Input>,
    value: Option<f64>,
    min: f64,
    max: f64,
    step: f64,
    precision: usize,
    hooked: bool,
    start: Option<SharedString>,
    end: Option<SharedString>,
}

impl EventEmitter<NumberInputEvent> for NumberInput {}

impl NumberInput {
    /// Wraps an [`Input`] entity (set its label, placeholder, size, variant yourself).
    pub fn new(input: Entity<Input>) -> Self {
        Self { input, value: None, min: f64::MIN, max: f64::MAX, step: 1.0, precision: 0, hooked: false, start: None, end: None }
    }

    /// Lower bound (inclusive).
    pub fn min(mut self, min: f64) -> Self {
        self.min = min;
        self
    }

    /// Upper bound (inclusive).
    pub fn max(mut self, max: f64) -> Self {
        self.max = max;
        self
    }

    /// Amount added or removed per step (default 1).
    pub fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }

    /// Decimal places shown and rounded to (default 0, so set it when step is fractional).
    pub fn precision(mut self, precision: usize) -> Self {
        self.precision = precision;
        self
    }

    /// Start adornment such as `"$"`; forwarded to the wrapped [`Input`] on first render.
    pub fn start_content(mut self, content: impl Into<SharedString>) -> Self {
        self.start = Some(content.into());
        self
    }

    /// End adornment such as `"kg"`; forwarded to the wrapped [`Input`] on first render.
    pub fn end_content(mut self, content: impl Into<SharedString>) -> Self {
        self.end = Some(content.into());
        self
    }

    /// The last committed value.
    pub fn value(&self) -> Option<f64> {
        self.value
    }

    /// Sets the value (clamped and rounded) and updates the text; does not emit.
    pub fn set_value(&mut self, v: Option<f64>, cx: &mut Context<Self>) {
        self.value = v.and_then(|v| resolve(&v.to_string(), None, 0, self.min, self.max, self.step, self.precision));
        let text = format_value(self.value, self.precision);
        self.input.update(cx, |i, cx| i.set_text(text, cx));
        cx.notify();
    }

    fn apply(&mut self, dir: i32, cx: &mut Context<Self>) {
        let text = self.input.read(cx).text().to_string();
        let new = resolve(&text, self.value, dir, self.min, self.max, self.step, self.precision);
        let text = format_value(new, self.precision);
        self.input.update(cx, |i, cx| i.set_text(text, cx));
        if new != self.value {
            self.value = new;
            cx.emit(NumberInputEvent::Change(new));
        }
        cx.notify();
    }

    fn button(&self, id: &'static str, glyph: &'static str, dir: i32, disabled: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let b = div()
            .id(id)
            .size(px(40.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(12.))
            .bg(theme.default.opacity(0.3))
            .text_color(if disabled { theme.muted } else { theme.foreground })
            .child(glyph);
        if disabled {
            b.opacity(0.5).cursor_not_allowed()
        } else {
            b.cursor_pointer()
                .hover(|s| s.bg(theme.default.opacity(0.5)))
                .on_click(cx.listener(move |this, _, _, cx| this.apply(dir, cx)))
        }
    }
}

impl Focusable for NumberInput {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.input.read(cx).focus_handle(cx)
    }
}

impl Render for NumberInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.hooked {
            self.hooked = true;
            let (start, end) = (self.start.take(), self.end.take());
            self.input.update(cx, |i, cx| {
                if start.is_some() {
                    i.set_start_content(start, cx);
                }
                if end.is_some() {
                    i.set_end_content(end, cx);
                }
            });
            let handle = self.input.read(cx).focus_handle(cx);
            cx.on_focus_out(&handle, window, |this, _, _, cx| this.apply(0, cx)).detach();
        }
        let (at_min, at_max) = (
            self.value.is_some_and(|v| v <= self.min),
            self.value.is_some_and(|v| v >= self.max),
        );
        div()
            .key_context(CONTEXT)
            .on_action(cx.listener(|this, _: &Increment, _, cx| this.apply(1, cx)))
            .on_action(cx.listener(|this, _: &Decrement, _, cx| this.apply(-1, cx)))
            .on_action(cx.listener(|this, _: &Commit, _, cx| this.apply(0, cx)))
            .flex()
            .items_end()
            .gap_2()
            .child(div().flex_1().child(self.input.clone()))
            .child(self.button("dec", "−", -1, at_min, cx))
            .child(self.button("inc", "+", 1, at_max, cx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(t: &str, fb: Option<f64>, dir: i32) -> Option<f64> {
        resolve(t, fb, dir, 0.0, 10.0, 1.0, 0)
    }

    #[test]
    fn bounds_and_steps() {
        assert_eq!(r("5", None, 1), Some(6.0));
        assert_eq!(r("10", None, 1), Some(10.0));
        assert_eq!(r("0", None, -1), Some(0.0));
        assert_eq!(r("99", None, 0), Some(10.0));
        assert_eq!(r("-4", None, 0), Some(0.0));
    }

    #[test]
    fn precision_rounding() {
        assert_eq!(resolve("1.005", None, 0, 0.0, 100.0, 0.1, 2), Some(1.0));
        assert_eq!(resolve("0.1", None, 1, 0.0, 100.0, 0.2, 1), Some(0.3));
        assert_eq!(format_value(Some(3.0), 2), "3.00");
    }

    #[test]
    fn invalid_and_empty() {
        assert_eq!(r("abc", Some(4.0), 0), Some(4.0));
        assert_eq!(r("abc", None, 0), None);
        assert_eq!(r("NaN", Some(2.0), 0), Some(2.0));
        assert_eq!(r("", Some(4.0), 0), None);
        assert_eq!(r("  ", None, 1), Some(1.0)); // step from empty starts at 0
        assert_eq!(resolve("", None, -1, 5.0, 10.0, 1.0, 0), Some(5.0));
    }
}
