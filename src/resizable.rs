//! Resizable panel groups with nesting, min and max sizes and double-click reset (react-resizable-panels style).

use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, Context, EventEmitter, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Pixels, Window, canvas, div, prelude::*, px, relative,
};

use anvil_ui::Theme;

/// Emitted with the new sizes (percent, sum 100) whenever a handle moves.
pub enum PanelGroupEvent {
    Resize(Vec<f32>),
}

type ViewFn = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

pub struct Panel {
    view: ViewFn,
    default: Option<f32>,
    min: f32,
    max: f32,
}

impl Panel {
    pub fn new(view: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
        Self { view: Rc::new(view), default: None, min: 0., max: 100. }
    }

    /// Percent of the group. Panels without one share what is left equally.
    pub fn default_size(mut self, pct: f32) -> Self {
        self.default = Some(pct);
        self
    }

    pub fn min_size(mut self, pct: f32) -> Self {
        self.min = pct;
        self
    }

    pub fn max_size(mut self, pct: f32) -> Self {
        self.max = pct;
        self
    }
}

/// Move `handle` (between panel `handle` and `handle + 1`) by `delta_pct`, touching only those two
/// panels and clamping to both panels' min/max. The sum of `sizes` is preserved.
pub fn resize(sizes: &[f32], handle: usize, delta_pct: f32, mins: &[f32], maxs: &[f32]) -> Vec<f32> {
    let mut out = sizes.to_vec();
    let (i, j) = (handle, handle + 1);
    if j >= sizes.len() {
        return out;
    }
    let total = sizes[i] + sizes[j];
    let lo = mins[i].max(total - maxs[j]);
    let hi = maxs[i].min(total - mins[j]);
    if lo > hi {
        return out;
    }
    out[i] = (sizes[i] + delta_pct).clamp(lo, hi);
    out[j] = total - out[i];
    out
}

pub struct PanelGroup {
    panels: Vec<Panel>,
    defaults: Vec<f32>,
    sizes: Vec<f32>,
    vertical: bool,
    with_handle: bool,
    bounds: Bounds<Pixels>,
    /// (handle, mouse position on the main axis at start, sizes at start)
    drag: Option<(usize, f32, Vec<f32>)>,
}

impl EventEmitter<PanelGroupEvent> for PanelGroup {}

impl PanelGroup {
    /// Create inside `cx.new(|cx| PanelGroup::new(cx).panel(..).panel(..))`.
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            panels: vec![],
            defaults: vec![],
            sizes: vec![],
            vertical: false,
            with_handle: false,
            bounds: Bounds::default(),
            drag: None,
        }
    }

    pub fn horizontal(mut self) -> Self {
        self.vertical = false;
        self
    }

    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    pub fn panel(mut self, panel: Panel) -> Self {
        self.panels.push(panel);
        self.recompute();
        self
    }

    /// Draw a small grip pill on each handle.
    pub fn with_handle(mut self, on: bool) -> Self {
        self.with_handle = on;
        self
    }

    pub fn sizes(&self) -> &[f32] {
        &self.sizes
    }

    fn mins(&self) -> Vec<f32> {
        self.panels.iter().map(|p| p.min).collect()
    }

    fn maxs(&self) -> Vec<f32> {
        self.panels.iter().map(|p| p.max).collect()
    }

    fn apply(&mut self, sizes: Vec<f32>, cx: &mut Context<Self>) {
        if sizes != self.sizes {
            self.sizes = sizes.clone();
            cx.emit(PanelGroupEvent::Resize(sizes));
            cx.notify();
        }
    }

    fn move_to(&mut self, pos: f32, cx: &mut Context<Self>) {
        let Some((handle, start, start_sizes)) = self.drag.clone() else { return };
        let extent = f32::from(if self.vertical { self.bounds.size.height } else { self.bounds.size.width });
        if extent <= 0. {
            return;
        }
        let next = resize(&start_sizes, handle, (pos - start) / extent * 100., &self.mins(), &self.maxs());
        self.apply(next, cx);
    }

    /// Recompute defaults (unspecified panels split the remainder, then scaled to sum 100).
    fn recompute(&mut self) {
        let set: f32 = self.panels.iter().filter_map(|p| p.default).sum();
        let unset = self.panels.iter().filter(|p| p.default.is_none()).count();
        let fill = if unset > 0 { (100. - set).max(0.) / unset as f32 } else { 0. };
        let raw: Vec<f32> = self.panels.iter().map(|p| p.default.unwrap_or(fill)).collect();
        let sum: f32 = raw.iter().sum();
        self.defaults = raw.iter().map(|s| if sum > 0. { s / sum * 100. } else { 0. }).collect();
        self.sizes = self.defaults.clone();
    }
}

