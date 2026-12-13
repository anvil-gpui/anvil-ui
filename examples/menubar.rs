use anvil_ui::Theme;
use anvil_ui::menubar::{self, MenuItem, Menubar, MenubarEvent};
use gpui::{App, Bounds, Context, Entity, Window, WindowBounds, WindowOptions, div, prelude::*, px, size};
use gpui_platform::application;

struct Demo {
    bar: Entity<Menubar>,
    status: String,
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
            .child(div().text_xl().child("Menubar"))
            .child(self.bar.clone())
            .child(div().text_sm().text_color(theme.muted).child(self.status.clone()))
    }
}

fn main() {
    application().run(|cx: &mut App| {
        anvil_ui::init(cx);
        menubar::bind_keys(cx);
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(640.), px(480.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| {
                cx.new(|cx| {
                    let bar = cx.new(|cx| {
                        Menubar::new(cx)
                            .menu(
                                "File",
                                vec![
                                    MenuItem::action("new", "New").shortcut("Ctrl+N"),
                                    MenuItem::action("open", "Open...").shortcut("Ctrl+O"),
                                    MenuItem::submenu(
                                        "Open Recent",
                                        vec![MenuItem::action("r1", "project.rs"), MenuItem::action("r2", "notes.md")],
                                    ),
                                    MenuItem::separator(),
                                    MenuItem::action("save", "Save").shortcut("Ctrl+S"),
                                    MenuItem::action("saveas", "Save As...").disabled(),
                                    MenuItem::separator(),
                                    MenuItem::action("quit", "Quit").danger(),
                                ],
                            )
                            .menu(
                                "Edit",
                                vec![
                                    MenuItem::action("undo", "Undo").shortcut("Ctrl+Z"),
                                    MenuItem::action("redo", "Redo").shortcut("Ctrl+Y").disabled(),
                                    MenuItem::separator(),
                                    MenuItem::action("cut", "Cut").shortcut("Ctrl+X"),
                                    MenuItem::action("copy", "Copy").shortcut("Ctrl+C"),
                                    MenuItem::action("paste", "Paste").shortcut("Ctrl+V"),
                                ],
                            )
                            .menu(
                                "View",
                                vec![
                                    MenuItem::checkbox("sidebar", "Sidebar", true),
                                    MenuItem::checkbox("minimap", "Minimap", false),
                                    MenuItem::separator(),
                                    MenuItem::action("zoom", "Zoom In").shortcut("Ctrl++"),
                                ],
                            )
                    });
                    cx.subscribe(&bar, |this: &mut Demo, _, ev: &MenubarEvent, cx| {
                        this.status = format!("{ev:?}");
                        cx.notify();
                    })
                    .detach();
                    Demo { bar, status: "Click a menu".into() }
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
