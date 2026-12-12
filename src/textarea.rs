//! Multi-line text input.
//!
//! The editing core (IME, selection, clipboard, mouse) is adapted from GPUI's
//! `examples/input.rs` (Apache-2.0, Zed Industries), like `input.rs`; this
//! version stacks one shaped line per `\n`-separated line.

use std::ops::Range;

use gpui::{
    App, Bounds, ClipboardItem, Context, CursorStyle, ElementId, ElementInputHandler, Entity,
    EntityInputHandler, EventEmitter, FocusHandle, Focusable, GlobalElementId, KeyBinding,
    LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, PaintQuad, Pixels, Point,
    ShapedLine, SharedString, Style, TextRun, UTF16Selection, Window, actions, div, fill, point,
    prelude::*, px, relative, size, transparent_black,
};
use unicode_segmentation::*;

use anvil_ui::Theme;

actions!(
    anvil_textarea,
    [
        Backspace, Delete, Left, Right, SelectLeft, SelectRight, SelectAll, Home, End, Paste, Cut,
        Copy, Newline, Up, Down, SelectUp, SelectDown
    ]
);

const CONTEXT: &str = "AnvilTextarea";

// `secondary-` needs the OS at parse time, which KeyBinding::new lacks
#[cfg(target_os = "macos")]
macro_rules! cmd { ($k:literal) => { concat!("cmd-", $k) }; }
#[cfg(not(target_os = "macos"))]
macro_rules! cmd { ($k:literal) => { concat!("ctrl-", $k) }; }

