use anvil_ui::pagination;

use anvil_ui::Theme;
use gpui::{
    App, Bounds, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;
use pagination::{Color, Item, Pagination, Size, Variant};

struct Demo {
    page: usize,
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let rows = [
            ("pg-flat", Variant::Flat, Color::Primary, Size::Md),
            ("pg-bordered", Variant::Bordered, Color::Danger, Size::Sm),
            ("pg-light", Variant::Light, Color::Default, Size::Lg),
        ];
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child(format!("Pagination (page {})", self.page)))
            .children(rows.into_iter().map(|(id, variant, color, size)| {
                Pagination::new(id)
                    .total(20)
                    .page(self.page)
                    .variant(variant)
                    .color(color)
                    .size(size)
                    .on_change(cx.listener(|this, p: &usize, _, cx| {
                        this.page = *p;
                        cx.notify();
                    }))
            }))
            .child(Pagination::new("pg-wide").total(20).page(self.page).siblings(2).boundaries(2).controls(false))
            .child(Pagination::new("pg-disabled").total(20).page(self.page).disabled(true))
    }
}

fn main() {
    use Item::{Gap, Page};
    assert_eq!(
        pagination::items(10, 5, 1, 1),
        [Page(1), Gap, Page(4), Page(5), Page(6), Gap, Page(10)]
    );
    assert_eq!(pagination::items(5, 3, 1, 1), [Page(1), Page(2), Page(3), Page(4), Page(5)]);

    application().run(|cx: &mut App| {
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(640.), px(360.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Demo { page: 5 }),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
