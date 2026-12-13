//! Scheduler: week-view time-grid calendar (react-big-calendar / FullCalendar timeGrid style).

use std::ops::Range;

use gpui::{
    Bounds, ClickEvent, Context, EventEmitter, FontWeight, Hsla, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, Pixels, Point, SharedString, Window, canvas, div, prelude::*, px,
    relative,
};

use anvil_ui::Theme;
use anvil_ui::chip::Color;
use anvil_ui::date_picker::Date;
use anvil_ui::date_range::add_days;

const HOUR_H: f32 = 56.;
const GUTTER: f32 = 56.;
const WEEKDAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const SHORT: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

#[derive(Clone)]
pub struct Event {
    pub id: SharedString,
    pub title: SharedString,
    pub day: Date,
    /// Minutes from midnight.
    pub start: u16,
    pub end: u16,
    pub color: Color,
}

pub enum SchedulerEvent {
    Moved(SharedString, Date, u16, u16),
    Resized(SharedString, u16),
    Created(Date, u16, u16),
    Selected(SharedString),
}

#[derive(Clone, Copy)]
enum Drag {
    Move { ix: usize, grab: f32, orig: (Date, u16, u16) },
    Resize { ix: usize, orig_end: u16 },
    Create { day: Date, anchor: f32, cur: f32, moved: bool },
}

/// Round to the nearest slot boundary (never negative).
pub fn snap(minutes: f32, slot: u16) -> u16 {
    let slot = slot.max(1) as f32;
    ((minutes / slot).round().max(0.) * slot) as u16
}

/// Column index and column count for each event of one day; overlapping events share the width.
pub fn lay_out(events: &[(u16, u16)]) -> Vec<(usize, usize)> {
    let mut order: Vec<usize> = (0..events.len()).collect();
    order.sort_by_key(|&i| events[i]);
    let mut out = vec![(0, 1); events.len()];
    let mut cluster: Vec<usize> = vec![];
    let mut ends: Vec<u16> = vec![]; // last end per column in the current cluster
    let mut cluster_end = 0;
    let flush = |out: &mut Vec<(usize, usize)>, cluster: &mut Vec<usize>, ends: &mut Vec<u16>| {
        for &i in cluster.iter() {
            out[i].1 = ends.len();
        }
        cluster.clear();
        ends.clear();
    };
    for i in order {
        let (s, e) = events[i];
        if !cluster.is_empty() && s >= cluster_end {
            flush(&mut out, &mut cluster, &mut ends);
        }
        let col = ends.iter().position(|&end| end <= s).unwrap_or(ends.len());
        if col == ends.len() {
            ends.push(e);
        } else {
            ends[col] = e;
        }
        out[i].0 = col;
        cluster_end = if cluster.is_empty() { e } else { cluster_end.max(e) };
        cluster.push(i);
    }
    flush(&mut out, &mut cluster, &mut ends);
    out
}

/// Ghost range for a create-drag: snapped, at least one slot, inside `[lo, hi]`.
fn create_range(anchor: f32, cur: f32, slot: u16, lo: u16, hi: u16) -> (u16, u16) {
    let (a, b) = (snap(anchor, slot), snap(cur, slot));
    let (s, e) = (a.min(b), (a.max(b)).max(a.min(b) + slot));
    let e = e.min(hi).max(lo + slot);
    (s.min(e - slot).max(lo), e)
}

fn fmt_time(m: u16) -> String {
    format!("{}:{:02}", m / 60, m % 60)
}

fn fmt_week(a: Date, b: Date) -> String {
    let md = |d: Date| format!("{} {}", SHORT[d.month as usize - 1], d.day);
    if a.month == b.month {
        format!("{} \u{2013} {}, {}", md(a), b.day, b.year)
    } else if a.year == b.year {
        format!("{} \u{2013} {}, {}", md(a), md(b), b.year)
    } else {
        format!("{}, {} \u{2013} {}, {}", md(a), a.year, md(b), b.year)
    }
}

fn sunday_of(d: Date) -> Date {
    add_days(d, -(d.weekday() as i32))
}

pub struct Scheduler {
    week: Date,
    events: Vec<Event>,
    hours: Range<u16>,
    slot: u16,
    now: (Date, u16),
    selected: Option<SharedString>,
    bounds: Bounds<Pixels>,
    drag: Option<Drag>,
}

impl EventEmitter<SchedulerEvent> for Scheduler {}

