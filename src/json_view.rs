//! Collapsible JSON tree viewer (react-json-view / devtools style), virtualised with `uniform_list`.

use std::collections::HashSet;
use std::fmt;

use gpui::{
    Context, EventEmitter, Hsla, InteractiveElement, IntoElement, ParentElement, Render,
    SharedString, StatefulInteractiveElement, Styled, UniformListScrollHandle, Window, div, hsla,
    px, uniform_list,
};

use anvil_ui::Theme;

use anvil_ui::code_block::MONO;

const ROW_H: f32 = 24.;
const INDENT: f32 = 16.;
// ponytail: nesting cap keeps the recursive parser from overflowing the stack; raise or go iterative.
const MAX_DEPTH: usize = 128;

/// A parsed JSON value. Objects keep source order.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// `null`
    Null,
    /// `true` / `false`
    Bool(bool),
    /// A number, kept as its source text so nothing is rounded.
    Num(String),
    /// A string with escapes resolved.
    Str(String),
    /// An array.
    Array(Vec<Value>),
    /// An object as ordered key/value pairs.
    Object(Vec<(String, Value)>),
}

/// Why [`parse`] / [`JsonView::new`] rejected the input.
#[derive(Clone, Debug, PartialEq)]
pub struct ParseError {
    /// Human readable reason.
    pub message: String,
    /// Byte offset in the source where parsing failed.
    pub offset: usize,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at byte {}", self.message, self.offset)
    }
}

impl std::error::Error for ParseError {}

struct Parser<'a> {
    s: &'a [u8],
    src: &'a str,
    i: usize,
}

impl Parser<'_> {
    fn err<T>(&self, message: &str) -> Result<T, ParseError> {
        Err(ParseError { message: message.into(), offset: self.i })
    }

    fn ws(&mut self) {
        while matches!(self.s.get(self.i), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.i += 1;
        }
    }

    fn eat(&mut self, c: u8) -> bool {
        self.ws();
        let hit = self.s.get(self.i) == Some(&c);
        if hit {
            self.i += 1;
        }
        hit
    }

    fn lit(&mut self, word: &str, v: Value) -> Result<Value, ParseError> {
        if self.src[self.i..].starts_with(word) {
            self.i += word.len();
            Ok(v)
        } else {
            self.err("invalid literal")
        }
    }

    fn value(&mut self, depth: usize) -> Result<Value, ParseError> {
        if depth > MAX_DEPTH {
            return self.err("nesting too deep");
        }
        self.ws();
        match self.s.get(self.i) {
            None => self.err("unexpected end of input"),
            Some(b'{') => {
                self.i += 1;
                let mut out = Vec::new();
                if self.eat(b'}') {
                    return Ok(Value::Object(out));
                }
                loop {
                    self.ws();
                    if self.s.get(self.i) != Some(&b'"') {
                        return self.err("expected string key");
                    }
                    let k = self.string()?;
                    if !self.eat(b':') {
                        return self.err("expected ':'");
                    }
                    out.push((k, self.value(depth + 1)?));
                    if self.eat(b',') {
                        continue;
                    }
                    if self.eat(b'}') {
                        return Ok(Value::Object(out));
                    }
                    return self.err("expected ',' or '}'");
                }
            }
            Some(b'[') => {
                self.i += 1;
                let mut out = Vec::new();
                if self.eat(b']') {
                    return Ok(Value::Array(out));
                }
                loop {
                    out.push(self.value(depth + 1)?);
                    if self.eat(b',') {
                        continue;
                    }
                    if self.eat(b']') {
                        return Ok(Value::Array(out));
                    }
                    return self.err("expected ',' or ']'");
                }
            }
            Some(b'"') => Ok(Value::Str(self.string()?)),
            Some(b't') => self.lit("true", Value::Bool(true)),
            Some(b'f') => self.lit("false", Value::Bool(false)),
            Some(b'n') => self.lit("null", Value::Null),
            Some(b'-' | b'0'..=b'9') => self.number(),
            Some(_) => self.err("unexpected character"),
        }
    }

    fn digits(&mut self) -> bool {
        let start = self.i;
        while matches!(self.s.get(self.i), Some(b'0'..=b'9')) {
            self.i += 1;
        }
        self.i > start
    }

    fn number(&mut self) -> Result<Value, ParseError> {
        let start = self.i;
        if self.s[self.i] == b'-' {
            self.i += 1;
        }
        if self.s.get(self.i) == Some(&b'0') {
            self.i += 1; // no leading zeros: "01" fails later as trailing characters
        } else if !self.digits() {
            return self.err("invalid number");
        }
        if self.s.get(self.i) == Some(&b'.') {
            self.i += 1;
            if !self.digits() {
                return self.err("expected digits after '.'");
            }
        }
        if matches!(self.s.get(self.i), Some(b'e' | b'E')) {
            self.i += 1;
            if matches!(self.s.get(self.i), Some(b'+' | b'-')) {
                self.i += 1;
            }
            if !self.digits() {
                return self.err("expected exponent digits");
            }
        }
        Ok(Value::Num(self.src[start..self.i].to_string()))
    }

    fn hex4(&mut self) -> Result<u32, ParseError> {
        let h = self.src.get(self.i..self.i + 4).and_then(|h| u32::from_str_radix(h, 16).ok());
        match h {
            Some(n) if self.s[self.i] != b'+' => {
                self.i += 4;
                Ok(n)
            }
            _ => self.err("invalid \\u escape"),
        }
    }

    fn string(&mut self) -> Result<String, ParseError> {
        self.i += 1; // opening quote
        let mut out = String::new();
        loop {
            let Some(&c) = self.s.get(self.i) else { return self.err("unterminated string") };
            match c {
                b'"' => {
                    self.i += 1;
                    return Ok(out);
                }
                b'\\' => {
                    self.i += 1;
                    let Some(&e) = self.s.get(self.i) else { return self.err("unterminated string") };
                    self.i += 1;
                    out.push(match e {
                        b'"' => '"',
                        b'\\' => '\\',
                        b'/' => '/',
                        b'b' => '\u{8}',
                        b'f' => '\u{c}',
                        b'n' => '\n',
                        b'r' => '\r',
                        b't' => '\t',
                        b'u' => {
                            let hi = self.hex4()?;
                            let cp = if (0xD800..0xDC00).contains(&hi) {
                                if !self.src[self.i..].starts_with("\\u") {
                                    return self.err("unpaired surrogate");
                                }
                                self.i += 2;
                                let lo = self.hex4()?;
                                if !(0xDC00..0xE000).contains(&lo) {
                                    return self.err("unpaired surrogate");
                                }
                                0x10000 + ((hi - 0xD800) << 10) + (lo - 0xDC00)
                            } else {
                                hi
                            };
                            match char::from_u32(cp) {
                                Some(ch) => ch,
                                None => return self.err("invalid code point"),
                            }
                        }
                        _ => {
                            self.i -= 1;
                            return self.err("invalid escape");
                        }
                    });
                }
                0..=0x1f => return self.err("control character in string"),
                _ => {
                    // copy one whole UTF-8 char (src is valid UTF-8, i is on a boundary)
                    let ch = self.src[self.i..].chars().next().unwrap();
                    out.push(ch);
                    self.i += ch.len_utf8();
                }
            }
        }
    }
}

