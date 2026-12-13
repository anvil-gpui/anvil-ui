//! Stacked toast notifications that spread on hover, with actions and loading-to-success (Sonner style).

use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{
    Animation, AnimationExt, App, Context, FontWeight, IntoElement, ParentElement, Render,
    SharedString, Styled, Window, anchored, deferred, div, point, prelude::*, px,
    pulsating_between,
};

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Position {
    TopRight,
    TopCenter,
    #[default]
    BottomRight,
    BottomCenter,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Kind {
    #[default]
    Default,
    Success,
    Error,
    Loading,
}

pub struct Notice {
    title: SharedString,
    description: Option<SharedString>,
    kind: Kind,
    action: Option<(SharedString, Rc<dyn Fn(&mut Window, &mut App)>)>,
    duration: Duration,
    id: Option<&'static str>,
}

impl Notice {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            kind: Kind::Default,
            action: None,
            duration: Duration::from_secs(4),
            id: None,
        }
    }
    pub fn description(mut self, d: impl Into<SharedString>) -> Self {
        self.description = Some(d.into());
        self
    }
    pub fn kind(mut self, kind: Kind) -> Self {
        self.kind = kind;
        self
    }
    pub fn action(
        mut self,
        label: impl Into<SharedString>,
        f: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some((label.into(), Rc::new(f)));
        self
    }
    pub fn duration(mut self, d: Duration) -> Self {
        self.duration = d;
        self
    }
    pub fn id(mut self, id: &'static str) -> Self {
        self.id = Some(id);
        self
    }
}

const W: f32 = 356.;
const H: f32 = 72.; // ponytail: fixed card height instead of measuring; long text is clipped.
const PEEK: f32 = 10.;
const GAP: f32 = 8.;
const TICK: Duration = Duration::from_millis(100);

/// (y offset from the front edge, opacity) per card, index 0 = newest/front.
/// `heights` is the card height.
pub fn layout(count: usize, expanded: bool, heights: f32) -> Vec<(f32, f32)> {
    (0..count)
        .map(|i| {
            let i = i as f32;
            if expanded {
                (i * (heights + GAP), 1.)
            } else {
                (i * PEEK, (1. - 0.3 * i).max(0.))
            }
        })
        .collect()
}

struct Item {
    uid: usize,
    notice: Notice,
    deadline: Instant,
}

/// Create once with `cx.new(|_| Sonner::new())` and render it as a child of the root view.
// ponytail: expand/collapse is instant, hover pause is approximate (deadlines slide while hovered).
pub struct Sonner {
    items: Vec<Item>, // oldest first
    next_uid: usize,
    position: Position,
    max_visible: usize,
    expanded: bool,
    ticking: bool,
}

impl Sonner {
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            next_uid: 0,
            position: Position::default(),
            max_visible: 3,
            expanded: false,
            ticking: false,
        }
    }
    pub fn position(mut self, p: Position) -> Self {
        self.position = p;
        self
    }
    pub fn max_visible(mut self, n: usize) -> Self {
        self.max_visible = n.max(1);
        self
    }
    pub fn set_position(&mut self, p: Position, cx: &mut Context<Self>) {
        self.position = p;
        cx.notify();
    }

    pub fn push(&mut self, notice: Notice, cx: &mut Context<Self>) {
        let uid = self.next_uid;
        self.next_uid += 1;
        let deadline = Instant::now() + notice.duration;
        self.items.push(Item { uid, notice, deadline });
        self.start_ticker(cx);
        cx.notify();
    }

    /// Replace the notice with this id in place (e.g. Loading -> Success).
    pub fn update(&mut self, id: &str, notice: Notice, cx: &mut Context<Self>) {
        if let Some(it) = self.items.iter_mut().find(|i| i.notice.id == Some(id)) {
            it.deadline = Instant::now() + notice.duration;
            it.notice = Notice { id: it.notice.id, ..notice };
            self.start_ticker(cx);
            cx.notify();
        }
    }

    pub fn dismiss(&mut self, id: &str, cx: &mut Context<Self>) {
        self.items.retain(|i| i.notice.id != Some(id));
        cx.notify();
    }

    fn dismiss_uid(&mut self, uid: usize, cx: &mut Context<Self>) {
        self.items.retain(|i| i.uid != uid);
        cx.notify();
    }

    fn start_ticker(&mut self, cx: &mut Context<Self>) {
        if self.ticking {
            return;
        }
        self.ticking = true;
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(TICK).await;
                let more = this
                    .update(cx, |s, cx| {
                        let now = Instant::now();
                        if s.expanded {
                            for i in &mut s.items {
                                i.deadline += TICK;
                            }
                        } else {
                            let n = s.items.len();
                            // Loading notices never expire on their own.
                            s.items.retain(|i| i.notice.kind == Kind::Loading || i.deadline > now);
                            if s.items.len() != n {
                                cx.notify();
                            }
                        }
                        s.ticking = !s.items.is_empty();
                        s.ticking
                    })
                    .unwrap_or(false);
                if !more {
                    break;
                }
            }
        })
        .detach();
    }
}

