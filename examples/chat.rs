//! Chat demo: seeded thread with a markdown reply, suggestion chips, and a fake streamed reply to anything you send.
use std::time::Duration;

use anvil_ui::Theme;
use anvil_ui::chat::{Chat, ChatEvent, Role};
use gpui::{
    App, Bounds, Context, Entity, Focusable, Task, Window, WindowBounds, WindowOptions, prelude::*, px, size,
};
use gpui_platform::application;

const REPLY: &str = "Sure! Here is a **tiny example** in Rust:\n\n```rust\nfn main() {\n    println!(\"hello\");\n}\n```\n\nA few notes:\n\n- it prints a greeting\n- `println!` is a macro\n- see [the book](https://doc.rust-lang.org/book/) for more\n";

struct Demo {
    chat: Entity<Chat>,
    task: Option<Task<()>>,
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.chat.clone()
    }
}

fn main() {
    application().run(|cx: &mut App| {
        anvil_ui::init(cx);
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(760.), px(680.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |window, cx| {
                cx.new(|cx| {
                    let chat = cx.new(|cx| {
                        Chat::new(cx)
                            .message(Role::User, "Show me hello world in Rust")
                            .message(Role::Assistant, REPLY)
                            .message(Role::User, "Thanks!")
                    });
                    let focus = chat.read(cx).focus_handle(cx);
                    focus.focus(window, cx);
                    cx.subscribe(&chat, |this: &mut Demo, chat, ev: &ChatEvent, cx| match ev {
                        ChatEvent::Send(_) => {
                            let id = chat.update(cx, |c, cx| c.start_reply(cx));
                            this.task = Some(cx.spawn(async move |_, cx| {
                                for word in REPLY.split_inclusive(' ') {
                                    cx.background_executor().timer(Duration::from_millis(60)).await;
                                    chat.update(cx, |c, cx| c.push_delta(id, word, cx));
                                }
                                chat.update(cx, |c, cx| c.finish_reply(id, cx));
                            }));
                        }
                        ChatEvent::Stop => {
                            this.task = None; // dropping the task stops the words
                            if let Some(id) = chat.read(cx).messages().last().map(|m| m.id) {
                                chat.update(cx, |c, cx| c.finish_reply(id, cx));
                            }
                        }
                    })
                    .detach();
                    Demo { chat, task: None }
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
