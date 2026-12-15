//! TimePicker: segmented HH:MM(:SS) field with keyboard entry and a column dropdown.

use std::fmt;

use anvil_ui::Theme;
use anvil_ui::date_picker::Variant;
use gpui::{
    App, Bounds, Context, EventEmitter, FocusHandle, Focusable, FontWeight, KeyBinding,
    KeyDownEvent, MouseButton, Pixels, Render, ScrollHandle, SharedString, Window, actions,
    anchored, canvas, deferred, div, prelude::*, px, transparent_black,
};

actions!(anvil_time_picker, [Up, Down, Left, Right, NextSeg, PrevSeg, Backspace, Escape]);

const CONTEXT: &str = "AnvilTimePicker";

/// Binds arrows / tab / backspace / escape for focused time pickers. Call once at startup.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("up", Up, Some(CONTEXT)),
        KeyBinding::new("down", Down, Some(CONTEXT)),
        KeyBinding::new("left", Left, Some(CONTEXT)),
        KeyBinding::new("right", Right, Some(CONTEXT)),
        KeyBinding::new("tab", NextSeg, Some(CONTEXT)),
        KeyBinding::new("shift-tab", PrevSeg, Some(CONTEXT)),
        KeyBinding::new("backspace", Backspace, Some(CONTEXT)),
        KeyBinding::new("escape", Escape, Some(CONTEXT)),
    ]);
}

/// A wall-clock time of day, 24-hour, no time zone.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default)]
pub struct Time {
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

impl Time {
    /// Builds a time from 24-hour `hour` (0-23), `minute` and `second` (0-59).
    pub fn new(hour: u8, minute: u8, second: u8) -> Self {
        Self { hour, minute, second }
    }
}

impl fmt::Display for Time {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:02}:{:02}:{:02}", self.hour, self.minute, self.second)
    }
}

/// Emitted when the complete value changes.
pub enum TimePickerEvent {
    /// `Some` when every visible segment is filled and valid, `None` when one was cleared.
    Change(Option<Time>),
}

// ---- pure helpers -------------------------------------------------------

/// Steps `cur` by `delta` inside `lo..=hi`, wrapping. An empty segment starts at `lo` (up) or `hi` (down).
pub fn step(cur: Option<u8>, delta: i32, lo: u8, hi: u8) -> u8 {
    match cur {
        None if delta >= 0 => lo,
        None => hi,
        Some(c) => {
            let span = (hi - lo) as i32 + 1;
            lo + (c.saturating_sub(lo) as i32 + delta).rem_euclid(span) as u8
        }
    }
}

/// Feeds one typed digit. `prev` is the first digit still awaiting a second one.
/// Returns the segment value and the digit still pending (None = segment finished).
pub fn enter_digit(prev: Option<u8>, d: u8, lo: u8, hi: u8) -> (u8, Option<u8>) {
    if let Some(p) = prev {
        let v = p * 10 + d;
        if (lo..=hi).contains(&v) {
            return (v, None);
        }
    }
    // a digit that cannot start a valid two-digit value commits immediately
    (d.max(lo), (d * 10 <= hi).then_some(d))
}

/// 12-hour clock (1-12, pm) to 24-hour.
pub fn to_24h(hour12: u8, pm: bool) -> u8 {
    hour12 % 12 + if pm { 12 } else { 0 }
}

/// 24-hour to 12-hour clock (1-12, pm).
pub fn from_24h(hour: u8) -> (u8, bool) {
    (if hour.is_multiple_of(12) { 12 } else { hour % 12 }, hour >= 12)
}

// ---- component ----------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
enum Seg {
    Hour,
    Minute,
    Second,
    Ampm,
}

/// Segmented time field with a dropdown of hour / minute / AM-PM columns.
pub struct TimePicker {
    label: Option<SharedString>,
    variant: Variant,
    disabled: bool,
    seconds: bool,
    hour12: bool,
    step: u8,
    min: Option<Time>,
    max: Option<Time>,
    open_on_focus: bool,
    /// Display-domain values indexed by `Seg`: hour (0-23 or 1-12), minute, second, am(0)/pm(1).
    v: [Option<u8>; 4],
    last: Option<Time>,
    active: usize,
    pending: Option<u8>,
    open: bool,
    trigger_bounds: Bounds<Pixels>,
    focus_handle: FocusHandle,
    scrolls: [ScrollHandle; 4],
}

