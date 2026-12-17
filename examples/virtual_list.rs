//! VirtualList demo: 100k generated rows, selection readout, jump-to-row button.
use anvil_ui::Theme;
use anvil_ui::virtual_list::{VirtualList, VirtualListEvent};
use gpui::{
    App, Bounds, Context, Entity, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;

const COUNT: usize = 100_000;
const FIRST: [&str; 8] = ["Ada", "Linus", "Grace", "Alan", "Margaret", "Dennis", "Barbara", "Ken"];
const LAST: [&str; 8] = ["Lovelace", "Torvalds", "Hopper", "Turing", "Hamilton", "Ritchie", "Liskov", "Thompson"];

fn name(i: usize) -> String {
    format!("{} {}", FIRST[i % 8], LAST[(i / 8) % 8])
}

fn value(i: usize) -> usize {
    i.wrapping_mul(2_654_435_761) % 10_000
}

struct Demo {
    list: Entity<VirtualList>,
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let readout = match self.list.read(cx).selected_index() {
            Some(i) => format!("Selected #{i}: {} (value {})", name(i), value(i)),
            None => "Nothing selected".to_string(),
        };
        let list = self.list.clone();
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("VirtualList: 100,000 rows"))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_4()
                    .child(
                        div()
                            .id("jump")
                            .px_3()
                            .py_1()
                            .rounded_lg()
                            .cursor_pointer()
                            .bg(theme.primary)
                            .text_color(theme.primary_foreground)
                            .child("Jump to row 50,000")
                            .on_click(move |_, _, cx| {
                                list.update(cx, |l, cx| {
                                    l.scroll_to(50_000, cx);
                                    l.select(50_000, cx);
                                })
                            }),
                    )
                    .child(div().text_color(theme.muted).child(readout)),
            )
            .child(div().flex_1().min_h_0().child(self.list.clone()))
    }
}

fn main() {
    application().run(|cx: &mut App| {
        anvil_ui::init(cx);
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(560.), px(640.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| {
                cx.new(|cx| {
                    let muted = Theme::of(cx).muted;
                    let list = cx.new(|cx| {
                        VirtualList::new(cx, COUNT, move |i, _, _| {
                            div()
                                .w_full()
                                .flex()
                                .gap_3()
                                .child(div().w(px(70.)).text_color(muted).child(format!("#{i}")))
                                .child(div().flex_1().child(name(i)))
                                .child(div().child(format!("{}", value(i))))
                                .into_any_element()
                        })
                    });
                    cx.subscribe(&list, |_, _, _: &VirtualListEvent, cx| cx.notify()).detach();
                    Demo { list }
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
