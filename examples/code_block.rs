use anvil_ui::code_block;

use anvil_ui::Theme;
use code_block::{CodeBlock, Lang};
use gpui::{App, Bounds, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px, size};
use gpui_platform::application;

const RUST: &str = r#"use std::collections::HashMap;

#[derive(Debug, Clone)]
struct Parser<'a> {
    src: &'a str,
    pos: usize,
}

impl<'a> Parser<'a> {
    fn new(src: &'a str) -> Self {
        Self { src, pos: 0 }
    }

    fn next_char(&mut self) -> Option<char> {
        let c = self.src[self.pos..].chars().next()?;
        self.pos += c.len_utf8();
        Some(c)
    }
}

fn main() {
    let mut counts: HashMap<char, u32> = HashMap::new();
    let mut p = Parser::new("hello \"world\"");
    let bump = |c: char| *counts.entry(c).or_insert(0) += 1;
    while let Some(c) = p.next_char() {
        if c != '\n' { bump(c); }
    }
    println!("{} unique", 1_000 + 0xFF); // done
}"#;

const TOML: &str = r#"[package]
name = "anvil-ui"
version = "0.1.0"
edition = "2021"

[dependencies]
gpui = { version = "0.3", features = ["x11"] } # ui
serde = "1.0""#;

struct Demo;

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        div()
            .id("page")
            .size_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_4()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("CodeBlock"))
            .child(
                CodeBlock::new("rs", RUST)
                    .language(Lang::Rust)
                    .filename("src/main.rs")
                    .line_numbers(true)
                    .highlight_lines(5..=7)
                    .max_height(px(380.)),
            )
            .child(CodeBlock::new("toml", TOML).language(Lang::Toml).filename("Cargo.toml"))
            .child(CodeBlock::new("sh", "$ cargo add anvil-ui --features full").language(Lang::Shell))
    }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(760.), px(780.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| cx.new(|_| Demo),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
