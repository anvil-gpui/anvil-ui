//! Code block with Rust, TOML, JSON and shell highlighting, line numbers, highlighted lines and copy (Shiki style).

#[cfg(target_os = "windows")]
pub(crate) const MONO: &str = "Cascadia Code";
#[cfg(target_os = "macos")]
pub(crate) const MONO: &str = "Menlo";
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
pub(crate) const MONO: &str = "DejaVu Sans Mono";

use std::{ops::Range, time::Duration};

use gpui::{
    App, ClipboardItem, ElementId, Hsla, IntoElement, ParentElement, Pixels, RenderOnce,
    SharedString, Styled, Window, div, prelude::*, px, rgb,
};

use anvil_ui::Theme;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum Lang {
    #[default]
    Plain,
    Rust,
    Toml,
    Json,
    Shell,
}

impl Lang {
    fn label(self) -> &'static str {
        match self {
            Lang::Plain => "text",
            Lang::Rust => "rust",
            Lang::Toml => "toml",
            Lang::Json => "json",
            Lang::Shell => "shell",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TokenKind {
    Keyword,
    Type,
    String,
    Number,
    Comment,
    Function,
    Macro,
    Punct,
    Plain,
    Attribute,
    Lifetime,
}

const KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type", "unsafe",
    "use", "where", "while",
];
const PRIMS: &[&str] = &[
    "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize", "f32",
    "f64", "bool", "char", "str",
];

fn ident_byte(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_' || c >= 128
}

/// End (exclusive) of a quoted run starting at `i`, honouring backslash escapes.
fn string_end(b: &[u8], i: usize) -> usize {
    let mut j = i + 1;
    while j < b.len() {
        match b[j] {
            b'\\' => j += 2,
            q if q == b[i] => return j + 1,
            _ => j += 1,
        }
    }
    b.len()
}

/// Tokenizes ONE line into contiguous ranges covering the whole line.
// ponytail: per-line only; block comments / multi-line strings / raw strings are not tracked.
pub fn tokenize(lang: Lang, line: &str) -> Vec<(TokenKind, Range<usize>)> {
    use TokenKind::*;
    let b = line.as_bytes();
    let n = b.len();
    let mut out: Vec<(TokenKind, Range<usize>)> = Vec::new();
    let (mut i, mut first_word) = (0, true);
    while i < n && lang != Lang::Plain {
        let (start, c) = (i, b[i]);
        let kind = if c.is_ascii_whitespace() {
            while i < n && b[i].is_ascii_whitespace() {
                i += 1;
            }
            Plain
        } else if lang == Lang::Shell {
            if c == b'#' {
                i = n;
                Comment
            } else if c == b'"' || c == b'\'' {
                i = string_end(b, i);
                String
            } else {
                while i < n && !b[i].is_ascii_whitespace() && b[i] != b'"' && b[i] != b'\'' {
                    i += 1;
                }
                let w = &line[start..i];
                if w.starts_with('-') {
                    Attribute
                } else if w == "$" {
                    Punct
                } else if std::mem::take(&mut first_word) {
                    Function
                } else {
                    Plain
                }
            }
        } else if (lang == Lang::Rust && line[i..].starts_with("//")) || (lang == Lang::Toml && c == b'#') {
            i = n;
            Comment
        } else if c == b'"' || (lang == Lang::Toml && c == b'\'') {
            i = string_end(b, i);
            if lang == Lang::Json && b[i..].trim_ascii_start().first() == Some(&b':') {
                Function // object key
            } else {
                String
            }
        } else if lang == Lang::Rust && c == b'\'' {
            // char literal ('a', '\n', '\'') or lifetime ('a)
            let end = if b.get(i + 1) == Some(&b'\\') {
                Some(string_end(b, i))
            } else {
                line[i + 1..].chars().next().and_then(|ch| {
                    let e = i + 1 + ch.len_utf8();
                    (b.get(e) == Some(&b'\'')).then_some(e + 1)
                })
            };
            if let Some(e) = end {
                i = e;
                String
            } else if b.get(i + 1).is_some_and(|&c| c.is_ascii_alphabetic() || c == b'_') {
                i += 1;
                while i < n && ident_byte(b[i]) {
                    i += 1;
                }
                Lifetime
            } else {
                i += 1;
                Punct
            }
        } else if lang == Lang::Rust && c == b'#' && (b[i + 1..].starts_with(b"[") || b[i + 1..].starts_with(b"![")) {
            i = line[i..].find(']').map_or(n, |p| i + p + 1);
            Attribute
        } else if lang == Lang::Toml && c == b'[' && line[..i].trim().is_empty() {
            i = line[i..].rfind(']').map_or(n, |p| i + p + 1);
            Type
        } else if c.is_ascii_digit() || (lang == Lang::Json && c == b'-' && b.get(i + 1).is_some_and(u8::is_ascii_digit)) {
            i += 1;
            while i < n
                && (b[i].is_ascii_alphanumeric()
                    || b[i] == b'_'
                    || (b[i] == b'.' && b.get(i + 1).is_some_and(u8::is_ascii_digit)))
            {
                i += 1;
            }
            Number
        } else if ident_byte(c) {
            while i < n && (ident_byte(b[i]) || (lang == Lang::Toml && b[i] == b'-')) {
                i += 1;
            }
            let w = &line[start..i];
            match lang {
                Lang::Rust => {
                    if KEYWORDS.contains(&w) {
                        Keyword
                    } else if b.get(i) == Some(&b'!') && b.get(i + 1) != Some(&b'=') {
                        Macro
                    } else if PRIMS.contains(&w) || w.starts_with(char::is_uppercase) {
                        Type
                    } else if b.get(i) == Some(&b'(') {
                        Function
                    } else {
                        Plain
                    }
                }
                _ if matches!(w, "true" | "false") || (lang == Lang::Json && w == "null") => Keyword,
                Lang::Toml if line[i..].trim_start().starts_with('=') => Function, // key
                _ => Plain,
            }
        } else {
            i += line[i..].chars().next().map_or(1, char::len_utf8);
            Punct
        };
        match out.last_mut() {
            Some((k, r)) if *k == kind => r.end = i,
            _ => out.push((kind, start..i)),
        }
    }
    if lang == Lang::Plain && n > 0 {
        out.push((Plain, 0..n));
    }
    out
}

fn color(kind: TokenKind, theme: &Theme) -> Hsla {
    let hex = match kind {
        TokenKind::Keyword => 0xc678dd,
        TokenKind::Type => 0xe5c07b,
        TokenKind::String => 0x98c379,
        TokenKind::Number => 0xd19a66,
        TokenKind::Comment => 0x6b7280,
        TokenKind::Function => 0x61afef,
        TokenKind::Macro => 0x56b6c2,
        TokenKind::Attribute => 0xe06c75,
        TokenKind::Lifetime => 0xd19a66,
        TokenKind::Punct => 0x9aa4b2,
        TokenKind::Plain => 0xe4e4e7,
    };
    let _ = theme;
    rgb(hex).into()
}

/// Always-dark syntax highlighted block with a copy button. Stateless; the
/// "Copied" flag lives in window keyed state under `id`.
// ponytail: tokenizer is per-line (no multi-line strings/comments); long lines scroll, rows don't stretch to full width.
#[derive(IntoElement)]
pub struct CodeBlock {
    id: ElementId,
    code: SharedString,
    lang: Lang,
    filename: Option<SharedString>,
    line_numbers: bool,
    highlight: Vec<usize>,
    max_height: Option<Pixels>,
}

impl CodeBlock {
    pub fn new(id: impl Into<ElementId>, code: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            code: code.into(),
            lang: Lang::default(),
            filename: None,
            line_numbers: false,
            highlight: Vec::new(),
            max_height: None,
        }
    }

