use anvil_ui::breadcrumbs;

use anvil_ui::Theme;
use breadcrumbs::{Breadcrumbs, Color, Size, Variant};
use gpui::{
    App, Bounds, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;

// Each trail is a Vec in the view; clicking a crumb truncates it to that depth.
struct Demo {
    trails: Vec<Vec<&'static str>>,
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let styles = [
            (Variant::Light, Size::Md, Color::Default, "/", None),
            (Variant::Solid, Size::Md, Color::Primary, "/", None),
            (Variant::Bordered, Size::Sm, Color::Danger, "›", None),
            (Variant::Light, Size::Lg, Color::Primary, "/", Some(3)),
        ];
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("Breadcrumbs"))
            .children(styles.into_iter().enumerate().map(|(i, (variant, size, color, sep, max))| {
                let mut bc = Breadcrumbs::new(("trail", i))
                    .variant(variant)
                    .size(size)
                    .color(color)
                    .separator(sep);
                if let Some(max) = max {
                    bc = bc.max_items(max);
                }
                for seg in &self.trails[i] {
                    bc = bc.item(*seg);
                }
                bc.on_click(cx.listener(move |this, idx: &usize, _, cx| {
                    this.trails[i].truncate(*idx + 1);
                    cx.notify();
                }))
            }))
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
            |_, cx| {
                cx.new(|_| Demo {
                    trails: vec![
                        vec!["Home", "Components", "Breadcrumbs", "Examples"],
                        vec!["Docs", "Guides", "Setup", "Install", "Windows"],
                        vec!["Account", "Billing", "Invoices", "2026", "December"],
                        vec!["Home", "A", "B", "C", "D", "E", "Current page"],
                    ],
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
