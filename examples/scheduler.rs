use anvil_ui::scheduler;

use anvil_ui::Theme;
use anvil_ui::chip::Color;
use anvil_ui::date_picker::Date;
use anvil_ui::date_range::add_days;
use gpui::{App, Bounds, Context, Entity, Window, WindowBounds, WindowOptions, div, prelude::*, px, size};
use gpui_platform::application;
use scheduler::{Event, Scheduler, SchedulerEvent};

struct Demo {
    sched: Entity<Scheduler>,
    text: String,
    next: usize,
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_3()
            .p_6()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().flex_1().min_h_0().child(self.sched.clone()))
            .child(div().text_sm().text_color(theme.muted).child(self.text.clone()))
    }
}

fn ev(id: &str, title: &str, day: Date, start: u16, end: u16, color: Color) -> Event {
    Event { id: id.to_string().into(), title: title.to_string().into(), day, start, end, color }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(1100.), px(760.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| {
                let monday = Date::new(2026, 12, 7);
                let d = |n| add_days(monday, n);
                let mut events: Vec<Event> =
                    (0..5).map(|i| ev(&format!("standup{i}"), "Standup", d(i), 9 * 60 + 30, 10 * 60, Color::Default)).collect();
                events.extend([
                    ev("design", "Design review", d(1), 13 * 60, 15 * 60, Color::Primary),
                    ev("sync", "Roadmap sync", d(2), 11 * 60, 12 * 60 + 30, Color::Primary),
                    ev("oncall", "Incident handoff", d(2), 12 * 60, 13 * 60, Color::Danger),
                    ev("lunch", "Lunch", d(3), 12 * 60, 13 * 60, Color::Default),
                    ev("one", "1:1 with Sam", d(4), 14 * 60, 14 * 60 + 30, Color::Primary),
                ]);
                let sched = cx.new(|cx| {
                    Scheduler::new(cx).week_of(monday).events(events).hours(8..20).slot_minutes(30).now(d(1), 10 * 60 + 15)
                });
                cx.new(|cx| {
                    cx.subscribe(&sched, |this: &mut Demo, s, e: &SchedulerEvent, cx| {
                        this.text = match e {
                            SchedulerEvent::Moved(id, day, a, b) => format!("Moved {id} to {}/{} {a}-{b}", day.month, day.day),
                            SchedulerEvent::Resized(id, end) => format!("Resized {id}, ends at minute {end}"),
                            SchedulerEvent::Selected(id) => format!("Selected {id}"),
                            SchedulerEvent::Created(day, a, b) => {
                                this.next += 1;
                                let id = format!("new{}", this.next);
                                s.update(cx, |s, cx| {
                                    s.push_event(Event { id: id.clone().into(), title: "New event".into(), day: *day, start: *a, end: *b, color: Color::Primary }, cx)
                                });
                                format!("Created {id} on {}/{} {a}-{b}", day.month, day.day)
                            }
                        };
                        cx.notify();
                    })
                    .detach();
                    Demo { sched, text: "Drag to create, drag a block to move, drag its bottom edge to resize.".into(), next: 0 }
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
