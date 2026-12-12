use anvil_ui::listbox;

use anvil_ui::Theme;
use gpui::{App, Bounds, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px, size};
use gpui_platform::application;
use listbox::{Color, Listbox, Selection, Variant};

struct Demo {
    single: usize,
    multi: Vec<usize>,
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let variants = [
            ("Flat", Variant::Flat, Color::Default),
            ("Solid", Variant::Solid, Color::Primary),
            ("Bordered", Variant::Bordered, Color::Primary),
            ("Light", Variant::Light, Color::Danger),
        ];
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("Listbox"))
            .child(
                div()
                    .flex()
                    .gap_4()
                    .child(
                        Listbox::new("single")
                            .bordered_container(true)
                            .selection(Selection::Single)
                            .selected([self.single])
                            .color(Color::Primary)
                            .disabled_items([3])
                            .item_with_description("New file", "Create a new file")
                            .item_with_description("Copy link", "Copy the link to clipboard")
                            .item("Edit file")
                            .item("Delete file")
                            .on_action(cx.listener(|this, i: &usize, _, cx| {
                                this.single = *i;
                                cx.notify();
                            })),
                    )
                    .child(
                        Listbox::new("multi")
                            .bordered_container(true)
                            .selection(Selection::Multiple)
                            .selected(self.multi.clone())
                            .color(Color::Primary)
                            .section("Actions")
                            .item("New")
                            .item("Open")
                            .section("Danger zone")
                            .item("Delete")
                            .item("Archive")
                            .on_action(cx.listener(|this, i: &usize, _, cx| {
                                match this.multi.iter().position(|x| x == i) {
                                    Some(p) => drop(this.multi.remove(p)),
                                    None => this.multi.push(*i),
                                }
                                cx.notify();
                            })),
                    ),
            )
            .child(div().flex().gap_4().children(variants.into_iter().map(|(name, v, c)| {
                Listbox::new(name)
                    .variant(v)
                    .color(c)
                    .selection(Selection::Single)
                    .selected([0])
                    .item(name)
                    .item("Second")
            })))
    }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(640.), px(560.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| cx.new(|_| Demo { single: 0, multi: vec![1] }),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
