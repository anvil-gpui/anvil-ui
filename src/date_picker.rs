//! Calendar (stateless) and DatePicker (Entity with a popup calendar).

use std::{fmt, rc::Rc};

use gpui::{
    App, Bounds, Context, ElementId, EventEmitter, FontWeight, Pixels, Render, SharedString,
    Window, anchored, canvas, deferred, div, prelude::*, px, transparent_black,
};

use anvil_ui::Theme;

/// Minimal proleptic-Gregorian date (no date crates).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Date {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

impl Date {
    /// Today's date in UTC, from the system clock (no time-zone handling).
    pub fn today() -> Self {
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        // Howard Hinnant's civil_from_days
        let z = secs.div_euclid(86_400) + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u8;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u8;
        let year = (yoe + era * 400 + if month <= 2 { 1 } else { 0 }) as i32;
        Self { year, month, day }
    }

    pub fn new(year: i32, month: u8, day: u8) -> Self {
        Self { year, month, day }
    }

    pub fn days_in_month(year: i32, month: u8) -> u8 {
        match month {
            2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        }
    }

    /// 0 = Sunday (Sakamoto's algorithm).
    pub fn weekday(&self) -> u8 {
        const T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
        let y = self.year - (self.month < 3) as i32;
        (y + y / 4 - y / 100 + y / 400 + T[self.month as usize - 1] + self.day as i32).rem_euclid(7) as u8
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

const MONTHS: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September",
    "October", "November", "December",
];

fn shift_month((y, m): (i32, u8), delta: i32) -> (i32, u8) {
    let i = y * 12 + (m as i32 - 1) + delta;
    (i.div_euclid(12), i.rem_euclid(12) as u8 + 1)
}

type SelectFn = Rc<dyn Fn(&Date, &mut Window, &mut App)>;
type MonthFn = Rc<dyn Fn(&(i32, u8), &mut Window, &mut App)>;

/// Stateless month grid; the parent owns the shown month and the selection.
#[derive(IntoElement)]
pub struct Calendar {
    id: ElementId,
    month: (i32, u8),
    selected: Option<Date>,
    today: Option<Date>,
    popup: bool,
    on_select: Option<SelectFn>,
    on_month_change: Option<MonthFn>,
}

impl Calendar {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self { id: id.into(), month: (2026, 1), selected: None, today: None, popup: false, on_select: None, on_month_change: None }
    }

    pub fn month(mut self, year: i32, month: u8) -> Self {
        self.month = (year, month);
        self
    }

    pub fn selected(mut self, selected: Option<Date>) -> Self {
        self.selected = selected;
        self
    }

    pub fn today(mut self, today: Option<Date>) -> Self {
        self.today = today;
        self
    }

    /// Adds the popup shadow (used by `DatePicker`).
    pub fn popup(mut self, popup: bool) -> Self {
        self.popup = popup;
        self
    }