impl Default for Sonner {
    fn default() -> Self {
        Self::new()
    }
}

impl Render for Sonner {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.items.is_empty() {
            return div().into_any_element();
        }
        let theme = anvil_ui::Theme::of(cx);
        let vp = window.viewport_size();
        let bottom = matches!(self.position, Position::BottomRight | Position::BottomCenter);
        let center = matches!(self.position, Position::TopCenter | Position::BottomCenter);

        // newest first
        let shown: Vec<&Item> = self
            .items
            .iter()
            .rev()
            .take(if self.expanded { usize::MAX } else { self.max_visible })
            .collect();
        let lay = layout(shown.len(), self.expanded, H);
        let total = lay.last().map_or(0., |l| l.0) + H;

        let cards: Vec<_> = shown
            .iter()
            .enumerate()
            .rev() // paint oldest first so the front card is on top
            .map(|(i, it)| {
                let (y, opacity) = lay[i];
                let scale = if self.expanded { 1. } else { 1. - 0.05 * i as f32 };
                let w = W * scale;
                let uid = it.uid;
                let n = &it.notice;
                let glyph = match n.kind {
                    Kind::Default => div().size_2().rounded_full().bg(theme.muted).into_any_element(),
                    Kind::Success => div().text_color(theme.primary).child("✓").into_any_element(),
                    Kind::Error => div().text_color(theme.danger).child("!").into_any_element(),
                    Kind::Loading => div()
                        .size_2()
                        .rounded_full()
                        .bg(theme.primary)
                        .with_animation(
                            ("sn-dot", uid),
                            Animation::new(Duration::from_millis(900))
                                .repeat()
                                .with_easing(pulsating_between(0.25, 1.)),
                            |d, t| d.opacity(t),
                        )
                        .into_any_element(),
                };
                let action = n.action.clone().map(|(label, f)| {
                    div()
                        .id(("sn-act", uid))
                        .flex_none()
                        .px_2()
                        .py_1()
                        .rounded_md()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .cursor_pointer()
                        .bg(theme.default)
                        .text_color(theme.default_foreground)
                        .hover(move |s| s.bg(theme.default.opacity(0.7)))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            f(window, cx);
                            this.dismiss_uid(uid, cx);
                        }))
                        .child(label)
                });
                let card = div()
                    .absolute()
                    .left(px((W - w) / 2.))
                    .w(px(w))
                    .h(px(H))
                    .overflow_hidden()
                    .flex()
                    .items_center()
                    .gap_3()
                    .p_4()
                    .bg(theme.surface)
                    .text_color(theme.foreground)
                    .border_1()
                    .border_color(theme.border)
                    .rounded_lg()
                    .shadow_lg()
                    .child(div().flex_none().w_4().flex().justify_center().text_sm().child(glyph))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap_0p5()
                            .child(div().text_sm().font_weight(FontWeight::MEDIUM).child(n.title.clone()))
                            .children(n.description.clone().map(|d| {
                                div().text_xs().text_color(theme.muted).child(d)
                            })),
                    )
                    .children(action);
                // Slide 16px + fade in over 200ms (only the front card is ever new).
                card.with_animation(
                    ("sn-in", uid),
                    Animation::new(Duration::from_millis(200)),
                    move |c, t| {
                        let edge = px(y + 16. * (1. - t));
                        let c = if bottom { c.bottom(edge) } else { c.top(edge) };
                        c.opacity(opacity * t)
                    },
                )
            })
            .collect();

        let stack = div()
            .id("sonner-stack")
            .relative()
            .w(px(W))
            .h(px(total))
            .occlude() // only the stack blocks the mouse; the full-window layer stays click-through
            .on_hover(cx.listener(|this, h: &bool, _, cx| {
                if this.expanded != *h {
                    this.expanded = *h;
                    cx.notify();
                }
            }))
            .children(cards);

        let mut layer = div().w(vp.width).h(vp.height).flex().flex_col().p_4();
        layer = if bottom { layer.justify_end() } else { layer.justify_start() };
        layer = if center { layer.items_center() } else { layer.items_end() };

        deferred(anchored().position(point(px(0.), px(0.))).child(layer.child(stack)))
            .with_priority(200)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collapsed() {
        let l = layout(3, false, 72.);
        assert_eq!(l.iter().map(|x| x.0).collect::<Vec<_>>(), vec![0., 10., 20.]);
        assert_eq!(l[0].1, 1.);
        assert!(l[0].1 > l[1].1 && l[1].1 > l[2].1);
    }

    #[test]
    fn expanded() {
        let l = layout(3, true, 72.);
        assert_eq!(l.iter().map(|x| x.0).collect::<Vec<_>>(), vec![0., 80., 160.]);
        assert!(l.iter().all(|x| x.1 == 1.));
    }
}
