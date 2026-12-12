use anvil_ui::textarea;

use anvil_ui::Theme;
use gpui::{App, Bounds, Context, Entity, Window, WindowBounds, WindowOptions, div, prelude::*, px, size};
use gpui_platform::application;
use textarea::{Textarea, TextareaEvent, Variant};

struct Demo {
    bio: Entity<Textarea>,
    notes: Entity<Textarea>,
    count: usize,
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("Textarea"))
            .child(self.bio.clone())
            .child(div().text_xs().text_color(theme.muted).child(format!("{} characters", self.count)))
            .child(self.notes.clone())
    }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.set_global(Theme::dark());
        textarea::bind_keys(cx);
        let bounds = Bounds::centered(None, size(px(460.), px(520.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| {
                cx.new(|cx| {
                    let bio = cx.new(|cx| {
                        Textarea::new(cx)
                            .label("Bio")
                            .placeholder("Tell us about yourself")
                            .description("Enter adds a new line.")
                            .min_rows(4)
                    });
                    cx.subscribe(&bio, |this: &mut Demo, bio, _: &TextareaEvent, cx| {
                        this.count = bio.read(cx).text().chars().count();
                        cx.notify();
                    })
                    .detach();
                    let notes = cx.new(|cx| {
                        Textarea::new(cx)
                            .label("Notes")
                            .variant(Variant::Bordered)
                            .default_value("Bordered\nwith two rows")
                            .rows(2)
                    });
                    Demo { bio, notes, count: 0 }
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
