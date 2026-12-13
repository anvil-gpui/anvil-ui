//! Markdown viewer: headings, lists, task lists, tables, quotes, links and highlighted code (react-markdown style).

#[cfg(target_os = "windows")]
const MONO: &str = "Cascadia Code";
#[cfg(target_os = "macos")]
const MONO: &str = "Menlo";
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
const MONO: &str = "DejaVu Sans Mono";

use std::{cell::Cell, ops::Range, rc::Rc};

use gpui::{
    AnyElement, App, ElementId, FontStyle, FontWeight, HighlightStyle, InteractiveText,
    IntoElement, ParentElement, RenderOnce, SharedString, StrikethroughStyle, Styled, StyledText,
    UnderlineStyle, Window, div, prelude::*, px, relative,
};

use anvil_ui::code_block::Lang;
use anvil_ui::{CodeBlock, Divider, Theme};

#[derive(Clone, Debug, PartialEq)]
pub enum Inline {
    Text(String),
    Bold(Vec<Inline>),
    Italic(Vec<Inline>),
    Code(String),
    Link { text: Vec<Inline>, url: String },
    Strike(Vec<Inline>),
    /// Task-list box; only produced as the first inline of a list item.
    Check(bool),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Block {
    Heading(u8, Vec<Inline>),
    Paragraph(Vec<Inline>),
    Code { lang: String, code: String },
    Quote(Vec<Block>),
    List { ordered: bool, start: u32, items: Vec<Vec<Inline>> },
    Rule,
    Table { head: Vec<Vec<Inline>>, rows: Vec<Vec<Vec<Inline>>> },
}

// ---------------------------------------------------------------- parser

fn run(b: &[u8], i: usize, ch: u8) -> usize {
    b[i..].iter().take_while(|&&c| c == ch).count()
}

/// Start of the next run of exactly `n` `ch` bytes at or after `from`.
fn find_run(b: &[u8], from: usize, ch: u8, n: usize) -> Option<usize> {
    let mut j = from;
    while j < b.len() {
        if b[j] == ch {
            let r = run(b, j, ch);
            if r == n {
                return Some(j);
            }
            j += r;
        } else {
            j += 1;
        }
    }
    None
}

/// Position of the closing delimiter for an `n`-long opener, skipping code spans and escapes.
fn find_close(b: &[u8], from: usize, ch: u8, n: usize) -> Option<usize> {
    let mut j = from;
    while j < b.len() {
        let c = b[j];
        if c == b'\\' {
            j += 2;
        } else if c == b'`' {
            let r = run(b, j, c);
            j = find_run(b, j + r, c, r).map_or(j + r, |e| e + r);
        } else if c == ch {
            let r = run(b, j, c);
            // a lone `*` must not close on the middle of `**`
            if r >= n && (n != 1 || r != 2) {
                return Some(j + r - n);
            }
            j += r;
        } else {
            j += 1;
        }
    }
    None
}

fn try_span(s: &str, i: usize) -> Option<(Inline, usize)> {
    let b = s.as_bytes();
    match b[i] {
        b'`' => {
            let n = run(b, i, b'`');
            let e = find_run(b, i + n, b'`', n)?;
            let code = &s[i + n..e];
            let code = match (code.strip_prefix(' '), code.strip_suffix(' ')) {
                (Some(_), Some(_)) if code.trim() != "" => &code[1..code.len() - 1],
                _ => code,
            };
            Some((Inline::Code(code.to_string()), e + n))
        }
        b'[' => {
            let (mut depth, mut close) = (0, None);
            for (k, &c) in b.iter().enumerate().skip(i) {
                match c {
                    b'[' => depth += 1,
                    b']' => {
                        depth -= 1;
                        if depth == 0 {
                            close = Some(k);
                            break;
                        }
                    }
                    _ => {}
                }
            }
            let close = close?;
            if b.get(close + 1) != Some(&b'(') {
                return None;
            }
            let end = close + 2 + s[close + 2..].find(')')?;
            let url = s[close + 2..end].split_whitespace().next().unwrap_or("");
            Some((Inline::Link { text: inlines(&s[i + 1..close]), url: url.to_string() }, end + 1))
        }
        ch @ (b'*' | b'_' | b'~') => {
            let n = run(b, i, ch).min(3);
            if (ch == b'~' && n != 2) || run(b, i, ch) > 3 {
                return None;
            }
            if s[i + n..].chars().next().is_none_or(char::is_whitespace) {
                return None;
            }
            if ch == b'_' && s[..i].chars().last().is_some_and(char::is_alphanumeric) {
                return None;
            }
            let close = find_close(b, i + n, ch, n)?;
            let body = &s[i + n..close];
            if body.is_empty() || body.ends_with(char::is_whitespace) {
                return None;
            }
            let inner = inlines(body);
            let node = match (ch, n) {
                (b'~', _) => Inline::Strike(inner),
                (_, 1) => Inline::Italic(inner),
                (_, 2) => Inline::Bold(inner),
                _ => Inline::Bold(vec![Inline::Italic(inner)]),
            };
            Some((node, close + n))
        }
        _ => None,
    }
}

fn flush(out: &mut Vec<Inline>, buf: &mut String) {
    if !buf.is_empty() {
        out.push(Inline::Text(std::mem::take(buf)));
    }
}

fn inlines(s: &str) -> Vec<Inline> {
    let (b, mut out, mut buf, mut i) = (s.as_bytes(), Vec::new(), String::new(), 0);
    while i < b.len() {
        if b[i] == b'\\' && b.get(i + 1).is_some_and(u8::is_ascii_punctuation) {
            buf.push(b[i + 1] as char);
            i += 2;
        } else if let Some((node, next)) = try_span(s, i) {
            flush(&mut out, &mut buf);
            out.push(node);
            i = next;
        } else {
            let ch = s[i..].chars().next().unwrap();
            buf.push(ch);
            i += ch.len_utf8();
        }
    }
    flush(&mut out, &mut buf);
    out
}

fn list_marker(l: &str) -> Option<(bool, u32, &str)> {
    let t = l.trim_start();
    if let Some(rest) = t.strip_prefix(['-', '*', '+']).and_then(|r| r.strip_prefix(' ')) {
        return Some((false, 0, rest));
    }
    let d = t.bytes().take_while(u8::is_ascii_digit).count();
    let rest = t[d..].strip_prefix(['.', ')']).and_then(|r| r.strip_prefix(' '))?;
    (1..=9).contains(&d).then(|| (true, t[..d].parse().unwrap_or(1), rest))
}

fn is_rule(l: &str) -> bool {
    let t: String = l.chars().filter(|c| !c.is_whitespace()).collect();
    t.len() >= 3 && ['-', '*', '_'].iter().any(|&c| t.chars().all(|x| x == c))
}

fn heading(l: &str) -> Option<(u8, &str)> {
    let t = l.trim_start();
    let n = t.bytes().take_while(|&c| c == b'#').count();
    let rest = &t[n..];
    ((1..=6).contains(&n) && (rest.is_empty() || rest.starts_with(' '))).then(|| (n as u8, rest.trim()))
}

fn fence(l: &str) -> Option<(&str, &str)> {
    let t = l.trim_start();
    let m = if t.starts_with("```") { "```" } else if t.starts_with("~~~") { "~~~" } else { return None };
    Some((m, t[3..].trim()))
}

fn starts_block(l: &str) -> bool {
    heading(l).is_some()
        || fence(l).is_some()
        || l.trim_start().starts_with('>')
        || is_rule(l)
        || list_marker(l).is_some_and(|(ordered, n, _)| !ordered || n == 1)
}

fn cells(l: &str) -> Vec<&str> {
    let t = l.trim();
    let t = t.strip_prefix('|').unwrap_or(t);
    t.strip_suffix('|').unwrap_or(t).split('|').map(str::trim).collect()
}

fn is_sep(l: &str) -> bool {
    l.contains('-')
        && cells(l).iter().all(|c| !c.is_empty() && c.trim_matches(':').chars().all(|x| x == '-') && c.contains('-'))
}

fn item(text: &str) -> Vec<Inline> {
    let (check, rest) = if let Some(r) = text.strip_prefix("[ ] ") {
        (Some(false), r)
    } else if let Some(r) = text.strip_prefix("[x] ").or_else(|| text.strip_prefix("[X] ")) {
        (Some(true), r)
    } else {
        (None, text)
    };
    check.map(Inline::Check).into_iter().chain(inlines(rest)).collect()
}

// ponytail: nested lists are flattened (no indentation); no fenced code / paragraphs inside list items; table alignment ignored; no HTML, images, footnotes or reference links.
pub fn parse(src: &str) -> Vec<Block> {
    let lines: Vec<&str> = src.lines().collect();
    let (mut out, mut i) = (Vec::new(), 0);
    while i < lines.len() {
        let l = lines[i];
        if l.trim().is_empty() {
            i += 1;
        } else if let Some((marker, lang)) = fence(l) {
            let mut code = Vec::new();
            i += 1;
            while i < lines.len() && !lines[i].trim_start().starts_with(marker) {
                code.push(lines[i]);
                i += 1;
            }
            i += 1; // closing fence
            out.push(Block::Code { lang: lang.to_string(), code: code.join("\n") });
        } else if let Some((n, text)) = heading(l) {
            out.push(Block::Heading(n, inlines(text)));
            i += 1;
        } else if is_rule(l) {
            out.push(Block::Rule);
            i += 1;
        } else if l.trim_start().starts_with('>') {
            let mut inner = Vec::new();
            while i < lines.len() && lines[i].trim_start().starts_with('>') {
                let t = lines[i].trim_start()[1..].to_string();
                inner.push(t.strip_prefix(' ').map(str::to_string).unwrap_or(t));
                i += 1;
            }
            out.push(Block::Quote(parse(&inner.join("\n"))));
        } else if let Some((ordered, start, _)) = list_marker(l) {
            let mut items: Vec<String> = Vec::new();
            while i < lines.len() {
                let l = lines[i];
                if l.trim().is_empty() {
                    // a blank line only ends the list when no more items follow
                    match lines[i..].iter().position(|x| !x.trim().is_empty()) {
                        Some(k) if list_marker(lines[i + k]).is_some() => i += k,
                        _ => break,
                    }
                } else if let Some((o, _, rest)) = list_marker(l) {
                    if o != ordered && !l.starts_with(' ') {
                        break;
                    }
                    items.push(rest.to_string());
                    i += 1;
                } else if l.starts_with(' ') || !starts_block(l) {
                    let last = items.last_mut().unwrap();
                    last.push(' ');
                    last.push_str(l.trim());
                    i += 1;
                } else {
                    break;
                }
            }
            out.push(Block::List { ordered, start, items: items.iter().map(|t| item(t)).collect() });
        } else if l.contains('|') && lines.get(i + 1).is_some_and(|s| is_sep(s)) {
            let head = cells(l).into_iter().map(inlines).collect();
            i += 2;
            let mut rows = Vec::new();
            while i < lines.len() && lines[i].contains('|') && !lines[i].trim().is_empty() {
                rows.push(cells(lines[i]).into_iter().map(inlines).collect());
                i += 1;
            }
            out.push(Block::Table { head, rows });
        } else {
            let mut text = l.trim().to_string();
            i += 1;
            while i < lines.len() && !lines[i].trim().is_empty() && !starts_block(lines[i]) {
                text.push(' ');
                text.push_str(lines[i].trim());
                i += 1;
            }
            out.push(Block::Paragraph(inlines(&text)));
        }
    }
    out
}

// ---------------------------------------------------------------- render

type LinkHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// Markdown document renderer. Stateless; `id` namespaces the code-block copy buttons and links.
// ponytail: links have no hover/pointer cursor; inline code uses the surrounding font size; no text selection.
#[derive(IntoElement)]
pub struct Markdown {
    id: ElementId,
    source: SharedString,
    on_link: Option<LinkHandler>,
}

impl Markdown {
    pub fn new(id: impl Into<ElementId>, source: impl Into<SharedString>) -> Self {
        Self { id: id.into(), source: source.into(), on_link: None }
    }

