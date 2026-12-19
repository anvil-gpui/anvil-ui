//! MonthView: full-page month calendar grid (6 weeks) with event pills, day selection and month navigation.

use gpui::{
    ClickEvent, Context, EventEmitter, FontWeight, Hsla, Render, SharedString, Window, div,
    prelude::*, px,
};

use crate::Theme;
use crate::chip::Color;
use crate::date_picker::Date;
use crate::date_range::add_days;

const MONTHS: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September",
    "October", "November", "December",
];
const WEEKDAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

/// First day of the week shown in the leftmost column.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum WeekStart {
    /// Sunday first.
    #[default]
    Sunday,
    /// Monday first.
    Monday,
}

impl WeekStart {
    fn index(self) -> u8 {
        match self {
            WeekStart::Sunday => 0,
            WeekStart::Monday => 1,
        }
    }
}

/// An all-day event shown as a pill on its day.
#[derive(Clone)]
pub struct MonthEvent {
    /// Identifier echoed back in `MonthViewEvent::EventClicked`.
    pub id: SharedString,
    /// Pill text.
    pub title: SharedString,
    /// The day the event falls on.
    pub day: Date,
    /// Pill tint.
    pub color: Color,
}

impl MonthEvent {
    /// A default-colored event.
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>, day: Date) -> Self {
        Self { id: id.into(), title: title.into(), day, color: Color::Default }
    }

    /// Pill tint.
    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }
}

/// Emitted by `MonthView`.
pub enum MonthViewEvent {
    /// A day cell was clicked (it is now the selection).
    DaySelected(Date),
    /// An event pill was clicked; carries `MonthEvent::id`.
    EventClicked(SharedString),
    /// The visible month changed (year, month 1-12).
    MonthChanged(i32, u8),
}

/// The first date of the 6x7 grid for `year`/`month`: the `week_start` weekday on or before the 1st.
pub fn first_visible(year: i32, month: u8, week_start: WeekStart) -> Date {
    let first = Date::new(year, month, 1);
    let back = (first.weekday() + 7 - week_start.index()) % 7;
    add_days(first, -(back as i32))
}

fn shift_month(year: i32, month: u8, delta: i32) -> (i32, u8) {
    let i = year * 12 + (month as i32 - 1) + delta;
    (i.div_euclid(12), i.rem_euclid(12) as u8 + 1)
}

fn tint(theme: &Theme, c: Color) -> Hsla {
    match c {
        Color::Default => theme.muted,
        Color::Primary => theme.primary,
        Color::Danger => theme.danger,
    }
}

/// Month calendar entity. Build inside `cx.new(|cx| MonthView::new(cx).month(2025, 6).events(..))`.
// ponytail: single-day events only, pill count per cell is a fixed cap (`max_pills`) rather than measured; no keyboard nav.
pub struct MonthView {
    year: i32,
    month: u8,
    week_start: WeekStart,
    events: Vec<MonthEvent>,
    selected: Option<Date>,
    today: Option<Date>,
    max_pills: usize,
}

impl EventEmitter<MonthViewEvent> for MonthView {}

impl MonthView {
    /// Shows the current month (UTC), Sunday-first, today highlighted, up to 3 pills per day.
    pub fn new(_cx: &mut Context<Self>) -> Self {
        let today = Date::today();
        Self {
            year: today.year,
            month: today.month,
            week_start: WeekStart::Sunday,
            events: vec![],
            selected: None,
            today: Some(today),
            max_pills: 3,
        }
    }

    /// Month to show (1-12).
    pub fn month(mut self, year: i32, month: u8) -> Self {
        self.year = year;
        self.month = month.clamp(1, 12);
        self
    }

    /// First weekday column.
    pub fn week_start(mut self, week_start: WeekStart) -> Self {
        self.week_start = week_start;
        self
    }

    /// Replace all events.
    pub fn events(mut self, events: Vec<MonthEvent>) -> Self {
        self.events = events;
        self
    }

    /// Initially selected day.
    pub fn selected(mut self, selected: Option<Date>) -> Self {
        self.selected = selected;
        self
    }

    /// Override which day counts as today (`None` disables the highlight).
    pub fn today(mut self, today: Option<Date>) -> Self {
        self.today = today;
        self
    }

    /// Pills shown per cell before "+N more".
    pub fn max_pills(mut self, n: usize) -> Self {
        self.max_pills = n.max(1);
        self
    }

    /// Currently selected day.
    pub fn selected_day(&self) -> Option<Date> {
        self.selected
    }

    /// Visible (year, month).
    pub fn shown(&self) -> (i32, u8) {
        (self.year, self.month)
    }

    /// Add an event.
    pub fn push_event(&mut self, e: MonthEvent, cx: &mut Context<Self>) {
        self.events.push(e);
        cx.notify();
    }

    /// Show `year`/`month`, emitting `MonthChanged`.
    pub fn set_month(&mut self, year: i32, month: u8, cx: &mut Context<Self>) {
        self.year = year;
        self.month = month.clamp(1, 12);
        cx.emit(MonthViewEvent::MonthChanged(self.year, self.month));
        cx.notify();
    }

    fn shift(&mut self, delta: i32, cx: &mut Context<Self>) {
        let (y, m) = shift_month(self.year, self.month, delta);
        self.set_month(y, m, cx);
    }

    /// Select `d`, emitting `DaySelected`.
    pub fn select(&mut self, d: Date, cx: &mut Context<Self>) {
        self.selected = Some(d);
        cx.emit(MonthViewEvent::DaySelected(d));
        cx.notify();
    }
}