    pub fn language(mut self, lang: Lang) -> Self {
        self.lang = lang;
        self
    }

    pub fn filename(mut self, name: impl Into<SharedString>) -> Self {
        self.filename = Some(name.into());
        self
    }

    pub fn line_numbers(mut self, on: bool) -> Self {
        self.line_numbers = on;
        self
    }

    /// 1-based line numbers to highlight.
    pub fn highlight_lines(mut self, lines: impl IntoIterator<Item = usize>) -> Self {
        self.highlight = lines.into_iter().collect();
        self
    }

    pub fn max_height(mut self, h: Pixels) -> Self {
        self.max_height = Some(h);
        self
    }
}

impl RenderOnce for CodeBlock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx).clone();
        let muted: Hsla = rgb(0x6b7280).into();
        let copied = window.use_keyed_state((self.id.clone(), "copied"), cx, |_, _| false);
        let is_copied = *copied.read(cx);
        let code = self.code.clone();

        let copy = div()
            .id((self.id.clone(), "copy"))
            .flex()
            .items_center()
            .gap_1()
            .px_2()
            .py_0p5()
            .rounded_md()
            .text_xs()
            .text_color(if is_copied { rgb(0x98c379).into() } else { muted })
            .cursor_pointer()
            .hover(|s| s.bg(gpui::white().opacity(0.08)))
            .child(if is_copied { "✓ Copied" } else { "Copy" })
            .on_click(move |_, window, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(code.to_string()));
                copied.update(cx, |s, cx| {
                    *s = true;
                    cx.notify();
                });
                let copied = copied.clone();
                window
                    .spawn(cx, async move |cx| {
                        cx.background_executor().timer(Duration::from_millis(1500)).await;
                        copied.update(cx, |s, cx| {
                            *s = false;
                            cx.notify();
                        });
                    })
                    .detach();
            });

        let border: Hsla = gpui::white().opacity(0.1);
        let mut panel = div()
            .flex()
            .flex_col()
            .w_full()
            .overflow_hidden()
            .rounded_xl()
            .border_1()
            .border_color(border)
            .bg(gpui::hsla(240. / 360., 0.06, 0.06, 1.));

        {
            panel = panel.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px_3()
                    .py_1()
                    .border_b_1()
                    .border_color(border)
                    .text_xs()
                    .text_color(muted)
                    .child(div().child(self.filename.clone().unwrap_or_else(|| self.lang.label().into())))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(div().child(if self.filename.is_some() { self.lang.label() } else { "" }))
                            .child(copy),
                    ),
            );
        }

        let code = self.code.clone();
        let rows = code.lines().enumerate().map(|(ix, line)| {
            let hl = self.highlight.contains(&(ix + 1));
            let mut row = div()
                .flex()
                .flex_none()
                .h(px(20.))
                .px_3()
                .whitespace_nowrap()
                .border_l_2()
                .border_color(if hl { theme.primary } else { gpui::transparent_black() });
            if hl {
                row = row.bg(theme.primary.opacity(0.12));
            }
            if self.line_numbers {
                row = row.child(
                    div().w(px(28.)).mr_3().flex_none().text_right().text_color(muted).child((ix + 1).to_string()),
                );
            }
            row.children(tokenize(self.lang, line).into_iter().map(|(k, r)| {
                let t = div().text_color(color(k, &theme)).child(SharedString::from(line[r].to_string()));
                if k == TokenKind::Comment { t.italic() } else { t }
            }))
        });

        let mut body = div()
            .id((self.id, "body"))
            .flex()
            .flex_col()
            .py_2()
            .text_size(px(13.))
            .font_family(MONO)
            .overflow_x_scroll();
        if let Some(h) = self.max_height {
            body = body.max_h(h).overflow_scroll();
        }
        panel.child(body.children(rows))
    }
}

