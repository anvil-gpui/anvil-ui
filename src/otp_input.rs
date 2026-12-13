//! One-time-code input (shadcn InputOTP style). Entity; handles keys itself.

use std::time::Duration;

use anvil_ui::Theme;
use gpui::{
    App, Context, EventEmitter, FocusHandle, Focusable, KeyBinding, KeyDownEvent, MouseButton,
    SharedString, Window, actions, div, prelude::*, px,
};

actions!(anvil_otp, [Backspace, Left, Right, Paste]);

const CONTEXT: &str = "AnvilOtp";

#[cfg(target_os = "macos")]
macro_rules! cmd { ($k:literal) => { concat!("cmd-", $k) }; }
#[cfg(not(target_os = "macos"))]
macro_rules! cmd { ($k:literal) => { concat!("ctrl-", $k) }; }

/// Binds backspace / left / right / paste. Call once at startup.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("backspace", Backspace, Some(CONTEXT)),
        KeyBinding::new("left", Left, Some(CONTEXT)),
        KeyBinding::new("right", Right, Some(CONTEXT)),
        KeyBinding::new(cmd!("v"), Paste, Some(CONTEXT)),
    ]);
}

pub enum OtpEvent {
    Change(String),
    Complete(String),
}

/// Returns the (uppercased) char if allowed: digits only when `numeric`, else A-Z0-9.
pub fn accept(c: char, numeric: bool) -> Option<char> {
    if c.is_ascii_digit() || (!numeric && c.is_ascii_alphabetic()) {
        Some(c.to_ascii_uppercase())
    } else {
        None
    }
}

/// Fills slots from `at` with the valid chars of `text`; returns the new slots and the next active slot.
pub fn apply_paste(
    current: &[Option<char>],
    at: usize,
    text: &str,
    numeric: bool,
) -> (Vec<Option<char>>, usize) {
    let mut slots = current.to_vec();
    let mut i = at;
    for c in text.chars().filter_map(|c| accept(c, numeric)) {
        if i >= slots.len() {
            break;
        }
        slots[i] = Some(c);
        i += 1;
    }
    let next = i.min(slots.len().saturating_sub(1));
    (slots, next)
}

pub struct OtpInput {
    focus_handle: FocusHandle,
    slots: Vec<Option<char>>,
    value: String,
    active: usize,
    groups: Vec<usize>,
    numeric: bool,
    masked: bool,
    invalid: bool,
    disabled: bool,
    label: Option<SharedString>,
    caret: bool,
    focused: bool,
}

impl EventEmitter<OtpEvent> for OtpInput {}

impl Focusable for OtpInput {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl OtpInput {
    pub fn new(cx: &mut Context<Self>) -> Self {
        // Caret blink; ends when the entity is dropped.
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_millis(500)).await;
                if this
                    .update(cx, |t, cx| {
                        // only redraw while focused; render records focus each frame
                        if t.focused {
                            t.caret = !t.caret;
                            cx.notify();
                        }
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
        Self {
            focus_handle: cx.focus_handle(),
            slots: vec![None; 6],
            value: String::new(),
            active: 0,
            groups: vec![6],
            numeric: true,
            masked: false,
            invalid: false,
            disabled: false,
            label: None,
            caret: true,
            focused: false,
        }
    }

    /// Resets groups to one group of `n`.
    pub fn length(mut self, n: usize) -> Self {
        self.slots = vec![None; n.max(1)];
        self.groups = vec![self.slots.len()];
        self
    }

    /// Group sizes with a dash between groups; call after `length`.
    pub fn groups(mut self, groups: &[usize]) -> Self {
        let n: usize = groups.iter().sum();
        if n > 0 {
            self.slots = vec![None; n];
            self.groups = groups.to_vec();
        }
        self
    }

    pub fn numeric(mut self, numeric: bool) -> Self {
        self.numeric = numeric;
        self
    }

    pub fn masked(mut self, masked: bool) -> Self {
        self.masked = masked;
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn value(&self) -> &str {
        &self.value
    }

    pub fn set_invalid(&mut self, invalid: bool, cx: &mut Context<Self>) {
        self.invalid = invalid;
        cx.notify();
    }

    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.slots.iter_mut().for_each(|s| *s = None);
        self.active = 0;
        self.changed(cx);
    }

    fn changed(&mut self, cx: &mut Context<Self>) {
        // ponytail: value is the filled chars in order, gaps are skipped
        self.value = self.slots.iter().flatten().collect();
        cx.emit(OtpEvent::Change(self.value.clone()));
        if self.slots.iter().all(Option::is_some) {
            cx.emit(OtpEvent::Complete(self.value.clone()));
        }
        self.caret = true;
        cx.notify();
    }

    fn key_down(&mut self, ev: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let m = ev.keystroke.modifiers;
        if self.disabled || m.control || m.platform || m.alt {
            return;
        }
        let Some(c) = ev.keystroke.key_char.as_deref().and_then(|s| s.chars().next()) else { return };
        if let Some(c) = accept(c, self.numeric) {
            self.slots[self.active] = Some(c);
            self.active = (self.active + 1).min(self.slots.len() - 1);
            self.changed(cx);
        }
    }

    fn backspace(&mut self, _: &Backspace, _: &mut Window, cx: &mut Context<Self>) {
        if self.slots[self.active].is_none() && self.active > 0 {
            self.active -= 1;
        }
        self.slots[self.active] = None;
        self.changed(cx);
    }

    fn left(&mut self, _: &Left, _: &mut Window, cx: &mut Context<Self>) {
        self.active = self.active.saturating_sub(1);
        cx.notify();
    }

    fn right(&mut self, _: &Right, _: &mut Window, cx: &mut Context<Self>) {
        self.active = (self.active + 1).min(self.slots.len() - 1);
        cx.notify();
    }

    fn paste(&mut self, _: &Paste, _: &mut Window, cx: &mut Context<Self>) {
        let Some(text) = cx.read_from_clipboard().and_then(|c| c.text()) else { return };
        (self.slots, self.active) = apply_paste(&self.slots, self.active, &text, self.numeric);
        self.changed(cx);
    }
}

impl Render for OtpInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let focused = self.focus_handle.is_focused(window);
        self.focused = focused;
        let border = if self.invalid { theme.danger } else { theme.default };
        let ring = if self.invalid { theme.danger } else { theme.primary };

