//! Diff viewer, unified or split, with collapsed context and changed-span highlight (react-diff-viewer style).

#[cfg(target_os = "windows")]
const MONO: &str = "Cascadia Code";
#[cfg(target_os = "macos")]
const MONO: &str = "Menlo";
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
const MONO: &str = "DejaVu Sans Mono";

use std::{collections::HashSet, ops::Range};

use gpui::{
    AnyElement, Context, Div, Hsla, IntoElement, ParentElement, Render, SharedString, Styled, Window, div,
    prelude::*, px, rgb,
};

use anvil_ui::Theme;
use anvil_ui::button::{Button, Color, Size, Variant};
use anvil_ui::code_block::{Lang, TokenKind, tokenize};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Same,
    Add,
    Del,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct DiffLine {
    pub kind: Kind,
    pub old_no: Option<usize>,
    pub new_no: Option<usize>,
    pub text: String,
}

/// A run of changed lines plus context. `hidden_before` is the collapsed range of
/// unchanged lines between the previous hunk (or file start) and this one.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Hunk {
    pub range: Range<usize>,
    pub hidden_before: Range<usize>,
}

/// Line diff via an O(n*m) LCS table.
// ponytail: quadratic memory/time, fine for a few thousand lines; swap in Myers (O(ND)) for big files.
pub fn diff_lines(old: &str, new: &str) -> Vec<DiffLine> {
    let (a, b): (Vec<&str>, Vec<&str>) = (old.lines().collect(), new.lines().collect());
    let (n, m) = (a.len(), b.len());
    let mut dp = vec![vec![0u32; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            dp[i][j] = if a[i] == b[j] { dp[i + 1][j + 1] + 1 } else { dp[i + 1][j].max(dp[i][j + 1]) };
        }
    }
    let (mut i, mut j, mut out) = (0, 0, Vec::new());
    let mut push = |kind, o: Option<usize>, n: Option<usize>, t: &str| {
        out.push(DiffLine { kind, old_no: o, new_no: n, text: t.to_string() })
    };
    while i < n || j < m {
        if i < n && j < m && a[i] == b[j] {
            push(Kind::Same, Some(i + 1), Some(j + 1), a[i]);
            (i, j) = (i + 1, j + 1);
        } else if j >= m || (i < n && dp[i + 1][j] >= dp[i][j + 1]) {
            push(Kind::Del, Some(i + 1), None, a[i]);
            i += 1;
        } else {
            push(Kind::Add, None, Some(j + 1), b[j]);
            j += 1;
        }
    }
    out
}

/// Groups changes with `context` unchanged lines around them; overlapping groups merge.
pub fn hunks(lines: &[DiffLine], context: usize) -> Vec<Hunk> {
    let mut out: Vec<Hunk> = Vec::new();
    for (i, _) in lines.iter().enumerate().filter(|(_, l)| l.kind != Kind::Same) {
        let (s, e) = (i.saturating_sub(context), (i + context + 1).min(lines.len()));
        match out.last_mut() {
            Some(h) if s <= h.range.end => h.range.end = e,
            _ => {
                let prev = out.last().map_or(0, |h| h.range.end);
                out.push(Hunk { range: s..e, hidden_before: prev..s });
            }
        }
    }
    out
}

/// Pairs each del/add run (between unchanged lines) side by side, padding with None.
fn split_rows(lines: &[DiffLine]) -> Vec<(Option<&DiffLine>, Option<&DiffLine>)> {
    let (mut out, mut i) = (Vec::new(), 0);
    while i < lines.len() {
        if lines[i].kind == Kind::Same {
            out.push((Some(&lines[i]), Some(&lines[i])));
            i += 1;
            continue;
        }
        let (mut dels, mut adds) = (Vec::new(), Vec::new());
        while i < lines.len() && lines[i].kind != Kind::Same {
            if lines[i].kind == Kind::Del { dels.push(&lines[i]) } else { adds.push(&lines[i]) }
            i += 1;
        }
        for k in 0..dels.len().max(adds.len()) {
            out.push((dels.get(k).copied(), adds.get(k).copied()));
        }
    }
    out
}

/// Byte ranges that differ in a replaced pair (common prefix/suffix trimmed).
// ponytail: single changed span per line, not a real word diff.
fn inner_diff(a: &str, b: &str) -> Option<(Range<usize>, Range<usize>)> {
    let pre: usize = a.chars().zip(b.chars()).take_while(|(x, y)| x == y).map(|(c, _)| c.len_utf8()).sum();
    let suf: usize = a[pre..].chars().rev().zip(b[pre..].chars().rev()).take_while(|(x, y)| x == y).map(|(c, _)| c.len_utf8()).sum();
    (pre + suf > 0).then(|| (pre..a.len() - suf, pre..b.len() - suf))
}

