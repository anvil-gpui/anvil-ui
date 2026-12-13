//! Line, area and bar charts with hover tooltip and grow-in animation (Recharts style).

use std::{rc::Rc, time::Duration};

use gpui::{
    Animation, AnimationExt, App, Bounds, Corners, ElementId, Hsla, IntoElement, ParentElement,
    PathBuilder, Pixels, Point, RenderOnce, SharedString, Styled, Window, canvas, div, ease_out_quint,
    fill, point, prelude::*, px, relative, size,
};

use anvil_ui::Theme;

/// "Nice" axis ticks (steps of 1/2/5 x 10^n) covering `min..=max`, roughly `count` intervals.
pub fn nice_ticks(min: f32, max: f32, count: usize) -> Vec<f32> {
    let max = if max > min { max } else { min + 1. };
    let raw = (max - min) / count.max(1) as f32;
    let mag = 10f32.powf(raw.log10().floor());
    let norm = raw / mag;
    let step = mag * if norm <= 1. { 1. } else if norm <= 2. { 2. } else if norm <= 5. { 5. } else { 10. };
    let (a, b) = ((min / step).floor() as i32, (max / step).ceil() as i32);
    (a..=b).map(|i| i as f32 * step).collect()
}

/// Linear map of `v` from `domain` to `range`.
pub fn scale(v: f32, domain: (f32, f32), range: (f32, f32)) -> f32 {
    if domain.1 == domain.0 {
        return range.0;
    }
    range.0 + (v - domain.0) / (domain.1 - domain.0) * (range.1 - range.0)
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Line,
    Area,
    Bar,
}

#[derive(Clone)]
struct Series {
    name: SharedString,
    values: Vec<f32>,
    color: Option<Hsla>,
}

/// Hover state kept per chart id: last plot bounds + mouse position.
#[derive(Default)]
struct Hover {
    bounds: Bounds<Pixels>,
    mouse: Option<Point<Pixels>>,
}

// ponytail: no legend, no negative-value bars below a baseline label, no resize-aware label thinning beyond a simple skip.
struct Chart {
    id: ElementId,
    kind: Kind,
    labels: Vec<SharedString>,
    series: Vec<Series>,
    height: Pixels,
    y_ticks: usize,
    grid: bool,
    dots: bool,
}

struct Spec {
    kind: Kind,
    labels: Vec<SharedString>,
    series: Vec<(SharedString, Vec<f32>, Hsla)>,
    ticks: Vec<f32>,
    grid: bool,
    dots: bool,
    border: Hsla,
    muted: Hsla,
    hover: Option<usize>,
}

impl Spec {
    fn domain(&self) -> (f32, f32) {
        (self.ticks[0], *self.ticks.last().unwrap())
    }
}

fn pt(x: f32, y: f32) -> Point<Pixels> {
    point(px(x), px(y))
}

/// Monotone cubic (Fritsch-Carlson, equal x spacing) through `pts`.
fn curve(pb: &mut PathBuilder, pts: &[(f32, f32)]) {
    pb.move_to(pt(pts[0].0, pts[0].1));
    let n = pts.len();
    let d: Vec<f32> = (0..n - 1).map(|i| (pts[i + 1].1 - pts[i].1) / (pts[i + 1].0 - pts[i].0)).collect();
    let m: Vec<f32> = (0..n)
        .map(|i| {
            if i == 0 || i == n - 1 {
                d[i.min(n - 2)]
            } else if d[i - 1] * d[i] <= 0. {
                0.
            } else {
                2. * d[i - 1] * d[i] / (d[i - 1] + d[i])
            }
        })
        .collect();
    for i in 0..n - 1 {
        let dx = (pts[i + 1].0 - pts[i].0) / 3.;
        pb.cubic_bezier_to(
            pt(pts[i + 1].0, pts[i + 1].1),
            pt(pts[i].0 + dx, pts[i].1 + m[i] * dx),
            pt(pts[i + 1].0 - dx, pts[i + 1].1 - m[i + 1] * dx),
        );
    }
}

