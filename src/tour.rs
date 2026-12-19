//! Guided product tour: dims the window, spotlights a target element and shows a step popover beside it.

use std::{cell::{Cell, RefCell}, collections::HashMap, rc::Rc, time::Duration};

use gpui::{
    Animation, AnimationExt, AnyElement, App, Bounds, Context, Div, EventEmitter, FocusHandle,
    Focusable, FontWeight, IntoElement, KeyBinding, MouseButton, Pixels, Point, Render, SharedString,
    Size, WeakEntity, Window, actions, anchored, black, canvas, deferred, div, ease_out_quint, point,
    prelude::*, px, size,
};

use crate::{
    Theme,
    button::{Button, Color, Variant},
};

actions!(anvil_tour, [NextStep, PrevStep, SkipTour]);

const CONTEXT: &str = "AnvilTour";
const GAP: f32 = 12.;
const MARGIN: f32 = 8.;
const PAD: f32 = 6.;
const POP_W: f32 = 320.;

/// Register key bindings (right/enter next, left back, escape skip); call once at startup.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("right", NextStep, Some(CONTEXT)),
        KeyBinding::new("enter", NextStep, Some(CONTEXT)),
        KeyBinding::new("left", PrevStep, Some(CONTEXT)),
        KeyBinding::new("escape", SkipTour, Some(CONTEXT)),
    ]);
}

/// Which side of the target the popover prefers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Side {
    Top,
    Bottom,
    Left,
    Right,
}

/// One tour step: an optional target id (see [`Tour::target`]), a title and a body.
#[derive(Clone)]
pub struct TourStep {
    target: Option<SharedString>,
    title: SharedString,
    body: SharedString,
    side: Option<Side>,
}

impl TourStep {
    /// A step spotlighting the element registered under `target`.
    pub fn new(target: impl Into<SharedString>, title: impl Into<SharedString>, body: impl Into<SharedString>) -> Self {
        Self { target: Some(target.into()), title: title.into(), body: body.into(), side: None }
    }

    /// A step with no target: the popover is centered in the window.
    pub fn centered(title: impl Into<SharedString>, body: impl Into<SharedString>) -> Self {
        Self { target: None, title: title.into(), body: body.into(), side: None }
    }

    /// Preferred popover side (falls back to one with room).
    pub fn side(mut self, side: Side) -> Self {
        self.side = Some(side);
        self
    }
}

/// Emitted by [`Tour`].
#[derive(Clone, Debug, PartialEq)]
pub enum TourEvent {
    /// The tour moved to (or started at) this step index.
    StepChanged(usize),
    /// The user finished the last step.
    Finished,
    /// The user skipped the tour (close button or Escape).
    Skipped,
}

/// Popover top-left and the side chosen: `pref` first, then bottom, top, right, left; if none fits, the least-overflowing
/// side. Always clamped inside the window.
pub fn place(target: Bounds<Pixels>, pop: Size<Pixels>, win: Size<Pixels>, pref: Option<Side>) -> (Point<Pixels>, Side) {
    let (tx, ty, tw, th) = (f32::from(target.origin.x), f32::from(target.origin.y), f32::from(target.size.width), f32::from(target.size.height));
    let (pw, ph, ww, wh) = (f32::from(pop.width), f32::from(pop.height), f32::from(win.width), f32::from(win.height));
    // Spare room on each side (negative = overflow).
    let spare = |s: Side| match s {
        Side::Bottom => wh - (ty + th + GAP) - MARGIN - ph,
        Side::Top => ty - GAP - MARGIN - ph,
        Side::Right => ww - (tx + tw + GAP) - MARGIN - pw,
        Side::Left => tx - GAP - MARGIN - pw,
    };
    let order = [Side::Bottom, Side::Top, Side::Right, Side::Left];
    let side = pref
        .into_iter()
        .chain(order)
        .find(|&s| spare(s) >= 0.)
        .unwrap_or_else(|| order.into_iter().max_by(|&a, &b| spare(a).total_cmp(&spare(b))).unwrap());
    let (x, y) = match side {
        Side::Bottom => (tx + tw / 2. - pw / 2., ty + th + GAP),
        Side::Top => (tx + tw / 2. - pw / 2., ty - GAP - ph),
        Side::Right => (tx + tw + GAP, ty + th / 2. - ph / 2.),
        Side::Left => (tx - GAP - pw, ty + th / 2. - ph / 2.),
    };
    let x = x.min(ww - pw - MARGIN).max(MARGIN);
    let y = y.min(wh - ph - MARGIN).max(MARGIN);
    (point(px(x), px(y)), side)
}

