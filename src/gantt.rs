//! Gantt: task list plus a horizontally scrollable day timeline with draggable bars and dependencies.

use gpui::{
    Bounds, Context, DragMoveEvent, EventEmitter, FontWeight, Hsla, MouseButton, MouseDownEvent,
    PathBuilder, Pixels, Point, Render, SharedString, Window, canvas, div, point, prelude::*, px,
};

use crate::date_picker::Date;
use crate::date_range::{add_days, from_days, to_days};
use anvil_ui::Theme;

const ROW_H: f32 = 36.;
const MONTH_H: f32 = 22.;
const DAY_H: f32 = 22.;
const HEAD_H: f32 = MONTH_H + DAY_H;
const BAR_H: f32 = 22.;
const NAME_W: f32 = 180.;
const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/// X offset (px) of the left edge of `date`'s column, relative to the `origin` column.
fn x_for(date: Date, origin: Date, col_w: f32) -> f32 {
    (to_days(date) - to_days(origin)) as f32 * col_w
}

/// Whole days a horizontal drag of `dx` px moves a bar (rounded to the nearest column).
fn snap_days(dx: f32, col_w: f32) -> i64 {
    (dx / col_w).round() as i64
}

/// One task row: a bar from `start` to `end` (inclusive), or a milestone on `start`.
#[derive(Clone, Debug)]
pub struct GanttTask {
    /// Stable id, used by events and `depends_on`.
    pub id: SharedString,
    /// Label in the left column.
    pub name: SharedString,
    /// First day of the bar.
    pub start: Date,
    /// Last day of the bar (inclusive).
    pub end: Date,
    /// Completed fraction, 0..=1.
    pub progress: f32,
    /// Bar color; the theme primary when `None`.
    pub color: Option<Hsla>,
    /// Draw a diamond on `start` instead of a bar.
    pub milestone: bool,
    /// Ids of tasks that must finish before this one starts.
    pub deps: Vec<SharedString>,
}

impl GanttTask {
    /// A bar task from `start` to `end` inclusive.
    pub fn new(id: impl Into<SharedString>, name: impl Into<SharedString>, start: Date, end: Date) -> Self {
        Self { id: id.into(), name: name.into(), start, end, progress: 0., color: None, milestone: false, deps: vec![] }
    }

    /// A zero-length milestone on `date`.
    pub fn milestone(id: impl Into<SharedString>, name: impl Into<SharedString>, date: Date) -> Self {
        Self { milestone: true, ..Self::new(id, name, date, date) }
    }

    /// Completed fraction, clamped to 0..=1.
    pub fn progress(mut self, p: f32) -> Self {
        self.progress = p.clamp(0., 1.);
        self
    }

    /// Bar color override.
    pub fn color(mut self, c: impl Into<Hsla>) -> Self {
        self.color = Some(c.into());
        self
    }

    /// Draw a connector from task `id`'s end to this task's start.
    pub fn depends_on(mut self, id: impl Into<SharedString>) -> Self {
        self.deps.push(id.into());
        self
    }
}

/// Events emitted by [`Gantt`].
#[derive(Clone, Debug)]
pub enum GanttEvent {
    /// A bar was pressed (also fires when a drag starts); carries the task id.
    Selected(SharedString),
    /// A bar was dropped on new days; the task already holds the new dates.
    Moved {
        /// Task id.
        id: SharedString,
        /// New start date.
        start: Date,
        /// New end date.
        end: Date,
    },
}

struct Dragged;
struct Ghost;
impl Render for Ghost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// Gantt chart entity. Subscribe to [`GanttEvent`] for selection and moves.
pub struct Gantt {
    tasks: Vec<GanttTask>,
    col_w: f32,
    today: Option<Date>,
    selected: Option<usize>,
    /// (task index, mouse x at press)
    press: Option<(usize, f32)>,
    /// (task index, whole days shifted so far)
    drag: Option<(usize, i64)>,
}

impl EventEmitter<GanttEvent> for Gantt {}