impl EventEmitter<TimePickerEvent> for TimePicker {}

impl Focusable for TimePicker {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl TimePicker {
    /// Create inside `cx.new(|cx| TimePicker::new(cx).label("Start"))`.
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            label: None,
            variant: Variant::default(),
            disabled: false,
            seconds: false,
            hour12: false,
            step: 5,
            min: None,
            max: None,
            open_on_focus: false,
            v: [None; 4],
            last: None,
            active: 0,
            pending: None,
            open: false,
            trigger_bounds: Bounds::default(),
            focus_handle: cx.focus_handle().tab_stop(true),
            scrolls: Default::default(),
        }
    }

    /// Builder: label above the field.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Builder: field style (shared with `DatePicker`).
    pub fn variant(mut self, v: Variant) -> Self {
        self.variant = v;
        self
    }

    /// Builder: disable interaction.
    pub fn disabled(mut self, d: bool) -> Self {
        self.disabled = d;
        self
    }

    /// Builder: show a seconds segment.
    pub fn with_seconds(mut self, on: bool) -> Self {
        self.seconds = on;
        self
    }

    /// Builder: 12-hour clock with an AM/PM segment (keeps any value already set).
    pub fn hour12(mut self, on: bool) -> Self {
        let cur = self.value();
        self.hour12 = on;
        self.load(cur);
        self
    }

    /// Builder: minute step used by the dropdown (default 5).
    pub fn minute_step(mut self, n: u8) -> Self {
        self.step = n.clamp(1, 59);
        self
    }

    /// Builder: earliest valid time; earlier values get the danger border.
    pub fn min(mut self, t: Time) -> Self {
        self.min = Some(t);
        self
    }

    /// Builder: latest valid time; later values get the danger border.
    pub fn max(mut self, t: Time) -> Self {
        self.max = Some(t);
        self
    }

    /// Builder: open the dropdown when a segment is clicked.
    pub fn open_on_focus(mut self, on: bool) -> Self {
        self.open_on_focus = on;
        self
    }

    /// Builder: initial value (does not emit).
    pub fn default_value(mut self, t: Option<Time>) -> Self {
        self.load(t);
        self.last = t;
        self
    }

    /// The time, or `None` until every visible segment is filled.
    pub fn value(&self) -> Option<Time> {
        let h = self.v[0]?;
        let hour = if self.hour12 { to_24h(h, self.v[3]? == 1) } else { h };
        let second = if self.seconds { self.v[2]? } else { self.v[2].unwrap_or(0) };
        Some(Time::new(hour, self.v[1]?, second))
    }

    /// Set programmatically; does not emit `Change`.
    pub fn set_value(&mut self, t: Option<Time>, cx: &mut Context<Self>) {
        self.load(t);
        self.last = t;
        cx.notify();
    }

    fn load(&mut self, t: Option<Time>) {
        self.v = match t {
            None => [None; 4],
            Some(t) if self.hour12 => {
                let (h, pm) = from_24h(t.hour);
                [Some(h), Some(t.minute), Some(t.second), Some(pm as u8)]
            }
            Some(t) => [Some(t.hour), Some(t.minute), Some(t.second), None],
        };
    }

    fn segs(&self) -> Vec<Seg> {
        let mut s = vec![Seg::Hour, Seg::Minute];
        if self.seconds {
            s.push(Seg::Second);
        }
        if self.hour12 {
            s.push(Seg::Ampm);
        }
        s
    }

    fn range(&self, seg: Seg) -> (u8, u8) {
        match seg {
            Seg::Hour if self.hour12 => (1, 12),
            Seg::Hour => (0, 23),
            Seg::Ampm => (0, 1),
            _ => (0, 59),
        }
    }

    fn out_of_range(&self) -> bool {
        self.value().is_some_and(|t| self.min.is_some_and(|m| t < m) || self.max.is_some_and(|m| t > m))
    }

    fn changed(&mut self, cx: &mut Context<Self>) {
        let v = self.value();
        if v != self.last {
            self.last = v;
            cx.emit(TimePickerEvent::Change(v));
        }
        cx.notify();
    }

    fn set_active(&mut self, i: usize, cx: &mut Context<Self>) {
        self.active = i.min(self.segs().len() - 1);
        self.pending = None;
        cx.notify();
    }

    fn cur(&self) -> Seg {
        self.segs()[self.active.min(self.segs().len() - 1)]
    }

    fn nudge(&mut self, delta: i32, cx: &mut Context<Self>) {
        let seg = self.cur();
        let (lo, hi) = self.range(seg);
        self.v[seg as usize] = Some(step(self.v[seg as usize], delta, lo, hi));
        self.pending = None;
        self.changed(cx);
    }

    /// Dropdown pick; empty visible segments are filled with their lowest value so a value exists.
    fn pick(&mut self, seg: Seg, val: u8, cx: &mut Context<Self>) {
        for s in self.segs() {
            if self.v[s as usize].is_none() {
                self.v[s as usize] = Some(if s == Seg::Hour && self.hour12 { 12 } else { self.range(s).0 });
            }
        }
        self.v[seg as usize] = Some(val);
        self.changed(cx);
    }

    fn column_items(&self, seg: Seg) -> Vec<u8> {
        let (lo, hi) = self.range(seg);
        match seg {
            Seg::Minute | Seg::Second => (lo..=hi).step_by(self.step as usize).collect(),
            _ => (lo..=hi).collect(),
        }
    }

    fn toggle(&mut self, cx: &mut Context<Self>) {
        self.open = !self.open;
        if self.open {
            for seg in self.segs() {
                if let Some(ix) = self.column_items(seg).iter().position(|&x| Some(x) == self.v[seg as usize]) {
                    self.scrolls[seg as usize].scroll_to_item(ix);
                }
            }
        }
        cx.notify();
    }

    fn key_down(&mut self, ev: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let m = ev.keystroke.modifiers;
        if self.disabled || m.control || m.platform || m.alt {
            return;
        }
        let Some(c) = ev.keystroke.key_char.as_deref().and_then(|s| s.chars().next()) else { return };
        let seg = self.cur();
        if seg == Seg::Ampm {
            match c.to_ascii_lowercase() {
                'a' => self.v[3] = Some(0),
                'p' => self.v[3] = Some(1),
                _ => return,
            }
            self.changed(cx);
            return;
        }
        let Some(d) = c.to_digit(10) else { return };
        let (lo, hi) = self.range(seg);
        let (val, pending) = enter_digit(self.pending, d as u8, lo, hi);
        self.v[seg as usize] = Some(val);
        self.pending = pending;
        if pending.is_none() && self.active + 1 < self.segs().len() {
            self.active += 1;
        }
        self.changed(cx);
    }

    fn backspace(&mut self, _: &Backspace, _: &mut Window, cx: &mut Context<Self>) {
        let seg = self.cur();
        self.v[seg as usize] = None;
        self.pending = None;
        self.changed(cx);
    }

    fn tab(&mut self, forward: bool, window: &mut Window, cx: &mut Context<Self>) {
        let last = self.segs().len() - 1;
        if forward && self.active < last {
            self.set_active(self.active + 1, cx);
        } else if !forward && self.active > 0 {
            self.set_active(self.active - 1, cx);
        } else if forward {
            window.focus_next(cx);
        } else {
            window.focus_prev(cx);
        }
    }
}

