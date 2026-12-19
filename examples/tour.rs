//! Tour demo: a fake app (sidebar, toolbar button, card) with a four-step tour that starts on launch.
use anvil_ui::tour::{Side, Tour, TourStep};
use anvil_ui::{Button, Theme};
use gpui::{
    App, Bounds, Context, Entity, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;

struct Demo {
    tour: Entity<Tour>,
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let tour = self.tour.read(cx);
        let sidebar = div().w(px(200.)).h_full().p_4().flex().flex_col().gap_2().bg(theme.surface).border_r_1().border_color(theme.border)
            .child(div().font_weight(gpui::FontWeight::SEMIBOLD).child("Workspace"))
            .children(["Inbox", "Projects", "Reports"].map(|s| div().text_sm().text_color(theme.muted).child(s)));
        let tour_entity = self.tour.clone();
        div()
            .size_full()
            .flex()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(tour.target("sidebar", sidebar).h_full())
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap_6()
                    .p_6()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(div().text_xl().child("Dashboard"))
                            .child(
                                div()
                                    .flex()
                                    .gap_2()
                                    .child(Button::new("start", "Start tour").on_click(move |_, w, cx| {
                                        tour_entity.update(cx, |t, cx| t.start(w, cx))
                                    }))
                                    .child(tour.target("share", Button::new("share", "Share").color(anvil_ui::button::Color::Primary))),
                            ),
                    )
                    .child(tour.target(
                        "card",
                        div().w(px(360.)).p_4().rounded_xl().bg(theme.surface).border_1().border_color(theme.border)
                            .child(div().font_weight(gpui::FontWeight::SEMIBOLD).child("Weekly revenue"))
                            .child(div().text_sm().text_color(theme.muted).child("Up 12% on last week.")),
                    )),
            )
            .child(self.tour.clone())
    }
}

fn main() {
    application().run(|cx: &mut App| {
        anvil_ui::init(cx);
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(900.), px(600.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |window, cx| {
                let tour = cx.new(|cx| {
                    Tour::new(cx)
                        .step(TourStep::new("sidebar", "Navigation", "Jump between your inbox, projects and reports here.").side(Side::Right))
                        .step(TourStep::new("share", "Share", "Invite teammates to this dashboard.").side(Side::Bottom))
                        .step(TourStep::new("card", "Your numbers", "Cards summarise the metrics you care about."))
                        .step(TourStep::centered("You're all set", "Press the Start tour button any time to see this again."))
                });
                tour.update(cx, |t, cx| t.start(window, cx));
                cx.new(|_| Demo { tour })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