impl Scheduler {
    /// Create inside `cx.new(|cx| Scheduler::new(cx).week_of(date).events(vec![..]))`.
    pub fn new(_cx: &mut Context<Self>) -> Self {
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let today = Date::today();
        Self {
            week: sunday_of(today),
            events: vec![],
            hours: 8..20,
            slot: 30,
            now: (today, (secs % 86_400 / 60) as u16), // ponytail: UTC clock, no time zone
            selected: None,
            bounds: Bounds::default(),
            drag: None,
        }
    }

    /// Show the week (Sunday-first) containing `d`.
    pub fn week_of(mut self, d: Date) -> Self {
        self.week = sunday_of(d);
        self
    }

    pub fn events(mut self, events: Vec<Event>) -> Self {
        self.events = events;
        self
    }

    pub fn hours(mut self, hours: Range<u16>) -> Self {
        self.hours = hours;
        self
    }

    pub fn slot_minutes(mut self, m: u16) -> Self {
        self.slot = m.max(5);
        self
    }

    /// Fix "now" (date, minutes from midnight), e.g. for screenshots and tests.
    pub fn now(mut self, day: Date, minutes: u16) -> Self {
        self.now = (day, minutes);
        self
    }

    pub fn push_event(&mut self, e: Event, cx: &mut Context<Self>) {
        self.events.push(e);
        cx.notify();
    }

    fn shift(&mut self, days: i32, cx: &mut Context<Self>) {
        self.week = add_days(self.week, days);
        cx.notify();
    }

    /// Window point -> (day column 0..7, minutes from midnight).
    fn locate(&self, p: Point<Pixels>) -> (i32, f32) {
        let w = (f32::from(self.bounds.size.width) / 7.).max(1.);
        let day = (f32::from(p.x - self.bounds.left()) / w).floor().clamp(0., 6.) as i32;
        let m = self.hours.start as f32 * 60. + f32::from(p.y - self.bounds.top()) / HOUR_H * 60.;
        (day, m)
    }

    fn drag_to(&mut self, p: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(drag) = self.drag else { return };
        let (d, m) = self.locate(p);
        let (lo, hi, slot) = (self.hours.start * 60, self.hours.end * 60, self.slot);
        match drag {
            Drag::Move { ix, grab, .. } => {
                let day = add_days(self.week, d);
                let ev = &mut self.events[ix];
                let dur = ev.end - ev.start;
                let start = snap(m - grab, slot).max(lo).min(hi.saturating_sub(dur).max(lo));
                (ev.day, ev.start, ev.end) = (day, start, start + dur);
            }
            Drag::Resize { ix, .. } => {
                let ev = &mut self.events[ix];
                ev.end = snap(m, slot).min(hi).max(ev.start + slot);
            }
            Drag::Create { day, anchor, moved, .. } => {
                let moved = moved || (m - anchor).abs() > slot as f32 / 2.;
                self.drag = Some(Drag::Create { day, anchor, cur: m, moved });
            }
        }
        cx.notify();
    }

    fn finish(&mut self, cx: &mut Context<Self>) {
        let Some(drag) = self.drag.take() else { return };
        match drag {
            Drag::Move { ix, orig, .. } => {
                let e = &self.events[ix];
                if (e.day, e.start, e.end) != orig {
                    cx.emit(SchedulerEvent::Moved(e.id.clone(), e.day, e.start, e.end));
                }
            }
            Drag::Resize { ix, orig_end } => {
                let e = &self.events[ix];
                if e.end != orig_end {
                    cx.emit(SchedulerEvent::Resized(e.id.clone(), e.end));
                }
            }
            Drag::Create { day, anchor, cur, moved } if moved => {
                let (s, e) = create_range(anchor, cur, self.slot, self.hours.start * 60, self.hours.end * 60);
                cx.emit(SchedulerEvent::Created(day, s, e));
            }
            Drag::Create { .. } => {}
        }
        cx.notify();
    }
}

fn tint(theme: &Theme, c: Color) -> Hsla {
    match c {
        Color::Default => theme.muted,
        Color::Primary => theme.primary,
        Color::Danger => theme.danger,
    }
}

impl Render for Scheduler {
    // ponytail: no keyboard, no all-day row, no multi-day events, no touch; events clipped to `hours`.
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let this = cx.entity();
        let (h0, h1) = (self.hours.start, self.hours.end);
        let (lo, hi) = (h0 * 60, h1 * 60);
        let n_hours = h1.saturating_sub(h0) as usize;
        let y = |m: u16| px((m.clamp(lo, hi) - lo) as f32 * HOUR_H / 60.);
        let last = add_days(self.week, 6);

