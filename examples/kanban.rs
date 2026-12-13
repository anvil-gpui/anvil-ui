use anvil_ui::kanban;

use anvil_ui::Theme;
use gpui::{
    App, Bounds, Context, Entity, SharedString, Window, WindowBounds, WindowOptions, div,
    prelude::*, px, size,
};
use gpui_platform::application;
use kanban::{Card, Kanban, KanbanEvent};

struct Demo {
    board: Entity<Kanban>,
    status: SharedString,
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .p_6()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("Kanban"))
            .child(self.board.clone())
            .child(div().text_sm().text_color(theme.muted).child(self.status.clone()))
    }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(980.), px(560.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| {
                let board = cx.new(|cx| {
                    Kanban::new(cx)
                        .column("todo", "To do", vec![
                            Card::new("1", "Write Kanban component").tag("feature"),
                            Card::new("2", "Add Table sorting").tag("feature"),
                            Card::new("3", "Fix Select focus ring").tag("bug"),
                            Card::new("4", "Document theme tokens"),
                        ])
                        .column("doing", "In progress", vec![
                            Card::new("5", "Slider drag polish").tag("bug"),
                            Card::new("6", "Modal animations"),
                        ])
                        .column("done", "Done", vec![
                            Card::new("7", "Button variants").tag("feature"),
                            Card::new("8", "Checkbox").tag("feature"),
                        ])
                });
                cx.new(|cx| {
                    cx.subscribe(&board, |this: &mut Demo, b, e: &KanbanEvent, cx| {
                        let KanbanEvent::Move { card, to_column, to_index } = e;
                        let col = b.read(cx).columns()[*to_column].title.clone();
                        this.status = format!("Moved card {card} to {col} at position {}", to_index + 1).into();
                        cx.notify();
                    })
                    .detach();
                    Demo { board, status: "Drag a card to move it".into() }
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
