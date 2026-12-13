use anvil_ui::resizable;

use anvil_ui::Theme;
use std::{cell::RefCell, rc::Rc};

use gpui::{
    App, Bounds, Context, Entity, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;
use resizable::{Panel, PanelGroup, PanelGroupEvent};

type Shared = Rc<RefCell<Vec<f32>>>;

/// A labelled surface box showing panel `i`'s size from `sizes` (kept current by the Resize event).
fn pane(label: &'static str, sizes: Shared, i: usize) -> Panel {
    Panel::new(move |_, cx| {
        let theme = Theme::of(cx);
        let pct = sizes.borrow().get(i).copied().unwrap_or(0.);
        div()
            .size_full()
            .bg(theme.surface)
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .text_color(theme.foreground)
            .child(label)
            .child(div().text_sm().text_color(theme.muted).child(format!("{pct:.1}%")))
            .into_any_element()
    })
}

struct Demo {
    outer: Entity<PanelGroup>,
}

impl Demo {
    fn new(cx: &mut Context<Self>) -> Self {
        let (os, is): (Shared, Shared) = (Rc::new(RefCell::new(vec![20., 60., 20.])), Rc::new(RefCell::new(vec![70., 30.])));
        let inner = cx.new(|cx| {
            PanelGroup::new(cx)
                .vertical()
                .with_handle(true)
                .panel(pane("Editor", is.clone(), 0).default_size(70.).min_size(20.))
                .panel(pane("Terminal", is.clone(), 1).default_size(30.).min_size(10.))
        });
        let inner_el = inner.clone();
        let outer = cx.new(|cx| {
            PanelGroup::new(cx)
                .horizontal()
                .with_handle(true)
                .panel(pane("Sidebar", os.clone(), 0).default_size(20.).min_size(10.).max_size(40.))
                .panel(Panel::new(move |_, _| inner_el.clone().into_any_element()).default_size(60.))
                .panel(pane("Inspector", os.clone(), 2).default_size(20.).min_size(10.))
        });
        for (g, s) in [(&inner, is), (&outer, os)] {
            *s.borrow_mut() = g.read(cx).sizes().to_vec();
            cx.subscribe(g, move |_, _, e: &PanelGroupEvent, cx| {
                let PanelGroupEvent::Resize(v) = e;
                *s.borrow_mut() = v.clone();
                cx.notify();
            })
            .detach();
        }
        Self { outer }
    }
}

impl Render for Demo {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        div()
            .size_full()
            .p_4()
            .bg(theme.background)
            .child(div().size_full().rounded_lg().border_1().border_color(theme.border).overflow_hidden().child(self.outer.clone()))
    }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(900.), px(560.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| cx.new(Demo::new),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
