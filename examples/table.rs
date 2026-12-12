use anvil_ui::table;

use anvil_ui::{Badge, Theme, badge};
use gpui::{
    App, Bounds, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;
use table::{Selection, SortDirection, Table};

struct Demo {
    users: Vec<(&'static str, &'static str, bool)>,
    sort: Option<(usize, SortDirection)>,
    selected: Option<usize>,
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let mut t = Table::new("users")
            .column("Name")
            .column("Role")
            .column_width("Status", px(120.))
            .sort(self.sort)
            .selection(Selection::Single)
            .selected(self.selected)
            .striped(true)
            .empty("No users")
            .on_sort(cx.listener(|this, col: &usize, _, cx| {
                let dir = match this.sort {
                    Some((c, SortDirection::Asc)) if c == *col => SortDirection::Desc,
                    _ => SortDirection::Asc,
                };
                this.sort = Some((*col, dir));
                this.users.sort_by_key(|u| if *col == 0 { u.0 } else { u.1 });
                if dir == SortDirection::Desc {
                    this.users.reverse();
                }
                this.selected = None;
                cx.notify();
            }))
            .on_row_click(cx.listener(|this, i: &usize, _, cx| {
                this.selected = Some(*i);
                cx.notify();
            }));
        for (name, role, active) in &self.users {
            let (label, color) = if *active {
                ("Active", badge::Color::Primary)
            } else {
                ("Paused", badge::Color::Default)
            };
            t = t.row([
                div().child(*name).into_any_element(),
                div().child(*role).into_any_element(),
                Badge::new(label).color(color).into_any_element(),
            ]);
        }
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("Table"))
            .child(t)
            .child(Table::new("empty").column("Name").column("Role").empty("Nothing here"))
            .child(
                Table::new("bare")
                    .wrapper(false)
                    .hide_header(true)
                    .selection(Selection::Multiple)
                    .selected([0])
                    .column("A")
                    .row(["Headerless, unwrapped"]),
            )
    }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(560.), px(520.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| {
                cx.new(|_| Demo {
                    users: vec![
                        ("Tony Reichert", "CEO", true),
                        ("Zoey Lang", "Tech Lead", true),
                        ("Jane Fisher", "Designer", false),
                        ("William Howard", "Community Manager", true),
                    ],
                    sort: None,
                    selected: None,
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