fn paint(spec: &Spec, t: f32, b: Bounds<Pixels>, window: &mut Window) {
    let (l, top) = (f32::from(b.origin.x), f32::from(b.origin.y));
    let (w, h) = (f32::from(b.size.width), f32::from(b.size.height));
    let dom = spec.domain();
    let ys = |v: f32| top + scale(v, dom, (h, 0.));
    let n = spec.labels.len().max(1);
    let band = w / n as f32;
    let cx = |i: usize| l + (i as f32 + 0.5) * band;
    let base = ys(0.);

    if spec.grid {
        for &tk in &spec.ticks {
            window.paint_quad(fill(Bounds::new(pt(l, ys(tk) - 0.5), size(b.size.width, px(1.))), spec.border));
        }
    }
    if let Some(i) = spec.hover {
        window.paint_quad(fill(Bounds::new(pt(cx(i) - 0.5, top), size(px(1.), b.size.height)), spec.muted.opacity(0.6)));
    }

    let k = spec.series.len();
    for (si, (_, vals, color)) in spec.series.iter().enumerate() {
        // grow from the baseline
        let ys_t = |v: f32| base + (ys(v) - base) * t;
        if spec.kind == Kind::Bar {
            let group = band * 0.8;
            let bw = group / k as f32;
            for (i, &v) in vals.iter().enumerate() {
                let x = cx(i) - group / 2. + si as f32 * bw;
                let y = ys_t(v);
                let (y0, y1) = (y.min(base), y.max(base));
                let r = px(4.).min(px(bw / 2.));
                let c = if spec.hover == Some(i) { *color } else { color.opacity(0.9) };
                window.paint_quad(gpui::quad(
                    Bounds::new(pt(x + 1., y0), size(px((bw - 2.).max(1.)), px(y1 - y0))),
                    Corners { top_left: r, top_right: r, bottom_left: px(0.), bottom_right: px(0.) },
                    c,
                    0.,
                    gpui::transparent_black(),
                    gpui::BorderStyle::default(),
                ));
            }
            continue;
        }
        let pts: Vec<(f32, f32)> = vals.iter().enumerate().map(|(i, &v)| (cx(i), ys_t(v))).collect();
        if pts.len() < 2 {
            continue;
        }
        if spec.kind == Kind::Area {
            let mut pb = PathBuilder::fill();
            curve(&mut pb, &pts);
            pb.line_to(pt(pts[pts.len() - 1].0, base));
            pb.line_to(pt(pts[0].0, base));
            pb.close();
            if let Ok(p) = pb.build() {
                window.paint_path(p, color.opacity(0.2));
            }
        }
        let mut pb = PathBuilder::stroke(px(2.));
        curve(&mut pb, &pts);
        if let Ok(p) = pb.build() {
            window.paint_path(p, *color);
        }
        for (i, &(x, y)) in pts.iter().enumerate() {
            if spec.dots || spec.hover == Some(i) {
                let r = if spec.hover == Some(i) { 5. } else { 4. };
                window.paint_quad(gpui::quad(
                    Bounds::new(pt(x - r, y - r), size(px(2. * r), px(2. * r))),
                    px(r),
                    spec.border.opacity(0.), // transparent fill; ring only
                    2.,
                    *color,
                    gpui::BorderStyle::default(),
                ));
            }
        }
    }
}

impl Chart {
    fn new(id: ElementId, kind: Kind) -> Self {
        Self { id, kind, labels: vec![], series: vec![], height: px(220.), y_ticks: 4, grid: true, dots: false }
    }

    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let hover = window.use_keyed_state(self.id.clone(), cx, |_, _| Hover::default());
        let (bounds, mouse) = {
            let h = hover.read(cx);
            (h.bounds, h.mouse)
        };
        let n = self.labels.len();
        let (pw, pl) = (f32::from(bounds.size.width), f32::from(bounds.origin.x));
        let idx = mouse
            .filter(|_| n > 0 && pw > 0.)
            .map(|m| ((f32::from(m.x) - pl) / pw * n as f32).floor().clamp(0., n as f32 - 1.) as usize);

        let all = self.series.iter().flat_map(|s| s.values.iter().copied());
        let lo = all.clone().fold(0f32, f32::min); // domain always includes 0 (bars need it)
        let hi = all.fold(0f32, f32::max);
        let ticks = nice_ticks(lo, hi, self.y_ticks);
        let series: Vec<_> = self
            .series
            .iter()
            .map(|s| (s.name.clone(), s.values.clone(), s.color.unwrap_or(theme.primary)))
            .collect();
        let spec = Rc::new(Spec {
            kind: self.kind,
            labels: self.labels.clone(),
            series,
            ticks,
            grid: self.grid,
            dots: self.dots,
            border: theme.border,
            muted: theme.muted,
            hover: idx,
        });
        let dom = spec.domain();
        let skip = if pw > 0. { (n as f32 * 56. / pw).ceil().max(1.) as usize } else { 1 };
        let frac_x = |i: usize| (i as f32 + 0.5) / n.max(1) as f32;

