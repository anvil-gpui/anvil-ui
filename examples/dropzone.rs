use std::time::Duration;

use anvil_ui::Theme;
use anvil_ui::dropzone::{Dropzone, DropzoneEvent};
use gpui::{
    App, Bounds, Context, Entity, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;

struct Demo {
    zone: Entity<Dropzone>,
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
            .child(div().text_xl().child("File dropzone"))
            .child(self.zone.clone())
    }
}

fn main() {
    application().run(|cx: &mut App| {
        anvil_ui::init(cx);
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(560.), px(640.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| {
                cx.new(|cx| {
                    let zone = cx.new(|_| Dropzone::new().accept(&["png", "jpg", "txt", "md"]).max_files(5));
                    cx.subscribe(&zone, |_, zone, ev: &DropzoneEvent, cx| {
                        if let DropzoneEvent::Added(paths) = ev {
                            // Simulated upload: bump progress every 100ms until done.
                            for p in paths.clone() {
                                let zone = zone.clone();
                                cx.spawn(async move |_, cx| {
                                    for i in 0..=20 {
                                        cx.background_executor().timer(Duration::from_millis(100)).await;
                                        zone.update(cx, |z, cx| z.set_progress(&p, i as f32 / 20., cx));
                                    }
                                })
                                .detach();
                            }
                        }
                    })
                    .detach();
                    Demo { zone }
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