    pub fn on_select(mut self, f: impl Fn(&Date, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }

    pub fn on_month_change(mut self, f: impl Fn(&(i32, u8), &mut Window, &mut App) + 'static) -> Self {
        self.on_month_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Calendar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let (y, m) = self.month;
        let first = Date::new(y, m, 1).weekday() as i32;
        let dim = Date::days_in_month(y, m) as i32;
        let (py, pm) = shift_month(self.month, -1);
        let pdim = Date::days_in_month(py, pm) as i32;
        let (ny, nm) = shift_month(self.month, 1);

        let nav = |dir: i32, glyph: &'static str| {
            let target = shift_month(self.month, dir);
            let cb = self.on_month_change.clone();
            div()
                .id((self.id.clone(), if dir < 0 { "prev" } else { "next" }))
                .size_8()
                .flex()
                .items_center()
                .justify_center()
                .rounded_lg()
                .text_color(theme.muted)
                .cursor_pointer()
                .hover(move |s| s.bg(theme.default.opacity(0.4)))
                .on_click(move |_, w, cx| {
                    if let Some(cb) = &cb {
                        cb(&target, w, cx);
                    }
                })
                .child(glyph)
        };

        let cells = (0..42).map(|i| {
            let n = i - first + 1;
            // (date, in_month); days outside the month are muted and inert
            let (date, inside) = if n < 1 {
                (Date::new(py, pm, (pdim + n) as u8), false)
            } else if n > dim {
                (Date::new(ny, nm, (n - dim) as u8), false)
            } else {
                (Date::new(y, m, n as u8), true)
            };
            let selected = inside && self.selected == Some(date);
            let cell = div()
                .id((self.id.clone(), format!("d{i}")))
                .size_8()
                .flex()
                .items_center()
                .justify_center()
                .rounded_lg()
                .text_sm()
                .border_1()
                .border_color(if inside && self.today == Some(date) { theme.primary } else { transparent_black() })
                .child(date.day.to_string());
            if !inside {
                return cell.text_color(theme.muted.opacity(0.4));
            }
            let cb = self.on_select.clone();
            let cell = if selected {
                cell.bg(theme.primary).text_color(theme.primary_foreground)
            } else {
                cell.hover(move |s| s.bg(theme.default.opacity(0.4)))
            };
            cell.cursor_pointer().on_click(move |_, w, cx| {
                if let Some(cb) = &cb {
                    cb(&date, w, cx);
                }
            })
        });

        div()
            .id(self.id.clone())
            .w(px(7. * 36.))
            .p_3()
            .flex()
            .flex_col()
            .gap_2()
            .bg(theme.surface)
            .text_color(theme.foreground)
            .border_1()
            .border_color(theme.border)
            .rounded_xl()
            .when(self.popup, |d| d.shadow_lg())
            .occlude()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(nav(-1, "‹"))
                    .child(div().text_sm().font_weight(FontWeight::MEDIUM).child(format!("{} {}", MONTHS[m as usize - 1], y)))
                    .child(nav(1, "›")),
            )
            .child(div().flex().children(["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"].map(|d| {
                div().w(px(36.)).flex().justify_center().text_xs().text_color(theme.muted).child(d)
            })))
            // 6 rows x 7 columns of 32px cells in 36px slots
            .child(div().flex().flex_wrap().children(cells.map(|c| div().size(px(36.)).flex().items_center().justify_center().child(c))))
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Variant {
    #[default]
    Flat,
    Bordered,
    Faded,
}

/// Emitted when the user picks a day.
pub enum DatePickerEvent {
    Change(Date),
}

pub struct DatePicker {
    label: Option<SharedString>,
    placeholder: SharedString,
    value: Option<Date>,
    month: (i32, u8),
    today: Option<Date>,
    variant: Variant,
    disabled: bool,
    open: bool,
    trigger_bounds: Bounds<Pixels>,
}

impl EventEmitter<DatePickerEvent> for DatePicker {}

impl DatePicker {
    /// Create inside `cx.new(|cx| DatePicker::new(cx).label("Start"))`.
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            label: None,
            placeholder: SharedString::default(),
            value: None,
            month: { let t = Date::today(); (t.year, t.month) },
            today: Some(Date::today()),
            variant: Variant::default(),
            disabled: false,
            open: false,
            trigger_bounds: Bounds::default(),
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn placeholder(mut self, p: impl Into<SharedString>) -> Self {
        self.placeholder = p.into();
        self
    }

    /// Builder: initial date (also moves the shown month to it).
    pub fn selected(mut self, value: Option<Date>) -> Self {
        if let Some(d) = value {
            self.month = (d.year, d.month);
        }
        self.value = value;
        self
    }

    /// Builder: highlight ring (the crate has no clock, the caller supplies today).
    pub fn today(mut self, today: Option<Date>) -> Self {
        self.today = today;
        if self.value.is_none() {
            if let Some(d) = today {
                self.month = (d.year, d.month);
            }
        }
        self
    }

