use anvil_ui::date_range;

use anvil_ui::Theme;
use date_range::{DateRangeEvent, DateRangePicker};
use gpui::{
    App, Bounds, Context, Entity, SharedString, Window, WindowBounds, WindowOptions, div, prelude::*,
    px, size,
};
use gpui_platform::application;

struct Demo {
    status: SharedString,
    _picker: Entity<DateRangePicker>,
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
            .child(div().text_xl().child("Date range picker"))
            .child(div().w(px(320.)).child(self._picker.clone()))
            .child(div().text_sm().text_color(theme.muted).child(self.status.clone()))
    }
}

fn main() {
    application().run(|cx: &mut App| {
        anvil_ui::init(cx);
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(760.), px(560.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| {
                cx.new(|cx| {
                    let picker = cx.new(|cx| DateRangePicker::new(cx).label("Dates").placeholder("Pick a date range"));
                    cx.subscribe(&picker, |this: &mut Demo, _, e: &DateRangeEvent, cx| {
                        let DateRangeEvent::Change(a, b) = e;
                        let r = this._picker.read(cx).range();
                        debug_assert_eq!(r, Some((*a, *b)));
                        this.status = format!("Applied: {a} to {b}").into();
                        cx.notify();
                    })
                    .detach();
                    Demo { status: "Nothing applied yet".into(), _picker: picker }
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
