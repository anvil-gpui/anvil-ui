//! Hover-triggered floating card (Entity), like Radix/shadcn HoverCard.

use std::rc::Rc;
use std::time::Duration;

use gpui::{
    AnyElement, App, Context, Pixels, Render, Window, anchored, deferred, div, prelude::*, px,
};

use anvil_ui::Theme;
use anvil_ui::popover::Placement;

type Builder = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// Card that opens after `open_delay` of hovering the trigger and closes
/// `close_delay` after the pointer leaves both trigger and card.
pub struct HoverCard {
    trigger: Option<Builder>,
    content: Option<Builder>,
    placement: Placement,
    open_delay: Duration,
    close_delay: Duration,
    width: Pixels,
    open: bool,
    over_trigger: bool,
    over_card: bool,
    /// Bumped on every hover change; a timer whose generation is stale is ignored.
    generation: u64,
}

impl HoverCard {
    /// Create inside `cx.new(|cx| HoverCard::new(cx).trigger(..).content(..))`.
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            trigger: None,
            content: None,
            placement: Placement::default(),
            open_delay: Duration::from_millis(700),
            close_delay: Duration::from_millis(300),
            width: px(280.),
            open: false,
            over_trigger: false,
            over_card: false,
            generation: 0,
        }
    }

    /// Element the pointer hovers to reveal the card.
    pub fn trigger(mut self, f: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
        self.trigger = Some(Rc::new(f));
        self
    }

    /// Card body.
    pub fn content(mut self, f: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
        self.content = Some(Rc::new(f));
        self
    }

    /// Where the card appears relative to the trigger (default Bottom).
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Hover time before the card opens (default 700ms).
    pub fn open_delay(mut self, d: Duration) -> Self {
        self.open_delay = d;
        self
    }

    /// Time after the pointer leaves trigger and card before it closes (default 300ms).
    pub fn close_delay(mut self, d: Duration) -> Self {
        self.close_delay = d;
        self
    }

    /// Card width (default 280px).
    pub fn width(mut self, width: Pixels) -> Self {
        self.width = width;
        self
    }

    /// Whether the card is currently shown.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Records hover state and schedules the open/close; any earlier timer goes stale.
    fn hover(&mut self, card: bool, hovered: bool, cx: &mut Context<Self>) {
        if card {
            self.over_card = hovered;
        } else {
            self.over_trigger = hovered;
        }
        self.generation += 1;
        let (generation, want) = (self.generation, self.over_trigger || self.over_card);
        if want == self.open {
            return;
        }
        let delay = if want { self.open_delay } else { self.close_delay };
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(delay).await;
            this.update(cx, |s, cx| {
                if s.generation == generation {
                    s.open = want;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }
}

impl Render for HoverCard {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);

        let trigger = div()
            .id("anvil-hover-card-trigger")
            .on_hover(cx.listener(|s, h, _, cx| s.hover(false, *h, cx)))
            .children(self.trigger.clone().map(|t| t(window, cx)));

        // ponytail: no arrow, no flip near window edges, no keyboard/touch open
        let popup = self.open.then(|| {
            let panel = div()
                .id("anvil-hover-card-panel")
                .w(self.width)
                .p_4()
                .bg(theme.surface)
                .text_color(theme.foreground)
                .border_1()
                .border_color(theme.border)
                .rounded_lg()
                .shadow_lg()
                .occlude()
                .on_hover(cx.listener(|s, h, _, cx| s.hover(true, *h, cx)))
                .children(self.content.clone().map(|c| c(window, cx)));
            let panel = match self.placement {
                Placement::Bottom => panel.mt_2(),
                Placement::Top => panel.mb_2(),
                Placement::Right => panel.ml_2(),
            };
            let anchor = if self.placement == Placement::Top {
                gpui::Anchor::BottomLeft
            } else {
                gpui::Anchor::TopLeft
            };
            deferred(anchored().anchor(anchor).snap_to_window().child(panel)).with_priority(100)
        });

        let holder = div().absolute();
        let holder = match self.placement {
            Placement::Bottom => holder.top(gpui::relative(1.)).left_0(),
            Placement::Top => holder.bottom(gpui::relative(1.)).left_0(),
            Placement::Right => holder.left(gpui::relative(1.)).top_0(),
        };
        div().relative().child(trigger).child(holder.children(popup))
    }
}