    pub fn variant(mut self, v: Variant) -> Self {
        self.variant = v;
        self
    }

    pub fn disabled(mut self, d: bool) -> Self {
        self.disabled = d;
        self
    }

    /// Getter (the builder is `selected`).
    pub fn date(&self) -> Option<Date> {
        self.value
    }

    /// Set programmatically; does not emit `Change`.
    pub fn set_value(&mut self, value: Option<Date>, cx: &mut Context<Self>) {
        if let Some(d) = value {
            self.month = (d.year, d.month);
        }
        self.value = value;
        cx.notify();
    }
}

impl Render for DatePicker {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let this = cx.entity();

        let (bg, border) = match self.variant {
            Variant::Flat => (theme.default.opacity(if self.open { 0.45 } else { 0.3 }), transparent_black()),
            Variant::Bordered => (transparent_black(), if self.open { theme.foreground } else { theme.default }),
            Variant::Faded => (
                theme.default.opacity(0.15),
                if self.open { theme.foreground } else { theme.default.opacity(0.6) },
            ),
        };
        let (text, color) = match self.value {
            Some(d) => (SharedString::from(d.to_string()), theme.foreground),
            None => (self.placeholder.clone(), theme.muted),
        };

        let mut trigger = div()
            .id("anvil-date-picker")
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
            .text_sm()
            .text_color(color)
            .child(div().overflow_hidden().child(text))
            .child(div().text_color(theme.muted).child("⌄"))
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
        trigger = if self.disabled {
            trigger.opacity(0.5).cursor_not_allowed()
        } else {
            trigger.cursor_pointer().on_click(cx.listener(|s, _, _, cx| {
                s.open = !s.open;
                cx.notify();
            }))
        };

        // ponytail: no Escape / keyboard navigation, no flip-above near the window bottom, no min/max dates
        let popup = (self.open && !self.disabled).then(|| {
            let bounds = self.trigger_bounds;
            let (sel, nav, out) = (this.clone(), this.clone(), this.clone());
            deferred(
                anchored().snap_to_window().child(
                    div()
                        .mt_1()
                        .on_mouse_down_out(move |e, _, cx| {
                            // a press on the trigger is handled by its own click toggle
                            if !bounds.contains(&e.position) {
                                out.update(cx, |s, cx| {
                                    s.open = false;
                                    cx.notify();
                                });
                            }
                        })
                        .child(
                            Calendar::new("anvil-date-picker-cal")
                                .popup(true)
                                .month(self.month.0, self.month.1)
                                .selected(self.value)
                                .today(self.today)
                                .on_select(move |d, _, cx| {
                                    sel.update(cx, |s, cx| {
                                        s.value = Some(*d);
                                        s.open = false;
                                        cx.emit(DatePickerEvent::Change(*d));
                                        cx.notify();
                                    })
                                })
                                .on_month_change(move |m, _, cx| {
                                    nav.update(cx, |s, cx| {
                                        s.month = *m;
                                        cx.notify();
                                    })
                                }),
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
                    .child(trigger)
                    .child(div().absolute().top(gpui::relative(1.)).left_0().children(popup)),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates() {
        check();
    }
}

/// Runtime self-check (also called from the example, since the module is not in lib.rs yet).
pub fn check() {
    assert_eq!(Date::days_in_month(2024, 2), 29);
    assert_eq!(Date::days_in_month(1900, 2), 28);
    assert_eq!(Date::new(2026, 12, 13).weekday(), 0);
    assert_eq!(Date::new(2026, 12, 13).to_string(), "2026-12-13");
    assert_eq!(shift_month((2026, 1), -1), (2025, 12));
    let t = Date::today();
    assert!(t.year >= 2024 && (1..=12).contains(&t.month) && t.day >= 1 && t.day <= Date::days_in_month(t.year, t.month));
}
