//! Read-only terminal / log output view with ANSI colours, virtualised rows and stick-to-bottom scrolling.

use std::collections::VecDeque;

use anvil_ui::Theme;
use gpui::{
    Context, FontWeight, Hsla, IntoElement, Render, SharedString, UniformListScrollHandle, Window,
    div, prelude::*, px, rgb, uniform_list,
};

use anvil_ui::code_block::MONO;

const ROW_H: f32 = 18.;
/// Longest unfinished escape sequence carried between pushes; longer ones are dropped.
const MAX_PENDING: usize = 64;

// ponytail: fixed palette (One Dark-ish, tuned for the dark surface), not theme-derived or user-configurable;
// make it a field on Terminal if hosts need their own scheme. Index 0-7 normal, 8-15 bright.
const PALETTE: [u32; 16] = [
    0x5c6370, 0xe06c75, 0x98c379, 0xe5c07b, 0x61afef, 0xc678dd, 0x56b6c2, 0xabb2bf, //
    0x7f848e, 0xff7b86, 0xb5e890, 0xf0d08a, 0x82c4ff, 0xdd8cf5, 0x7ad0dc, 0xffffff,
];

/// SGR state applied to a run of text. Colours are indices into the 16-colour palette.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct AnsiStyle {
    /// Foreground colour index (0-15), `None` for the default.
    pub fg: Option<u8>,
    /// Background colour index (0-15), `None` for none.
    pub bg: Option<u8>,
    /// Bold weight.
    pub bold: bool,
    /// Dimmed (reduced opacity).
    pub dim: bool,
}

/// A run of text sharing one style.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Span {
    /// The text of the run (no newlines or escape codes).
    pub text: String,
    /// Style of the run.
    pub style: AnsiStyle,
}

/// One output line as styled spans.
pub type Line = Vec<Span>;

fn apply_sgr(style: &mut AnsiStyle, params: &str) {
    for p in params.split(';') {
        match p.parse::<u8>().unwrap_or(0) {
            0 => *style = AnsiStyle::default(),
            1 => style.bold = true,
            2 => style.dim = true,
            22 => (style.bold, style.dim) = (false, false),
            n @ 30..=37 => style.fg = Some(n - 30),
            39 => style.fg = None,
            n @ 40..=47 => style.bg = Some(n - 40),
            49 => style.bg = None,
            n @ 90..=97 => style.fg = Some(n - 90 + 8),
            n @ 100..=107 => style.bg = Some(n - 100 + 8),
            _ => {}
        }
    }
}

/// Appends `text` to `lines`, continuing the last (open) line and splitting on `\n`.
/// `lines` must be non-empty; `style` carries SGR state across calls. Supports SGR
/// reset/bold/dim and 16 fg/bg colours; every other CSI sequence is stripped, `\r` is dropped.
/// Returns an escape sequence left unfinished at the end of `text`; prefix it to the next chunk.
pub fn parse_ansi(lines: &mut VecDeque<Line>, style: &mut AnsiStyle, text: &str) -> String {
    let mut chars = text.char_indices().peekable();
    let mut run = String::new();
    let flush = |lines: &mut VecDeque<Line>, run: &mut String, style: AnsiStyle| {
        if run.is_empty() {
            return;
        }
        let line = lines.back_mut().expect("lines is never empty");
        match line.last_mut() {
            Some(s) if s.style == style => s.text.push_str(run),
            _ => line.push(Span { text: run.clone(), style }),
        }
        run.clear();
    };
    while let Some((i, c)) = chars.next() {
        match c {
            '\n' => {
                flush(lines, &mut run, *style);
                lines.push_back(Vec::new());
            }
            '\r' => {}
            // escape cut off at the end of this chunk: hand it back to be prefixed to the next one
            '\x1b' if chars.peek().is_none() => {
                flush(lines, &mut run, *style);
                return text[i..].to_string();
            }
            '\x1b' if chars.peek().map(|p| p.1) == Some('[') => {
                chars.next();
                let mut params = String::new();
                let mut fin = None;
                // only parameter/intermediate bytes may sit inside a CSI; anything else ends it as malformed
                while let Some(&(_, c)) = chars.peek() {
                    if ('\x40'..='\x7e').contains(&c) {
                        chars.next();
                        fin = Some(c);
                        break;
                    }
                    if !('\x20'..='\x3f').contains(&c) {
                        fin = Some('\0');
                        break;
                    }
                    params.push(c);
                    chars.next();
                }
                match fin {
                    // cut off at the chunk end: carry it over, unless it is too long to be a real sequence
                    None if text.len() - i <= MAX_PENDING => {
                        flush(lines, &mut run, *style);
                        return text[i..].to_string();
                    }
                    Some('m') => {
                        flush(lines, &mut run, *style);
                        apply_sgr(style, &params);
                    }
                    _ => {}
                }
            }
            '\x1b' => {}
            c => run.push(c),
        }
    }
    flush(lines, &mut run, *style);
    String::new()
}

/// Read-only log / terminal output pane. Feed it with [`Terminal::push`].
pub struct Terminal {
    lines: VecDeque<Line>,
    style: AnsiStyle,
    /// Unfinished escape sequence carried over from the previous push.
    pending: String,
    max_lines: usize,
    title: Option<SharedString>,
    scroll: UniformListScrollHandle,
}

impl Terminal {
    /// Empty terminal, capped at 10,000 lines.
    pub fn new() -> Self {
        Self {
            lines: VecDeque::from([Vec::new()]),
            style: AnsiStyle::default(),
            pending: String::new(),
            max_lines: 10_000,
            title: None,
            scroll: UniformListScrollHandle::new(),
        }
    }

