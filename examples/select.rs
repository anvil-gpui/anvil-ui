use anvil_ui::select;

use anvil_ui::Theme;
use gpui::{
    App, Bounds, Context, Entity, SharedString, Window, WindowBounds, WindowOptions, div, prelude::*,
    px, size,
};
use gpui_platform::application;
use select::{Select, SelectEvent, Variant};

struct Demo {
    chosen: SharedString,
    _flat: Entity<Select>,
    _bordered: Entity<Select>,
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("Select"))
            .child(self._flat.clone())
            .child(self._bordered.clone())
            .child(div().text_color(theme.muted).child(self.chosen.clone()))
    }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(420.), px(420.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| {
                let animals = ["Cat", "Dog", "Otter"];
                let flat = cx.new(|cx| Select::new(cx).label("Animal").placeholder("Pick one").options(animals));
                let bordered = cx.new(|cx| {
                    Select::new(cx)
                        .label("Favourite")
                        .placeholder("Pick one")
                        .options(animals)
                        .variant(Variant::Bordered)
                        .selected(Some(1))
                });
                cx.new(|cx| {
                    for s in [&flat, &bordered] {
                        cx.subscribe(s, |this: &mut Demo, s, ev: &SelectEvent, cx| {
                            let SelectEvent::Change(_) = ev;
                            this.chosen = format!("Chose: {}", s.read(cx).selected_label().unwrap()).into();
                            cx.notify();
                        })
                        .detach();
                    }
                    Demo { chosen: "Chose: nothing yet".into(), _flat: flat, _bordered: bordered }
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
