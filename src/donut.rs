//! Donut and pie chart with hover pop-out, centre label, legend and click events (shadcn charts style).

use std::{cell::Cell, f32::consts::{FRAC_PI_2, TAU}, rc::Rc};

use gpui::{
    App, Bounds, ClickEvent, Context, FontWeight, Hsla, IntoElement, PathBuilder, Pixels, Point, Render,
    SharedString, Window, canvas, deferred, div, hsla, point, prelude::*, px,
};

use crate::Theme;

/// Where the legend goes.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum Legend {
    /// To the right of the ring.
    #[default]
    Right,
    /// Under the ring.
    Bottom,
    /// No legend.
    Hidden,
}

/// Default slice colors; mid lightness so they read on dark and light backgrounds.
const PALETTE: [(f32, f32, f32); 8] = [
    (0.60, 0.80, 0.60),
    (0.38, 0.65, 0.45),
    (0.08, 0.90, 0.55),
    (0.78, 0.60, 0.62),
    (0.95, 0.75, 0.60),
    (0.50, 0.75, 0.45),
    (0.14, 0.85, 0.50),
    (0.00, 0.70, 0.58),
];

const POP: f32 = 5.;

/// Integer percentages of `values` (all must be >= 0) that sum to exactly 100 (largest remainder); empty if the total is 0.
pub fn percents(values: &[f32]) -> Vec<u32> {
    let total: f32 = values.iter().sum();
    if values.is_empty() || total <= 0. {
        return vec![];
    }
    let exact: Vec<f32> = values.iter().map(|v| v / total * 100.).collect();
    let mut out: Vec<u32> = exact.iter().map(|e| e.floor() as u32).collect();
    let mut order: Vec<usize> = (0..out.len()).collect();
    order.sort_by(|&a, &b| (exact[b].fract()).total_cmp(&exact[a].fract()));
    let left = 100u32.saturating_sub(out.iter().sum());
    for &i in order.iter().cycle().take(left as usize) {
        out[i] += 1;
    }
    out
}

/// Start/end angles (radians clockwise from 12 o'clock) of each slice, shrunk by half of `gap` on each side. A lone slice is a full ring.
pub fn spans(values: &[f32], gap: f32) -> Vec<(f32, f32)> {
    let total: f32 = values.iter().sum();
    if values.len() == 1 {
        return vec![(0., TAU)];
    }
    let mut acc = 0.;
    values
        .iter()
        .map(|v| {
            let (a0, a1) = (acc / total * TAU, (acc + v) / total * TAU);
            acc += v;
            let half = (gap / 2.).min((a1 - a0) * 0.25);
            (a0 + half, a1 - half)
        })
        .collect()
}

/// Which span contains the point `(dx, dy)` measured from the centre; the hole, gaps and points outside the circle give `None`.
pub fn hit_slice(spans: &[(f32, f32)], dx: f32, dy: f32, r_in: f32, r_out: f32) -> Option<usize> {
    let r = dx.hypot(dy);
    if r < r_in || r > r_out {
        return None;
    }
    let a = dx.atan2(-dy).rem_euclid(TAU);
    spans.iter().position(|&(a0, a1)| a >= a0 && a <= a1)
}

fn at(c: Point<Pixels>, r: f32, a: f32) -> Point<Pixels> {
    point(c.x + px(r * a.sin()), c.y - px(r * a.cos()))
}

/// Arc from angle `a0` to `a1` in chunks of at most 90 degrees so `arc_to` never sees a large sweep.
fn arc(pb: &mut PathBuilder, c: Point<Pixels>, r: f32, a0: f32, a1: f32) {
    let n = ((a1 - a0).abs() / FRAC_PI_2).ceil().max(1.) as usize;
    for i in 1..=n {
        let a = a0 + (a1 - a0) * i as f32 / n as f32;
        pb.arc_to(point(px(r), px(r)), px(0.), false, a1 > a0, at(c, r, a));
    }
}