/// Binds the editing keys. Call once at startup.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("backspace", Backspace, Some(CONTEXT)),
        KeyBinding::new("delete", Delete, Some(CONTEXT)),
        KeyBinding::new("left", Left, Some(CONTEXT)),
        KeyBinding::new("right", Right, Some(CONTEXT)),
        KeyBinding::new("shift-left", SelectLeft, Some(CONTEXT)),
        KeyBinding::new("shift-right", SelectRight, Some(CONTEXT)),
        KeyBinding::new(cmd!("a"), SelectAll, Some(CONTEXT)),
        KeyBinding::new(cmd!("v"), Paste, Some(CONTEXT)),
        KeyBinding::new(cmd!("c"), Copy, Some(CONTEXT)),
        KeyBinding::new(cmd!("x"), Cut, Some(CONTEXT)),
        KeyBinding::new("home", Home, Some(CONTEXT)),
        KeyBinding::new("end", End, Some(CONTEXT)),
        KeyBinding::new("enter", Newline, Some(CONTEXT)),
        KeyBinding::new("up", Up, Some(CONTEXT)),
        KeyBinding::new("down", Down, Some(CONTEXT)),
        KeyBinding::new("shift-up", SelectUp, Some(CONTEXT)),
        KeyBinding::new("shift-down", SelectDown, Some(CONTEXT)),
    ]);
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Variant {
    #[default]
    Flat,
    Bordered,
    Faded,
    Underlined,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Size {
    Sm,
    #[default]
    Md,
    Lg,
}

/// Emitted whenever the text changes.
pub enum TextareaEvent {
    Change,
}

pub struct Textarea {
    focus_handle: FocusHandle,
    content: SharedString,
    placeholder: SharedString,
    label: Option<SharedString>,
    description: Option<SharedString>,
    error: Option<SharedString>,
    variant: Variant,
    size: Size,
    disabled: bool,
    min_rows: usize,
    max_rows: usize,
    selected_range: Range<usize>,
    selection_reversed: bool,
    marked_range: Option<Range<usize>>,
    /// (start offset, shaped line) per `\n` line from the last paint; empty while showing the placeholder
    lines: Vec<(usize, ShapedLine)>,
    line_height: Pixels,
    last_bounds: Option<Bounds<Pixels>>,
    is_selecting: bool,
}

impl EventEmitter<TextareaEvent> for Textarea {}

impl Textarea {
    /// Create inside `cx.new(|cx| Textarea::new(cx).label("Bio").rows(4))`.
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            focus_handle: cx.focus_handle(),
            content: SharedString::default(),
            placeholder: SharedString::default(),
            label: None,
            description: None,
            error: None,
            variant: Variant::default(),
            size: Size::default(),
            disabled: false,
            min_rows: 3,
            max_rows: 8,
            selected_range: 0..0,
            selection_reversed: false,
            marked_range: None,
            lines: Vec::new(),
            line_height: px(0.),
            last_bounds: None,
            is_selecting: false,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Fixed height of `rows` lines (sets both min and max).
    pub fn rows(mut self, rows: usize) -> Self {
        self.min_rows = rows;
        self.max_rows = rows;
        self
    }

    pub fn min_rows(mut self, rows: usize) -> Self {
        self.min_rows = rows;
        self
    }

    /// Beyond this many lines the content clips (ponytail: no scrolling).
    pub fn max_rows(mut self, rows: usize) -> Self {
        self.max_rows = rows;
        self
    }

    pub fn default_value(mut self, text: impl Into<SharedString>) -> Self {
        self.content = text.into();
        self.selected_range = self.content.len()..self.content.len();
        self
    }

    pub fn text(&self) -> &str {
        &self.content
    }

    pub fn set_text(&mut self, text: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.content = text.into();
        self.selected_range = self.content.len()..self.content.len();
        self.marked_range = None;
        cx.emit(TextareaEvent::Change);
        cx.notify();
    }

    /// Show an error under the field and colour it danger; `None` clears it.
    pub fn set_error(&mut self, error: Option<SharedString>, cx: &mut Context<Self>) {
        self.error = error;
        cx.notify();
    }

    fn left(&mut self, _: &Left, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.move_to(self.previous_boundary(self.cursor_offset()), window, cx);
        } else {
            self.move_to(self.selected_range.start, window, cx)
        }
    }

    fn right(&mut self, _: &Right, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.move_to(self.next_boundary(self.selected_range.end), window, cx);
        } else {
            self.move_to(self.selected_range.end, window, cx)
        }
    }

    fn select_left(&mut self, _: &SelectLeft, window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.previous_boundary(self.cursor_offset()), window, cx);
    }

    fn select_right(&mut self, _: &SelectRight, window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.next_boundary(self.cursor_offset()), window, cx);
    }

    fn select_all(&mut self, _: &SelectAll, window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(0, window, cx);
        self.select_to(self.content.len(), window, cx)
    }

    fn home(&mut self, _: &Home, window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(self.line_start(self.cursor_offset()), window, cx);
    }

    fn end(&mut self, _: &End, window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(self.line_end(self.cursor_offset()), window, cx);
    }

    fn up(&mut self, _: &Up, window: &mut Window, cx: &mut Context<Self>) {
        let to = self.vertical(false);
        self.move_to(to, window, cx);
    }

    fn down(&mut self, _: &Down, window: &mut Window, cx: &mut Context<Self>) {
        let to = self.vertical(true);
        self.move_to(to, window, cx);
    }

    fn select_up(&mut self, _: &SelectUp, window: &mut Window, cx: &mut Context<Self>) {
        let to = self.vertical(false);
        self.select_to(to, window, cx);
    }

    fn select_down(&mut self, _: &SelectDown, window: &mut Window, cx: &mut Context<Self>) {
        let to = self.vertical(true);
        self.select_to(to, window, cx);
    }

    fn newline(&mut self, _: &Newline, window: &mut Window, cx: &mut Context<Self>) {
        self.replace_text_in_range(None, "\n", window, cx)
    }

    fn backspace(&mut self, _: &Backspace, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            let prev = self.previous_boundary(self.cursor_offset());
            if self.cursor_offset() == prev {
                return;
            }
            self.select_to(prev, window, cx)
        }
        self.replace_text_in_range(None, "", window, cx)
    }

    fn delete(&mut self, _: &Delete, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            let next = self.next_boundary(self.cursor_offset());
            if self.cursor_offset() == next {
                return;
            }
            self.select_to(next, window, cx)
        }
        self.replace_text_in_range(None, "", window, cx)
    }

    fn paste(&mut self, _: &Paste, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            self.replace_text_in_range(None, &text, window, cx);
        }
    }

    fn copy(&mut self, _: &Copy, _: &mut Window, cx: &mut Context<Self>) {
        if !self.selected_range.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
        }
    }

    fn cut(&mut self, _: &Cut, window: &mut Window, cx: &mut Context<Self>) {
        if !self.selected_range.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
            self.replace_text_in_range(None, "", window, cx)
        }
    }

    fn on_mouse_down(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.is_selecting = true;
        window.focus(&self.focus_handle, cx);
        let at = self.index_for_point(event.position);
        if event.modifiers.shift {
            self.select_to(at, window, cx);
        } else {
            self.move_to(at, window, cx)
        }
    }

    fn on_mouse_up(&mut self, _: &MouseUpEvent, _: &mut Window, _: &mut Context<Self>) {
        self.is_selecting = false;
    }

    fn on_mouse_move(&mut self, event: &MouseMoveEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_selecting {
            self.select_to(self.index_for_point(event.position), window, cx);
        }
    }

    fn move_to(&mut self, offset: usize, window: &Window, cx: &mut Context<Self>) {
        self.selected_range = offset..offset;
        self.selection_reversed = false;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify()
    }

    fn cursor_offset(&self) -> usize {
        if self.selection_reversed {
            self.selected_range.start
        } else {
            self.selected_range.end
        }
    }

    fn line_start(&self, offset: usize) -> usize {
        self.content[..offset].rfind('\n').map_or(0, |i| i + 1)
    }

    fn line_end(&self, offset: usize) -> usize {
        self.content[offset..].find('\n').map_or(self.content.len(), |i| offset + i)
    }

    fn line_index(&self, offset: usize) -> usize {
        self.content[..offset].matches('\n').count()
    }

    /// Line index and x (relative to the text origin) of `offset` in the last layout.
    fn locate(&self, offset: usize) -> Option<(usize, Pixels)> {
        let idx = self.line_index(offset);
        let (start, line) = self.lines.get(idx)?;
        Some((idx, line.x_for_index(offset.saturating_sub(*start).min(line.text.len()))))
    }

    /// Offset one line up/down, keeping the x position approximately.
    fn vertical(&self, down: bool) -> usize {
        let cur = self.cursor_offset();
        let start = self.line_start(cur);
        let target = if down {
            match self.line_end(cur) {
                end if end == self.content.len() => return end,
                end => end + 1,
            }
        } else if start == 0 {
            return 0;
        } else {
            self.line_start(start - 1)
        };
        let end = self.line_end(target);
        match (self.locate(cur), self.lines.get(self.line_index(target))) {
            (Some((_, x)), Some((_, line))) => target + line.closest_index_for_x(x).min(end - target),
            _ => (target + cur - start).min(end),
        }
    }

    fn index_for_point(&self, position: Point<Pixels>) -> usize {
        let Some(bounds) = self.last_bounds.as_ref() else { return 0 };
        if self.lines.is_empty() {
            return 0;
        }
        let row = ((position.y - bounds.top()) / self.line_height).max(0.) as usize;
        let (start, line) = &self.lines[row.min(self.lines.len() - 1)];
        start + line.closest_index_for_x(position.x - bounds.left()).min(line.text.len())
    }

    fn select_to(&mut self, offset: usize, window: &Window, cx: &mut Context<Self>) {
        if self.selection_reversed {
            self.selected_range.start = offset
        } else {
            self.selected_range.end = offset
        };
        if self.selected_range.end < self.selected_range.start {
            self.selection_reversed = !self.selection_reversed;
            self.selected_range = self.selected_range.end..self.selected_range.start;
        }
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify()
    }

    fn offset_from_utf16(&self, offset: usize) -> usize {
        let mut utf8_offset = 0;
        let mut utf16_count = 0;
        for ch in self.content.chars() {
            if utf16_count >= offset {
                break;
            }
            utf16_count += ch.len_utf16();
            utf8_offset += ch.len_utf8();
        }
        utf8_offset
    }

    fn offset_to_utf16(&self, offset: usize) -> usize {
        let mut utf16_offset = 0;
        let mut utf8_count = 0;
        for ch in self.content.chars() {
            if utf8_count >= offset {
                break;
            }
            utf8_count += ch.len_utf8();
            utf16_offset += ch.len_utf16();
        }
        utf16_offset
    }

    fn range_to_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_to_utf16(range.start)..self.offset_to_utf16(range.end)
    }

    fn range_from_utf16(&self, range_utf16: &Range<usize>) -> Range<usize> {
        self.offset_from_utf16(range_utf16.start)..self.offset_from_utf16(range_utf16.end)
    }

    fn previous_boundary(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .rev()
            .find_map(|(idx, _)| (idx < offset).then_some(idx))
            .unwrap_or(0)
    }

    fn next_boundary(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .find_map(|(idx, _)| (idx > offset).then_some(idx))
            .unwrap_or(self.content.len())
    }
}

