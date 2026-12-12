use anvil_ui::accordion;

use accordion::{Accordion, Variant};
use anvil_ui::Theme;
use gpui::{App, Bounds, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px, size};
use gpui_platform::application;

struct Demo {
    light: Vec<usize>,
    splitted: Vec<usize>,
}

fn toggle(v: &mut Vec<usize>, i: usize, single: bool) {
    if let Some(p) = v.iter().position(|&x| x == i) {
        v.remove(p);
    } else {
        if single {
            v.clear();
        }
        v.push(i);
    }
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_6()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("Accordion"))
            .child(
                Accordion::new("light")
                    .variant(Variant::Light)
                    .expanded(self.light.clone())
                    .item("Anchor", "A point where the ship holds fast.")
                    .item_with_subtitle("Rudder", "Steering", "Turns the vessel.")
                    .item("Sail", "Catches the wind.")
                    .on_toggle(cx.listener(|this, i: &usize, _, cx| {
                        toggle(&mut this.light, *i, true);
                        cx.notify();
                    })),
            )
            .child(
                Accordion::new("splitted")
                    .variant(Variant::Splitted)
                    .expanded(self.splitted.clone())
                    .item("Anchor", "A point where the ship holds fast.")
                    .item("Rudder", "Turns the vessel.")
                    .item("Sail", "Catches the wind.")
                    .on_toggle(cx.listener(|this, i: &usize, _, cx| {
                        toggle(&mut this.splitted, *i, false);
                        cx.notify();
                    })),
            )
            .child(
                Accordion::new("shadow")
                    .variant(Variant::Shadow)
                    .expanded([0])
                    .item("Shadow", "Surface card with shadow."),
            )
            .child(
                Accordion::new("bordered")
                    .variant(Variant::Bordered)
                    .expanded([0])
                    .item("Bordered", "Two pixel border."),
            )
    }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(520.), px(760.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| cx.new(|_| Demo { light: vec![0], splitted: vec![0, 2] }),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