        let probe = canvas(
            {
                let this = this.clone();
                move |bounds, _, cx| this.update(cx, |s, _| s.bounds = bounds)
            },
            move |_, _, window, _| {
                let t = this.clone();
                window.on_mouse_event(move |e: &MouseMoveEvent, _, _, cx| {
                    t.update(cx, |s, cx| s.drag_to(e.position, cx))
                });
                window.on_mouse_event(move |_: &MouseUpEvent, _, _, cx| {
                    this.update(cx, |s, cx| s.finish(cx))
                });
            },
        )
        .absolute()
        .size_full();

        let nav = |id: &'static str, label: &'static str| {
            div()
                .id(id)
                .cursor_pointer()
                .px_3()
                .py_1()
                .rounded_lg()
                .bg(theme.default)
                .text_sm()
                .font_weight(FontWeight::MEDIUM)
                .hover(|s| s.opacity(0.8))
                .child(label)
        };
        let header = div()
            .flex()
            .items_center()
            .gap_2()
            .pb_3()
            .child(nav("sched-prev", "\u{2039}").on_click(cx.listener(|s, _: &ClickEvent, _, cx| s.shift(-7, cx))))
            .child(nav("sched-today", "Today").on_click(cx.listener(|s, _: &ClickEvent, _, cx| {
                s.week = sunday_of(s.now.0);
                cx.notify();
            })))
            .child(nav("sched-next", "\u{203a}").on_click(cx.listener(|s, _: &ClickEvent, _, cx| s.shift(7, cx))))
            .child(div().ml_2().text_lg().font_weight(FontWeight::SEMIBOLD).child(fmt_week(self.week, last)));

