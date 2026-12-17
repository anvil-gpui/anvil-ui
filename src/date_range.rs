//! RangeCalendar (stateless) and DateRangePicker (Entity with presets + 2-month popup).

use std::rc::Rc;

use gpui::{
    App, Bounds, Context, ElementId, EventEmitter, FontWeight, Pixels, Render, SharedString,
    Window, anchored, canvas, deferred, div, prelude::*, px, transparent_black,
};

use anvil_ui::Theme;
use anvil_ui::date_picker::Date;

pub type Range = Option<(Date, Option<Date>)>;

const MONTHS: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September",
    "October", "November", "December",
];
const SHORT: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/// Days since 1970-01-01 (Hinnant's days_from_civil).
pub(crate) fn to_days(d: Date) -> i64 {
    let y = d.year as i64 - (d.month <= 2) as i64;
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (d.month as i64 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d.day as i64 - 1;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
}

/// Inverse of [`to_days`].
pub(crate) fn from_days(z: i64) -> Date {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u8;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u8;
    Date::new((yoe + era * 400 + (month <= 2) as i64) as i32, month, day)
}

/// `d` shifted by `n` days (negative goes back).
pub fn add_days(d: Date, n: i32) -> Date {
    from_days(to_days(d) + n as i64)
}

/// Inclusive on both ends.
pub fn in_range(d: Date, start: Date, end: Date) -> bool {
    key(start) <= key(d) && key(d) <= key(end)
}

fn key(d: Date) -> (i32, u8, u8) {
    (d.year, d.month, d.day)
}

/// Click logic: no/complete range starts fresh; a start-only range completes, or restarts if clicked earlier.
pub fn select(range: Range, clicked: Date) -> Range {
    match range {
        Some((s, None)) if key(clicked) >= key(s) => Some((s, Some(clicked))),
        _ => Some((clicked, None)),
    }
}

fn shift_month((y, m): (i32, u8), delta: i32) -> (i32, u8) {
    let i = y * 12 + (m as i32 - 1) + delta;
    (i.div_euclid(12), i.rem_euclid(12) as u8 + 1)
}

fn fmt_range(a: Date, b: Date) -> String {
    let md = |d: Date| format!("{} {}", SHORT[d.month as usize - 1], d.day);
    if a.year == b.year {
        format!("{} \u{2013} {}, {}", md(a), md(b), b.year)
    } else {
        format!("{}, {} \u{2013} {}, {}", md(a), a.year, md(b), b.year)
    }
}

type SelectFn = Rc<dyn Fn(&Date, &mut Window, &mut App)>;
type HoverFn = Rc<dyn Fn(&Option<Date>, &mut Window, &mut App)>;
type MonthFn = Rc<dyn Fn(&(i32, u8), &mut Window, &mut App)>;

/// Stateless range grid; the parent owns the shown month, range and hover.
#[derive(IntoElement)]
pub struct RangeCalendar {
    id: ElementId,
    month: (i32, u8),
    months: u8,
    range: Range,
    hover: Option<Date>,
    today: Option<Date>,
    on_select: Option<SelectFn>,
    on_hover: Option<HoverFn>,
    on_month_change: Option<MonthFn>,
}

impl RangeCalendar {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            month: (2026, 1),
            months: 2,
            range: None,
            hover: None,
            today: None,
            on_select: None,
            on_hover: None,
            on_month_change: None,
        }
    }

    pub fn month(mut self, year: i32, month: u8) -> Self {
        self.month = (year, month);
        self
    }

    /// 1 or 2 months side by side.
    pub fn months(mut self, n: u8) -> Self {
        self.months = n.clamp(1, 2);
        self
    }

    pub fn range(mut self, range: Range) -> Self {
        self.range = range;
        self
    }

    pub fn hover(mut self, hover: Option<Date>) -> Self {
        self.hover = hover;
        self
    }

    pub fn today(mut self, today: Option<Date>) -> Self {
        self.today = today;
        self
    }

    pub fn on_select(mut self, f: impl Fn(&Date, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }

    pub fn on_hover(mut self, f: impl Fn(&Option<Date>, &mut Window, &mut App) + 'static) -> Self {
        self.on_hover = Some(Rc::new(f));
        self
    }

    pub fn on_month_change(mut self, f: impl Fn(&(i32, u8), &mut Window, &mut App) + 'static) -> Self {
        self.on_month_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for RangeCalendar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let start = self.range.map(|r| r.0);
        let end = self.range.and_then(|r| r.1);
        // band bounds: the full range, or start..hover while only a start is chosen
        let band = match (start, end, self.hover) {
            (Some(s), Some(e), _) => Some((s, e)),
            (Some(s), None, Some(h)) if key(h) > key(s) => Some((s, h)),
            (Some(s), None, _) => Some((s, s)),
            _ => None,
        };
        let preview = start.is_some() && end.is_none();
        let r = px(18.);

        let months = (0..self.months as i32).map(|mi| {
            let (y, m) = shift_month(self.month, mi);
            let first = Date::new(y, m, 1).weekday() as i32;
            let dim = Date::days_in_month(y, m) as i32;
            let (py, pm) = shift_month((y, m), -1);
            let pdim = Date::days_in_month(py, pm) as i32;
            let (ny, nm) = shift_month((y, m), 1);

            let nav = |show: bool, dir: i32, glyph: &'static str| {
                let base = if show {
                    let target = shift_month(self.month, dir);
                    let cb = self.on_month_change.clone();
                    div()
                        .id((self.id.clone(), format!("nav{mi}_{dir}")))
                        .text_color(theme.muted)
                        .cursor_pointer()
                        .hover(move |s| s.bg(theme.default.opacity(0.4)))
                        .on_click(move |_, w, cx| {
                            if let Some(cb) = &cb {
                                cb(&target, w, cx);
                            }
                        })
                        .child(glyph)
                } else {
                    div().id((self.id.clone(), format!("nav{mi}_{dir}")))
                };
                base.size_8().flex().items_center().justify_center().rounded_lg()
            };

            let cells = (0..42).map(|i| {
                let n = i - first + 1;
                let col = i % 7;
                let (date, inside) = if n < 1 {
                    (Date::new(py, pm, (pdim + n) as u8), false)
                } else if n > dim {
                    (Date::new(ny, nm, (n - dim) as u8), false)
                } else {
                    (Date::new(y, m, n as u8), true)
                };
                let slot = div().w(px(36.)).h(px(36.)).flex().items_center().justify_center();
                let cell = div()
                    .id((self.id.clone(), format!("m{mi}d{i}")))
                    .size_8()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .text_sm()
                    .border_1()
                    .border_color(if inside && self.today == Some(date) { theme.primary } else { transparent_black() })
                    .child(date.day.to_string());
                if !inside {
                    return slot.child(cell.text_color(theme.muted.opacity(0.4)));
                }
                let mut slot = slot;
                if let Some((lo, hi)) = band.filter(|&(lo, hi)| in_range(date, lo, hi)) {
                    slot = slot.bg(theme.primary.opacity(0.15));
                    if date == lo || col == 0 {
                        slot = slot.rounded_tl(r).rounded_bl(r);
                    }
                    if date == hi || col == 6 {
                        slot = slot.rounded_tr(r).rounded_br(r);
                    }
                }
                let filled = Some(date) == start || Some(date) == end;
                let (sel, hov) = (self.on_select.clone(), self.on_hover.clone());
                let cell = if filled {
                    cell.bg(theme.primary).text_color(theme.primary_foreground)
                } else {
                    cell.hover(move |s| s.bg(theme.default.opacity(0.4)))
                };
                slot.child(
                    cell.cursor_pointer()
                        .on_click(move |_, w, cx| {
                            if let Some(cb) = &sel {
                                cb(&date, w, cx);
                            }
                        })
                        .when(preview, |c| {
                            c.on_hover(move |on, w, cx| {
                                // ponytail: the preview stays on the last hovered day when the pointer leaves the grid
                                if let (true, Some(cb)) = (*on, &hov) {
                                    cb(&Some(date), w, cx);
                                }
                            })
                        }),
                )
            });

            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(nav(mi == 0, -1, "\u{2039}"))
                        .child(div().text_sm().font_weight(FontWeight::MEDIUM).child(format!("{} {}", MONTHS[m as usize - 1], y)))
                        .child(nav(mi == self.months as i32 - 1, 1, "\u{203a}")),
                )
                .child(div().flex().children(["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"].map(|d| {
                    div().w(px(36.)).flex().justify_center().text_xs().text_color(theme.muted).child(d)
                })))
                .child(div().w(px(7. * 36.)).flex().flex_wrap().children(cells))
        });

        div().id(self.id.clone()).flex().gap_4().text_color(theme.foreground).children(months)
    }
}