        let mut row = div().flex().items_center().gap_2();
        let mut i = 0;
        for (g, &size) in self.groups.iter().enumerate() {
            if g > 0 {
                row = row.child(div().w_3().h(px(2.)).rounded_full().bg(theme.muted));
            }
            let mut group = div().flex();
            for j in 0..size {
                let idx = i;
                i += 1;
                let (first, last) = (j == 0, j == size - 1);
                let ch = self.slots[idx];
                let active = focused && idx == self.active && !self.disabled;
                let text = match ch {
                    Some(_) if self.masked => Some('•'),
                    c => c,
                };
                let mut slot = div()
                    .id(("otp-slot", idx))
                    .relative()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(48.))
                    .h(px(56.))
                    .text_2xl()
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(theme.foreground)
                    .bg(theme.default.opacity(0.3))
                    .border_color(border)
                    .border_y_1()
                    .border_r_1();
                if first {
                    slot = slot.border_l_1().rounded_l_lg();
                }
                if last {
                    slot = slot.rounded_r_lg();
                }
                if let Some(c) = text {
                    slot = slot.child(c.to_string());
                } else if active && self.caret {
                    slot = slot.child(div().w(px(2.)).h(px(24.)).bg(theme.foreground));
                }
                if active {
                    // ring overlay so the 2px primary border doesn't shift the layout
                    let mut r = div().absolute().inset_0().border_2().border_color(ring);
                    if first { r = r.rounded_l_lg(); }
                    if last { r = r.rounded_r_lg(); }
                    if !first { r = r.rounded_none(); }
                    slot = slot.child(r);
                }
                slot = if self.disabled {
                    slot.cursor_not_allowed()
                } else {
                    slot.cursor_text().on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, window, cx| {
                            this.active = idx;
                            this.focus_handle.focus(window, cx);
                            cx.notify();
                        }),
                    )
                };
                group = group.child(slot);
            }
            row = row.child(group);
        }

        let mut root = div()
            .key_context(CONTEXT)
            .track_focus(&self.focus_handle)
            .flex()
            .flex_col()
            .gap_2()
            .when(self.disabled, |d| d.opacity(0.5))
            .children(self.label.clone().map(|l| div().text_sm().text_color(theme.foreground).child(l)))
            .child(row);
        if !self.disabled {
            root = root
                .on_key_down(cx.listener(Self::key_down))
                .on_action(cx.listener(Self::backspace))
                .on_action(cx.listener(Self::left))
                .on_action(cx.listener(Self::right))
                .on_action(cx.listener(Self::paste));
        }
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accept_filters() {
        assert_eq!(accept('5', true), Some('5'));
        assert_eq!(accept('a', true), None);
        assert_eq!(accept('a', false), Some('A'));
        assert_eq!(accept('-', false), None);
    }

    #[test]
    fn paste_fills_from_active_and_filters() {
        let cur = vec![Some('1'), None, None, None];
        let (s, next) = apply_paste(&cur, 1, "a2-3", true);
        assert_eq!(s, vec![Some('1'), Some('2'), Some('3'), None]);
        assert_eq!(next, 3);
        let (s, next) = apply_paste(&cur, 2, "98765", true);
        assert_eq!(s, vec![Some('1'), None, Some('9'), Some('8')]);
        assert_eq!(next, 3);
        let (s, _) = apply_paste(&cur, 0, "ab1", false);
        assert_eq!(s[..3], [Some('A'), Some('B'), Some('1')]);
    }
}
