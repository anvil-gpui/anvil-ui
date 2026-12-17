//! Input demo: start/end adornments ("https://" prefix, "kg" suffix) and a plain field.
use anvil_ui::{Input, Theme};
use gpui::{
    App, Bounds, Context, Entity, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;

struct Demo {
    fields: Vec<Entity<Input>>,
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_5()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("Input"))
            .children(self.fields.iter().map(|f| div().w(px(320.)).child(f.clone())))
    }
}

fn main() {
    application().run(|cx: &mut App| {
        anvil_ui::init(cx);
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(480.), px(420.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| {
                cx.new(|cx| Demo {
                    fields: vec![
                        cx.new(|cx| Input::new(cx).label("Name").placeholder("Ada Lovelace")),
                        cx.new(|cx| Input::new(cx).label("Website").placeholder("example.com").start_content("https://")),
                        cx.new(|cx| Input::new(cx).label("Weight").placeholder("0").end_content("kg")),
                    ],
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
