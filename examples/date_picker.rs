use anvil_ui::date_picker;

use anvil_ui::Theme;
use date_picker::{Calendar, Date, DatePicker, DatePickerEvent, Variant};
use gpui::{
    App, Bounds, Context, Entity, SharedString, Window, WindowBounds, WindowOptions, div, prelude::*,
    px, size,
};
use gpui_platform::application;

struct Demo {
    chosen: SharedString,
    cal_month: (i32, u8),
    cal_sel: Option<Date>,
    _a: Entity<DatePicker>,
    _b: Entity<DatePicker>,
    _c: Entity<DatePicker>,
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
            .child(div().text_xl().child("DatePicker"))
            .child(div().flex().gap_4().child(self._a.clone()).child(self._b.clone()).child(self._c.clone()))
            .child(div().text_sm().text_color(theme.muted).child(self.chosen.clone()))
            .child(
                Calendar::new("standalone")
                    .month(self.cal_month.0, self.cal_month.1)
                    .selected(self.cal_sel)
                    .today(Some(Date::new(2026, 12, 13)))
                    .on_select(cx.listener(|this, d: &Date, _, cx| {
                        this.cal_sel = Some(*d);
                        cx.notify();
                    }))
                    .on_month_change(cx.listener(|this, m: &(i32, u8), _, cx| {
                        this.cal_month = *m;
                        cx.notify();
                    })),
            )
    }
}

fn main() {
    date_picker::check();
    application().run(|cx: &mut App| {
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(620.), px(560.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| {
                let a = cx.new(|cx| {
                    DatePicker::new(cx)
                        .label("Start date")
                        .placeholder("Pick a date")
                        .selected(Some(Date::new(2026, 12, 13)))
                        .today(Some(Date::new(2026, 12, 13)))
                });
                let b = cx.new(|cx| {
                    DatePicker::new(cx)
                        .label("End date")
                        .placeholder("Pick a date")
                        .variant(Variant::Bordered)
                        .today(Some(Date::new(2026, 12, 13)))
                });
                let c = cx.new(|cx| DatePicker::new(cx).label("Disabled").placeholder("n/a").variant(Variant::Faded).disabled(true));
                c.update(cx, |c, cx| c.set_value(Some(Date::new(2024, 2, 29)), cx));
                cx.new(|cx| {
                    for p in [&a, &b] {
                        cx.subscribe(p, |this: &mut Demo, _, ev: &DatePickerEvent, cx| {
                            let DatePickerEvent::Change(d) = ev;
                            this.chosen = format!("Chosen: {d} (picker holds {:?})", this._a.read(cx).date().map(|d| d.to_string())).into();
                            cx.notify();
                        })
                        .detach();
                    }
                    Demo { chosen: "Chosen: none".into(), cal_month: (2026, 12), cal_sel: None, _a: a, _b: b, _c: c }
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