impl Gantt {
    /// Empty chart, 28px day columns, today line on.
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self { tasks: vec![], col_w: 28., today: Some(Date::today()), selected: None, press: None, drag: None }
    }

    /// Replace all tasks.
    pub fn tasks(mut self, tasks: impl IntoIterator<Item = GanttTask>) -> Self {
        self.tasks = tasks.into_iter().collect();
        self
    }

    /// Day column width in px (zoom); clamped to 8..=120.
    pub fn col_width(mut self, w: f32) -> Self {
        self.col_w = w.clamp(8., 120.);
        self
    }

    /// Date of the today line (`None` hides it). Defaults to the system date.
    pub fn today(mut self, d: Option<Date>) -> Self {
        self.today = d;
        self
    }

    /// Change zoom at runtime.
    pub fn set_col_width(&mut self, w: f32, cx: &mut Context<Self>) {
        self.col_w = w.clamp(8., 120.);
        cx.notify();
    }

    /// Currently selected task, if any.
    pub fn selected(&self) -> Option<&GanttTask> {
        self.selected.and_then(|i| self.tasks.get(i))
    }

    fn commit(&mut self, cx: &mut Context<Self>) {
        if let Some((i, n)) = self.drag.take()
            && n != 0
            && let Some(t) = self.tasks.get_mut(i)
        {
            t.start = add_days(t.start, n as i32);
            t.end = add_days(t.end, n as i32);
            cx.emit(GanttEvent::Moved { id: t.id.clone(), start: t.start, end: t.end });
        }
        self.press = None;
        cx.notify();
    }

    /// Visible day range as (first day, number of days); a few days of padding around the tasks.
    fn range(&self) -> (Date, usize) {
        let lo = self.tasks.iter().map(|t| to_days(t.start)).min().unwrap_or_else(|| to_days(Date::today()));
        let hi = self.tasks.iter().map(|t| to_days(t.end)).max().unwrap_or(lo);
        // ponytail: range is fixed to the tasks at render; dragging past the edge is clipped, not scrolled.
        (from_days(lo - 3), (hi - lo + 10) as usize)
    }
}

impl Render for Gantt {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.drag.is_some() && !cx.has_active_drag() {
            self.drag = None; // drag cancelled (released outside the timeline)
        }
        let theme = Theme::of(cx);
        let (origin, days) = self.range();
        let cw = self.col_w;
        let total_w = days as f32 * cw;
        let body_h = self.tasks.len() as f32 * ROW_H;
        let shift = |i: usize| match self.drag {
            Some((d, n)) if d == i => n,
            _ => 0,
        };

        // Header: month segments + day numbers; body: weekend shading.
        let mut months = div().flex().h(px(MONTH_H));
        let mut nums = div().flex().h(px(DAY_H));
        let mut weekends = div().absolute().top_0().left_0().w(px(total_w)).h(px(body_h));
        let (mut seg_start, mut seg_len) = (0usize, 0usize);
        for k in 0..=days {
            let d = (k < days).then(|| add_days(origin, k as i32));
            let new_month = d.is_none_or(|d| d.day == 1);
            if new_month && seg_len > 0 {
                let first = add_days(origin, seg_start as i32);
                months = months.child(
                    div()
                        .w(px(seg_len as f32 * cw))
                        .px_2()
                        .border_l_1()
                        .border_color(theme.border)
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .overflow_hidden()
                        .child(format!("{} {}", MONTHS[first.month as usize - 1], first.year)),
                );
                (seg_start, seg_len) = (k, 0);
            }
            let Some(d) = d else { break };
            seg_len += 1;
            let wk = matches!(d.weekday(), 0 | 6);
            nums = nums.child(
                div()
                    .w(px(cw))
                    .flex_none()
                    .flex()
                    .justify_center()
                    .items_center()
                    .border_l_1()
                    .border_color(theme.border)
                    .text_xs()
                    .text_color(if wk { theme.muted.opacity(0.6) } else { theme.muted })
                    .child(d.day.to_string()),
            );
            if wk {
                weekends = weekends
                    .child(div().absolute().top_0().left(px(k as f32 * cw)).w(px(cw)).h_full().bg(theme.default.opacity(0.35)));
            }
        }

        // Geometry per task (left x, right x, row center y), including live drag shift.
        let geo: Vec<(f32, f32, f32)> = self
            .tasks
            .iter()
            .enumerate()
            .map(|(i, t)| {
                let dx = shift(i) as f32 * cw;
                let y = i as f32 * ROW_H + ROW_H / 2.;
                if t.milestone {
                    let c = x_for(t.start, origin, cw) + cw / 2. + dx;
                    (c - BAR_H / 2., c + BAR_H / 2., y)
                } else {
                    (x_for(t.start, origin, cw) + dx + 1., x_for(add_days(t.end, 1), origin, cw) + dx - 1., y)
                }
            })
            .collect();

