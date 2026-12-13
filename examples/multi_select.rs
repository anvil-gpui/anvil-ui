use anvil_ui::multi_select;

use anvil_ui::Theme;
use gpui::{
    App, Bounds, Context, Entity, SharedString, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;
use multi_select::{MultiSelect, MultiSelectEvent};

struct Demo {
    stack: Vec<SharedString>,
    limited: Vec<SharedString>,
    a: Entity<MultiSelect>,
    b: Entity<MultiSelect>,
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let join = |v: &[SharedString]| v.iter().map(|s| s.as_ref()).collect::<Vec<_>>().join(", ");
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("Multi-select"))
            .child(self.a.clone())
            .child(self.b.clone())
            .child(
                div()
                    .text_sm()
                    .text_color(theme.muted)
                    .child(format!("Stack: [{}]   Limited: [{}]", join(&self.stack), join(&self.limited))),
            )
    }
}

fn main() {
    application().run(|cx: &mut App| {
        anvil_ui::init(cx);
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(480.), px(560.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| {
                cx.new(|cx| {
                    let a = cx.new(|cx| {
                        MultiSelect::new(cx)
                            .label("Tech stack")
                            .placeholder("Search or add")
                            .options([
                                "Rust", "GPUI", "Go", "Python", "TypeScript", "Zig", "C", "C++", "Swift", "Kotlin",
                                "Elixir", "Docker", "Postgres", "Redis", "Linux",
                            ])
                            .selected(["Rust", "GPUI"])
                            .creatable(true)
                    });
                    let b = cx.new(|cx| {
                        MultiSelect::new(cx)
                            .label("Pick up to 3")
                            .placeholder("Fruit")
                            .options(["Apple", "Banana", "Cherry", "Date", "Elderberry", "Fig"])
                            .max_selected(Some(3))
                    });
                    cx.subscribe(&a, |this: &mut Demo, _, e: &MultiSelectEvent, cx| {
                        let MultiSelectEvent::Change(v) = e;
                        this.stack = v.clone();
                        cx.notify();
                    })
                    .detach();
                    cx.subscribe(&b, |this: &mut Demo, _, e: &MultiSelectEvent, cx| {
                        let MultiSelectEvent::Change(v) = e;
                        this.limited = v.clone();
                        cx.notify();
                    })
                    .detach();
                    let stack = a.read(cx).values().to_vec();
                    Demo { stack, limited: Vec::new(), a, b }
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
