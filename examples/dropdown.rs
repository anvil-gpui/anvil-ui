use anvil_ui::dropdown;

use anvil_ui::Theme;
use anvil_ui::button::Variant;
use dropdown::Dropdown;
use gpui::{
    App, Bounds, Context, Entity, SharedString, WeakEntity, Window, WindowBounds, WindowOptions,
    div, prelude::*, px, size,
};
use gpui_platform::application;

struct Demo {
    last: SharedString,
    actions: Entity<Dropdown>,
    flat: Entity<Dropdown>,
    disabled: Entity<Dropdown>,
}

impl Demo {
    fn new(cx: &mut Context<Self>) -> Self {
        let me: WeakEntity<Self> = cx.weak_entity();
        let say = move |msg: &'static str| {
            let me = me.clone();
            move |_: &mut Window, cx: &mut App| {
                me.update(cx, |this, cx| {
                    this.last = msg.into();
                    cx.notify();
                })
                .ok();
            }
        };
        Self {
            last: "none".into(),
            actions: cx.new(|cx| {
                Dropdown::new(cx, "Actions")
                    .item("New file", say("New file"))
                    .item_with_shortcut("Copy link", "Ctrl+L", say("Copy link"))
                    .separator()
                    .danger_item("Delete file", say("Delete file"))
            }),
            flat: cx.new(|cx| {
                Dropdown::new(cx, "Flat trigger")
                    .trigger_variant(Variant::Flat)
                    .item("One", say("One"))
                    .item("Two", say("Two"))
            }),
            disabled: cx.new(|cx| Dropdown::new(cx, "Disabled").disabled(true).item("Never", say("Never"))),
        }
    }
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
            .child(div().text_xl().child("Dropdown"))
            .child(div().flex().gap_4().child(self.actions.clone()).child(self.flat.clone()).child(self.disabled.clone()))
            .child(div().text_color(theme.muted).child(format!("Last action: {}", self.last)))
    }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(560.), px(420.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(Demo::new),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