        // Dependency elbows: right edge of the predecessor to left edge of the successor.
        let mut links: Vec<[f32; 4]> = vec![];
        for (j, t) in self.tasks.iter().enumerate() {
            for dep in &t.deps {
                if let Some(i) = self.tasks.iter().position(|p| &p.id == dep) {
                    links.push([geo[i].1, geo[i].2, geo[j].0, geo[j].2]);
                }
            }
        }
        let line_color = theme.muted;
        let diamonds: Vec<(f32, f32, Hsla)> = self
            .tasks
            .iter()
            .zip(&geo)
            .filter(|(t, _)| t.milestone)
            .map(|(t, g)| ((g.0 + g.1) / 2., g.2, t.color.unwrap_or(theme.primary)))
            .collect();
        let lines = canvas(
            |_, _, _| {},
            move |b: Bounds<Pixels>, _, window, _| {
                let at = |x: f32, y: f32| -> Point<Pixels> { point(b.origin.x + px(x), b.origin.y + px(y)) };
                for (x, y, c) in &diamonds {
                    let r = BAR_H / 2. - 2.;
                    let mut pb = PathBuilder::fill();
                    pb.move_to(at(*x, *y - r));
                    pb.line_to(at(*x + r, *y));
                    pb.line_to(at(*x, *y + r));
                    pb.line_to(at(*x - r, *y));
                    pb.close();
                    if let Ok(p) = pb.build() {
                        window.paint_path(p, *c);
                    }
                }
                for [x1, y1, x2, y2] in &links {
                    // ponytail: simple 3-segment elbow; overlaps bars when the successor starts before the predecessor ends.
                    let xm = x1 + 8.;
                    let mut pb = PathBuilder::stroke(px(1.5));
                    pb.move_to(at(*x1, *y1));
                    pb.line_to(at(xm, *y1));
                    pb.line_to(at(xm, *y2));
                    pb.line_to(at(*x2 - 4., *y2));
                    if let Ok(p) = pb.build() {
                        window.paint_path(p, line_color);
                    }
                    let mut pb = PathBuilder::fill();
                    pb.move_to(at(*x2 - 5., *y2 - 4.));
                    pb.line_to(at(*x2, *y2));
                    pb.line_to(at(*x2 - 5., *y2 + 4.));
                    pb.close();
                    if let Ok(p) = pb.build() {
                        window.paint_path(p, line_color);
                    }
                }
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .w(px(total_w))
        .h(px(body_h));

        let mut body = div()
            .id("gantt-body")
            .relative()
            .w(px(total_w))
            .h(px(body_h))
            .on_drag_move(cx.listener(|this, e: &DragMoveEvent<Dragged>, _, cx| {
                if let Some((i, x0)) = this.press {
                    let n = snap_days(f32::from(e.event.position.x) - x0, this.col_w);
                    if this.drag != Some((i, n)) {
                        this.drag = Some((i, n));
                        cx.notify();
                    }
                }
            }))
            .on_drop(cx.listener(|this, _: &Dragged, _, cx| this.commit(cx)))
            .child(weekends)
            .child(lines);
        // Row separators.
        for i in 1..self.tasks.len() {
            body = body.child(div().absolute().left_0().top(px(i as f32 * ROW_H)).w(px(total_w)).h(px(1.)).bg(theme.border));
        }
        if let Some(t) = self.today {
            let x = x_for(t, origin, cw) + cw / 2.;
            if (0. ..total_w).contains(&x) {
                body = body.child(div().absolute().top_0().left(px(x - 1.)).w(px(2.)).h(px(body_h)).bg(theme.danger));
            }
        }
        for (i, t) in self.tasks.iter().enumerate() {
            let (l, r, cy) = geo[i];
            let color = t.color.unwrap_or(theme.primary);
            let sel = self.selected == Some(i);
            let mut bar = div()
                .id(SharedString::from(format!("gantt-bar-{}", t.id)))
                .debug_selector(|| format!("gantt-bar-{}", t.id))
                .absolute()
                .left(px(l))
                .top(px(cy - BAR_H / 2.))
                .w(px(r - l))
                .h(px(BAR_H))
                .cursor_grab()
                .border_2()
                .border_color(if sel { theme.foreground } else { gpui::transparent_black() })
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                        this.press = Some((i, f32::from(e.position.x)));
                        this.selected = Some(i);
                        cx.emit(GanttEvent::Selected(this.tasks[i].id.clone()));
                        cx.notify();
                    }),
                )
                .on_drag(Dragged, |_, _, _, cx| cx.new(|_| Ghost));
            bar = if t.milestone {

                bar.rounded(px(4.)) // diamond itself is painted on the canvas
            } else {
                bar.rounded_md()
                    .overflow_hidden()
                    .bg(color.opacity(0.3))
                    .child(div().h_full().w(px((r - l) * t.progress)).bg(color))
            };
            body = body.child(bar);
        }

        let names = self.tasks.iter().enumerate().map(|(i, t)| {
            div()
                .h(px(ROW_H))
                .flex()
                .items_center()
                .px_3()
                .border_t_1()
                .border_color(if i == 0 { gpui::transparent_black() } else { theme.border })
                .text_sm()
                .when(self.selected == Some(i), |d| d.font_weight(FontWeight::SEMIBOLD))
                .child(if t.milestone { format!("◆ {}", t.name) } else { t.name.to_string() })
        });

        div()
            .flex()
            .w_full()
            .rounded_lg()
            .border_1()
            .border_color(theme.border)
            .bg(theme.background)
            .text_color(theme.foreground)
            .overflow_hidden()
            .child(
                div()
                    .w(px(NAME_W))
                    .flex_none()
                    .border_r_1()
                    .border_color(theme.border)
                    .child(
                        div()
                            .h(px(HEAD_H))
                            .flex()
                            .items_end()
                            .px_3()
                            .pb_1()
                            .text_xs()
                            .text_color(theme.muted)
                            .border_b_1()
                            .border_color(theme.border)
                            .child("Task"),
                    )
                    .children(names),
            )
            .child(
                div().id("gantt-scroll").flex_1().min_w_0().overflow_x_scroll().child(
                    div()
                        .w(px(total_w))
                        .child(
                            div().h(px(HEAD_H)).border_b_1().border_color(theme.border).bg(theme.surface).child(months).child(nums),
                        )
                        .child(body),
                ),
            )
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_roundtrip() {
        assert_eq!(to_days(Date::new(1970, 1, 1)), 0);
        for n in [-800, -1, 0, 59, 60, 11_000, 20_800] {
            assert_eq!(to_days(from_days(n)), n);
        }
        assert_eq!(add_days(Date::new(2024, 2, 28), 2), Date::new(2024, 3, 1));
        assert_eq!(add_days(Date::new(2025, 1, 1), -1), Date::new(2024, 12, 31));
    }

    #[test]
    fn date_to_x() {
        let o = Date::new(2025, 1, 30);
        assert_eq!(x_for(o, o, 28.), 0.);
        assert_eq!(x_for(Date::new(2025, 2, 2), o, 28.), 84.);
        assert_eq!(x_for(Date::new(2025, 1, 29), o, 28.), -28.);
    }

    #[test]
    fn drag_snaps_to_whole_days() {
        assert_eq!(snap_days(13., 28.), 0);
        assert_eq!(snap_days(15., 28.), 1);
        assert_eq!(snap_days(-43., 28.), -2);
        assert_eq!(snap_days(56., 28.), 2);
    }
}

#[cfg(test)]
mod ui_tests {
    use super::*;

    #[gpui::test]
    fn dragging_a_bar_moves_it_by_whole_days(cx: &mut gpui::TestAppContext) {
        cx.update(crate::init);
        let (g, cx) = cx.add_window_view(|_, cx| {
            Gantt::new(cx)
                .col_width(20.)
                .tasks([GanttTask::new("a", "A", Date::new(2026, 1, 5), Date::new(2026, 1, 9))])
        });
        let from = cx.debug_bounds("gantt-bar-a").unwrap().center();
        let none = gpui::Modifiers::default();
        cx.simulate_mouse_down(from, MouseButton::Left, none);
        // 47 px at 20 px a day rounds to 2 days.
        for dx in [10., 30., 47.] {
            cx.simulate_mouse_move(from + point(px(dx), px(0.)), MouseButton::Left, none);
        }
        cx.simulate_mouse_up(from + point(px(47.), px(0.)), MouseButton::Left, none);
        let got = g.read_with(cx, |g, _| (g.tasks[0].start, g.tasks[0].end));
        assert_eq!(got, (Date::new(2026, 1, 7), Date::new(2026, 1, 11)));
    }
}
