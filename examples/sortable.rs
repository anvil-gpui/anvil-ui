use anvil_ui::Theme;
use anvil_ui::sortable::{self, SortItem, Sortable, SortableEvent};
use gpui::{
    App, Bounds, Context, Entity, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;

struct Demo {
    tasks: Entity<Sortable>,
    playlist: Entity<Sortable>,
    status: String,
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("Sortable"))
            .child(div().text_sm().text_color(theme.muted).child("Task priority (drag, or click a row then alt-up/alt-down; first row is pinned)"))
            .child(self.tasks.clone())
            .child(div().text_sm().text_color(theme.muted).child("Playlist (removable)"))
            .child(self.playlist.clone())
            .child(div().text_sm().text_color(theme.muted).child(self.status.clone()))
    }
}

fn main() {
    application().run(|cx: &mut App| {
        anvil_ui::init(cx);
        sortable::bind_keys(cx);
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(480.), px(720.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| {
                cx.new(|cx| {
                    let tasks = cx.new(|cx| {
                        Sortable::new(cx)
                            .item(SortItem::new("t0", "Ship v1").description("Pinned by release manager").disabled(true))
                            .item(SortItem::new("t1", "Fix login bug").description("Blocks QA"))
                            .item(SortItem::new("t2", "Write docs"))
                            .item(SortItem::new("t3", "Refactor theme").description("Nice to have"))
                            .item(SortItem::new("t4", "Update dependencies"))
                    });
                    let playlist = cx.new(|cx| {
                        Sortable::new(cx).removable(true).items(
                            [("Midnight City", "M83"), ("Genesis", "Grimes"), ("Nightcall", "Kavinsky"), ("Intro", "The xx")]
                                .map(|(t, a)| SortItem::new(t, t).description(a)),
                        )
                    });
                    for (e, name) in [(&tasks, "tasks"), (&playlist, "playlist")] {
                        cx.subscribe(e, move |this: &mut Demo, _, ev: &SortableEvent, cx| {
                            this.status = match ev {
                                SortableEvent::Reorder { from, to } => format!("{name}: moved {from} -> {to}"),
                                SortableEvent::Remove(id) => format!("{name}: removed {id}"),
                            };
                            cx.notify();
                        })
                        .detach();
                    }
                    Demo { tasks, playlist, status: String::new() }
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