        let days: Vec<Date> = (0..7).map(|i| add_days(self.week, i)).collect();
        let day_heads = div().flex().pl(px(GUTTER)).border_b_1().border_color(theme.border).children(days.iter().map(|&d| {
            let today = d == self.now.0;
            div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .gap_2()
                .py_2()
                .text_sm()
                .text_color(theme.muted)
                .child(WEEKDAYS[d.weekday() as usize])
                .child(
                    div()
                        .size(px(26.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .font_weight(FontWeight::SEMIBOLD)
                        .when(today, |s| s.bg(theme.primary).text_color(theme.primary_foreground))
                        .when(!today, |s| s.text_color(theme.foreground))
                        .child(d.day.to_string()),
                )
        }));

        let gutter = div()
            .relative()
            .flex_none()
            .w(px(GUTTER))
            .h(px(n_hours as f32 * HOUR_H))
            .children((1..n_hours).map(|i| {
                let h = h0 as usize + i;
                let label = format!("{} {}", if h % 12 == 0 { 12 } else { h % 12 }, if h % 24 < 12 { "AM" } else { "PM" });
                div().absolute().top(px(i as f32 * HOUR_H - 8.)).right(px(8.)).text_xs().text_color(theme.muted).child(label)
            }));

        let lines = (0..n_hours).flat_map(|i| {
            let top = i as f32 * HOUR_H;
            [
                div().absolute().left_0().right_0().top(px(top)).h(px(1.)).bg(theme.border),
                div().absolute().left_0().right_0().top(px(top + HOUR_H / 2.)).h(px(1.)).bg(theme.border.opacity(0.35)),
            ]
        });

        let ghost = match self.drag {
            Some(Drag::Create { day, anchor, cur, moved: true }) => {
                Some((day, create_range(anchor, cur, self.slot, lo, hi)))
            }
            _ => None,
        };

        let columns = days.iter().enumerate().map(|(ci, &date)| {
            let idx: Vec<usize> = (0..self.events.len())
                .filter(|&i| self.events[i].day == date && self.events[i].end > lo && self.events[i].start < hi)
                .collect();
            let spans: Vec<(u16, u16)> = idx.iter().map(|&i| (self.events[i].start, self.events[i].end)).collect();
            let places = lay_out(&spans);
            let blocks = idx.iter().zip(places).map(|(&i, (col, cols))| {
                let ev = &self.events[i];
                let c = tint(&theme, ev.color);
                let selected = self.selected.as_ref() == Some(&ev.id);
                let (top, bottom) = (y(ev.start), y(ev.end));
                let id = ev.id.clone();
                div()
                    .id(("sched-ev", i))
                    .absolute()
                    .top(top)
                    .h(bottom - top)
                    .left(relative(col as f32 / cols as f32))
                    .w(relative(1. / cols as f32))
                    .overflow_hidden()
                    .rounded_md()
                    .bg(c.opacity(0.2))
                    .border_1()
                    .border_color(if selected { theme.foreground } else { theme.background })
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |s, e: &MouseDownEvent, _, cx| {
                            cx.stop_propagation();
                            let (_, m) = s.locate(e.position);
                            let ev = &s.events[i];
                            s.drag = Some(Drag::Move { ix: i, grab: m - ev.start as f32, orig: (ev.day, ev.start, ev.end) });
                            if s.selected.as_ref() != Some(&id) {
                                s.selected = Some(id.clone());
                                cx.emit(SchedulerEvent::Selected(id.clone()));
                            }
                            cx.notify();
                        }),
                    )
                    .child(div().absolute().left_0().top_0().bottom_0().w(px(3.)).bg(c))
                    .child(
                        div()
                            .pl(px(8.))
                            .pt(px(2.))
                            .text_xs()
                            .overflow_hidden()
                            .child(div().font_weight(FontWeight::SEMIBOLD).truncate().child(ev.title.clone()))
                            .child(div().text_color(theme.muted).truncate().child(format!("{} \u{2013} {}", fmt_time(ev.start), fmt_time(ev.end)))),
                    )
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .right_0()
                            .bottom_0()
                            .h(px(6.))
                            .cursor_row_resize()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |s, _: &MouseDownEvent, _, cx| {
                                    cx.stop_propagation();
                                    s.drag = Some(Drag::Resize { ix: i, orig_end: s.events[i].end });
                                }),
                            ),
                    )
            });
            let now_line = (date == self.now.0 && (lo..hi).contains(&self.now.1)).then(|| {
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(y(self.now.1))
                    .h(px(2.))
                    .bg(theme.danger)
                    .child(div().absolute().left(px(-4.)).top(px(-3.)).size(px(8.)).rounded_full().bg(theme.danger))
            });
            let ghost = ghost.filter(|(d, _)| *d == date).map(|(_, (s, e))| {
                div().absolute().left_0().right_0().top(y(s)).h(y(e) - y(s)).rounded_md().bg(theme.primary.opacity(0.35)).border_1().border_color(theme.primary)
            });
            div()
                .id(("sched-col", ci))
                .relative()
                .flex_1()
                .min_w_0()
                .h_full()
                .border_l_1()
                .border_color(theme.border)
                .children(blocks)
                .children(ghost)
                .children(now_line)
        });

        let grid = div()
            .relative()
            .flex_1()
            .h(px(n_hours as f32 * HOUR_H))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|s, e: &MouseDownEvent, _, cx| {
                    let (d, m) = s.locate(e.position);
                    s.drag = Some(Drag::Create { day: add_days(s.week, d), anchor: m, cur: m, moved: false });
                    s.selected = None;
                    cx.notify();
                }),
            )
            .child(probe)
            .children(lines)
            .child(div().absolute().size_full().flex().children(columns));

        div()
            .size_full()
            .flex()
            .flex_col()
            .child(header)
            .child(day_heads)
            .child(
                div()
                    .id("sched-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(div().flex().child(gutter).child(grid)),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snaps_to_slots() {
        assert_eq!(snap(14., 30), 0);
        assert_eq!(snap(16., 30), 30);
        assert_eq!(snap(545., 30), 540);
        assert_eq!(snap(-20., 15), 0);
    }

    #[test]
    fn lays_out_overlaps() {
        assert_eq!(lay_out(&[(540, 600), (600, 660)]), vec![(0, 1), (0, 1)]);
        assert_eq!(lay_out(&[(540, 630), (600, 660)]), vec![(0, 2), (1, 2)]);
        // chain: a overlaps b, b overlaps c, a and c do not -> c reuses column 0, cluster has 2 cols
        assert_eq!(lay_out(&[(0, 60), (30, 120), (90, 150)]), vec![(0, 2), (1, 2), (0, 2)]);
        // three at once, then a later lone event
        assert_eq!(lay_out(&[(0, 60), (0, 60), (0, 60), (200, 230)]), vec![(0, 3), (1, 3), (2, 3), (0, 1)]);
    }

    #[test]
    fn create_range_is_ordered_and_clamped() {
        assert_eq!(create_range(600., 700., 30, 480, 1200), (600, 690));
        assert_eq!(create_range(700., 600., 30, 480, 1200), (600, 690));
        assert_eq!(create_range(600., 600., 30, 480, 1200), (600, 630));
        assert_eq!(create_range(1190., 1300., 30, 480, 1200), (1170, 1200));
    }

    #[test]
    fn week_title() {
        assert_eq!(fmt_week(Date::new(2026, 12, 6), Date::new(2026, 12, 12)), "Dec 6 \u{2013} 12, 2026");
        assert_eq!(fmt_week(Date::new(2026, 11, 29), Date::new(2026, 12, 5)), "Nov 29 \u{2013} Dec 5, 2026");
    }
}