fn slice_path(c: Point<Pixels>, r_in: f32, r_out: f32, a0: f32, a1: f32) -> Option<gpui::Path> {
    let mut pb = PathBuilder::fill();
    pb.move_to(at(c, r_out, a0));
    arc(&mut pb, c, r_out, a0, a1);
    if r_in > 0.5 {
        pb.line_to(at(c, r_in, a1));
        arc(&mut pb, c, r_in, a1, a0);
    } else {
        pb.line_to(c);
    }
    pb.close();
    pb.build().ok()
}

struct Slice {
    index: usize,
    label: SharedString,
    value: f32,
    color: Hsla,
}

type ClickFn = Box<dyn Fn(usize, &mut Window, &mut App)>;

/// Donut or pie chart entity. Build with `cx.new(|cx| DonutChart::new(cx).data(...))`.
// ponytail: slice gaps are angular (wedge-shaped on pies); hit testing ignores the pop-out offset; no grow-in animation.
pub struct DonutChart {
    data: Vec<(SharedString, f32)>,
    colors: Vec<Option<Hsla>>,
    thickness: f32,
    size: Pixels,
    legend: Legend,
    center: Option<(SharedString, SharedString)>,
    format: Box<dyn Fn(f32) -> String>,
    on_click: Option<ClickFn>,
    hovered: Option<usize>,
    mouse: Option<Point<Pixels>>,
    bounds: Rc<Cell<Bounds<Pixels>>>,
}

impl DonutChart {
    /// An empty donut, 220 px, legend on the right.
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            data: vec![],
            colors: vec![],
            thickness: 0.35,
            size: px(220.),
            legend: Legend::Right,
            center: None,
            format: Box::new(|v| if v.fract() == 0. { format!("{v:.0}") } else { format!("{v:.1}") }),
            on_click: None,
            hovered: None,
            mouse: None,
            bounds: Default::default(),
        }
    }

    /// `(label, value)` slices; zero, negative and non-finite values are skipped.
    pub fn data(mut self, data: Vec<(SharedString, f32)>) -> Self {
        self.data = data;
        self
    }

    /// Per-slice colors by data index; missing or `None` entries use the palette.
    pub fn colors(mut self, colors: Vec<Option<Hsla>>) -> Self {
        self.colors = colors;
        self
    }

    /// Ring thickness as a fraction of the radius, 0.0 to 1.0; 1.0 is a full pie.
    pub fn thickness(mut self, t: f32) -> Self {
        self.thickness = t.clamp(0.05, 1.);
        self
    }

    /// Diameter of the ring.
    pub fn size(mut self, size: Pixels) -> Self {
        self.size = size;
        self
    }

    /// Legend placement.
    pub fn legend(mut self, legend: Legend) -> Self {
        self.legend = legend;
        self
    }

    /// Big value and small caption shown in the hole (donuts only).
    pub fn center(mut self, value: impl Into<SharedString>, caption: impl Into<SharedString>) -> Self {
        self.center = Some((value.into(), caption.into()));
        self
    }

    /// Formats slice values in the legend, centre and tooltip.
    pub fn format(mut self, f: impl Fn(f32) -> String + 'static) -> Self {
        self.format = Box::new(f);
        self
    }

    /// Called with the data index of a clicked slice or legend row.
    pub fn on_click(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }

    /// Data index of the hovered slice, if any.
    pub fn hovered(&self) -> Option<usize> {
        self.hovered
    }

    fn slices(&self) -> Vec<Slice> {
        self.data
            .iter()
            .enumerate()
            .filter(|(_, (_, v))| v.is_finite() && *v > 0.)
            .map(|(i, (label, v))| Slice {
                index: i,
                label: label.clone(),
                value: *v,
                color: self.colors.get(i).copied().flatten().unwrap_or_else(|| {
                    let (h, s, l) = PALETTE[i % PALETTE.len()];
                    hsla(h, s, l, 1.)
                }),
            })
            .collect()
    }

    fn radii(&self) -> (f32, f32) {
        let r_out = f32::from(self.size) / 2. - POP - 1.;
        (r_out * (1. - self.thickness), r_out)
    }

    /// Data index under a window-space point.
    fn hit(&self, p: Point<Pixels>) -> Option<usize> {
        let slices = self.slices();
        let b = self.bounds.get();
        let (r_in, r_out) = self.radii();
        let values: Vec<f32> = slices.iter().map(|s| s.value).collect();
        let c = b.center();
        let gap = 3. / r_out;
        hit_slice(&spans(&values, gap), f32::from(p.x - c.x), f32::from(p.y - c.y), r_in, r_out)
            .map(|i| slices[i].index)
    }

    fn set_hover(&mut self, i: Option<usize>, cx: &mut Context<Self>) {
        if self.hovered != i {
            self.hovered = i;
            cx.notify();
        }
    }

    fn click(&mut self, i: usize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(f) = &self.on_click {
            f(i, window, cx);
        }
    }
}

