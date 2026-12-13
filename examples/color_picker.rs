use anvil_ui::color_picker;

use anvil_ui::Theme;
use color_picker::{ColorPicker, ColorPickerEvent, hsla_to_hsv, parse_hex, to_hex};
use gpui::{
    App, Bounds, Context, Entity, Hsla, Window, WindowBounds, WindowOptions, div, prelude::*, px,
    size,
};
use gpui_platform::application;

struct Demo {
    picker: Entity<ColorPicker>,
    color: Hsla,
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        div()
            .size_full()
            .flex()
            .items_start()
            .gap_6()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(self.picker.clone())
            .child(
                div()
                    .flex_1()
                    .h(px(240.))
                    .rounded_xl()
                    .bg(self.color)
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xl()
                    .text_color(if hsla_to_hsv(self.color).2 > 0.6 { gpui::black() } else { gpui::white() })
                    .child(to_hex(self.color)),
            )
    }
}

fn main() {
    application().run(|cx: &mut App| {
        anvil_ui::init(cx);
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(620.), px(380.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| {
                cx.new(|cx| {
                    let start = parse_hex("#3b82f6").unwrap();
                    let picker = cx.new(|cx| {
                        ColorPicker::new(cx).value(start).swatches(
                            ["#ef4444", "#f97316", "#eab308", "#22c55e", "#3b82f6", "#a855f7", "#ec4899"]
                                .map(|h| parse_hex(h).unwrap()),
                        )
                    });
                    cx.subscribe(&picker, |this: &mut Demo, _, e: &ColorPickerEvent, cx| {
                        let ColorPickerEvent::Change(c) = e;
                        this.color = *c;
                        cx.notify();
                    })
                    .detach();
                    Demo { picker, color: start }
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