impl EntityInputHandler for Textarea {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        actual_range: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.range_from_utf16(&range_utf16);
        actual_range.replace(self.range_to_utf16(&range));
        Some(self.content[range].to_string())
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.range_to_utf16(&self.selected_range),
            reversed: self.selection_reversed,
        })
    }

    fn set_selected_text_range(
        &mut self,
        range_utf16: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.selected_range = self.range_from_utf16(&range_utf16);
        self.selection_reversed = false;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn text_length_utf16(&mut self, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        Some(self.content.encode_utf16().count())
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.marked_range.as_ref().map(|range| self.range_to_utf16(range))
    }

    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.marked_range = None;
        window.notify_text_input_changed(&self.focus_handle);
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.disabled {
            return;
        }
        let range = range_utf16
            .as_ref()
            .map(|r| self.range_from_utf16(r))
            .or(self.marked_range.clone())
            .unwrap_or(self.selected_range.clone());

        self.content =
            (self.content[0..range.start].to_owned() + new_text + &self.content[range.end..]).into();
        self.selected_range = range.start + new_text.len()..range.start + new_text.len();
        self.selection_reversed = false;
        self.marked_range.take();
        window.notify_text_input_changed(&self.focus_handle);
        cx.emit(TextareaEvent::Change);
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.disabled {
            return;
        }
        let range = range_utf16
            .as_ref()
            .map(|r| self.range_from_utf16(r))
            .or(self.marked_range.clone())
            .unwrap_or(self.selected_range.clone());

        self.content =
            (self.content[0..range.start].to_owned() + new_text + &self.content[range.end..]).into();
        self.marked_range =
            (!new_text.is_empty()).then(|| range.start..range.start + new_text.len());
        let insertion_start_utf16 = self.offset_to_utf16(range.start);
        let inserted_length_utf16 = new_text.encode_utf16().count();
        self.selected_range = new_selected_range_utf16
            .map(|selected| {
                self.range_from_utf16(
                    &(insertion_start_utf16 + selected.start.min(inserted_length_utf16)
                        ..insertion_start_utf16 + selected.end.min(inserted_length_utf16)),
                )
            })
            .unwrap_or_else(|| range.start + new_text.len()..range.start + new_text.len());
        self.selection_reversed = false;
        window.notify_text_input_changed(&self.focus_handle);
        cx.emit(TextareaEvent::Change);
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let range = self.range_from_utf16(&range_utf16);
        let (row, x0) = self.locate(range.start)?;
        // ponytail: a range spanning lines is clipped to its first line
        let (_, x1) = self.locate(range.end.min(self.line_end(range.start)))?;
        let top = bounds.top() + self.line_height * row as f32;
        Some(Bounds::from_corners(
            point(bounds.left() + x0, top),
            point(bounds.left() + x1, top + self.line_height),
        ))
    }

    fn character_index_for_point(
        &mut self,
        point: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        self.last_bounds?.localize(&point)?;
        Some(self.offset_to_utf16(self.index_for_point(point)))
    }
}

