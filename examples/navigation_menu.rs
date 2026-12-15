//! NavigationMenu demo: site header with mega-menu panels and plain links.
use anvil_ui::navigation_menu::{NavLink, NavigationMenu, NavigationMenuEvent};
use anvil_ui::Theme;
use gpui::{
    App, Bounds, Context, Entity, SharedString, Window, WindowBounds, WindowOptions, div,
    prelude::*, px, size,
};
use gpui_platform::application;

struct Demo {
    nav: Entity<NavigationMenu>,
    selected: Option<SharedString>,
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_6()
                    .px_6()
                    .py_3()
                    .border_b_1()
                    .border_color(theme.border)
                    .child(div().text_lg().child("Anvil"))
                    .child(self.nav.clone()),
            )
            .child(div().p_8().child(match &self.selected {
                Some(id) => format!("Selected: {id}"),
                None => "Nothing selected yet".to_string(),
            }))
    }
}

fn main() {
    application().run(|cx: &mut App| {
        anvil_ui::init(cx);
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(820.), px(480.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| {
                cx.new(|cx| {
                    let nav = cx.new(|cx| {
                        NavigationMenu::new(cx)
                            .menu(
                                "Getting started",
                                vec![
                                    NavLink::new("intro", "Introduction").description("What Anvil UI is and why."),
                                    NavLink::new("install", "Installation").description("Add the crate and call init."),
                                    NavLink::new("theming", "Theming").description("Light, dark and custom tokens."),
                                ],
                            )
                            .menu(
                                "Components",
                                ["Button", "Input", "Stepper", "Carousel", "Menubar", "Sonner"]
                                    .into_iter()
                                    .map(|n| NavLink::new(n.to_lowercase(), n).description(format!("The {n} component.")))
                                    .collect(),
                            )
                            .columns(2)
                            .link("docs", "Docs")
                            .link("github", "GitHub")
                            .active("docs")
                    });
                    cx.subscribe(&nav, |this: &mut Demo, _, e: &NavigationMenuEvent, cx| {
                        let NavigationMenuEvent::Select(id) = e;
                        this.selected = Some(id.clone());
                        cx.notify();
                    })
                    .detach();
                    Demo { nav, selected: None }
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