/// Parses a complete JSON document; trailing non-whitespace is an error.
pub fn parse(src: &str) -> Result<Value, ParseError> {
    let mut p = Parser { s: src.as_bytes(), src, i: 0 };
    let v = p.value(0)?;
    p.ws();
    if p.i != src.len() {
        return p.err("trailing characters");
    }
    Ok(v)
}

/// Appends an object key to a path: `$.name`, or `$["odd key"]` when not identifier-like.
fn key_path(parent: &str, key: &str) -> String {
    let ident = !key.is_empty()
        && !key.starts_with(|c: char| c.is_ascii_digit())
        && key.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '$');
    if ident { format!("{parent}.{key}") } else { format!("{parent}[{key:?}]") }
}

/// Appends an array index to a path: `$.users[2]`.
fn index_path(parent: &str, i: usize) -> String {
    format!("{parent}[{i}]")
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Obj,
    Arr,
    Str,
    Num,
    Bool,
    Null,
}

struct Row {
    depth: usize,
    path: SharedString,
    /// Object key (quoted) or array index; `None` for the root.
    key: Option<(SharedString, bool)>,
    kind: Kind,
    /// Scalar text, or `{3}` / `[12]` for containers.
    text: SharedString,
    open: bool,
}

fn scalar(v: &Value) -> (Kind, String) {
    match v {
        Value::Null => (Kind::Null, "null".into()),
        Value::Bool(b) => (Kind::Bool, b.to_string()),
        Value::Num(n) => (Kind::Num, n.clone()),
        Value::Str(s) => (Kind::Str, format!("{s:?}")),
        Value::Array(a) => (Kind::Arr, format!("[{}]", a.len())),
        Value::Object(o) => (Kind::Obj, format!("{{{}}}", o.len())),
    }
}