type Rect = [f32; 4];
/// Target bounds and the draw they were recorded in, so targets that left the page are not spotlighted.
type Map = Rc<RefCell<HashMap<SharedString, (Bounds<Pixels>, usize)>>>;

/// Guided tour entity. Create with `cx.new(|cx| Tour::new(cx).step(..))`, render it once at the root of the host's view,
/// and wrap each spotlight target with [`Tour::target`].
// ponytail: the spotlight glides between steps but the popover snaps; targets inside a cached view are not seen.
pub struct Tour {
    steps: Vec<TourStep>,
    current: Option<usize>,
    bounds: Map,
    /// Counts draws; see [`Map`].
    frame: Rc<Cell<usize>>,
    /// Measured popover height and the step it belongs to.
    pop_h: Option<(usize, f32)>,
    me: WeakEntity<Tour>,
    /// Hole rect the spotlight glides from after a step change.
    from: Option<Rect>,
    anim_key: usize,
    prev_focus: Option<FocusHandle>,
    focus: FocusHandle,
}

impl EventEmitter<TourEvent> for Tour {}

impl Focusable for Tour {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Tour {
    /// An empty, closed tour.
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            steps: vec![],
            current: None,
            bounds: Default::default(),
            frame: Default::default(),
            pop_h: None,
            me: cx.entity().downgrade(),
            from: None,
            anim_key: 0,
            prev_focus: None,
            focus: cx.focus_handle(),
        }
    }

    /// Append a step.
    pub fn step(mut self, step: TourStep) -> Self {
        self.steps.push(step);
        self
    }

    /// Wrap `child` so its window bounds are recorded under `id` each frame. Returns a plain `Div` to style further.
    pub fn target(&self, id: impl Into<SharedString>, child: impl IntoElement) -> Div {
        let (id, map, frame, me) = (id.into(), self.bounds.clone(), self.frame.clone(), self.me.clone());
        div().relative().child(child).child(
            canvas(
                move |b, _, cx| {
                    let f = frame.get();
                    let seen = map.borrow_mut().insert(id.clone(), (b, f));
                    if seen.is_none_or(|(old, at)| old != b || at + 1 < f) {
                        // Deferred: GPUI ignores `notify` while it is drawing.
                        let me = me.clone();
                        cx.defer(move |cx| {
                            let _ = me.update(cx, |t, cx| {
                                if t.current.is_some() {
                                    cx.notify();
                                }
                            });
                        });
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0(),
        )
    }

    /// Whether the tour is showing.
    pub fn is_open(&self) -> bool {
        self.current.is_some()
    }

    /// Index of the current step while open.
    pub fn step_index(&self) -> Option<usize> {
        self.current
    }

    /// Open at the first step, remembering the focused element and taking focus. No-op without steps or when open.
    pub fn start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.steps.is_empty() || self.is_open() {
            return;
        }
        self.prev_focus = window.focused(cx);
        window.focus(&self.focus, cx);
        self.from = None;
        self.current = Some(0);
        cx.emit(TourEvent::StepChanged(0));
        cx.notify();
    }

    /// Advance; on the last step finish the tour (`Finished`).
    pub fn next(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.current {
            Some(i) if i + 1 < self.steps.len() => self.go(i + 1, cx),
            Some(_) => {
                self.stop(window, cx);
                cx.emit(TourEvent::Finished);
            }
            None => {}
        }
    }

    /// Go back one step; does nothing on the first step.
    pub fn back(&mut self, cx: &mut Context<Self>) {
        if let Some(i) = self.current.filter(|&i| i > 0) {
            self.go(i - 1, cx);
        }
    }

    /// Close silently and restore the previously focused element.
    pub fn stop(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.current.take().is_some() {
            if let Some(f) = self.prev_focus.take() {
                window.focus(&f, cx);
            }
            cx.notify();
        }
    }

    fn skip(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_open() {
            self.stop(window, cx);
            cx.emit(TourEvent::Skipped);
        }
    }

    fn go(&mut self, i: usize, cx: &mut Context<Self>) {
        self.from = self.current.and_then(|c| self.rect(c));
        self.anim_key += 1;
        self.current = Some(i);
        cx.emit(TourEvent::StepChanged(i));
        cx.notify();
    }

    /// Padded hole rect for step `i`; `None` for a centered step or a target missing from the last frame.
    fn rect(&self, i: usize) -> Option<Rect> {
        let (b, at) = self.bounds.borrow().get(self.steps[i].target.as_ref()?).copied()?;
        if at != self.frame.get() || b.size.width <= px(0.) {
            return None;
        }
        Some([
            f32::from(b.origin.x) - PAD,
            f32::from(b.origin.y) - PAD,
            f32::from(b.size.width) + 2. * PAD,
            f32::from(b.size.height) + 2. * PAD,
        ])
    }
}

/// The dim layer around `hole` (or over everything) plus the primary ring.
fn spotlight(hole: Option<Rect>, vp: [f32; 2], ring: gpui::Hsla) -> Vec<AnyElement> {
    let block = |x: f32, y: f32, w: f32, h: f32| {
        div()
            .absolute()
            .left(px(x))
            .top(px(y))
            .w(px(w.max(0.)))
            .h(px(h.max(0.)))
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
    };
    let [vw, vh] = vp;
    let dim = black().opacity(0.6);
    let Some([x, y, w, h]) = hole else { return vec![block(0., 0., vw, vh).bg(dim).into_any_element()] };
    // One border thick enough to cover the window; its inner edge is the rounded hole.
    let t = vw + vh;
    vec![
        block(0., 0., vw, y).into_any_element(),
        block(0., y + h, vw, vh - y - h).into_any_element(),
        block(0., y, x, h).into_any_element(),
        block(x + w, y, vw - x - w, h).into_any_element(),
        div()
            .absolute()
            .left(px(x - t))
            .top(px(y - t))
            .w(px(w + 2. * t))
            .h(px(h + 2. * t))
            .rounded(px(t + 8.))
            .border(px(t))
            .border_color(dim)
            .into_any_element(),
        div()
            .absolute()
            .left(px(x))
            .top(px(y))
            .w(px(w))
            .h(px(h))
            .rounded(px(8.))
            .border_2()
            .border_color(ring)
            .into_any_element(),
    ]
}

impl Render for Tour {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let to = self.current.and_then(|i| self.rect(i));
        self.frame.set(self.frame.get() + 1);
        let Some(i) = self.current else { return div().into_any_element() };
        let theme = Theme::of(cx);
        let step = self.steps[i].clone();
        let vp = window.viewport_size();
        let (vw, vh) = (f32::from(vp.width), f32::from(vp.height));

        let dimmed = match (self.from, to) {
            (Some(from), Some(to)) => div()
                .absolute()
                .size_full()
                .with_animation(
                    ("anvil-tour-spot", self.anim_key),
                    Animation::new(Duration::from_millis(250)).with_easing(ease_out_quint()),
                    move |el, t| {
                        let r: Rect = std::array::from_fn(|k| from[k] + (to[k] - from[k]) * t);
                        el.children(spotlight(Some(r), [vw, vh], theme.primary))
                    },
                )
                .into_any_element(),
            _ => div().absolute().size_full().children(spotlight(to, [vw, vh], theme.primary)).into_any_element(),
        };

        // Popover: fixed width; height is estimated for a step's first frame, then measured.
        let pw = POP_W.min(vw - 2. * MARGIN);
        let ph = match self.pop_h {
            Some((step, h)) if step == i => h,
            _ => 120. + 20. * (step.body.len() as f32 * 7. / (pw - 32.)).ceil(),
        };
        let pop_size = size(px(pw), px(ph));
        let origin = match to {
            Some([x, y, w, h]) => {
                place(Bounds::new(point(px(x), px(y)), size(px(w), px(h))), pop_size, vp, step.side).0
            }
            None => point(px(((vw - pw) / 2.).max(MARGIN)), px(((vh - ph) / 2.).max(MARGIN))),
        };
        let last = i + 1 == self.steps.len();
        let popover = div()
            .id("anvil-tour-popover")
            .debug_selector(|| "tour-popover".into())
            .absolute()
            .left(origin.x)
            .top(origin.y)
            .w(px(pw))
            .max_h(vp.height - px(2. * MARGIN))
            .overflow_hidden()
            .flex()
            .flex_col()
            .gap_2()
            .p_4()
            .rounded(px(12.))
            .bg(theme.surface)
            .border_1()
            .border_color(theme.border)
            .text_color(theme.foreground)
            .shadow_lg()
            .occlude()
            .child(
                canvas(
                    {
                        let me = self.me.clone();
                        move |b, _, cx| {
                            let seen = Some((i, f32::from(b.size.height)));
                            let me = me.clone();
                            cx.defer(move |cx| {
                                let _ = me.update(cx, |t, cx| {
                                    // `to` came from the last draw: redraw if the target has gone since.
                                    let gone = to.is_some() && t.rect(i).is_none();
                                    if t.pop_h != seen || gone {
                                        t.pop_h = seen;
                                        cx.notify();
                                    }
                                });
                            });
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset(px(-1.)), // out over the border, so the whole box is measured
            )
            .child(
                div()
                    .flex()
                    .items_start()
                    .justify_between()
                    .gap_2()
                    .child(div().min_w_0().font_weight(FontWeight::SEMIBOLD).child(step.title))
                    .child(
                        div()
                            .id("tour-skip")
                            .flex_none()
                            .size_6()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .cursor_pointer()
                            .text_color(theme.muted)
                            .hover(move |s| s.bg(theme.default.opacity(0.3)))
                            .on_click(cx.listener(|t, _, w, cx| t.skip(w, cx)))
                            .child("×"),
                    ),
            )
            .child(div().text_sm().text_color(theme.muted).child(step.body))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .pt_1()
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_xs()
                            .text_color(theme.muted)
                            .child(format!("{} of {}", i + 1, self.steps.len())),
                    )
                    .child(
                        div()
                            .flex_none()
                            .flex()
                            .gap_2()
                            .child(
                                Button::new("tour-back", "Back")
                                    .variant(Variant::Flat)
                                    .disabled(i == 0)
                                    .on_click(cx.listener(|t, _, _, cx| t.back(cx))),
                            )
                            .child(
                                div().debug_selector(|| "tour-next".into()).child(
                                    Button::new("tour-next", if last { "Done" } else { "Next" })
                                        .color(Color::Primary)
                                        .on_click(cx.listener(|t, _, w, cx| t.next(w, cx))),
                                ),
                            ),
                    ),
            );

        let root = div()
            .id("anvil-tour")
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .w(vp.width)
            .h(vp.height)
            .on_action(cx.listener(|t, _: &NextStep, w, cx| t.next(w, cx)))
            .on_action(cx.listener(|t, _: &PrevStep, _, cx| t.back(cx)))
            .on_action(cx.listener(|t, _: &SkipTour, w, cx| t.skip(w, cx)))
            .child(dimmed)
            .child(popover);
        // Anchored at the window origin so it escapes any nested offset; deferred paints it last.
        deferred(anchored().position(point(px(0.), px(0.))).child(root)).with_priority(100).into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn b(x: f32, y: f32, w: f32, h: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(x), px(y)), size(px(w), px(h)))
    }
    fn inside(p: Point<Pixels>, pop: Size<Pixels>, win: Size<Pixels>) -> bool {
        p.x >= px(0.) && p.y >= px(0.) && p.x + pop.width <= win.width && p.y + pop.height <= win.height
    }

    #[test]
    fn prefers_requested_side_then_falls_back() {
        let (win, pop) = (size(px(900.), px(600.)), size(px(320.), px(150.)));
        assert_eq!(place(b(300., 200., 100., 40.), pop, win, None).1, Side::Bottom);
        assert_eq!(place(b(300., 200., 100., 40.), pop, win, Some(Side::Top)).1, Side::Top);
        // Target at the bottom: bottom has no room, so top wins even though bottom was asked for.
        assert_eq!(place(b(300., 540., 100., 40.), pop, win, Some(Side::Bottom)).1, Side::Top);
        // Full-height sidebar on the left: only the right fits.
        assert_eq!(place(b(0., 0., 200., 600.), pop, win, Some(Side::Left)).1, Side::Right);
    }

    #[test]
    fn never_leaves_the_window() {
        let pop = size(px(320.), px(150.));
        for win in [size(px(900.), px(600.)), size(px(340.), px(200.)), size(px(330.), px(160.))] {
            for t in [b(0., 0., 30., 30.), b(870., 570., 30., 30.), b(100., 10., 500., 500.), b(0., 0., 900., 600.)] {
                for pref in [None, Some(Side::Left), Some(Side::Top)] {
                    let (p, _) = place(t, pop, win, pref);
                    assert!(inside(p, pop, win) || p.x == px(MARGIN) || p.y == px(MARGIN), "{p:?} in {win:?}");
                    assert!(p.x >= px(MARGIN) && p.y >= px(MARGIN));
                }
            }
        }
        let (p, _) = place(b(870., 570., 30., 30.), pop, size(px(900.), px(600.)), None);
        assert!(inside(p, pop, size(px(900.), px(600.))));
    }
}

