//! Stepper / wizard (Mantine style). Entity; the host renders the active step's content.

use anvil_ui::Theme;
use gpui::{
    Context, EventEmitter, Hsla, IntoElement, Render, SharedString, Window, div, prelude::*, px,
};

/// Emitted when the active step changes.
pub enum StepperEvent {
    Change(usize),
}

struct Step {
    title: SharedString,
    description: Option<SharedString>,
}

pub struct Stepper {
    steps: Vec<Step>,
    errors: Vec<bool>,
    active: usize,
    vertical: bool,
    allow_jump: bool,
}

impl EventEmitter<StepperEvent> for Stepper {}

impl Stepper {
    pub fn new() -> Self {
        Self { steps: vec![], errors: vec![], active: 0, vertical: false, allow_jump: false }
    }

    pub fn step(mut self, title: impl Into<SharedString>) -> Self {
        self.steps.push(Step { title: title.into(), description: None });
        self.errors.push(false);
        self
    }

    /// Adds a step with a description line under the title.
    pub fn step_with(mut self, title: impl Into<SharedString>, description: impl Into<SharedString>) -> Self {
        self = self.step(title);
        self.steps.last_mut().unwrap().description = Some(description.into());
        self
    }

    pub fn vertical(mut self, vertical: bool) -> Self {
        self.vertical = vertical;
        self
    }

    /// Completed steps become clickable to go back.
    pub fn allow_jump(mut self, allow: bool) -> Self {
        self.allow_jump = allow;
        self
    }

    /// Initial active step (clamped); equal to the step count means completed.
    pub fn active_step(mut self, i: usize) -> Self {
        self.active = i.min(self.steps.len());
        self
    }

    /// Index of the active step; equals the step count once completed.
    pub fn active(&self) -> usize {
        self.active
    }

    pub fn is_completed(&self) -> bool {
        self.active >= self.steps.len()
    }

    pub fn next(&mut self, cx: &mut Context<Self>) {
        self.set_active(self.active + 1, cx);
    }

    pub fn back(&mut self, cx: &mut Context<Self>) {
        self.set_active(self.active.saturating_sub(1), cx);
    }

    pub fn set_active(&mut self, i: usize, cx: &mut Context<Self>) {
        let i = i.min(self.steps.len());
        if i != self.active {
            self.active = i;
            cx.emit(StepperEvent::Change(i));
            cx.notify();
        }
    }

    pub fn set_error(&mut self, step: usize, error: bool, cx: &mut Context<Self>) {
        if let Some(e) = self.errors.get_mut(step) {
            *e = error;
            cx.notify();
        }
    }
}

impl Default for Stepper {
    fn default() -> Self {
        Self::new()
    }
}

const DOT: f32 = 32.;
const LINE: f32 = 2.;

impl Render for Stepper {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let n = self.steps.len();
        let line = |filled: bool| -> Hsla { if filled { theme.primary } else { theme.default } };
        let mut root = div().flex().gap_2();
        root = if self.vertical { root.flex_col() } else { root.flex_row().items_start() };

        for (i, step) in self.steps.iter().enumerate() {
            let done = i < self.active;
            let err = self.errors[i];
            let current = i == self.active;
            // ponytail: "✓" / "!" are font glyphs, not drawn icons; swap for svg() if a font lacks them
            let (bg, border, fg, label) = if err {
                (theme.danger, theme.danger, theme.danger_foreground, "!".to_string())
            } else if done {
                (theme.primary, theme.primary, theme.primary_foreground, "✓".to_string())
            } else if current {
                (theme.background, theme.primary, theme.primary, (i + 1).to_string())
            } else {
                (theme.background, theme.default, theme.muted, (i + 1).to_string())
            };
            let dot = div()
                .size(px(DOT))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .border_2()
                .border_color(border)
                .bg(bg)
                .text_color(fg)
                .text_sm()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .child(label);
            let text = div()
                .flex()
                .flex_col()
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(if err { theme.danger } else if done || current { theme.foreground } else { theme.muted })
                        .child(step.title.clone()),
                )
                .children(step.description.clone().map(|d| div().text_xs().text_color(theme.muted).child(d)));
            let connector = (i + 1 < n).then(|| {
                let c = div().bg(line(done)).rounded_full();
                if self.vertical { c.w(px(LINE)).flex_1().min_h(px(24.)) } else { c.h(px(LINE)).flex_1().min_w(px(24.)).mt(px(DOT / 2. - LINE / 2.)) }
            });
            let item = div().id(("step", i)).flex().gap_2().items_start().child(dot).child(text);
            let item = if self.allow_jump && done {
                item.cursor_pointer().on_click(cx.listener(move |this, _, _, cx| this.set_active(i, cx)))
            } else {
                item
            };
            if self.vertical {
                // ponytail: fixed 28px vertical gap; make it content-sized if hosts put content between steps
                root = root.child(
                    div().flex().flex_col().child(item).children(connector.map(|c| {
                        div().ml(px(DOT / 2. - LINE / 2.)).my_1().flex().flex_col().h(px(28.)).child(c)
                    })),
                );
            } else {
                root = root.child(item).children(connector);
            }
        }
        root
    }
}
