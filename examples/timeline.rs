//! Timeline demo: release activity feed, plus a right-aligned reverse-active build log.
use anvil_ui::timeline::{Timeline, TimelineItem};
use anvil_ui::Theme;
use gpui::{
    App, Bounds, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;

struct Demo;

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let card = div()
            .p_2()
            .rounded_md()
            .border_1()
            .border_color(theme.border)
            .bg(theme.surface)
            .text_xs()
            .child("anvil-ui v0.4.0 - 12 new components, 3 breaking changes");
        let releases = Timeline::new()
            .active(2)
            .item(TimelineItem::new("Branch created").description("feature/timeline from main").time("2 hours ago").bullet("1"))
            .item(TimelineItem::new("Commits pushed").description("You pushed 23 commits").time("52 minutes ago").bullet("2"))
            .item(TimelineItem::new("Pull request opened").description("Merged after 2 approvals").time("34 minutes ago").bullet("✓").body(card))
            .item(TimelineItem::new("Release scheduled").description("Waiting for CI on main").time("Pending"));
        let builds = Timeline::new()
            .active(1)
            .reverse_active(true)
            .align_right(true)
            .bullet_size(16.)
            .item(TimelineItem::new("Deploy to production").time("queued"))
            .item(TimelineItem::new("Run tests").description("212 passed").time("1m 40s"))
            .item(TimelineItem::new("Compile").description("release profile").time("3m 05s"));
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_5()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("Timeline"))
            .child(releases)
            .child(div().text_lg().child("Pipeline (right-aligned, reverse active)"))
            .child(builds)
    }
}

fn main() {
    application().run(|cx: &mut App| {
        anvil_ui::init(cx);
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(560.), px(760.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| cx.new(|_| Demo),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
