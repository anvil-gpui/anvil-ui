//! Segmented demo: period picker with readout, full-width primary control, small list/grid toggle.
use anvil_ui::Theme;
use anvil_ui::segmented::{Color, Segmented, SegmentedEvent, Size};
use gpui::{
    App, Bounds, Context, Entity, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;

struct Demo {
    period: Entity<Segmented>,
    mode: Entity<Segmented>,
    view: Entity<Segmented>,
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let periods = ["Day", "Week", "Month", "Year"];
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_5()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("Segmented"))
            .child(self.period.clone())
            .child(format!("Showing: {}", periods[self.period.read(cx).index()]))
            .child(self.mode.clone())
            .child(self.view.clone())
    }
}

fn main() {
    application().run(|cx: &mut App| {
        anvil_ui::init(cx);
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(520.), px(420.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| {
                cx.new(|cx| {
                    let period = cx.new(|cx| {
                        Segmented::new(cx).item("Day").item("Week").item("Month").item("Year").selected(1)
                    });
                    cx.subscribe(&period, |_, _, _: &SegmentedEvent, cx| cx.notify()).detach();
                    Demo {
                        period,
                        mode: cx.new(|cx| {
                            Segmented::new(cx)
                                .item("Preview")
                                .item("Code")
                                .item_disabled("Export")
                                .full_width(true)
                                .color(Color::Primary)
                        }),
                        view: cx.new(|cx| Segmented::new(cx).item("List").item("Grid").size(Size::Sm)),
                    }
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
