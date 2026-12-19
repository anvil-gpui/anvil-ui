//! Donut demo: donut with centre total and right legend, full pie with bottom legend, and the empty state.
use anvil_ui::Theme;
use anvil_ui::donut::{DonutChart, Legend};
use gpui::{
    App, Bounds, Context, Entity, SharedString, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;

struct Demo {
    donut: Entity<DonutChart>,
    pie: Entity<DonutChart>,
    empty: Entity<DonutChart>,
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        div()
            .size_full()
            .flex()
            .flex_row()
            .flex_wrap()
            .gap_8()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(self.donut.clone())
            .child(self.pie.clone())
            .child(self.empty.clone())
    }
}

fn traffic() -> Vec<(SharedString, f32)> {
    vec![
        ("Direct".into(), 4210.),
        ("Organic search".into(), 3120.),
        ("Referral from a partner with a very long name".into(), 1480.),
        ("Social".into(), 960.),
        ("Email".into(), 530.),
    ]
}

fn main() {
    application().run(|cx: &mut App| {
        anvil_ui::init(cx);
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(960.), px(600.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| {
                cx.new(|cx| Demo {
                    donut: cx.new(|cx| {
                        DonutChart::new(cx).data(traffic()).size(px(240.)).center("10,300", "Visitors")
                    }),
                    pie: cx.new(|cx| {
                        DonutChart::new(cx)
                            .data(vec![("Won".into(), 62.), ("Lost".into(), 25.), ("Open".into(), 13.)])
                            .thickness(1.)
                            .size(px(200.))
                            .legend(Legend::Bottom)
                            .format(|v| format!("{v:.0} deals"))
                    }),
                    empty: cx.new(|cx| DonutChart::new(cx).size(px(160.))),
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
