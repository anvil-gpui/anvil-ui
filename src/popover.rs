//! Click-to-open floating panel (Entity: owns its open/closed state).

use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, Context, Pixels, Render, Window, anchored, canvas, deferred, div,
    prelude::*,
};

use anvil_ui::Theme;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Placement {
    #[default]
    Bottom,
    Top,
    Right,
}

type Builder = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

pub struct Popover {
    trigger: Option<Builder>,
    content: Option<Builder>,
    placement: Placement,
    open: bool,
    trigger_bounds: Bounds<Pixels>,
}

impl Popover {
    /// Create inside `cx.new(|cx| Popover::new(cx).trigger(..).content(..))`.
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            trigger: None,
            content: None,
            placement: Placement::default(),
            open: false,
            trigger_bounds: Bounds::default(),
        }
    }

    pub fn trigger(mut self, f: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
        self.trigger = Some(Rc::new(f));
        self
    }

    pub fn content(mut self, f: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
        self.content = Some(Rc::new(f));
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Initial open state.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn set_open(&mut self, open: bool, cx: &mut Context<Self>) {
        self.open = open;
        cx.notify();
    }

    pub fn is_open(&self) -> bool {
        self.open
    }
}

impl Render for Popover {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let this = cx.entity();

        let trigger = div()
            .id("anvil-popover-trigger")
            .cursor_pointer()
            .on_click(cx.listener(|s, _, _, cx| {
                s.open = !s.open;
                cx.notify();
            }))
            .children(self.trigger.clone().map(|t| t(window, cx)))
            // Records the trigger's bounds each frame for the outside-click check.
            .child({
                let this = this.clone();
                canvas(
                    move |b, _, cx| this.update(cx, |s, _| s.trigger_bounds = b),
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full()
            });

        // ponytail: no arrow, no Escape, no flip when near the window edge
        let popup = self.open.then(|| {
            let bounds = self.trigger_bounds;
            let panel = div()
                .id("anvil-popover-panel")
                .p_3()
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
                        this.update(cx, |s, cx| {
                            s.open = false;
                            cx.notify();
                        });
                    }
                })
                .children(self.content.clone().map(|c| c(window, cx)));
            let panel = match self.placement {
                Placement::Bottom => panel.mt_2(),
                Placement::Top => panel.mb_2(),
                Placement::Right => panel.ml_2(),
            };
            // anchored() grows down-right from its point; Top must grow upward from the trigger's top edge
            let anchor = if self.placement == Placement::Top { gpui::Anchor::BottomLeft } else { gpui::Anchor::TopLeft };
            deferred(anchored().anchor(anchor).snap_to_window().child(panel)).with_priority(100)
        });

        // anchored() is absolutely positioned, so pin it to the trigger's edge
        let holder = div().absolute();
        let holder = match self.placement {
            Placement::Bottom => holder.top(gpui::relative(1.)).left_0(),
            Placement::Top => holder.bottom(gpui::relative(1.)).left_0(),
            Placement::Right => holder.left(gpui::relative(1.)).top_0(),
        };
        div().relative().child(trigger).child(holder.children(popup))
    }
}