/// Paints the text lines, selection and caret, and registers the IME handler.
struct TextElement {
    input: Entity<Textarea>,
}

struct PrepaintState {
    lines: Vec<(usize, ShapedLine)>,
    placeholder: bool,
    cursor: Option<PaintQuad>,
    selection: Vec<PaintQuad>,
}

impl Element for TextElement {
    type RequestLayoutState = ();
    type PrepaintState = PrepaintState;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let ta = self.input.read(cx);
        let rows = (ta.content.matches('\n').count() + 1).min(ta.max_rows).max(ta.min_rows);
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = (window.line_height() * rows as f32).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let theme = Theme::of(cx);
        let ta = self.input.read(cx);
        let placeholder = ta.content.is_empty();
        let sel = ta.selected_range.clone();
        let cursor = ta.cursor_offset();
        let style = window.text_style();
        // ponytail: IME marked text is not underlined
        let (text, color) = if placeholder {
            (ta.placeholder.clone(), theme.muted)
        } else {
            (ta.content.clone(), style.color)
        };
        let lh = window.line_height();
        let font_size = style.font_size.to_pixels(window.rem_size());

        let mut start = 0;
        let lines: Vec<(usize, ShapedLine)> = text
            .split('\n')
            .map(|l| {
                let run = TextRun {
                    len: l.len(),
                    font: style.font(),
                    color,
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                };
                let line = window.text_system().shape_line(l.to_string().into(), font_size, &[run], None);
                let s = start;
                start += l.len() + 1;
                (s, line)
            })
            .collect();

