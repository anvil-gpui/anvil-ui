//! Terminal demo: a fake `cargo build` log streamed in by a timer, with Clear / Restart.
use std::time::Duration;

use anvil_ui::terminal::Terminal;
use anvil_ui::{Button, Theme};
use gpui::{
    App, Bounds, Context, Entity, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;

struct Demo {
    term: Entity<Terminal>,
    run: usize,
}

impl Demo {
    /// Streams a fresh build log; a newer run cancels the older one via the run counter.
    fn restart(&mut self, cx: &mut Context<Self>) {
        self.run += 1;
        let run = self.run;
        self.term.update(cx, |t, cx| t.clear(cx));
        cx.spawn(async move |this, cx| {
            let mut script: Vec<String> = ["serde", "tokio", "gpui", "anvil-ui"]
                .iter()
                .map(|c| format!("\x1b[1;32m   Compiling\x1b[0m {c} v0.1.0\n"))
                .collect();
            script.push("\x1b[1;33mwarning\x1b[0m\x1b[1m: unused variable: `x`\x1b[0m\n".into());
            script.push("\x1b[34m  -->\x1b[0m src/main.rs:4:9\n".into());
            script.push("\x1b[1;31merror[E0308]\x1b[0m\x1b[1m: mismatched types\x1b[0m\n".into());
            script.push("\x1b[2m   = note: expected `u32`, found `&str`\x1b[0m\n".into());
            script.extend((0..200).map(|i| format!("\x1b[1;32m   Compiling\x1b[0m dep-{i} v1.{i}.0\n")));
            script.push("\x1b[1;32m    Finished\x1b[0m dev [unoptimized + debuginfo] in 3.2s\n".into());
            for chunk in script {
                cx.background_executor().timer(Duration::from_millis(60)).await;
                let alive = this.update(cx, |this, cx| {
                    if this.run != run {
                        return false;
                    }
                    this.term.update(cx, |t, cx| t.push(&chunk, cx));
                    true
                });
                if !alive.unwrap_or(false) {
                    break;
                }
            }
        })
        .detach();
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
            .p_6()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("Terminal"))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        Button::new("clear", "Clear")
                            .on_click(cx.listener(|this, _, _, cx| this.term.update(cx, |t, cx| t.clear(cx)))),
                    )
                    .child(
                        Button::new("restart", "Restart")
                            .color(anvil_ui::button::Color::Primary)
                            .on_click(cx.listener(|this, _, _, cx| this.restart(cx))),
                    ),
            )
            .child(div().flex_1().min_h_0().child(self.term.clone()))
    }
}

fn main() {
    application().run(|cx: &mut App| {
        anvil_ui::init(cx);
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(760.), px(560.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| {
                cx.new(|cx| {
                    let mut demo = Demo { term: cx.new(|_| Terminal::new().title("cargo build")), run: 0 };
                    demo.restart(cx);
                    demo
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