#[cfg(test)]
mod ui_tests {
    use super::*;
    use gpui::{Modifiers, TestAppContext, VisualTestContext};

    struct Host {
        tour: gpui::Entity<Tour>,
        focus: FocusHandle,
        clicks: usize,
        events: Vec<TourEvent>,
    }

    impl Render for Host {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let tour = self.tour.read(cx);
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_4()
                .child(tour.target("side", div().id("side").track_focus(&self.focus).w(px(200.)).h(px(100.))))
                .child(
                    div()
                        .id("app-btn")
                        .debug_selector(|| "app-btn".into())
                        .mt(px(300.))
                        .w(px(120.))
                        .h(px(40.))
                        .on_click(cx.listener(|h, _, _, cx| {
                            h.clicks += 1;
                            cx.notify();
                        }))
                        .child("App"),
                )
                .child(self.tour.clone())
        }
    }

    fn setup(cx: &mut TestAppContext, steps: Vec<TourStep>) -> (gpui::Entity<Host>, &mut VisualTestContext) {
        cx.update(|cx| {
            crate::init(cx);
            bind_keys(cx);
        });
        let (host, vcx) = cx.add_window_view(|window, cx| {
            let tour = cx.new(|cx| steps.into_iter().fold(Tour::new(cx), |t, s| t.step(s)));
            cx.subscribe(&tour, |h: &mut Host, _, e: &TourEvent, _| h.events.push(e.clone())).detach();
            let focus = cx.focus_handle();
            window.focus(&focus, cx);
            Host { tour, focus, clicks: 0, events: vec![] }
        });
        vcx.run_until_parked();
        (host, vcx)
    }

    fn three() -> Vec<TourStep> {
        vec![
            TourStep::new("side", "One", "first"),
            TourStep::new("nope", "Two", "missing target"),
            TourStep::centered("Three", "last"),
        ]
    }

    fn start(host: &gpui::Entity<Host>, cx: &mut VisualTestContext) {
        host.update_in(cx, |h, w, cx| h.tour.update(cx, |t, cx| t.start(w, cx)));
        cx.run_until_parked();
    }

    fn events(host: &gpui::Entity<Host>, cx: &mut VisualTestContext) -> Vec<TourEvent> {
        host.read_with(cx, |h, _| h.events.clone())
    }

    #[gpui::test]
    fn keys_run_the_tour_to_finished(cx: &mut TestAppContext) {
        let (host, cx) = setup(cx, three());
        start(&host, cx);
        cx.simulate_keystrokes("right enter left right enter");
        use TourEvent::*;
        assert_eq!(events(&host, cx), [StepChanged(0), StepChanged(1), StepChanged(2), StepChanged(1), StepChanged(2), Finished]);
        assert!(!host.read_with(cx, |h, cx| h.tour.read(cx).is_open()));
    }

    #[gpui::test]
    fn back_on_first_step_does_nothing(cx: &mut TestAppContext) {
        let (host, cx) = setup(cx, three());
        start(&host, cx);
        cx.simulate_keystrokes("left");
        assert_eq!(host.read_with(cx, |h, cx| h.tour.read(cx).step_index()), Some(0));
        assert_eq!(events(&host, cx), [TourEvent::StepChanged(0)]);
    }

    #[gpui::test]
    fn escape_skips(cx: &mut TestAppContext) {
        let (host, cx) = setup(cx, three());
        start(&host, cx);
        cx.simulate_keystrokes("escape");
        assert_eq!(events(&host, cx).last(), Some(&TourEvent::Skipped));
        assert!(!host.read_with(cx, |h, cx| h.tour.read(cx).is_open()));
    }

    #[gpui::test]
    fn clicking_next_advances(cx: &mut TestAppContext) {
        let (host, cx) = setup(cx, three());
        start(&host, cx);
        let next = cx.debug_bounds("tour-next").expect("next button");
        cx.simulate_click(next.center(), Modifiers::none());
        assert_eq!(host.read_with(cx, |h, cx| h.tour.read(cx).step_index()), Some(1));
    }

    #[gpui::test]
    fn dimmed_area_swallows_clicks_until_closed(cx: &mut TestAppContext) {
        let (host, cx) = setup(cx, three());
        let btn = cx.debug_bounds("app-btn").expect("app button").center();
        cx.simulate_click(btn, Modifiers::none());
        assert_eq!(host.read_with(cx, |h, _| h.clicks), 1);
        start(&host, cx);
        cx.simulate_click(btn, Modifiers::none());
        assert_eq!(host.read_with(cx, |h, _| h.clicks), 1, "click leaked through the dim layer");
        assert!(host.read_with(cx, |h, cx| h.tour.read(cx).is_open()), "dim click must not close the tour");
        cx.simulate_keystrokes("escape");
        cx.simulate_click(btn, Modifiers::none());
        assert_eq!(host.read_with(cx, |h, _| h.clicks), 2);
    }

    #[gpui::test]
    fn missing_target_is_centered_and_inside(cx: &mut TestAppContext) {
        let (host, cx) = setup(cx, three());
        start(&host, cx);
        cx.simulate_keystrokes("right");
        let (pop, win) = (cx.debug_bounds("tour-popover").expect("popover"), cx.update(|w, _| w.viewport_size()));
        assert!(pop.origin.x >= px(0.) && pop.right() <= win.width && pop.bottom() <= win.height);
        assert!((pop.center().x - win.width / 2.).abs() < px(1.));
    }

    #[gpui::test]
    fn popover_stays_inside_small_window(cx: &mut TestAppContext) {
        let (host, cx) = setup(cx, three());
        cx.simulate_resize(size(px(260.), px(220.)));
        start(&host, cx);
        let (pop, win) = (cx.debug_bounds("tour-popover").expect("popover"), cx.update(|w, _| w.viewport_size()));
        assert!(pop.origin.x >= px(0.) && pop.origin.y >= px(0.) && pop.right() <= win.width && pop.bottom() <= win.height, "{pop:?} in {win:?}");
    }

    #[gpui::test]
    fn focus_is_restored(cx: &mut TestAppContext) {
        let (host, cx) = setup(cx, three());
        let before = host.read_with(cx, |h, _| h.focus.clone());
        assert!(cx.update(|w, _| before.is_focused(w)));
        start(&host, cx);
        assert!(!cx.update(|w, _| before.is_focused(w)));
        cx.simulate_keystrokes("escape");
        assert!(cx.update(|w, _| before.is_focused(w)));
    }

    struct Vanishing {
        tour: gpui::Entity<Tour>,
        show: bool,
    }

    impl Render for Vanishing {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let t = self.tour.read(cx).target("box", div().size(px(50.)));
            div().size_full().children(self.show.then_some(t)).child(self.tour.clone())
        }
    }

    #[gpui::test]
    fn target_that_disappears_is_no_longer_spotlighted(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let (host, cx) = cx.add_window_view(|window, cx| {
            let tour = cx.new(|cx| Tour::new(cx).step(TourStep::new("box", "Box", "here")));
            tour.update(cx, |t, cx| t.start(window, cx));
            Vanishing { tour, show: true }
        });
        cx.run_until_parked();
        let lit = |cx: &mut VisualTestContext| host.read_with(cx, |h, cx| h.tour.read(cx).rect(0).is_some());
        let centered = |cx: &mut VisualTestContext| {
            let c = cx.debug_bounds("tour-popover").unwrap().center();
            let w = cx.update(|w, _| w.viewport_size());
            (c.x - w.width / 2.).abs() < px(2.) && (c.y - w.height / 2.).abs() < px(2.)
        };
        assert!(lit(cx) && !centered(cx));
        host.update(cx, |h, cx| {
            h.show = false;
            cx.notify();
        });
        cx.run_until_parked();
        assert!(!lit(cx) && centered(cx));
        host.update(cx, |h, cx| {
            h.show = true;
            cx.notify();
        });
        cx.run_until_parked();
        assert!(lit(cx) && !centered(cx));
    }

    #[gpui::test]
    fn spotlight_surrounds_the_target(cx: &mut TestAppContext) {
        let (host, cx) = setup(cx, three());
        start(&host, cx);
        // The "side" target is the first thing in the window, 100 px tall.
        let [_, y, _, h] = host.read_with(cx, |h, cx| h.tour.read(cx).rect(0)).unwrap();
        assert_eq!((y, h), (-PAD, 100. + 2. * PAD));
    }

    #[gpui::test]
    fn long_text_stays_inside_the_window(cx: &mut TestAppContext) {
        let (host, cx) = setup(cx, vec![TourStep::new("side", "Title", "wide words ".repeat(40))]);
        start(&host, cx);
        let (b, next) = (cx.debug_bounds("tour-popover").unwrap(), cx.debug_bounds("tour-next").unwrap());
        let w = cx.update(|w, _| w.viewport_size());
        assert!(b.bottom() <= w.height && next.bottom() <= b.bottom(), "{b:?} {next:?}");
        assert_eq!(host.read_with(cx, |h, cx| h.tour.read(cx).pop_h), Some((0, f32::from(b.size.height))));
    }
}