impl Render for MonthView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let start = first_visible(self.year, self.month, self.week_start);

        let nav_btn = |id: &'static str, label: &'static str| {
            div()
                .id(id)
                .debug_selector(move || id.into())
                .px_3()
                .h(px(30.))
                .flex()
                .items_center()
                .rounded_lg()
                .text_sm()
                .bg(theme.default.opacity(0.4))
                .cursor_pointer()
                .hover(move |s| s.bg(theme.default.opacity(0.7)))
                .child(label)
        };
        let header = div()
            .flex()
            .items_center()
            .gap_2()
            .pb_3()
            .child(
                div()
                    .flex_1()
                    .text_xl()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(format!("{} {}", MONTHS[self.month as usize - 1], self.year)),
            )
            .child(nav_btn("anvil-month-prev", "<").on_click(cx.listener(|s, _: &ClickEvent, _, cx| s.shift(-1, cx))))
            .child(nav_btn("anvil-month-today", "Today").on_click(cx.listener(|s, _: &ClickEvent, _, cx| {
                let t = s.today.unwrap_or_else(Date::today);
                s.set_month(t.year, t.month, cx);
            })))
            .child(nav_btn("anvil-month-next", ">").on_click(cx.listener(|s, _: &ClickEvent, _, cx| s.shift(1, cx))));

        let weekdays = div().flex().border_b_1().border_color(theme.border).children((0..7).map(|i| {
            div()
                .flex_1()
                .w_0()
                .py_1()
                .text_center()
                .text_xs()
                .text_color(theme.muted)
                .child(WEEKDAYS[(self.week_start.index() as usize + i) % 7])
        }));

        let rows = (0..6).map(|w| {
            div().flex().flex_1().min_h_0().children((0..7).map(|c| {
                let d = add_days(start, (w * 7 + c) as i32);
                let in_month = d.month == self.month && d.year == self.year;
                let is_today = self.today == Some(d);
                let is_sel = self.selected == Some(d);
                let day_events: Vec<&MonthEvent> = self.events.iter().filter(|e| e.day == d).collect();
                let extra = day_events.len().saturating_sub(self.max_pills);

                let number = div()
                    .size(px(24.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .text_xs()
                    .when(is_today, |n| n.bg(theme.primary).text_color(theme.primary_foreground).font_weight(FontWeight::SEMIBOLD))
                    .child(d.day.to_string());

                let pills = day_events.iter().take(self.max_pills).enumerate().map(|(i, e)| {
                    let id = e.id.clone();
                    let t = tint(&theme, e.color);
                    div()
                        .id(("anvil-month-event", (w * 7 + c) * 16 + i))
                        .h(px(18.))
                        .px_1()
                        .flex_none()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .rounded_md()
                        .text_xs()
                        .bg(t.opacity(0.25))
                        .border_l_2()
                        .border_color(t)
                        .cursor_pointer()
                        .hover(move |s| s.bg(t.opacity(0.4)))
                        .child(e.title.clone())
                        .on_click(cx.listener(move |_, _: &ClickEvent, _, cx| {
                            cx.stop_propagation();
                            cx.emit(MonthViewEvent::EventClicked(id.clone()));
                        }))
                });

                div()
                    .id(("anvil-month-day", w * 7 + c))
                    .flex_1()
                    .w_0()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .p_1()
                    .overflow_hidden()
                    .border_r_1()
                    .border_b_1()
                    .border_color(theme.border)
                    .text_color(if in_month { theme.foreground } else { theme.muted.opacity(0.6) })
                    .when(is_sel, |s| s.bg(theme.primary.opacity(0.12)))
                    .cursor_pointer()
                    .hover(move |s| s.bg(theme.default.opacity(0.2)))
                    .on_click(cx.listener(move |s, _: &ClickEvent, _, cx| s.select(d, cx)))
                    .child(number)
                    .children(pills)
                    .when(extra > 0, |s| s.child(div().px_1().text_xs().text_color(theme.muted).child(format!("+{extra} more"))))
            }))
        });

        div()
            .size_full()
            .flex()
            .flex_col()
            .child(header)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .border_t_1()
                    .border_l_1()
                    .border_color(theme.border)
                    .rounded_lg()
                    .overflow_hidden()
                    .child(weekdays)
                    .children(rows),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_visible_respects_week_start() {
        // June 2025 starts on a Sunday; Monday-first reaches back to Mon May 26.
        assert_eq!(first_visible(2025, 6, WeekStart::Sunday), Date::new(2025, 6, 1));
        assert_eq!(first_visible(2025, 6, WeekStart::Monday), Date::new(2025, 5, 26));
        // Jan 2026 starts on a Thursday; crosses the year boundary backwards.
        assert_eq!(first_visible(2026, 1, WeekStart::Sunday), Date::new(2025, 12, 28));
        assert_eq!(first_visible(2026, 1, WeekStart::Monday), Date::new(2025, 12, 29));
    }

    #[test]
    fn shift_month_wraps_years() {
        assert_eq!(shift_month(2025, 12, 1), (2026, 1));
        assert_eq!(shift_month(2025, 1, -1), (2024, 12));
    }
}

#[cfg(test)]
mod ui_tests {
    use super::*;

    #[gpui::test]
    fn header_buttons_change_month(cx: &mut gpui::TestAppContext) {
        cx.update(crate::init);
        let (m, cx) = cx.add_window_view(|_, cx| {
            MonthView::new(cx).month(2026, 1).today(Some(Date::new(2025, 6, 10)))
        });
        for (button, want) in [
            ("anvil-month-prev", (2025, 12)),
            ("anvil-month-next", (2026, 1)),
            ("anvil-month-today", (2025, 6)),
        ] {
            let at = cx.debug_bounds(button).unwrap().center();
            cx.simulate_click(at, Default::default());
            assert_eq!(m.read_with(cx, |m, _| (m.year, m.month)), want, "{button}");
        }
    }
}