impl Render for TimePicker {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let this = cx.entity();
        let focused = self.focus_handle.is_focused(window) && !self.disabled;
        let segs = self.segs();
        let hot = self.open || focused;

        let (bg, border) = match self.variant {
            Variant::Flat => (theme.default.opacity(if hot { 0.45 } else { 0.3 }), transparent_black()),
            Variant::Bordered => (transparent_black(), if hot { theme.foreground } else { theme.default }),
            Variant::Faded => (
                theme.default.opacity(0.15),
                if hot { theme.foreground } else { theme.default.opacity(0.6) },
            ),
        };
        let border = if self.out_of_range() { theme.danger } else { border };

        let mut row = div().flex().items_center();
        for (i, &seg) in segs.iter().enumerate() {
            row = row.child(match (i, seg) {
                (0, _) => div(),
                (_, Seg::Ampm) => div().w(px(6.)),
                _ => div().text_color(theme.muted).child(":"),
            });
            let text = match (seg, self.v[seg as usize]) {
                (_, None) => "--".to_string(),
                (Seg::Ampm, Some(p)) => (if p == 1 { "PM" } else { "AM" }).to_string(),
                (_, Some(v)) => format!("{v:02}"),
            };
            let active = focused && i == self.active;
            let el = div()
                .id(("anvil-time-seg", i))
                .px_1()
                .rounded_md()
                .text_sm()
                .cursor_text()
                .child(text);
            let el = if active {
                el.bg(theme.primary).text_color(theme.primary_foreground)
            } else {
                let c = if self.v[seg as usize].is_some() { theme.foreground } else { theme.muted };
                el.text_color(c).hover(move |s| s.bg(theme.default.opacity(0.4)))
            };
            row = row.child(if self.disabled {
                el
            } else {
                el.on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |s, _, window, cx| {
                        s.set_active(i, cx);
                        s.focus_handle.focus(window, cx);
                        if s.open_on_focus && !s.open {
                            s.toggle(cx);
                        }
                    }),
                )
            });
        }

        // clock icon drawn from divs (no icon font in the crate)
        let hand = |w: f32, h: f32, x: f32, y: f32| div().absolute().left(px(x)).top(px(y)).w(px(w)).h(px(h)).bg(theme.muted);
        let clock = div()
            .relative()
            .size(px(16.))
            .rounded_full()
            .border_2()
            .border_color(theme.muted)
            .child(hand(2., 5., 5., 2.))
            .child(hand(4., 2., 5., 6.));
        let button = div()
            .id("anvil-time-btn")
            .size_6()
            .flex()
            .items_center()
            .justify_center()
            .rounded_lg()
            .hover(move |s| s.bg(theme.default.opacity(0.4)))
            .child(clock);
        let button = if self.disabled {
            button
        } else {
            button.cursor_pointer().on_click(cx.listener(|s, _, _, cx| s.toggle(cx)))
        };

        let mut field = div()
            .id("anvil-time-picker")
            .relative()
            .flex()
            .items_center()
            .justify_between()
            .h(px(40.))
            .px_3()
            .bg(bg)
            .rounded(px(12.))
            .border_2()
            .border_color(border)
            .text_color(theme.foreground)
            .child(row)
            .child(button)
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
        field = if self.disabled {
            field.opacity(0.5).cursor_not_allowed()
        } else {
            // key handlers must sit on the focused element (or an ancestor of it) to receive actions
            field
                .key_context(CONTEXT)
                .track_focus(&self.focus_handle)
                .on_mouse_down(MouseButton::Left, cx.listener(|s, _, window, cx| s.focus_handle.focus(window, cx)))
                .on_key_down(cx.listener(Self::key_down))
                .on_action(cx.listener(|s, _: &Up, _, cx| s.nudge(1, cx)))
                .on_action(cx.listener(|s, _: &Down, _, cx| s.nudge(-1, cx)))
                .on_action(cx.listener(|s, _: &Left, _, cx| s.set_active(s.active.saturating_sub(1), cx)))
                .on_action(cx.listener(|s, _: &Right, _, cx| s.set_active(s.active + 1, cx)))
                .on_action(cx.listener(|s, _: &NextSeg, w, cx| s.tab(true, w, cx)))
                .on_action(cx.listener(|s, _: &PrevSeg, w, cx| s.tab(false, w, cx)))
                .on_action(cx.listener(Self::backspace))
                .on_action(cx.listener(|s, _: &Escape, _, cx| {
                    s.open = false;
                    cx.notify();
                }))
        };

        // ponytail: no flip-above near the window bottom, seconds column uses the minute step, out-of-range items stay pickable
        let popup = (self.open && !self.disabled).then(|| {
            let bounds = self.trigger_bounds;
            let out = this.clone();
            let cols = segs.iter().map(|&seg| {
                let cur = self.v[seg as usize];
                let items = self.column_items(seg).into_iter().map(|val| {
                    let t = this.clone();
                    let label = if seg == Seg::Ampm {
                        (if val == 1 { "PM" } else { "AM" }).to_string()
                    } else {
                        format!("{val:02}")
                    };
                    let el = div()
                        .id(SharedString::from(format!("anvil-time-{}-{val}", seg as usize)))
                        .flex_none()
                        .h_8()
                        .w_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_lg()
                        .text_sm()
                        .cursor_pointer()
                        .on_click(move |_, _, cx| t.update(cx, |s, cx| s.pick(seg, val, cx)));
                    if cur == Some(val) {
                        el.bg(theme.primary).text_color(theme.primary_foreground).font_weight(FontWeight::MEDIUM)
                    } else {
                        el.hover(move |s| s.bg(theme.default.opacity(0.4)))
                    }
                    .child(label)
                });
                div()
                    .id(SharedString::from(format!("anvil-time-col-{}", seg as usize)))
                    .w(px(56.))
                    .h(px(200.))
                    .overflow_y_scroll()
                    .track_scroll(&self.scrolls[seg as usize])
                    .flex()
                    .flex_col()
                    .gap_0p5()
                    .children(items)
            });
            deferred(
                anchored().snap_to_window().child(
                    div()
                        .mt_1()
                        .on_mouse_down_out(move |e, _, cx| {
                            // a press on the field is handled by its own button
                            if !bounds.contains(&e.position) {
                                out.update(cx, |s, cx| {
                                    s.open = false;
                                    cx.notify();
                                });
                            }
                        })
                        .child(
                            div()
                                .flex()
                                .gap_1()
                                .p_2()
                                .bg(theme.surface)
                                .text_color(theme.foreground)
                                .border_1()
                                .border_color(theme.border)
                                .rounded_xl()
                                .shadow_lg()
                                .occlude()
                                .children(cols),
                        ),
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
            .child(
                div()
                    .relative()
                    .child(field)
                    .child(div().absolute().top(gpui::relative(1.)).left_0().children(popup)),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stepping_wraps() {
        assert_eq!(step(Some(23), 1, 0, 23), 0);
        assert_eq!(step(Some(0), -1, 0, 23), 23);
        assert_eq!(step(Some(12), 1, 1, 12), 1);
        assert_eq!(step(Some(1), -1, 1, 12), 12);
        assert_eq!(step(None, 1, 1, 12), 1);
        assert_eq!(step(None, -1, 0, 59), 59);
        assert_eq!(step(Some(1), 1, 0, 1), 0);
    }

    #[test]
    fn digit_entry() {
        // 24h hours: 3-9 commit at once, 0-2 wait
        assert_eq!(enter_digit(None, 3, 0, 23), (3, None));
        assert_eq!(enter_digit(None, 2, 0, 23), (2, Some(2)));
        assert_eq!(enter_digit(Some(2), 5, 0, 23), (5, None));
        assert_eq!(enter_digit(Some(2), 3, 0, 23), (23, None));
        // minutes: 6+ commit at once
        assert_eq!(enter_digit(None, 6, 0, 59), (6, None));
        assert_eq!(enter_digit(None, 5, 0, 59), (5, Some(5)));
        assert_eq!(enter_digit(Some(5), 9, 0, 59), (59, None));
        // 12h hours: 0 and 1 wait, 2+ commit; 00 is invalid and restarts
        assert_eq!(enter_digit(None, 1, 1, 12), (1, Some(1)));
        assert_eq!(enter_digit(Some(1), 2, 1, 12), (12, None));
        assert_eq!(enter_digit(Some(1), 3, 1, 12), (3, None));
        assert_eq!(enter_digit(Some(0), 7, 1, 12), (7, None));
        assert_eq!(enter_digit(Some(0), 0, 1, 12), (1, Some(0)));
    }

    #[test]
    fn twelve_hour_conversion() {
        assert_eq!(to_24h(12, false), 0);
        assert_eq!(to_24h(12, true), 12);
        assert_eq!(to_24h(1, true), 13);
        assert_eq!(to_24h(11, false), 11);
        assert_eq!(from_24h(0), (12, false));
        assert_eq!(from_24h(12), (12, true));
        assert_eq!(from_24h(23), (11, true));
        for h in 0..24 {
            let (h12, pm) = from_24h(h);
            assert_eq!(to_24h(h12, pm), h);
        }
    }
}
