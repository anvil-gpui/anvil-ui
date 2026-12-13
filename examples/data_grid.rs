use anvil_ui::data_grid;

use anvil_ui::Theme;
use data_grid::{Column, DataGrid, DataGridEvent};
use gpui::{
    App, Bounds, Context, Entity, SharedString, Window, WindowBounds, WindowOptions, div,
    prelude::*, px, size,
};
use gpui_platform::application;

struct Demo {
    grid: Entity<DataGrid>,
    selected: usize,
}

fn make_rows() -> Vec<Vec<SharedString>> {
    let names = ["Ada", "Linus", "Grace", "Alan", "Margaret", "Dennis"];
    let status = ["Active", "Pending", "Paused"];
    (0..100_000u64)
        .map(|i| {
            let amount = (i.wrapping_mul(2654435761) % 1_000_000) as f64 / 100.;
            vec![
                i.to_string().into(),
                format!("{} {}", names[i as usize % names.len()], i).into(),
                format!("user{i}@example.com").into(),
                format!("{amount:.2}").into(),
                status[(i * 7 % 3) as usize].into(),
            ]
        })
        .collect()
}

fn main() {
    application().run(|cx: &mut App| {
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(860.), px(700.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| {
                cx.new(|cx| {
                    let grid = cx.new(|cx| {
                        DataGrid::new(cx)
                            .column(Column::new("id", "ID").width(px(80.)).sortable(true).align_right(true))
                            .column(Column::new("name", "Name").width(px(180.)).sortable(true))
                            .column(Column::new("email", "Email").width(px(240.)).sortable(true))
                            .column(Column::new("amount", "Amount").width(px(120.)).sortable(true).align_right(true))
                            .column(Column::new("status", "Status").sortable(true))
                            .rows(make_rows())
                            .row_height(px(36.)).striped(true)
                    });
                    cx.subscribe(&grid, |this: &mut Demo, _, e: &DataGridEvent, cx| {
                        let DataGridEvent::SelectionChange(s) = e;
                        this.selected = s.len();
                        cx.notify();
                    })
                    .detach();
                    Demo { grid, selected: 0 }
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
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
            .child(div().text_xl().child("Data grid"))
            .child(div().h(px(560.)).child(self.grid.clone()))
            .child(div().text_sm().text_color(theme.muted).child(format!(
                "100,000 rows | {} selected | click / ctrl-click / shift-click",
                self.selected
            )))
    }
}
