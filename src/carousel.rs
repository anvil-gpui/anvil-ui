//! Carousel with drag to snap, arrows, dots, loop, autoplay and several slides per view (Embla style).

use std::{rc::Rc, time::Duration};

use gpui::{
    Animation, AnimationExt, AnyElement, App, ClickEvent, Context, EventEmitter, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Window, canvas, div, ease_out_quint,
    prelude::*, px, relative,
};

use anvil_ui::Theme;

/// Emitted whenever the current slide index changes.
pub enum CarouselEvent {
    Change(usize),
}

type Slide = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// Largest index so the last slide ends flush with the viewport (no empty space at the end).
pub fn max_index(count: usize, spv: f32) -> usize {
    (count as f32 - spv).ceil().max(0.) as usize
}

/// Furthest track position in slides; the last index stops here so no empty space shows.
pub fn end_pos(count: usize, spv: f32) -> f32 {
    (count as f32 - spv).max(0.)
}

/// Index to settle on after dragging the track to `offset_px` (<= 0 means scrolled forward).
/// A drag past 15% of a slide moves one slide; a long fling lands on the nearest slide.
pub fn snap_index(offset_px: f32, slide_w: f32, gap: f32, count: usize, spv: f32, current: usize) -> usize {
    let step = (slide_w + gap).max(1.);
    let pos = -offset_px / step;
    let d = pos - current as f32;
    let target = if d.abs() >= 1. {
        pos.round() as isize
    } else if d.abs() * step > 0.15 * slide_w {
        current as isize + d.signum() as isize
    } else {
        current as isize
    };
    (target.max(0) as usize).min(max_index(count, spv))
}

// ponytail: no velocity fling, no seamless loop (wrap just jumps), no keyboard, autoplay polls
// every second while off; mid-animation grabs restart from the target slide.
pub struct Carousel {
    slides: Vec<Slide>,
    spv: f32,
    gap: f32,
    looping: bool,
    autoplay: Option<Duration>,
    height: Pixels,
    index: usize,
    from: f32,
    anim_key: usize,
    vw: f32,
    hovered: bool,
    /// (mouse x at press, mouse dx so far)
    drag: Option<(f32, f32)>,
}

impl EventEmitter<CarouselEvent> for Carousel {}

impl Carousel {
    /// Create inside `cx.new(|cx| Carousel::new(cx).slide(..).slides_per_view(2.5))`.
    pub fn new(cx: &mut Context<Self>) -> Self {
        // Autoplay loop; ends when the entity is dropped.
        cx.spawn(async move |this, cx| {
            loop {
                let Ok(wait) = this.read_with(cx, |t, _| t.autoplay) else { break };
                cx.background_executor().timer(wait.unwrap_or(Duration::from_secs(1))).await;
                if wait.is_some()
                    && this
                        .update(cx, |t, cx| {
                            if !t.hovered && t.drag.is_none() {
                                t.next(cx)
                            }
                        })
                        .is_err()
                {
                    break;
                }
            }
        })
        .detach();
        Self {
            slides: vec![],
            spv: 1.,
            gap: 16.,
            looping: false,
            autoplay: None,
            height: px(240.),
            index: 0,
            from: 0.,
            anim_key: 0,
            vw: 0.,
            hovered: false,
            drag: None,
        }
    }

    pub fn slide(mut self, f: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
        self.slides.push(Rc::new(f));
        self
    }

    pub fn slides_per_view(mut self, spv: f32) -> Self {
        self.spv = spv.max(1.);
        self
    }

    pub fn gap(mut self, gap: Pixels) -> Self {
        self.gap = f32::from(gap);
        self
    }

    pub fn loop_(mut self, looping: bool) -> Self {
        self.looping = looping;
        self
    }

    pub fn autoplay(mut self, every: Option<Duration>) -> Self {
        self.autoplay = every;
        self
    }

    pub fn height(mut self, height: Pixels) -> Self {
        self.height = height;
        self
    }

    pub fn index(&self) -> usize {
        self.index
    }

    pub fn next(&mut self, cx: &mut Context<Self>) {
        let max = self.max();
        let i = if self.index >= max && self.looping { 0 } else { self.index + 1 };
        self.go_to(i, cx);
    }

    pub fn prev(&mut self, cx: &mut Context<Self>) {
        let i = if self.index == 0 && self.looping { self.max() } else { self.index.saturating_sub(1) };
        self.go_to(i, cx);
    }

    pub fn go_to(&mut self, i: usize, cx: &mut Context<Self>) {
        self.settle(i, self.index as f32, cx);
    }

    fn max(&self) -> usize {
        max_index(self.slides.len(), self.spv)
    }

    fn slide_w(&self) -> f32 {
        ((self.vw - self.gap * (self.spv - 1.)) / self.spv).max(0.)
    }

    /// Move to `i`, animating from the fractional index `from`.
    fn settle(&mut self, i: usize, from: f32, cx: &mut Context<Self>) {
        let i = i.min(self.max());
        if i != self.index || from != i as f32 {
            self.from = from;
            self.anim_key += 1;
            cx.notify();
        }
        if i != self.index {
            self.index = i;
            cx.emit(CarouselEvent::Change(i));
        }
    }