fn color(kind: TokenKind) -> Hsla {
    rgb(match kind {
        TokenKind::Keyword => 0xc678dd,
        TokenKind::Type => 0xe5c07b,
        TokenKind::String => 0x98c379,
        TokenKind::Number | TokenKind::Lifetime => 0xd19a66,
        TokenKind::Comment => 0x6b7280,
        TokenKind::Function => 0x61afef,
        TokenKind::Macro => 0x56b6c2,
        TokenKind::Attribute => 0xe06c75,
        TokenKind::Punct => 0x9aa4b2,
        TokenKind::Plain => 0xe4e4e7,
    })
    .into()
}

/// Tokens split further at the highlight boundaries; bool = inside highlight.
fn segments(lang: Lang, text: &str, hl: Option<Range<usize>>) -> Vec<(TokenKind, Range<usize>, bool)> {
    let mut out = Vec::new();
    for (k, r) in tokenize(lang, text) {
        let Some(h) = &hl else {
            out.push((k, r, false));
            continue;
        };
        let parts = [(r.start, r.end.min(h.start)), (r.start.max(h.start), r.end.min(h.end)), (r.start.max(h.end), r.end)];
        for (ix, (a, b)) in parts.into_iter().enumerate() {
            if a < b {
                out.push((k, a..b, ix == 1));
            }
        }
    }
    out
}

#[derive(Clone, Copy)]
struct Palette {
    add: Hsla,
    del: Hsla,
    muted: Hsla,
}

fn cell(line: Option<&DiffLine>, nums: &[Option<usize>], hl: Option<Range<usize>>, lang: Lang, p: Palette) -> Div {
    let (bg, tint, marker) = match line.map(|l| l.kind) {
        Some(Kind::Add) => (p.add.opacity(0.12), p.add, "+"),
        Some(Kind::Del) => (p.del.opacity(0.12), p.del, "−"),
        Some(Kind::Same) => (gpui::transparent_black(), p.muted, ""),
        None => (gpui::white().opacity(0.03), p.muted, ""),
    };
    let mut row = div().flex().h(px(20.)).bg(bg).whitespace_nowrap();
    for n in nums {
        row = row.child(
            div().w(px(40.)).flex_none().pr_2().text_right().text_color(p.muted).child(n.map(|n| n.to_string()).unwrap_or_default()),
        );
    }
    row = row.child(div().w(px(16.)).flex_none().text_center().text_color(tint).child(marker));
    let Some(l) = line else { return row };
    row.child(div().flex().children(segments(lang, &l.text, hl).into_iter().map(|(k, r, h)| {
        let t = div().text_color(color(k)).child(SharedString::from(l.text[r].to_string()));
        let t = if k == TokenKind::Comment { t.italic() } else { t };
        if h { t.bg(tint.opacity(0.35)) } else { t }
    })))
}

/// Side-by-side / unified diff viewer. Stateful entity (view mode + expanded regions).
pub struct DiffView {
    old: String,
    new: String,
    lang: Lang,
    filename: Option<SharedString>,
    split: bool,
    context: usize,
    expanded: HashSet<usize>,
}

impl DiffView {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            old: String::new(),
            new: String::new(),
            lang: Lang::default(),
            filename: None,
            split: false,
            context: 3,
            expanded: HashSet::new(),
        }
    }

    pub fn old(mut self, text: impl Into<String>) -> Self {
        self.old = text.into();
        self
    }

    pub fn new_text(mut self, text: impl Into<String>) -> Self {
        self.new = text.into();
        self
    }

    pub fn language(mut self, lang: Lang) -> Self {
        self.lang = lang;
        self
    }

    pub fn filename(mut self, name: impl Into<SharedString>) -> Self {
        self.filename = Some(name.into());
        self
    }

    /// true = side by side, false = unified.
    pub fn split(mut self, split: bool) -> Self {
        self.split = split;
        self
    }

    pub fn context(mut self, n: usize) -> Self {
        self.context = n;
        self
    }
}