impl Render for DonutChart {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let slices = self.slices();
        let values: Vec<f32> = slices.iter().map(|s| s.value).collect();
        let pcts = percents(&values);
        let (r_in, r_out) = self.radii();
        let spans = spans(&values, 3. / r_out);
        let hovered = self.hovered;
        let is_donut = r_in > 0.5;
        let empty = slices.is_empty();

        let paint: Vec<(f32, f32, Hsla, bool)> = slices
            .iter()
            .zip(&spans)
            .map(|(s, &(a0, a1))| {
                let dim = hovered.is_some_and(|h| h != s.index);
                (a0, a1, if dim { s.color.opacity(0.35) } else { s.color }, hovered == Some(s.index))
            })
            .collect();
        let muted = theme.muted.opacity(0.25);
        let bounds_cell = self.bounds.clone();

        let ring = canvas(
            move |b, _, _| bounds_cell.set(b),
            move |b, _, window, _| {
                let c = b.center();
                if let (true, Some(p)) = (paint.is_empty(), slice_path(c, r_in, r_out, 0., TAU)) {
                    window.paint_path(p, muted);
                }
                for &(a0, a1, color, pop) in &paint {
                    let mid = (a0 + a1) / 2.;
                    let c = if pop { at(c, POP, mid) } else { c };
                    if let Some(p) = slice_path(c, r_in, r_out, a0, a1) {
                        window.paint_path(p, color);
                    }
                }
            },
        )
        .size_full();

        // centre text: hovered slice, else the configured label
        let hov = hovered.and_then(|h| slices.iter().position(|s| s.index == h));
        let mut center = div().absolute().inset_0().flex().flex_col().items_center().justify_center().px_2();
        if empty {
            center = center.child(div().text_sm().text_color(theme.muted).child("No data"));
        } else if is_donut {
            let (big, small): (SharedString, SharedString) = match hov {
                Some(i) => ((self.format)(slices[i].value).into(), slices[i].label.clone()),
                None => self.center.clone().unwrap_or_default(),
            };
            center = center
                .child(div().text_2xl().font_weight(FontWeight::BOLD).text_color(theme.foreground).max_w_full().truncate().child(big))
                .child(div().text_xs().text_color(theme.muted).max_w_full().truncate().child(small));
        }

        let mut ring_box = div()
            .id("donut-ring")
            .debug_selector(|| "donut-ring".into())
            .relative()
            .flex_none()
            .size(self.size)
            .on_mouse_move(cx.listener(|this, e: &gpui::MouseMoveEvent, _, cx| {
                this.mouse = Some(e.position);
                let h = this.hit(e.position);
                this.set_hover(h, cx);
                cx.notify();
            }))
            .on_hover(cx.listener(|this, over: &bool, _, cx| {
                if !*over {
                    this.mouse = None;
                    this.set_hover(None, cx);
                }
            }))
            .on_click(cx.listener(|this, e: &ClickEvent, window, cx| {
                if let Some(i) = this.hit(e.position()) {
                    this.click(i, window, cx);
                }
            }))
            .child(div().absolute().inset_0().child(ring))
            .child(center);

        // tooltip card for pies (no hole to show the value in)
        if let (false, Some(i), Some(m)) = (is_donut, hov, self.mouse) {
            let o = self.bounds.get().origin;
            let s = &slices[i];
            ring_box = ring_box.child(deferred(
                div()
                    .absolute()
                    .left(m.x - o.x + px(12.))
                    .top(m.y - o.y + px(12.))
                    .p_2()
                    .rounded_lg()
                    .bg(theme.surface)
                    .border_1()
                    .border_color(theme.border)
                    .shadow_md()
                    .text_xs()
                    .text_color(theme.foreground)
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(div().size(px(8.)).rounded_full().bg(s.color))
                    .child(s.label.clone())
                    .child(div().font_weight(FontWeight::MEDIUM).child((self.format)(s.value))),
            ));
        }