#[cfg(test)]
mod tests {
    use super::{TokenKind::*, *};

    fn kinds(line: &str) -> Vec<(TokenKind, &str)> {
        tokenize(Lang::Rust, line).into_iter().map(|(k, r)| (k, &line[r])).collect()
    }

    #[test]
    fn rust_basics() {
        assert!(kinds("let x = Foo::new(1_000);").contains(&(Keyword, "let")));
        let k = kinds("let x = Foo::new(0x1F, 1.5f32);");
        assert!(k.contains(&(Type, "Foo")) && k.contains(&(Function, "new")));
        assert!(k.contains(&(Number, "0x1F")) && k.contains(&(Number, "1.5f32")));
        assert!(kinds("println!(\"hi\")").contains(&(Macro, "println")));
        assert!(kinds("x != y").iter().all(|(k, _)| *k != Macro));
        assert!(kinds("// note").contains(&(Comment, "// note")));
        assert!(kinds("#[derive(Debug)]").contains(&(Attribute, "#[derive(Debug)]")));
    }

    #[test]
    fn lifetime_vs_char() {
        assert!(kinds("fn f<'a>(x: &'a str)").contains(&(Lifetime, "'a")));
        assert!(kinds("let c = 'a';").contains(&(String, "'a'")));
        assert!(kinds(r"let c = '\'';").contains(&(String, r"'\''")));
    }

    #[test]
    fn string_escape_and_cover() {
        let line = r#"let s = "a \" b"; // x"#;
        assert!(kinds(line).contains(&(String, r#""a \" b""#)));
        let toks = tokenize(Lang::Rust, line);
        assert_eq!(toks.last().unwrap().1.end, line.len());
    }

    #[test]
    fn other_langs() {
        let t = tokenize(Lang::Json, r#"{"a": "b", "n": -1.5, "t": true}"#);
        assert!(t.iter().filter(|(k, _)| *k == Function).count() == 3);
        let t = tokenize(Lang::Shell, "$ cargo add --dev anvil-ui");
        assert!(t.iter().any(|(k, r)| *k == Function && &"$ cargo add --dev anvil-ui"[r.clone()] == "cargo"));
        assert!(t.iter().any(|(k, _)| *k == Attribute));
        let t = tokenize(Lang::Toml, "[dependencies]");
        assert_eq!(t, vec![(Type, 0..14)]);
    }
}
