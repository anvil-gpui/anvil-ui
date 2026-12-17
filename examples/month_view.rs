//! MonthView demo: June 2025 with sample events and a selected-day readout.
use anvil_ui::Theme;
use anvil_ui::chip::Color;
use anvil_ui::date_picker::Date;
use anvil_ui::month_view::{MonthEvent, MonthView, MonthViewEvent, WeekStart};
use gpui::{
    App, Bounds, Context, Entity, SharedString, Window, WindowBounds, WindowOptions, div,
    prelude::*, px, size,
};
use gpui_platform::application;

struct Demo {
    month: Entity<MonthView>,
    last: SharedString,
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let sel = self.month.read(cx).selected_day().map_or("none".to_string(), |d| d.to_string());
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_3()
            .p_6()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_sm().text_color(theme.muted).child(format!("Selected: {sel}  |  Last: {}", self.last)))
            .child(div().flex_1().min_h_0().child(self.month.clone()))
    }
}

fn main() {
    application().run(|cx: &mut App| {
        anvil_ui::init(cx);
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(980.), px(720.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| {
                cx.new(|cx| {
                    let d = |day| Date::new(2025, 6, day);
                    let events = vec![
                        MonthEvent::new("1", "Sprint planning", d(2)).color(Color::Primary),
                        MonthEvent::new("2", "Design review", d(5)),
                        MonthEvent::new("3", "Release v1.2", d(12)).color(Color::Danger),
                        MonthEvent::new("4", "Standup", d(12)),
                        MonthEvent::new("5", "1:1 with Sam", d(12)).color(Color::Primary),
                        MonthEvent::new("6", "Team lunch", d(12)),
                        MonthEvent::new("7", "Retro", d(20)).color(Color::Primary),
                        MonthEvent::new("8", "Offsite", d(27)).color(Color::Danger),
                    ];
                    let month = cx.new(|cx| {
                        MonthView::new(cx)
                            .month(2025, 6)
                            .today(Some(d(10)))
                            .week_start(WeekStart::Monday)
                            .selected(Some(d(12)))
                            .events(events)
                    });
                    cx.subscribe(&month, |s: &mut Demo, _, e: &MonthViewEvent, cx| {
                        s.last = match e {
                            MonthViewEvent::DaySelected(d) => format!("day {d}"),
                            MonthViewEvent::EventClicked(id) => format!("event {id}"),
                            MonthViewEvent::MonthChanged(y, m) => format!("month {y}-{m:02}"),
                        }
                        .into();
                        cx.notify();
                    })
                    .detach();
                    Demo { month, last: "-".into() }
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
