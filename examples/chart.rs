use anvil_ui::chart;

use anvil_ui::Theme;
use chart::{AreaChart, BarChart, LineChart};
use gpui::{App, Bounds, Context, Window, WindowBounds, WindowOptions, div, hsla, prelude::*, px, size};
use gpui_platform::application;

struct Demo;

fn card(title: &'static str, theme: &Theme, body: impl IntoElement) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .p_4()
        .rounded_xl()
        .bg(theme.surface)
        .border_1()
        .border_color(theme.border)
        .child(div().text_sm().font_weight(gpui::FontWeight::MEDIUM).child(title))
        .child(body)
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx).clone();
        let months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
        let revenue = [42., 48., 51., 49., 63., 70., 68., 82., 91., 88., 104., 120.];
        let costs = [30., 32., 38., 36., 41., 45., 50., 52., 58., 60., 66., 70.];
        let days = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
        let visits = [120., 180., 150., 210., 260., 90., 60.];
        let green = hsla(0.4, 0.7, 0.5, 1.);
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .p_6()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(card(
                "Revenue (k$)",
                &theme,
                AreaChart::new("rev")
                    .data(months.iter().zip(revenue).map(|(m, v)| ((*m).into(), v)).collect())
                    .series("Costs", costs.to_vec(), green),
            ))
            .child(card(
                "Weekly visits",
                &theme,
                BarChart::new("bars").height(px(160.)).data(days.iter().zip(visits).map(|(m, v)| ((*m).into(), v)).collect()),
            ))
            .child(card(
                "Sign-ups",
                &theme,
                LineChart::new("line")
                    .height(px(160.))
                    .show_dots(true)
                    .data(days.iter().zip([3., 9., 6., 12., 10., 15., 14.]).map(|(m, v)| ((*m).into(), v)).collect()),
            ))
    }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(720.), px(900.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| cx.new(|_| Demo),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
