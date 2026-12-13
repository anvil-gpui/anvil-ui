use anvil_ui::diff_view;

use anvil_ui::Theme;
use anvil_ui::code_block::Lang;
use diff_view::DiffView;
use gpui::{App, Bounds, Context, Entity, Window, WindowBounds, WindowOptions, div, prelude::*, px, size};
use gpui_platform::application;

const OLD: &str = r#"use std::collections::HashMap;

#[derive(Debug)]
struct Cache {
    items: HashMap<String, u32>,
    hits: u32,
}

impl Cache {
    fn new() -> Self {
        Cache { items: HashMap::new(), hits: 0 }
    }

    fn get(&mut self, key: &str) -> Option<u32> {
        let v = self.items.get(key).copied();
        if v.is_some() {
            self.hits += 1;
        }
        v
    }

    fn put(&mut self, key: &str, value: u32) {
        self.items.insert(key.to_string(), value);
    }

    fn len(&self) -> usize {
        self.items.len()
    }
}

fn main() {
    let mut cache = Cache::new();
    cache.put("a", 1);
    cache.put("b", 2);
    println!("{:?}", cache.get("a"));
    println!("size = {}", cache.len());
    // done
}
"#;

const NEW: &str = r#"use std::collections::HashMap;

#[derive(Debug, Default)]
struct Cache {
    items: HashMap<String, u32>,
    hits: u32,
}

impl Cache {
    fn new() -> Self {
        Self::default()
    }

    fn get(&mut self, key: &str) -> Option<u32> {
        let v = self.items.get(key).copied();
        if v.is_some() {
            self.hits += 1;
        }
        v
    }

    fn put(&mut self, key: &str, value: u32) -> Option<u32> {
        self.items.insert(key.to_string(), value)
    }

    fn len(&self) -> usize {
        self.items.len()
    }

    fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

fn main() {
    let mut cache = Cache::new();
    cache.put("a", 1);
    cache.put("b", 22);
    println!("{:?}", cache.get("a"));
    println!("size = {}", cache.len());
}
"#;

struct Demo {
    view: Entity<DiffView>,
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
            .child(div().text_xl().child("Diff view"))
            .child(self.view.clone())
    }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(1000.), px(820.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| {
                cx.new(|cx| Demo {
                    view: cx.new(|cx| {
                        DiffView::new(cx)
                            .old(OLD)
                            .new_text(NEW)
                            .language(Lang::Rust)
                            .split(false)
                            .filename("src/cache.rs")
                            .context(2)
                    }),
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