        let row_top = |i: usize| bounds.top() + lh * i as f32;
        let mut selection = Vec::new();
        for (i, (s, l)) in lines.iter().enumerate() {
            let e = s + l.text.len();
            if sel.is_empty() || sel.start > e || sel.end < *s {
                continue;
            }
            let (a, b) = (sel.start.max(*s) - s, sel.end.min(e) - s);
            let newline = sel.end > e; // selection continues past this line's '\n'
            if a == b && !newline {
                continue;
            }
            let x1 = l.x_for_index(b) + if newline { px(4.) } else { px(0.) };
            selection.push(fill(
                Bounds::from_corners(
                    point(bounds.left() + l.x_for_index(a), row_top(i)),
                    point(bounds.left() + x1, row_top(i + 1)),
                ),
                theme.primary.opacity(0.3),
            ));
        }

        let cursor = if sel.is_empty() {
            let i = ta.content[..cursor].matches('\n').count();
            lines.get(i).map(|(s, l)| {
                let x = l.x_for_index(cursor - s);
                fill(Bounds::new(point(bounds.left() + x, row_top(i)), size(px(1.5), lh)), theme.primary)
            })
        } else {
            None
        };
        PrepaintState { lines, placeholder, cursor, selection }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus_handle = self.input.read(cx).focus_handle.clone();
        window.handle_input(&focus_handle, ElementInputHandler::new(bounds, self.input.clone()), cx);
        for quad in prepaint.selection.drain(..) {
            window.paint_quad(quad)
        }
        let lh = window.line_height();
        for (i, (_, line)) in prepaint.lines.iter().enumerate() {
            let origin = point(bounds.left(), bounds.top() + lh * i as f32);
            line.paint(origin, lh, gpui::TextAlign::Left, None, window, cx).unwrap();
        }
        // ponytail: steady caret, no blink; add a blink timer if users ask
        if focus_handle.is_focused(window)
            && let Some(cursor) = prepaint.cursor.take()
        {
            window.paint_quad(cursor);
        }
        let lines = std::mem::take(&mut prepaint.lines);
        let placeholder = prepaint.placeholder;
        self.input.update(cx, |ta, _| {
            ta.lines = if placeholder { Vec::new() } else { lines };
            ta.line_height = lh;
            ta.last_bounds = Some(bounds);
        });
    }
}