impl Render for PanelGroup {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let this = cx.entity();
        let vertical = self.vertical;
        let last = self.panels.len().saturating_sub(1);

        // Records group bounds and follows the mouse window-wide while dragging.
        let probe = canvas(
            {
                let this = this.clone();
                move |bounds, _, cx| this.update(cx, |g, _| g.bounds = bounds)
            },
            move |_, _, window, _| {
                let t = this.clone();
                window.on_mouse_event(move |e: &MouseMoveEvent, _, _, cx| {
                    t.update(cx, |g, cx| {
                        let p = if g.vertical { e.position.y } else { e.position.x };
                        g.move_to(f32::from(p), cx)
                    })
                });
                let t = this.clone();
                window.on_mouse_event(move |_: &MouseUpEvent, _, _, cx| {
                    t.update(cx, |g, cx| {
                        if g.drag.take().is_some() {
                            cx.notify()
                        }
                    })
                });
            },
        )
        .absolute()
        .size_full();

        let mut root = div().relative().flex().size_full().overflow_hidden().child(probe);
        root = if vertical { root.flex_col() } else { root.flex_row() };

        for (i, panel) in self.panels.iter().enumerate() {
            let frac = relative(self.sizes[i] / 100.);
            // ponytail: panels are percent of the whole group, so the 1px handles make them shrink
            // by a pixel or so (flex_shrink); exact only if handles were taken out of the flow.
            let mut cell = div().flex_basis(frac).flex_shrink_1().overflow_hidden().child((panel.view)(window, cx));
            cell = if vertical { cell.min_h_0() } else { cell.min_w_0() };
            root = root.child(cell);

            if i == last {
                break;
            }
            let active = self.drag.as_ref().is_some_and(|d| d.0 == i);
            let group = format!("anvil-resizable-handle-{i}");
            let line = |d: gpui::Div| if vertical { d.w_full().h(px(1.)) } else { d.h_full().w(px(1.)) };
            let hit = div()
                .group(group.clone())
                .absolute()
                .flex()
                .items_center()
                .justify_center()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |g, e: &MouseDownEvent, _, cx| {
                        if e.click_count >= 2 {
                            // reset the two neighbours to their defaults, keeping their combined size
                            let delta = g.defaults[i] - g.sizes[i];
                            let next = resize(&g.sizes, i, delta, &g.mins(), &g.maxs());
                            g.apply(next, cx);
                        } else {
                            let p = if g.vertical { e.position.y } else { e.position.x };
                            g.drag = Some((i, f32::from(p), g.sizes.clone()));
                            cx.notify();
                        }
                    }),
                )
                .child(line(div()).bg(if active { theme.primary } else { theme.border }).group_hover(group, |s| s.bg(theme.primary)))
                .children(self.with_handle.then(|| {
                    // grip pill
                    let pill = div().absolute().rounded_full().bg(if active { theme.primary } else { theme.default });
                    if vertical { pill.w(px(24.)).h(px(4.)) } else { pill.h(px(24.)).w(px(4.)) }
                }));
            let hit = if vertical {
                hit.left_0().right_0().top(px(-4.)).h(px(8.)).cursor_row_resize()
            } else {
                hit.top_0().bottom_0().left(px(-4.)).w(px(8.)).cursor_col_resize()
            };
            let slot = div().relative().flex_none().child(hit);
            root = root.child(if vertical { slot.w_full().h(px(1.)) } else { slot.h_full().w(px(1.)) });
        }
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINS: [f32; 3] = [10., 10., 10.];
    const MAXS: [f32; 3] = [100., 60., 100.];

    #[test]
    fn moves_two_neighbours_only() {
        let r = resize(&[20., 50., 30.], 0, 5., &MINS, &MAXS);
        assert_eq!(r, vec![25., 45., 30.]);
    }

    #[test]
    fn clamps_to_min_and_max() {
        // left panel can't go below its min 10
        assert_eq!(resize(&[20., 50., 30.], 0, -50., &MINS, &MAXS), vec![10., 60., 30.]);
        assert_eq!(resize(&[20., 50., 30.], 0, -5., &MINS, &MAXS), vec![15., 55., 30.]);
        // right panel max 60 caps the move
        assert_eq!(resize(&[20., 50., 30.], 1, 100., &MINS, &MAXS), vec![20., 60., 20.]);
    }

    #[test]
    fn sum_stays_100() {
        for d in [-100., -7.3, 0., 3.1, 100.] {
            let r = resize(&[20., 50., 30.], 1, d, &MINS, &MAXS);
            assert!((r.iter().sum::<f32>() - 100.).abs() < 1e-4);
        }
    }
}