        let mut root = div().flex().items_center().gap_6();
        root = match self.legend {
            Legend::Bottom => root.flex_col(),
            _ => root.flex_row(),
        };
        root = root.child(ring_box);

        if self.legend != Legend::Hidden && !empty {
            let mut list = div().flex().flex_col().gap_1().min_w_0();
            if self.legend == Legend::Right {
                list = list.w(px(250.));
            }
            for (k, s) in slices.iter().enumerate() {
                let idx = s.index;
                let dim = hovered.is_some_and(|h| h != idx);
                list = list.child(
                    div()
                        .id(("donut-row", idx))
                        .debug_selector(move || format!("donut-row-{idx}"))
                        .flex()
                        .items_center()
                        .gap_2()
                        .px_2()
                        .py_1()
                        .rounded_md()
                        .text_sm()
                        .text_color(theme.foreground)
                        .when(hovered == Some(idx), |d| d.bg(theme.default))
                        .when(dim, |d| d.opacity(0.5))
                        .on_hover(cx.listener(move |this, over: &bool, _, cx| {
                            if *over {
                                this.mouse = None;
                                this.set_hover(Some(idx), cx);
                            } else if this.hovered == Some(idx) {
                                this.set_hover(None, cx);
                            }
                        }))
                        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.click(idx, window, cx)))
                        .child(div().flex_none().size(px(10.)).rounded_full().bg(s.color))
                        .child(div().flex_1().min_w_0().truncate().child(s.label.clone()))
                        .child(div().flex_none().font_weight(FontWeight::MEDIUM).child((self.format)(s.value)))
                        .child(div().flex_none().w(px(40.)).text_right().text_color(theme.muted).child(format!("{}%", pcts[k]))),
                );
            }
            root = root.child(list);
        }
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percents_sum_to_100() {
        for v in [vec![1., 1., 1.], vec![1., 2., 3., 4., 5., 6., 7.], vec![0.3, 0.3, 0.4], vec![5.]] {
            assert_eq!(percents(&v).iter().sum::<u32>(), 100, "{v:?}");
        }
        assert_eq!(percents(&[1., 1., 1.]), vec![34, 33, 33]);
        assert!(percents(&[]).is_empty());
    }

    #[test]
    fn hit_ignores_hole_gap_and_outside() {
        let s = spans(&[1., 1.], 0.2); // halves; gaps at angle 0 and PI
        assert_eq!(s.len(), 2);
        assert_eq!(hit_slice(&s, 50., 0., 40., 100.), Some(0)); // right of centre = 90 degrees
        assert_eq!(hit_slice(&s, -50., 0., 40., 100.), Some(1));
        assert_eq!(hit_slice(&s, 10., 0., 40., 100.), None); // hole
        assert_eq!(hit_slice(&s, 150., 0., 40., 100.), None); // outside
        assert_eq!(hit_slice(&s, 0., -50., 40., 100.), None); // gap at 12 o'clock
        assert_eq!(hit_slice(&s, 0., 50., 40., 100.), None); // gap at 6 o'clock
    }

    #[test]
    fn single_slice_is_full_ring() {
        let s = spans(&[7.], 0.2);
        assert_eq!(s, vec![(0., TAU)]);
        assert_eq!(hit_slice(&s, -1., -50., 40., 100.), Some(0));
        assert_eq!(hit_slice(&s, 0., -50., 40., 100.), Some(0));
    }
}

#[cfg(test)]
mod ui_tests {
    use super::*;
    use gpui::{Modifiers, TestAppContext};
    use std::cell::RefCell;

    fn data() -> Vec<(SharedString, f32)> {
        vec![
            ("A".into(), 50.),
            ("bad".into(), f32::NAN),
            ("B".into(), 30.),
            ("neg".into(), -4.),
            ("C".into(), 20.),
            ("inf".into(), f32::INFINITY),
        ]
    }

