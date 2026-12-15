//! TimePicker demo: 24h, 12h with seconds, and a bounded opening-hours field.
use anvil_ui::Theme;
use anvil_ui::time_picker::{Time, TimePicker, TimePickerEvent};
use gpui::{
    App, Bounds, Context, Entity, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;

struct Demo {
    meeting: Entity<TimePicker>,
    alarm: Entity<TimePicker>,
    hours: Entity<TimePicker>,
}

fn readout(t: Option<Time>, seconds: bool) -> String {
    match t {
        None => "incomplete".into(),
        Some(t) if seconds => t.to_string(),
        Some(t) => format!("{:02}:{:02}", t.hour, t.minute),
    }
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let muted = theme.muted;
        let field = |p: &Entity<TimePicker>, seconds: bool, note: &'static str| {
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(p.clone())
                .child(div().text_sm().text_color(muted).child(format!("value: {} {note}", readout(p.read(cx).value(), seconds))))
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_5()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("TimePicker"))
            .child(field(&self.meeting, false, "(24h, 5 min step)"))
            .child(field(&self.alarm, true, "(12h)"))
            .child(field(&self.hours, false, "(bounded 09:00-17:00)"))
    }
}

fn main() {
    application().run(|cx: &mut App| {
        anvil_ui::init(cx);
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(480.), px(520.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| {
                cx.new(|cx| {
                    let meeting = cx.new(|cx| TimePicker::new(cx).label("Meeting start"));
                    let alarm = cx.new(|cx| {
                        TimePicker::new(cx)
                            .label("Alarm")
                            .hour12(true)
                            .with_seconds(true)
                            .default_value(Some(Time::new(7, 30, 0)))
                    });
                    let hours = cx.new(|cx| {
                        TimePicker::new(cx)
                            .label("Opening hours")
                            .minute_step(15)
                            .min(Time::new(9, 0, 0))
                            .max(Time::new(17, 0, 0))
                            .default_value(Some(Time::new(8, 0, 0)))
                    });
                    for p in [&meeting, &alarm, &hours] {
                        cx.subscribe(p, |_, _, _: &TimePickerEvent, cx| cx.notify()).detach();
                    }
                    Demo { meeting, alarm, hours }
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
