use anvil_ui::Theme;
use anvil_ui::sidebar::{Sidebar, SidebarEvent, SidebarGroup, SidebarItem};
use gpui::{
    App, Bounds, Context, Entity, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;

struct Demo {
    sidebar: Entity<Sidebar>,
    page: String,
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        div()
            .size_full()
            .flex()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(self.sidebar.clone())
            .child(
                div()
                    .flex_1()
                    .p_8()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(div().text_xl().child(self.page.clone()))
                    .child(div().text_sm().text_color(theme.muted).child("Pick an item in the sidebar.")),
            )
    }
}

fn main() {
    application().run(|cx: &mut App| {
        anvil_ui::init(cx);
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(860.), px(560.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| {
                cx.new(|cx| {
                    let sidebar = cx.new(|_| {
                        Sidebar::new()
                            .selected("home")
                            .expanded(["projects"])
                            .header(|collapsed| {
                                div().text_sm().child(if collapsed { "A" } else { "Anvil Inc." }).into_any_element()
                            })
                            .footer(|collapsed| {
                                div().text_sm().child(if collapsed { "JD" } else { "Jane Doe" }).into_any_element()
                            })
                            .groups(vec![
                                SidebarGroup::new(
                                    "Platform",
                                    vec![
                                        SidebarItem::new("home", "⌂", "Home"),
                                        SidebarItem::new("inbox", "✉", "Inbox").badge(12),
                                        SidebarItem::new("projects", "▣", "Projects").children(vec![
                                            SidebarItem::new("p-alpha", "•", "Alpha"),
                                            SidebarItem::new("p-beta", "•", "Beta").badge(3),
                                        ]),
                                    ],
                                ),
                                SidebarGroup::new(
                                    "Account",
                                    vec![
                                        SidebarItem::new("settings", "⚙", "Settings"),
                                        SidebarItem::new("billing", "$", "Billing"),
                                    ],
                                ),
                            ])
                    });
                    cx.subscribe(&sidebar, |this: &mut Demo, _, ev: &SidebarEvent, cx| {
                        match ev {
                            SidebarEvent::Select(id) => this.page = format!("Selected: {id}"),
                            SidebarEvent::Toggle(c) => {
                                this.page = format!("{} the sidebar", if *c { "Collapsed" } else { "Expanded" })
                            }
                        }
                        cx.notify();
                    })
                    .detach();
                    Demo { sidebar, page: "Selected: home".into() }
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