    fn setup(
        cx: &mut TestAppContext,
        data: Vec<(SharedString, f32)>,
        clicks: Rc<RefCell<Vec<usize>>>,
    ) -> (gpui::Entity<DonutChart>, &mut gpui::VisualTestContext) {
        cx.update(crate::init);
        cx.add_window_view(move |_, cx| {
            DonutChart::new(cx).data(data).center("100", "Total").on_click(move |i, _, _| clicks.borrow_mut().push(i))
        })
    }

    /// Window point on the ring at `angle` (clockwise from 12) and radius fraction of the outer radius.
    fn ring_point(cx: &mut gpui::VisualTestContext, chart: &gpui::Entity<DonutChart>, angle: f32, frac: f32) -> Point<Pixels> {
        let b = cx.debug_bounds("donut-ring").unwrap();
        let (_, r_out) = chart.read_with(cx, |c, _| c.radii());
        at(b.center(), r_out * frac, angle)
    }

    #[gpui::test]
    fn hover_slice_hole_and_leave(cx: &mut TestAppContext) {
        let (chart, cx) = setup(cx, data(), Default::default());
        // valid values 50/30/20: B spans 180..288 degrees
        let on_b = ring_point(cx, &chart, 4., 0.85);
        cx.simulate_mouse_move(on_b, None, Modifiers::default());
        assert_eq!(chart.read_with(cx, |c, _| c.hovered()), Some(2));
        let hole = ring_point(cx, &chart, 4., 0.1);
        cx.simulate_mouse_move(hole, None, Modifiers::default());
        assert_eq!(chart.read_with(cx, |c, _| c.hovered()), None);
        cx.simulate_mouse_move(on_b, None, Modifiers::default());
        cx.simulate_mouse_move(point(px(-5.), px(-5.)), None, Modifiers::default());
        assert_eq!(chart.read_with(cx, |c, _| c.hovered()), None);
    }

    #[gpui::test]
    fn hover_legend_row_and_leave(cx: &mut TestAppContext) {
        let (chart, cx) = setup(cx, data(), Default::default());
        let row = cx.debug_bounds("donut-row-4").unwrap();
        cx.simulate_mouse_move(row.center(), None, Modifiers::default());
        assert_eq!(chart.read_with(cx, |c, _| c.hovered()), Some(4));
        cx.simulate_mouse_move(point(px(-5.), px(-5.)), None, Modifiers::default());
        assert_eq!(chart.read_with(cx, |c, _| c.hovered()), None);
    }

    #[gpui::test]
    fn click_reports_data_index(cx: &mut TestAppContext) {
        let clicks = Rc::new(RefCell::new(vec![]));
        let (chart, cx) = setup(cx, data(), clicks.clone());
        let p = ring_point(cx, &chart, 1., 0.85); // first slice A = index 0
        cx.simulate_mouse_move(p, None, Modifiers::default());
        cx.simulate_click(p, Modifiers::default());
        let p = ring_point(cx, &chart, 5.5, 0.85); // C = index 4
        cx.simulate_mouse_move(p, None, Modifiers::default());
        cx.simulate_click(p, Modifiers::default());
        let hole = ring_point(cx, &chart, 5.5, 0.1);
        cx.simulate_click(hole, Modifiers::default()); // hole: no event
        assert_eq!(*clicks.borrow(), vec![0, 4]);
    }

    #[gpui::test]
    fn empty_and_single_slice_render(cx: &mut TestAppContext) {
        let (chart, cx) = setup(cx, vec![], Default::default());
        assert!(cx.debug_bounds("donut-ring").is_some());
        let p = ring_point(cx, &chart, 1., 0.85);
        cx.simulate_mouse_move(p, None, Modifiers::default());
        assert_eq!(chart.read_with(cx, |c, _| c.hovered()), None);
        let (chart, cx) = setup(cx, vec![("only".into(), 9.)], Default::default());
        let p = ring_point(cx, &chart, 3., 0.85);
        cx.simulate_mouse_move(p, None, Modifiers::default());
        assert_eq!(chart.read_with(cx, |c, _| c.hovered()), Some(0));
    }
}