    /// Sets the maximum number of retained lines; the oldest are dropped first.
    pub fn max_lines(mut self, n: usize) -> Self {
        self.max_lines = n.max(1);
        self
    }

    /// Shows a title bar above the output.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Number of lines currently held (including a partial last line).
    pub fn line_count(&self) -> usize {
        self.lines.len()
    }

    /// Appends output (may hold several lines, a partial line and ANSI colour codes).
    /// Follows the end of the output unless the user has scrolled up.
    pub fn push(&mut self, text: &str, cx: &mut Context<Self>) {
        let follow = self.scroll.is_scrolled_to_end().unwrap_or(true);
        let text = std::mem::take(&mut self.pending) + text;
        self.pending = parse_ansi(&mut self.lines, &mut self.style, &text);
        while self.lines.len() > self.max_lines {
            self.lines.pop_front();
        }
        if follow {
            self.scroll.scroll_to_bottom();
        }
        cx.notify();
    }

    /// Removes all output and resets colours.
    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.lines = VecDeque::from([Vec::new()]);
        self.style = AnsiStyle::default();
        self.pending.clear();
        cx.notify();
    }
}

impl Default for Terminal {
    fn default() -> Self {
        Self::new()
    }
}

impl Render for Terminal {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx).clone();
        // a trailing empty line is just the cursor position after "\n"
        let count = self.lines.len() - usize::from(self.lines.back().is_some_and(Vec::is_empty));
        let (fg, surface, border, muted) = (theme.foreground, theme.surface, theme.border, theme.muted);
        let list = uniform_list(
            "anvil-terminal",
            count,
            cx.processor(move |this, range: std::ops::Range<usize>, _, _| {
                range
                    .map(|ix| {
                        let spans = this.lines[ix].iter().map(|s| {
                            let mut d = div().flex_none().child(s.text.clone());
                            d = d.text_color(s.style.fg.map_or(fg, |i| -> Hsla { rgb(PALETTE[i as usize]).into() }));
                            if let Some(i) = s.style.bg {
                                d = d.bg(rgb(PALETTE[i as usize]));
                            }
                            if s.style.bold {
                                d = d.font_weight(FontWeight::BOLD);
                            }
                            if s.style.dim {
                                d = d.opacity(0.6);
                            }
                            d
                        });
                        div().h(px(ROW_H)).flex().flex_none().whitespace_nowrap().children(spans)
                    })
                    .collect()
            }),
        )
        .track_scroll(&self.scroll)
        .flex_1()
        .px_3()
        .py_2();
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(surface)
            .text_color(fg)
            .text_size(px(13.))
            .font_family(MONO)
            .border_1()
            .border_color(border)
            .rounded_lg()
            .overflow_hidden()
            .children(self.title.clone().map(|t| {
                div().px_3().py_1().border_b_1().border_color(border).text_xs().text_color(muted).child(t)
            }))
            .child(list)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(chunks: &[&str]) -> Vec<Vec<(String, AnsiStyle)>> {
        let (mut lines, mut st) = (VecDeque::from([Vec::new()]), AnsiStyle::default());
        let mut pending = String::new();
        for c in chunks {
            pending = parse_ansi(&mut lines, &mut st, &(pending + c));
        }
        lines.into_iter().map(|l| l.into_iter().map(|s| (s.text, s.style)).collect()).collect()
    }

    #[test]
    fn colours_bold_reset() {
        let l = run(&["\x1b[1;31merr\x1b[0m ok \x1b[92;44mgo\x1b[22m"]);
        let red = AnsiStyle { fg: Some(1), bold: true, ..Default::default() };
        let green = AnsiStyle { fg: Some(10), bg: Some(4), ..Default::default() };
        assert_eq!(l[0], vec![("err".into(), red), (" ok ".into(), AnsiStyle::default()), ("go".into(), green)]);
        assert_eq!(run(&["\x1b[2mx\x1b[mY"])[0][1].1, AnsiStyle::default());
        assert!(run(&["\x1b[2mx"])[0][0].1.dim);
    }

    #[test]
    fn unknown_csi_stripped() {
        let l = run(&["a\x1b[2Kb\x1b[10;5Hc\x1b[38;5;200md"]);
        let text: String = l[0].iter().map(|s| s.0.as_str()).collect();
        assert_eq!(text, "abcd");
    }

    #[test]
    fn partial_line_continues() {
        let l = run(&["foo\x1b[32mba", "r\nbaz\r\n"]);
        assert_eq!(l.len(), 3);
        assert_eq!(l[0][0].0, "foo");
        assert_eq!((l[0][1].0.as_str(), l[0][1].1.fg), ("bar", Some(2)));
        assert_eq!(l[1][0].0, "baz");
        assert!(l[2].is_empty());
    }

    #[test]
    fn escape_split_across_pushes() {
        for split in [&["a\x1b", "[31mb"][..], &["a\x1b[3", "1mb"][..]] {
            let l = run(split);
            assert_eq!(l[0][0].0, "a");
            assert_eq!((l[0][1].0.as_str(), l[0][1].1.fg), ("b", Some(1)));
        }
    }

    #[test]
    fn malformed_or_huge_csi_is_bounded() {
        // a newline inside a CSI ends it; the text after it still shows
        let l = run(&["\x1b[12\nok"]);
        assert_eq!(l[1][0].0, "ok");
        // an endless parameter run is not carried over without limit
        let (mut lines, mut st) = (VecDeque::from([Vec::new()]), AnsiStyle::default());
        let pending = parse_ansi(&mut lines, &mut st, &format!("\x1b[{}", "1;".repeat(10_000)));
        assert!(pending.len() <= MAX_PENDING);
    }
}