/// Depth-first visible rows; children of a container appear only if its path is in `open`.
fn flatten(v: &Value, open: &HashSet<SharedString>) -> Vec<Row> {
    fn go(
        v: &Value,
        path: String,
        key: Option<(SharedString, bool)>,
        depth: usize,
        open: &HashSet<SharedString>,
        out: &mut Vec<Row>,
    ) {
        let (kind, text) = scalar(v);
        let path: SharedString = path.into();
        let is_open = open.contains(&path);
        out.push(Row { depth, path: path.clone(), key, kind, text: text.into(), open: is_open });
        if !is_open {
            return;
        }
        match v {
            Value::Array(a) => {
                for (i, c) in a.iter().enumerate() {
                    go(c, index_path(&path, i), Some((i.to_string().into(), false)), depth + 1, open, out);
                }
            }
            Value::Object(o) => {
                for (k, c) in o {
                    go(c, key_path(&path, k), Some((format!("{k:?}").into(), true)), depth + 1, open, out);
                }
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    go(v, "$".into(), None, 0, open, &mut out);
    out
}

/// Paths of every container at depth `< limit` (`usize::MAX` = all).
fn containers(v: &Value, limit: usize) -> HashSet<SharedString> {
    fn go(v: &Value, path: String, depth: usize, limit: usize, out: &mut HashSet<SharedString>) {
        if depth >= limit {
            return;
        }
        match v {
            Value::Array(a) => {
                for (i, c) in a.iter().enumerate() {
                    go(c, index_path(&path, i), depth + 1, limit, out);
                }
            }
            Value::Object(o) => {
                for (k, c) in o {
                    go(c, key_path(&path, k), depth + 1, limit, out);
                }
            }
            _ => return,
        }
        out.insert(path.into());
    }
    let mut out = HashSet::new();
    go(v, "$".into(), 0, limit, &mut out);
    out
}

/// Events emitted by [`JsonView`].
pub enum JsonViewEvent {
    /// A row was clicked; the payload is its path, e.g. `$.users[2].name`.
    Select(SharedString),
}

// ponytail: the visible row list is rebuilt on every render (fine to ~10^5 rows), cache it
// for bigger documents; no keyboard navigation, copy, or search.
/// Collapsible JSON tree. Build with [`JsonView::new`]; clicking a row selects it and emits
/// [`JsonViewEvent::Select`].
pub struct JsonView {
    root: Value,
    open: HashSet<SharedString>,
    selected: Option<SharedString>,
    scroll: UniformListScrollHandle,
}

impl EventEmitter<JsonViewEvent> for JsonView {}

impl JsonView {
    /// Parses `source`; the first two levels start expanded.
    pub fn new(source: &str) -> Result<Self, ParseError> {
        let root = parse(source)?;
        let open = containers(&root, 2);
        Ok(Self { root, open, selected: None, scroll: UniformListScrollHandle::new() })
    }

    /// Initially expands containers shallower than `n` levels (0 = all collapsed).
    pub fn expand_depth(mut self, n: usize) -> Self {
        self.open = containers(&self.root, n);
        self
    }

    /// Expands every object and array.
    pub fn expand_all(&mut self, cx: &mut Context<Self>) {
        self.open = containers(&self.root, usize::MAX);
        cx.notify();
    }

    /// Collapses everything down to the root row.
    pub fn collapse_all(&mut self, cx: &mut Context<Self>) {
        self.open.clear();
        cx.notify();
    }

    /// Path of the selected row, if any.
    pub fn selected(&self) -> Option<SharedString> {
        self.selected.clone()
    }

    fn click(&mut self, path: SharedString, branch: bool, cx: &mut Context<Self>) {
        if branch && !self.open.remove(&path) {
            self.open.insert(path.clone());
        }
        self.selected = Some(path.clone());
        cx.emit(JsonViewEvent::Select(path));
        cx.notify();
    }
}

impl Render for JsonView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let rows = flatten(&self.root, &self.open);
        let view = cx.entity();
        let selected = self.selected.clone();
        let (border, fg, muted, primary, hover) =
            (theme.border, theme.foreground, theme.muted, theme.primary, theme.default.opacity(0.4));
        // ponytail: fixed value colours (not themed), readable on both light and dark; move into Theme if needed.
        let (c_str, c_num, c_bool): (Hsla, Hsla, Hsla) =
            (hsla(0.33, 0.5, 0.55, 1.), hsla(0.07, 0.85, 0.6, 1.), hsla(0.75, 0.5, 0.7, 1.));

        let list = uniform_list("anvil-json-view", rows.len(), move |range, _, _| {
            range
                .map(|ix| {
                    let r = &rows[ix];
                    let branch = matches!(r.kind, Kind::Obj | Kind::Arr);
                    let (path, view) = (r.path.clone(), view.clone());
                    let is_sel = selected.as_ref() == Some(&r.path);
                    let mut row = div()
                        .id(("json-row", ix))
                        .relative()
                        .flex()
                        .items_center()
                        .gap_1()
                        .h(px(ROW_H))
                        .pl(px(8. + r.depth as f32 * INDENT))
                        .pr_2()
                        .text_sm()
                        .font_family(MONO)
                        .cursor_pointer()
                        .text_color(fg)
                        .on_click(move |_, _, cx| {
                            view.update(cx, |v, cx| v.click(path.clone(), branch, cx))
                        });
                    row = if is_sel {
                        row.bg(primary.opacity(0.2))
                    } else {
                        row.hover(move |s| s.bg(hover))
                    };
                    for d in 0..r.depth {
                        row = row.child(
                            div()
                                .absolute()
                                .top_0()
                                .bottom_0()
                                .left(px(8. + d as f32 * INDENT + 8.))
                                .w(px(1.))
                                .bg(border),
                        );
                    }
                    let chevron = if !branch { "" } else if r.open { "▾" } else { "▸" };
                    row = row.child(div().w(px(16.)).flex_none().text_center().text_color(muted).child(chevron));
                    if let Some((k, quoted)) = &r.key {
                        row = row
                            .child(div().flex_none().text_color(if *quoted { primary } else { muted }).child(k.clone()))
                            .child(div().flex_none().text_color(muted).child(":"));
                    }
                    let color = match r.kind {
                        Kind::Str => c_str,
                        Kind::Num => c_num,
                        Kind::Bool => c_bool,
                        Kind::Null | Kind::Obj | Kind::Arr => muted,
                    };
                    row.child(div().truncate().text_color(color).child(r.text.clone()))
                })
                .collect()
        })
        .track_scroll(&self.scroll)
        .size_full();

        div().size_full().child(list)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested() {
        let v = parse(r#" {"a": [1, {"b": null}, true], "c": {}} "#).unwrap();
        let Value::Object(o) = v else { panic!() };
        assert_eq!(o[0].0, "a");
        let Value::Array(a) = &o[0].1 else { panic!() };
        assert_eq!(a.len(), 3);
        assert_eq!(a[2], Value::Bool(true));
        assert_eq!(o[1].1, Value::Object(vec![]));
    }

    #[test]
    fn escapes() {
        assert_eq!(parse(r#""a\n\"\\\/é😀""#).unwrap(), Value::Str("a\n\"\\/é😀".into()));
        assert!(parse(r#""\ud83d""#).is_err());
        assert!(parse(r#""\q""#).is_err());
    }

    #[test]
    fn numbers() {
        for n in ["0", "-12", "3.5", "1e10", "-2.5E-3", "1e+2"] {
            assert_eq!(parse(n).unwrap(), Value::Num(n.into()));
        }
        for bad in ["01", "1.", "-", "1e", ".5"] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn error_offsets() {
        assert_eq!(parse("[1, 2,").unwrap_err().offset, 6);
        assert_eq!(parse(r#"{"a" 1}"#).unwrap_err().offset, 5);
        assert_eq!(parse("[1] x").unwrap_err().offset, 4);
        assert_eq!(parse("tru").unwrap_err().offset, 0);
    }

    #[test]
    fn path_builder() {
        assert_eq!(key_path("$", "name"), "$.name");
        assert_eq!(key_path("$", "odd key"), "$[\"odd key\"]");
        assert_eq!(key_path("$", "1x"), "$[\"1x\"]");
        assert_eq!(index_path(&key_path("$", "users"), 2), "$.users[2]");
    }

    #[test]
    fn flatten_paths_and_expansion() {
        let v = parse(r#"{"users":[{"name":"a"},{"name":"b"}],"n":1}"#).unwrap();
        let paths = |open: &HashSet<SharedString>| -> Vec<String> {
            flatten(&v, open).iter().map(|r| r.path.to_string()).collect()
        };
        assert_eq!(paths(&HashSet::new()), vec!["$"]);
        assert_eq!(paths(&containers(&v, 1)), vec!["$", "$.users", "$.n"]);
        let all = paths(&containers(&v, usize::MAX));
        assert!(all.contains(&"$.users[1].name".to_string()));
        assert_eq!(all.len(), 7);
    }
}
