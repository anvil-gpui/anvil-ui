//! Gantt demo: small project plan with milestones and dependencies, plus a selection readout.
use anvil_ui::Theme;
use anvil_ui::date_picker::Date;
use anvil_ui::date_range::add_days;
use anvil_ui::gantt::{Gantt, GanttEvent, GanttTask};
use gpui::{
    App, Bounds, Context, Entity, SharedString, Window, WindowBounds, WindowOptions, div, prelude::*, px, rgb,
    size,
};
use gpui_platform::application;

struct Demo {
    gantt: Entity<Gantt>,
    note: SharedString,
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("Gantt"))
            .child(self.gantt.clone())
            .child(div().text_sm().text_color(theme.muted).child(self.note.clone()))
    }
}

fn main() {
    application().run(|cx: &mut App| {
        anvil_ui::init(cx);
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(1000.), px(520.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| {
                cx.new(|cx| {
                    let t0 = add_days(Date::today(), -6);
                    let d = |n: i32| add_days(t0, n);
                    let gantt = cx.new(|cx| {
                        Gantt::new(cx).col_width(30.).tasks([
                            GanttTask::new("research", "Research", d(0), d(4)).progress(1.),
                            GanttTask::new("design", "Design", d(5), d(11)).progress(0.8).depends_on("research"),
                            GanttTask::milestone("m1", "Design sign-off", d(12)).color(rgb(0xf5a524)).depends_on("design"),
                            GanttTask::new("build", "Build", d(13), d(24)).progress(0.45).depends_on("m1"),
                            GanttTask::new("docs", "Docs", d(15), d(21)).progress(0.2).color(rgb(0x17c964)),
                            GanttTask::new("qa", "QA", d(25), d(30)).depends_on("build").color(rgb(0x7828c8)),
                            GanttTask::new("polish", "Polish", d(25), d(29)).depends_on("build").color(rgb(0x06b7db)),
                            GanttTask::milestone("m2", "Launch", d(32)).color(rgb(0xf31260)).depends_on("qa"),
                        ])
                    });
                    cx.subscribe(&gantt, |this: &mut Demo, g, ev: &GanttEvent, cx| {
                        this.note = match ev {
                            GanttEvent::Selected(_) => {
                                let t = g.read(cx).selected().cloned();
                                t.map_or("".into(), |t| {
                                    format!("Selected: {} ({} to {}, {:.0}% done)", t.name, t.start, t.end, t.progress * 100.)
                                        .into()
                                })
                            }
                            GanttEvent::Moved { id, start, end } => format!("Moved {id}: {start} to {end}").into(),
                        };
                        cx.notify();
                    })
                    .detach();
                    Demo { gantt, note: "Click a bar to select it; drag to move by whole days.".into() }
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