    fn release(&mut self, cx: &mut Context<Self>) {
        let Some((_, dx)) = self.drag.take() else { return };
        let (w, step) = (self.slide_w(), self.slide_w() + self.gap);
        let offset = -((self.index as f32).min(end_pos(self.slides.len(), self.spv)) * step) + dx;
        let mut t = snap_index(offset, w, self.gap, self.slides.len(), self.spv, self.index);
        // Loop: dragging past either end wraps.
        if self.looping && t == self.index && dx.abs() > 0.15 * w {
            if dx < 0. && self.index == self.max() {
                t = 0;
            } else if dx > 0. && self.index == 0 {
                t = self.max();
            }
        }
        self.settle(t, -offset / step.max(1.), cx);
    }
}

impl Render for Carousel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let this = cx.entity();
        let (w, gap) = (self.slide_w(), self.gap);
        let step = w + gap;
        let count = self.slides.len();
        let max = self.max();
        let end = end_pos(count, self.spv);

        // Records the viewport width and follows the mouse window-wide while dragging.
        let probe = canvas(
            {
                let this = this.clone();
                move |bounds, _, cx| {
                    let vw = f32::from(bounds.size.width);
                    this.update(cx, |s, cx| {
                        if s.vw != vw {
                            s.vw = vw;
                            cx.notify();
                        }
                    })
                }
            },
            {
                let this = this.clone();
                move |_, _, window, _| {
                    let t = this.clone();
                    window.on_mouse_event(move |e: &MouseMoveEvent, _, _, cx| {
                        t.update(cx, |s, cx| {
                            if let Some((x0, _)) = s.drag {
                                s.drag = Some((x0, f32::from(e.position.x) - x0));
                                cx.notify();
                            }
                        })
                    });
                    window.on_mouse_event(move |_: &MouseUpEvent, _, _, cx| {
                        this.update(cx, |s, cx| s.release(cx))
                    });
                }
            },
        )
        .absolute()
        .size_full();

        let slides: Vec<AnyElement> = self
            .slides
            .clone()
            .iter()
            .map(|f| div().flex_none().w(px(w)).h_full().child(f(window, cx)).into_any_element())
            .collect();
        let track_w = (count as f32 * step - gap).max(0.);
        let track = div()
            .id("anvil-carousel-track")
            .absolute()
            .top_0()
            .h_full()
            .w(px(track_w))
            .flex()
            .gap(px(gap))
            .cursor_grab()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|s, e: &MouseDownEvent, _, _| s.drag = Some((f32::from(e.position.x), 0.))),
            )
            .children(slides);
        let track: AnyElement = match self.drag {
            Some((_, dx)) => track.left(px(-((self.index as f32).min(end) * step) + dx)).into_any_element(),
            None => {
                let (from, to) = (self.from.min(end), (self.index as f32).min(end));
                track
                    .with_animation(
                        ("anvil-carousel-slide", self.anim_key),
                        Animation::new(Duration::from_millis(300)).with_easing(ease_out_quint()),
                        move |el, t| el.left(px(-(from + (to - from) * t) * step)),
                    )
                    .into_any_element()
            }
        };

        let arrow = |id: &'static str, glyph: &'static str, left: bool, enabled: bool| {
            let b = div()
                .id(id)
                .absolute()
                .top(relative(0.5))
                .mt(px(-18.))
                .size(px(36.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(theme.surface)
                .border_1()
                .border_color(theme.border)
                .shadow_md()
                .text_xl()
                .text_color(theme.foreground)
                .child(glyph);
            let b = if left { b.left(px(8.)) } else { b.right(px(8.)) };
            if enabled {
                b.cursor_pointer().on_click(cx.listener(move |s, _: &ClickEvent, _, cx| {
                    if left { s.prev(cx) } else { s.next(cx) }
                }))
            } else {
                b.opacity(0.5).cursor_not_allowed()
            }
        };

        let dots = (0..=max).map(|i| {
            let on = i == self.index;
            div()
                .id(("anvil-carousel-dot", i))
                .h(px(8.))
                .w(px(if on { 24. } else { 8. }))
                .rounded_full()
                .bg(if on { theme.primary } else { theme.default })
                .cursor_pointer()
                .on_click(cx.listener(move |s, _: &ClickEvent, _, cx| s.go_to(i, cx)))
        });

        div()
            .id("anvil-carousel")
            .w_full()
            .flex()
            .flex_col()
            .gap_3()
            .on_hover(cx.listener(|s, h: &bool, _, _| s.hovered = *h))
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(self.height)
                    .overflow_hidden()
                    .rounded_xl()
                    .child(probe)
                    .child(track)
                    .child(arrow("anvil-carousel-prev", "‹", true, self.looping || self.index > 0))
                    .child(arrow("anvil-carousel-next", "›", false, self.looping || self.index < max)),
            )
            .child(div().flex().justify_center().gap_1p5().children(dots))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn max_index_has_no_trailing_space() {
        assert_eq!(max_index(5, 1.), 4);
        assert_eq!(max_index(8, 2.5), 6);
        assert_eq!(end_pos(8, 2.5), 5.5);
        assert_eq!(max_index(2, 3.), 0);
        assert_eq!(max_index(0, 1.), 0);
    }

    #[test]
    fn snap_follows_drag_threshold() {
        // slide 100 + gap 20 => step 120
        assert_eq!(snap_index(-120. * 2. + 10., 100., 20., 5, 1., 2), 2); // tiny drag stays
        assert_eq!(snap_index(-240. - 20., 100., 20., 5, 1., 2), 3); // >15% forward
        assert_eq!(snap_index(-240. + 20., 100., 20., 5, 1., 2), 1); // >15% back
        assert_eq!(snap_index(-480. - 500., 100., 20., 5, 1., 2), 4); // clamped
        assert_eq!(snap_index(300., 100., 20., 5, 1., 2), 0); // clamped
    }
}
