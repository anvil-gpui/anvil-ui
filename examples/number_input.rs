//! NumberInput demo: quantity (0-99) and a 2-decimal price with a live readout.
use anvil_ui::number_input::{NumberInput, NumberInputEvent};
use anvil_ui::{Input, Theme};
use gpui::{
    App, Bounds, Context, Entity, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;

struct Demo {
    qty: Entity<NumberInput>,
    price: Entity<NumberInput>,
    log: Vec<String>,
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let (q, p) = (self.qty.read(cx).value(), self.price.read(cx).value());
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_5()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("NumberInput"))
            .child(div().w(px(260.)).child(self.qty.clone()))
            .child(div().w(px(260.)).child(self.price.clone()))
            .child(div().text_color(theme.muted).child(format!("quantity = {q:?}, price = {p:?}")))
            .child(div().text_sm().text_color(theme.muted).child(self.log.join("\n")))
    }
}

fn main() {
    application().run(|cx: &mut App| {
        anvil_ui::init(cx);
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(480.), px(420.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| {
                cx.new(|cx| {
                    let qty_in = cx.new(|cx| Input::new(cx).label("Quantity").placeholder("0-99"));
                    let qty = cx.new(|_| NumberInput::new(qty_in).min(0.).max(99.));
                    qty.update(cx, |n, cx| n.set_value(Some(1.), cx));
                    // ponytail: no prefix slot on Input, so the currency goes in the label
                    let price_in = cx.new(|cx| Input::new(cx).label("Price ($)").placeholder("0.00"));
                    let price = cx.new(|_| NumberInput::new(price_in).min(0.).step(0.5).precision(2));
                    for (name, n) in [("quantity", &qty), ("price", &price)] {
                        cx.subscribe(n, move |this: &mut Demo, _, e: &NumberInputEvent, cx| {
                            let NumberInputEvent::Change(v) = e;
                            this.log.push(format!("{name} changed: {v:?}"));
                            this.log.drain(..this.log.len().saturating_sub(5));
                            cx.notify();
                        })
                        .detach();
                    }
                    Demo { qty, price, log: vec![] }
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