impl Render for DiffView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let p = Palette { add: rgb(0x3fb950).into(), del: theme.danger, muted: rgb(0x6b7280).into() };
        let border: Hsla = gpui::white().opacity(0.1);
        let lines = diff_lines(&self.old, &self.new);
        let adds = lines.iter().filter(|l| l.kind == Kind::Add).count();
        let dels = lines.iter().filter(|l| l.kind == Kind::Del).count();

        // (range, collapsed?) segments covering every line.
        let hs = hunks(&lines, self.context);
        let mut segs: Vec<(Range<usize>, bool)> = Vec::new();
        for h in &hs {
            segs.push((h.hidden_before.clone(), true));
            segs.push((h.range.clone(), false));
        }
        segs.push((hs.last().map_or(0, |h| h.range.end)..lines.len(), true));

        let (lang, split) = (self.lang, self.split);
        let mut rows: Vec<AnyElement> = Vec::new();
        for (r, collapsed) in segs.into_iter().filter(|(r, _)| !r.is_empty()) {
            if collapsed && !self.expanded.contains(&r.start) {
                let start = r.start;
                rows.push(
                    div()
                        .id(("expand", start))
                        .flex()
                        .items_center()
                        .h(px(26.))
                        .px_3()
                        .text_xs()
                        .text_color(theme.primary)
                        .bg(theme.primary.opacity(0.08))
                        .cursor_pointer()
                        .hover(|s| s.bg(theme.primary.opacity(0.16)))
                        .child(format!("⋯ Expand {} hidden line{}", r.len(), if r.len() == 1 { "" } else { "s" }))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.expanded.insert(start);
                            cx.notify();
                        }))
                        .into_any_element(),
                );
            } else if split {
                for (l, r) in split_rows(&lines[r]) {
                    let hl = match (l, r) {
                        (Some(a), Some(b)) if a.kind == Kind::Del && b.kind == Kind::Add => inner_diff(&a.text, &b.text),
                        _ => None,
                    };
                    let (lh, rh) = hl.unzip();
                    rows.push(
                        div()
                            .flex()
                            .w_full()
                            .child(cell(l, &[l.and_then(|l| l.old_no)], lh, lang, p).flex_1().min_w_0().overflow_hidden())
                            .child(
                                cell(r, &[r.and_then(|l| l.new_no)], rh, lang, p)
                                    .flex_1()
                                    .min_w_0()
                                    .overflow_hidden()
                                    .border_l_1()
                                    .border_color(border),
                            )
                            .into_any_element(),
                    );
                }
            } else {
                rows.extend(lines[r].iter().map(|l| {
                    cell(Some(l), &[l.old_no, l.new_no], None, lang, p).w_full().into_any_element()
                }));
            }
        }

        let toggle = |id: &'static str, label: &'static str, active: bool, to_split: bool| {
            Button::new(id, label)
                .size(Size::Sm)
                .variant(if active { Variant::Flat } else { Variant::Ghost })
                .color(if active { Color::Primary } else { Color::Default })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.split = to_split;
                    cx.notify();
                }))
        };

        div()
            .flex()
            .flex_col()
            .w_full()
            .overflow_hidden()
            .rounded_xl()
            .border_1()
            .border_color(border)
            .bg(gpui::hsla(240. / 360., 0.06, 0.06, 1.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px_3()
                    .py_1()
                    .border_b_1()
                    .border_color(border)
                    .text_xs()
                    .text_color(p.muted)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(self.filename.clone().unwrap_or_else(|| "diff".into()))
                            .child(div().text_color(p.add).child(format!("+{adds}")))
                            .child(div().text_color(p.del).child(format!("−{dels}"))),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_1()
                            .child(toggle("diff-unified", "Unified", !split, false))
                            .child(toggle("diff-split", "Split", split, true)),
                    ),
            )
            .child(div().flex().flex_col().py_1().text_size(px(13.)).font_family(MONO).children(rows))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(old: &str, new: &str) -> Vec<Kind> {
        diff_lines(old, new).iter().map(|l| l.kind).collect()
    }

    #[test]
    fn identical_add_delete_replace() {
        assert_eq!(kinds("a\nb", "a\nb"), [Kind::Same; 2]);
        assert_eq!(kinds("a", "a\nb\nc"), [Kind::Same, Kind::Add, Kind::Add]);
        assert_eq!(kinds("a\nb\nc", "a"), [Kind::Same, Kind::Del, Kind::Del]);
        let d = diff_lines("a\nb\nc", "a\nX\nc");
        assert_eq!(d.iter().map(|l| l.kind).collect::<Vec<_>>(), [Kind::Same, Kind::Del, Kind::Add, Kind::Same]);
        assert_eq!((d[1].old_no, d[1].new_no, d[2].old_no, d[2].new_no), (Some(2), None, None, Some(2)));
        assert_eq!(d[3].old_no.zip(d[3].new_no), Some((3, 3)));
    }

    #[test]
    fn hunk_grouping() {
        let old: Vec<String> = (0..30).map(|i| format!("l{i}")).collect();
        let mut new = old.clone();
        new[10] = "X".into();
        new[12] = "Y".into(); // close: merges with the first
        new[28] = "Z".into(); // far: own hunk
        let d = diff_lines(&old.join("\n"), &new.join("\n"));
        let h = hunks(&d, 3);
        assert_eq!(h.len(), 2);
        assert_eq!(h[0].hidden_before, 0..7);
        assert_eq!(h[0].range.start, 7);
        assert_eq!(h[1].hidden_before.start, h[0].range.end);
        assert_eq!(h[1].range.end, d.len());
        assert!(hunks(&diff_lines("a", "a"), 3).is_empty());
    }

    #[test]
    fn split_pairs_and_inner() {
        let d = diff_lines("a\nb\nc\nd", "a\nX\nd");
        let rows = split_rows(&d);
        assert_eq!(rows.len(), 4); // a | b/X | c/- | d
        assert!(rows[2].1.is_none());
        assert_eq!(inner_diff("let x = 1;", "let x = 22;"), Some((8..9, 8..10)));
    }
}
