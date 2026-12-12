#[path = "../src/tabs.rs"]
mod tabs;

use anvil_ui::Theme;
use gpui::{
    App, Bounds, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;
use tabs::{Color, Size, Tabs, Variant};

struct Demo {
    sel: [usize; 6],
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let rows = [
            (Variant::Solid, Color::Default, Size::Md, false, false),
            (Variant::Solid, Color::Primary, Size::Md, false, false),
            (Variant::Bordered, Color::Primary, Size::Md, false, false),
            (Variant::Light, Color::Danger, Size::Sm, false, false),
            (Variant::Underlined, Color::Primary, Size::Lg, true, false),
            (Variant::Solid, Color::Default, Size::Md, false, true),
        ];
        let panel = ["Photos: 24 items.", "Music: 112 tracks.", "Videos: 7 clips."][self.sel[0]];
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("Tabs"))
            .children(rows.into_iter().enumerate().map(|(i, (v, c, s, full, dis))| {
                let mut row = div().flex().flex_col().gap_2().child(
                    Tabs::new(("tabs", i))
                        .tab("Photos")
                        .tab("Music")
                        .tab("Videos")
                        .variant(v)
                        .color(c)
                        .size(s)
                        .full_width(full)
                        .disabled(dis)
                        .selected(self.sel[i])
                        .on_change(cx.listener(move |this, n: &usize, _, cx| {
                            this.sel[i] = *n;
                            cx.notify();
                        })),
                );
                if i == 0 {
                    row = row.child(div().p_3().text_sm().text_color(theme.muted).child(panel));
                }
                row
            }))
    }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(480.), px(520.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Demo { sel: [0; 6] }),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