    /// Called with the URL of a clicked link. Default: `cx.open_url` for http, https and mailto links only.
    pub fn on_link(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_link = Some(Rc::new(f));
        self
    }
}

struct Ctx {
    th: Theme,
    id: ElementId,
    link: LinkHandler,
    n: Cell<usize>,
}

impl Ctx {
    fn next_id(&self) -> ElementId {
        self.n.set(self.n.get() + 1);
        (self.id.clone(), format!("m{}", self.n.get())).into()
    }
}

#[derive(Clone, Copy, Default)]
struct St {
    bold: bool,
    italic: bool,
    strike: bool,
    code: bool,
    link: bool,
}

#[derive(Default)]
struct Flat {
    text: String,
    runs: Vec<(Range<usize>, HighlightStyle)>,
    mono: Vec<(Range<usize>, SharedString)>,
    links: Vec<(Range<usize>, SharedString)>,
}

fn flat(f: &mut Flat, th: &Theme, inls: &[Inline], st: St) {
    for inl in inls {
        match inl {
            Inline::Text(t) => leaf(f, th, t, st),
            Inline::Code(t) => leaf(f, th, t, St { code: true, ..st }),
            Inline::Check(on) => leaf(f, th, if *on { "☑ " } else { "☐ " }, st),
            Inline::Bold(x) => flat(f, th, x, St { bold: true, ..st }),
            Inline::Italic(x) => flat(f, th, x, St { italic: true, ..st }),
            Inline::Strike(x) => flat(f, th, x, St { strike: true, ..st }),
            Inline::Link { text, url } => {
                let start = f.text.len();
                flat(f, th, text, St { link: true, ..st });
                f.links.push((start..f.text.len(), url.clone().into()));
            }
        }
    }
}

fn leaf(f: &mut Flat, th: &Theme, t: &str, st: St) {
    if t.is_empty() {
        return;
    }
    let range = f.text.len()..f.text.len() + t.len();
    f.text.push_str(t);
    let color = if st.link { Some(th.primary) } else { None };
    let line = |c| (px(1.), Some(c));
    let hs = HighlightStyle {
        color,
        font_weight: st.bold.then_some(FontWeight::BOLD),
        font_style: st.italic.then_some(FontStyle::Italic),
        background_color: st.code.then(|| th.foreground.opacity(0.1)),
        underline: st.link.then(|| {
            let (thickness, color) = line(th.primary);
            UnderlineStyle { thickness, color, wavy: false }
        }),
        strikethrough: st.strike.then(|| StrikethroughStyle { thickness: px(1.), color: None }),
        ..Default::default()
    };
    if st.code {
        f.mono.push((range.clone(), MONO.into()));
    }
    f.runs.push((range, hs));
}

fn text_el(cx: &Ctx, inls: &[Inline]) -> AnyElement {
    let mut f = Flat::default();
    flat(&mut f, &cx.th, inls, St::default());
    let styled = StyledText::new(f.text)
        .with_highlights(f.runs)
        .with_font_family_overrides(f.mono);
    if f.links.is_empty() {
        return styled.into_any_element();
    }
    let (ranges, urls): (Vec<_>, Vec<_>) = f.links.into_iter().unzip();
    let on_link = cx.link.clone();
    InteractiveText::new(cx.next_id(), styled)
        .on_click(ranges, move |ix, window, app| on_link(&urls[ix], window, app))
        .into_any_element()
}

fn lang_of(s: &str) -> Lang {
    match s.split_whitespace().next().unwrap_or("") {
        "rust" | "rs" => Lang::Rust,
        "toml" => Lang::Toml,
        "json" => Lang::Json,
        "sh" | "bash" | "shell" => Lang::Shell,
        _ => Lang::Plain,
    }
}

fn block(cx: &Ctx, b: &Block) -> AnyElement {
    let th = &cx.th;
    match b {
        Block::Heading(level, x) => {
            let d = div().mt_2().font_weight(FontWeight::SEMIBOLD).child(text_el(cx, x));
            match level {
                1 => d.text_2xl().pb_2().border_b_1().border_color(th.border),
                2 => d.text_xl().mt_4(),
                3 => d.text_lg(),
                _ => d.text_base(),
            }
            .into_any_element()
        }
        Block::Paragraph(x) => div().child(text_el(cx, x)).into_any_element(),
        Block::Code { lang, code } => {
            CodeBlock::new(cx.next_id(), code.clone()).language(lang_of(lang)).into_any_element()
        }
        Block::Rule => Divider::new().into_any_element(),
        Block::Quote(inner) => div()
            .flex()
            .child(div().w(px(3.)).flex_none().rounded_full().bg(th.border))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .pl_4()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .text_color(th.muted)
                    .children(inner.iter().map(|b| block(cx, b))),
            )
            .into_any_element(),
        Block::List { ordered, start, items } => div()
            .flex()
            .flex_col()
            .gap_1()
            .children(items.iter().enumerate().map(|(i, it)| {
                let (task, body) = match it.split_first() {
                    Some((Inline::Check(on), rest)) => (Some(*on), rest),
                    _ => (None, &it[..]),
                };
                let gutter = div().w(px(24.)).flex_none().flex().justify_end().pr_2();
                let gutter = match task {
                    Some(on) => gutter.child(
                        div()
                            .mt(px(5.))
                            .size(px(16.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(4.))
                            .border_2()
                            .text_size(px(10.))
                            .border_color(if on { th.primary } else { th.default })
                            .when(on, |d| d.bg(th.primary).text_color(th.primary_foreground))
                            .child(if on { "✓" } else { "" }),
                    ),
                    None if *ordered => gutter.text_color(th.muted).child(format!("{}.", *start as usize + i)),
                    None => gutter.text_color(th.muted).child("•"),
                };
                div().flex().child(gutter).child(div().flex_1().min_w_0().child(text_el(cx, body)))
            }))
            .into_any_element(),
        Block::Table { head, rows } => {
            let row = |cells: &Vec<Vec<Inline>>, header: bool| {
                div()
                    .flex()
                    .when(header, |d| d.bg(th.foreground.opacity(0.06)).font_weight(FontWeight::SEMIBOLD))
                    .when(!header, |d| d.border_t_1().border_color(th.border))
                    .children(
                        cells
                            .iter()
                            .map(|c| div().flex_1().min_w_0().px_3().py_2().child(text_el(cx, c))),
                    )
            };
            div()
                .flex()
                .flex_col()
                .border_1()
                .border_color(th.border)
                .rounded_lg()
                .overflow_hidden()
                .child(row(head, true))
                .children(rows.iter().map(|r| row(r, false)))
                .into_any_element()
        }
    }
}

impl RenderOnce for Markdown {
    fn render(self, _window: &mut Window, app: &mut App) -> impl IntoElement {
        let cx = Ctx {
            th: Theme::of(app),
            id: self.id.clone(),
            link: self.on_link.unwrap_or_else(|| {
                Rc::new(|url, _, app| {
                    if safe_url(url) {
                        app.open_url(url)
                    }
                })
            }),
            n: Cell::new(0),
        };
        div()
            .id(self.id)
            .flex()
            .flex_col()
            .gap_4()
            .w_full()
            .text_color(cx.th.foreground)
            .line_height(relative(1.6))
            .children(parse(&self.source).iter().map(|b| block(&cx, b)))
    }
}

/// Only web and mail links open by default; `file:`, `javascript:` and app protocols are ignored.
pub fn safe_url(url: &str) -> bool {
    let u = url.trim().to_ascii_lowercase();
    ["https://", "http://", "mailto:"].iter().any(|p| u.starts_with(p))
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_web_links_open() {
        assert!(super::safe_url("https://github.com"));
        assert!(super::safe_url(" MAILTO:a@b.example"));
        assert!(!super::safe_url("file:///C:/Windows/System32/calc.exe"));
        assert!(!super::safe_url("javascript:alert(1)"));
        assert!(!super::safe_url("ms-settings:"));
    }
    use super::{Block::{self, *}, Inline::{Code as IC, *}, *};

    fn t(s: &str) -> Inline {
        Text(s.into())
    }

    #[test]
    fn headings_and_paragraph() {
        assert_eq!(parse("# Hi\n\n### Deep *x*\nline one\nline two"), vec![
            Heading(1, vec![t("Hi")]),
            Heading(3, vec![t("Deep "), Italic(vec![t("x")])]),
            Paragraph(vec![t("line one line two")]),
        ]);
    }

    #[test]
    fn emphasis_nesting() {
        assert_eq!(inlines("**bold *it***"), vec![Bold(vec![t("bold "), Italic(vec![t("it")])])]);
        assert_eq!(inlines("~~gone~~ and snake_case_name"), vec![Strike(vec![t("gone")]), t(" and snake_case_name")]);
        assert_eq!(inlines("2 * 3 * 4"), vec![t("2 * 3 * 4")]);
    }

    #[test]
    fn code_with_stars_and_links() {
        assert_eq!(inlines("`a*b*` *x*"), vec![IC("a*b*".into()), t(" "), Italic(vec![t("x")])]);
        assert_eq!(
            inlines("see [the **docs**](https://x.dev/a) now"),
            vec![t("see "), Link { text: vec![t("the "), Bold(vec![t("docs")])], url: "https://x.dev/a".into() }, t(" now")]
        );
        assert_eq!(inlines(r"\*lit\*"), vec![t("*lit*")]);
    }

    #[test]
    fn fenced_code() {
        assert_eq!(parse("```rust\nfn a() {}\n\n# not heading\n```\nafter"), vec![
            Block::Code { lang: "rust".into(), code: "fn a() {}\n\n# not heading".into() },
            Paragraph(vec![t("after")]),
        ]);
        assert_eq!(lang_of("bash"), Lang::Shell);
        assert_eq!(lang_of("zig"), Lang::Plain);
    }

    #[test]
    fn lists() {
        assert_eq!(parse("3. a\n4. b\n\n5. c"), vec![List {
            ordered: true,
            start: 3,
            items: vec![vec![t("a")], vec![t("b")], vec![t("c")]],
        }]);
        assert_eq!(parse("- [x] done\n- [ ] todo\n  - nested"), vec![List {
            ordered: false,
            start: 0,
            items: vec![vec![Check(true), t("done")], vec![Check(false), t("todo")], vec![t("nested")]],
        }]);
    }

    #[test]
    fn table_quote_rule() {
        assert_eq!(parse("| A | B |\n|---|:-:|\n| 1 | `2` |\n---"), vec![
            Table {
                head: vec![vec![t("A")], vec![t("B")]],
                rows: vec![vec![vec![t("1")], vec![IC("2".into())]]],
            },
            Rule,
        ]);
        assert_eq!(parse("> quoted\n> - item"), vec![Quote(vec![
            Paragraph(vec![t("quoted")]),
            List { ordered: false, start: 0, items: vec![vec![t("item")]] },
        ])]);
    }
}
