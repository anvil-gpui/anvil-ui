use anvil_ui::context_menu;

use anvil_ui::Theme;
use context_menu::{ContextMenu, ContextMenuEvent, MenuItem};
use gpui::{
    App, Bounds, Context, Entity, SharedString, Window, WindowBounds, WindowOptions, div,
    prelude::*, px, size,
};
use gpui_platform::application;

struct Demo {
    menu: Entity<ContextMenu>,
    last: SharedString,
}

impl Demo {
    fn new(cx: &mut Context<Self>) -> Self {
        let theme = Theme::dark();
        let menu = cx.new(|cx| {
            ContextMenu::new(cx)
                .items(vec![
                    MenuItem::action("back", "Back").shortcut("Ctrl+["),
                    MenuItem::action("forward", "Forward").shortcut("Ctrl+]").disabled(),
                    MenuItem::action("reload", "Reload").shortcut("Ctrl+R"),
                    MenuItem::separator(),
                    MenuItem::label("View"),
                    MenuItem::checkbox("bookmarks", "Show bookmarks bar", true),
                    MenuItem::checkbox("urls", "Show full URLs", false),
                    MenuItem::submenu(
                        "More tools",
                        vec![
                            MenuItem::action("save", "Save page as…"),
                            MenuItem::action("shortcut", "Create shortcut…"),
                            MenuItem::action("devtools", "Developer tools"),
                        ],
                    ),
                    MenuItem::separator(),
                    MenuItem::action("delete", "Delete").danger(),
                ])
                .area(move |_, _| {
                    div()
                        .w(px(520.))
                        .h(px(300.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_xl()
                        .border_2()
                        .border_dashed()
                        .border_color(theme.border)
                        .text_color(theme.muted)
                        .child("Right-click here")
                        .into_any_element()
                })
        });
        cx.subscribe(&menu, |this, _, e: &ContextMenuEvent, cx| {
            this.last = format!("{e:?}").into();
            cx.notify();
        })
        .detach();
        Self { menu, last: "none".into() }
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
            .child(div().text_xl().child("Context menu"))
            .child(self.menu.clone())
            .child(div().text_sm().text_color(theme.muted).child(format!("Last event: {}", self.last)))
    }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.set_global(Theme::dark());
        anvil_ui::init(cx);
        let bounds = Bounds::centered(None, size(px(640.), px(480.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| cx.new(Demo::new),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