impl Render for Textarea {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let focused = self.focus_handle.is_focused(window);
        let invalid = self.error.is_some();
        let accent = if invalid { theme.danger } else { theme.foreground };

        let (text_size, radius) = match self.size {
            Size::Sm => (px(12.), px(8.)),
            Size::Md => (px(14.), px(12.)),
            Size::Lg => (px(16.), px(14.)),
        };

        let (bg, border) = match self.variant {
            Variant::Flat if invalid => (theme.danger.opacity(0.15), transparent_black()),
            Variant::Flat => (theme.default.opacity(if focused { 0.45 } else { 0.3 }), transparent_black()),
            Variant::Bordered => (transparent_black(), if focused || invalid { accent } else { theme.default }),
            Variant::Faded => (
                theme.default.opacity(0.15),
                if focused || invalid { accent } else { theme.default.opacity(0.6) },
            ),
            Variant::Underlined => (transparent_black(), transparent_black()),
        };

        let mut field = div()
            .id("anvil-textarea")
            .key_context(CONTEXT)
            .track_focus(&self.focus_handle)
            .px_3()
            .py_2()
            .overflow_hidden() // ponytail: long lines and rows past max_rows are clipped, no scrolling
            .bg(bg)
            .text_size(text_size)
            .line_height(text_size * 1.5)
            .text_color(theme.foreground)
            .child(TextElement { input: cx.entity() });

        field = if self.variant == Variant::Underlined {
            field
                .border_b_2()
                .border_color(if focused || invalid { accent } else { theme.default })
        } else {
            field.rounded(radius).border_2().border_color(border)
        };

        if self.disabled {
            field = field.opacity(0.5).cursor_not_allowed();
        } else {
            field = field
                .cursor(CursorStyle::IBeam)
                .on_action(cx.listener(Self::backspace))
                .on_action(cx.listener(Self::delete))
                .on_action(cx.listener(Self::left))
                .on_action(cx.listener(Self::right))
                .on_action(cx.listener(Self::select_left))
                .on_action(cx.listener(Self::select_right))
                .on_action(cx.listener(Self::select_all))
                .on_action(cx.listener(Self::home))
                .on_action(cx.listener(Self::end))
                .on_action(cx.listener(Self::paste))
                .on_action(cx.listener(Self::cut))
                .on_action(cx.listener(Self::copy))
                .on_action(cx.listener(Self::newline))
                .on_action(cx.listener(Self::up))
                .on_action(cx.listener(Self::down))
                .on_action(cx.listener(Self::select_up))
                .on_action(cx.listener(Self::select_down))
                .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
                .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
                .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
                .on_mouse_move(cx.listener(Self::on_mouse_move));
        }

        let note = self
            .error
            .clone()
            .map(|e| (e, theme.danger))
            .or_else(|| self.description.clone().map(|d| (d, theme.muted)));

        div()
            .flex()
            .flex_col()
            .gap_1p5()
            .w_full()
            .children(self.label.clone().map(|l| {
                div()
                    .text_sm()
                    .text_color(if invalid { theme.danger } else { theme.foreground })
                    .child(l)
            }))
            .child(field)
            .children(note.map(|(text, color)| div().text_xs().text_color(color).child(text)))
    }
}

impl Focusable for Textarea {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}