        let mut plot = div().id((self.id.clone(), "plot")).absolute().left(px(40.)).right(px(8.)).top(px(8.)).bottom(px(24.));
        {
            let (h1, h2) = (hover.clone(), hover.clone());
            plot = plot
                .on_mouse_move(move |e, _, cx| h1.update(cx, |s, cx| {
                    s.mouse = Some(e.position);
                    cx.notify();
                }))
                .on_hover(move |over, _, cx| {
                    if !*over {
                        h2.update(cx, |s, cx| {
                            s.mouse = None;
                            cx.notify();
                        })
                    }
                });
        }
        for &tk in &spec.ticks {
            plot = plot.child(
                div()
                    .absolute()
                    .left(px(-40.))
                    .w(px(32.))
                    .h(px(16.))
                    .mt(px(-8.))
                    .top(relative(1. - scale(tk, dom, (0., 1.))))
                    .flex()
                    .items_center()
                    .justify_end()
                    .text_xs()
                    .text_color(theme.muted)
                    .child(if tk.fract() == 0. { format!("{tk:.0}") } else { format!("{tk}") }),
            );
        }
        for (i, lab) in spec.labels.iter().enumerate().filter(|(i, _)| i % skip == 0) {
            plot = plot.child(
                div()
                    .absolute()
                    .top(relative(1.))
                    .mt(px(6.))
                    .left(relative(frac_x(i)))
                    .ml(px(-28.))
                    .w(px(56.))
                    .flex()
                    .justify_center()
                    .text_xs()
                    .text_color(theme.muted)
                    .child(lab.clone()),
            );
        }
        if let Some(i) = idx {
            let f = frac_x(i);
            let mut tip = div()
                .absolute()
                .top(px(0.))
                .min_w(px(110.))
                .p_2()
                .rounded_lg()
                .bg(theme.surface)
                .border_1()
                .border_color(theme.border)
                .shadow_md()
                .text_xs()
                .text_color(theme.foreground)
                .flex()
                .flex_col()
                .gap_1()
                .child(div().text_color(theme.muted).child(spec.labels[i].clone()));
            tip = if f < 0.6 { tip.left(relative(f)).ml(px(12.)) } else { tip.right(relative(1. - f)).mr(px(12.)) };
            for (name, vals, color) in &spec.series {
                let v = vals.get(i).copied().unwrap_or(0.);
                tip = tip.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(div().size(px(8.)).rounded_full().bg(*color))
                        .child(div().flex_1().child(name.clone()))
                        .child(div().font_weight(gpui::FontWeight::MEDIUM).child(if v.fract() == 0. { format!("{v:.0}") } else { format!("{v:.1}") })),
                );
            }
            plot = plot.child(tip);
        }

        let anim = div().absolute().size_full().with_animation(
            (self.id.clone(), "grow"),
            Animation::new(Duration::from_millis(500)).with_easing(ease_out_quint()),
            {
                let (spec, hover) = (spec.clone(), hover.clone());
                move |d, t| {
                    let (spec, hover) = (spec.clone(), hover.clone());
                    d.child(
                        canvas(
                            move |b, _, cx| hover.update(cx, |s, _| s.bounds = b),
                            move |b, _, window, _| paint(&spec, t, b, window),
                        )
                        .size_full(),
                    )
                }
            },
        );
        // ponytail: labels/tooltip sit above the canvas but do not animate in with it.
        div().relative().w_full().h(self.height).child(plot.child(anim))
    }
}

macro_rules! chart_type {
    ($name:ident, $kind:expr, $doc:literal) => {
        #[doc = $doc]
        #[derive(IntoElement)]
        pub struct $name(Chart);

        impl $name {
            pub fn new(id: impl Into<ElementId>) -> Self {
                Self(Chart::new(id.into(), $kind))
            }
            /// x labels + values of the first series.
            pub fn data(mut self, data: Vec<(SharedString, f32)>) -> Self {
                self.0.labels = data.iter().map(|d| d.0.clone()).collect();
                self.0.series.push(Series {
                    name: "".into(),
                    values: data.iter().map(|d| d.1).collect(),
                    color: None,
                });
                self
            }
            /// Adds a series (values align with the x labels). First series without a colour uses `theme.primary`.
            pub fn series(mut self, name: impl Into<SharedString>, values: Vec<f32>, color: Hsla) -> Self {
                self.0.series.push(Series { name: name.into(), values, color: Some(color) });
                self
            }
            pub fn labels(mut self, labels: Vec<SharedString>) -> Self {
                self.0.labels = labels;
                self
            }
            pub fn height(mut self, h: Pixels) -> Self {
                self.0.height = h;
                self
            }
            pub fn y_ticks(mut self, n: usize) -> Self {
                self.0.y_ticks = n;
                self
            }
            pub fn grid(mut self, grid: bool) -> Self {
                self.0.grid = grid;
                self
            }
            pub fn show_dots(mut self, dots: bool) -> Self {
                self.0.dots = dots;
                self
            }
        }

        impl RenderOnce for $name {
            fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
                self.0.render(window, cx)
            }
        }
    };
}

chart_type!(LineChart, Kind::Line, "Smooth line chart; hover shows a guide and tooltip.");
chart_type!(AreaChart, Kind::Area, "Line chart with a translucent fill down to the baseline.");
chart_type!(BarChart, Kind::Bar, "Grouped bar chart (20% gap between groups).");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticks() {
        assert_eq!(nice_ticks(0., 97., 4), vec![0., 50., 100.]);
        assert_eq!(nice_ticks(0., 10., 5), vec![0., 2., 4., 6., 8., 10.]);
        assert_eq!(nice_ticks(0., 0., 4).first(), Some(&0.));
        assert_eq!(nice_ticks(-3., 7., 5), vec![-4., -2., 0., 2., 4., 6., 8.]);
    }

    #[test]
    fn scaling() {
        assert_eq!(scale(5., (0., 10.), (100., 0.)), 50.);
        assert_eq!(scale(0., (0., 10.), (100., 0.)), 100.);
        assert_eq!(scale(1., (1., 1.), (7., 9.)), 7.);
    }
}
