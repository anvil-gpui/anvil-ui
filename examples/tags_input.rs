//! TagsInput demo: plain field, suggestions, max 3, and a readout of the tags.
use anvil_ui::Theme;
use anvil_ui::tags_input::{TagsInput, TagsInputEvent};
use gpui::{
    App, Bounds, Context, Entity, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;

struct Demo {
    plain: Entity<TagsInput>,
    langs: Entity<TagsInput>,
    limited: Entity<TagsInput>,
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let join = |e: &Entity<TagsInput>| {
            e.read(cx).values().iter().map(|t| t.as_ref()).collect::<Vec<_>>().join(", ")
        };
        let readout = format!("plain: [{}]  langs: [{}]  max3: [{}]", join(&self.plain), join(&self.langs), join(&self.limited));
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_5()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("TagsInput"))
            .child(self.plain.clone())
            .child(self.langs.clone())
            .child(self.limited.clone())
            .child(div().text_sm().text_color(theme.muted).child(readout))
    }
}

fn main() {
    application().run(|cx: &mut App| {
        anvil_ui::init(cx);
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(560.), px(520.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| {
                cx.new(|cx| {
                    let plain = cx.new(|cx| {
                        TagsInput::new(cx)
                            .label("Tags")
                            .placeholder("Type and press Enter or comma")
                            .description("Backspace removes the last tag")
                            .tags(["design"])
                    });
                    let langs = cx.new(|cx| {
                        TagsInput::new(cx)
                            .label("Languages")
                            .placeholder("Pick or type")
                            .suggestions(["Rust", "Go", "Zig", "Gleam", "Python", "TypeScript"])
                    });
                    let limited = cx.new(|cx| {
                        TagsInput::new(cx).label("Max 3").placeholder("Up to three").max_tags(Some(3))
                    });
                    for e in [&plain, &langs, &limited] {
                        cx.subscribe(e, |_, _, _: &TagsInputEvent, cx| cx.notify()).detach();
                    }
                    Demo { plain, langs, limited }
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