/// Emitted when the user applies a range.
pub enum DateRangeEvent {
    Change(Date, Date),
}

pub struct DateRangePicker {
    label: Option<SharedString>,
    placeholder: SharedString,
    value: Option<(Date, Date)>,
    draft: Range,
    hover: Option<Date>,
    month: (i32, u8),
    today: Date,
    open: bool,
    trigger_bounds: Bounds<Pixels>,
}

impl EventEmitter<DateRangeEvent> for DateRangePicker {}

impl DateRangePicker {
    /// Create inside `cx.new(|cx| DateRangePicker::new(cx).label("Dates"))`.
    pub fn new(_cx: &mut Context<Self>) -> Self {
        let today = Date::today();
        Self {
            label: None,
            placeholder: "Pick a date range".into(),
            value: None,
            draft: None,
            hover: None,
            month: (today.year, today.month),
            today,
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

    pub fn range(&self) -> Option<(Date, Date)> {
        self.value
    }

    fn set_draft(&mut self, a: Date, b: Date, cx: &mut Context<Self>) {
        self.draft = Some((a, Some(b)));
        self.month = (a.year, a.month);
        cx.notify();
    }
}

impl Render for DateRangePicker {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let this = cx.entity();
        let (text, color) = match self.value {
            Some((a, b)) => (SharedString::from(fmt_range(a, b)), theme.foreground),
            None => (self.placeholder.clone(), theme.muted),
        };

        let trigger = div()
            .id("anvil-date-range")
            .relative()
            .flex()
            .items_center()
            .justify_between()
            .h(px(40.))
            .px_3()
            .bg(theme.default.opacity(if self.open { 0.45 } else { 0.3 }))
            .rounded(px(12.))
            .text_sm()
            .text_color(color)
            .cursor_pointer()
            .child(div().overflow_hidden().child(text))
            .child(div().text_color(theme.muted).child("\u{2304}"))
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
            )
            .on_click(cx.listener(|s, _, _, cx| {
                s.open = !s.open;
                if s.open {
                    s.draft = s.value.map(|(a, b)| (a, Some(b)));
                    s.hover = None;
                    s.month = s.value.map_or((s.today.year, s.today.month), |(a, _)| (a.year, a.month));
                }
                cx.notify();
            }));

        // ponytail: no Escape / keyboard navigation, no flip-above near the window bottom, no min/max dates
        let popup = self.open.then(|| {
            let bounds = self.trigger_bounds;
            let today = self.today;
            let (sel, hov, nav, out) = (this.clone(), this.clone(), this.clone(), this.clone());
            let (clear, apply) = (this.clone(), this.clone());
            let eom = Date::new(today.year, today.month, Date::days_in_month(today.year, today.month));
            let presets: [(&str, Date, Date); 4] = [
                ("Today", today, today),
                ("Last 7 days", add_days(today, -6), today),
                ("Last 30 days", add_days(today, -29), today),
                ("This month", Date::new(today.year, today.month, 1), eom),
            ];
            let complete = matches!(self.draft, Some((_, Some(_))));

            let preset_col = div().flex().flex_col().gap_1().w(px(130.)).pr_3().border_r_1().border_color(theme.border).children(
                presets.into_iter().enumerate().map(|(i, (label, a, b))| {
                    let t = this.clone();
                    anvil_ui::Button::new(("anvil-range-preset", i), label)
                        .variant(anvil_ui::button::Variant::Ghost)
                        .on_click(move |_, _, cx| t.update(cx, |s, cx| s.set_draft(a, b, cx)))
                }),
            );

            let footer = div()
                .flex()
                .justify_end()
                .gap_2()
                .child(
                    anvil_ui::Button::new("anvil-range-clear", "Clear")
                        .variant(anvil_ui::button::Variant::Flat)
                        .on_click(move |_, _, cx| {
                            clear.update(cx, |s, cx| {
                                s.draft = None;
                                s.value = None;
                                s.hover = None;
                                cx.notify();
                            })
                        }),
                )
                .child(
                    anvil_ui::Button::new("anvil-range-apply", "Apply")
                        .color(anvil_ui::button::Color::Primary)
                        .disabled(!complete)
                        .on_click(move |_, _, cx| {
                            apply.update(cx, |s, cx| {
                                if let Some((a, Some(b))) = s.draft {
                                    s.value = Some((a, b));
                                    s.open = false;
                                    cx.emit(DateRangeEvent::Change(a, b));
                                    cx.notify();
                                }
                            })
                        }),
                );

            deferred(
                anchored().snap_to_window().child(
                    div()
                        .mt_1()
                        .flex()
                        .p_3()
                        .gap_3()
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
                        .child(preset_col)
                        .child(
                            div().flex().flex_col().gap_3().child(
                                RangeCalendar::new("anvil-range-cal")
                                    .months(2)
                                    .month(self.month.0, self.month.1)
                                    .range(self.draft)
                                    .hover(self.hover)
                                    .today(Some(today))
                                    .on_select(move |d, _, cx| {
                                        sel.update(cx, |s, cx| {
                                            s.draft = select(s.draft, *d);
                                            s.hover = None;
                                            cx.notify();
                                        })
                                    })
                                    .on_hover(move |h, _, cx| {
                                        hov.update(cx, |s, cx| {
                                            if s.hover != *h {
                                                s.hover = *h;
                                                cx.notify();
                                            }
                                        })
                                    })
                                    .on_month_change(move |m, _, cx| {
                                        nav.update(cx, |s, cx| {
                                            s.month = *m;
                                            cx.notify();
                                        })
                                    }),
                            )
                            .child(footer),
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

    fn d(y: i32, m: u8, day: u8) -> Date {
        Date::new(y, m, day)
    }

    #[test]
    fn add_days_rolls_over() {
        assert_eq!(add_days(d(2026, 12, 31), 1), d(2027, 1, 1));
        assert_eq!(add_days(d(2027, 1, 1), -1), d(2026, 12, 31));
        assert_eq!(add_days(d(2026, 1, 31), 1), d(2026, 2, 1));
        assert_eq!(add_days(d(2024, 2, 28), 1), d(2024, 2, 29));
        assert_eq!(add_days(d(2023, 2, 28), 1), d(2023, 3, 1));
        assert_eq!(add_days(d(2024, 3, 1), -1), d(2024, 2, 29));
        assert_eq!(add_days(d(2026, 12, 13), -29), d(2026, 11, 14));
        assert_eq!(add_days(d(2026, 12, 13), 0), d(2026, 12, 13));
        assert_eq!(add_days(d(2000, 1, 1), 366), d(2001, 1, 1));
    }

    #[test]
    fn select_logic() {
        let (a, b, c) = (d(2026, 12, 3), d(2026, 12, 10), d(2026, 12, 17));
        assert_eq!(select(None, b), Some((b, None)));
        assert_eq!(select(Some((b, None)), c), Some((b, Some(c))));
        assert_eq!(select(Some((b, None)), a), Some((a, None)));
        assert_eq!(select(Some((b, None)), b), Some((b, Some(b))));
        assert_eq!(select(Some((a, Some(b))), c), Some((c, None)));
    }

    #[test]
    fn range_membership() {
        let (a, b) = (d(2026, 12, 3), d(2026, 12, 17));
        assert!(in_range(a, a, b) && in_range(b, a, b) && in_range(d(2026, 12, 9), a, b));
        assert!(!in_range(d(2026, 12, 2), a, b) && !in_range(d(2027, 1, 1), a, b));
    }

    #[test]
    fn formatting() {
        assert_eq!(fmt_range(d(2026, 12, 3), d(2026, 12, 17)), "Dec 3 \u{2013} Dec 17, 2026");
        assert_eq!(fmt_range(d(2026, 12, 30), d(2027, 1, 2)), "Dec 30, 2026 \u{2013} Jan 2, 2027");
    }
}
