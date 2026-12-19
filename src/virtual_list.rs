//! Virtual list: themed, keyboard-navigable list that renders only visible rows, built on `uniform_list`.

use std::rc::Rc;

use gpui::{
    AnyElement, App, Context, EventEmitter, FocusHandle, Focusable, IntoElement, KeyBinding, Render,
    ScrollStrategy, SharedString, UniformListScrollHandle, Window, actions, div, prelude::*, px,
    transparent_black, uniform_list,
};

use crate::Theme;

actions!(
    anvil_virtual_list,
    [SelectPrev, SelectNext, SelectFirst, SelectLast, PagePrev, PageNext]
);

const CONTEXT: &str = "AnvilVirtualList";

/// Register key bindings (up/down/home/end/pageup/pagedown); call once at startup.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("up", SelectPrev, Some(CONTEXT)),
        KeyBinding::new("down", SelectNext, Some(CONTEXT)),
        KeyBinding::new("home", SelectFirst, Some(CONTEXT)),
        KeyBinding::new("end", SelectLast, Some(CONTEXT)),
        KeyBinding::new("pageup", PagePrev, Some(CONTEXT)),
        KeyBinding::new("pagedown", PageNext, Some(CONTEXT)),
    ]);
}

/// Emitted when the selection changes.
pub enum VirtualListEvent {
    /// The newly selected row index.
    Select(usize),
}

/// Keyboard movement of the selection.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Move {
    /// One row up.
    Prev,
    /// One row down.
    Next,
    /// First row.
    First,
    /// Last row.
    Last,
    /// One page up.
    PagePrev,
    /// One page down.
    PageNext,
}

/// New selection after `mv` in a list of `len` rows, clamped to `0..len`; `None` for an empty list.
/// With no current selection, down/page-down start at the first row and up/page-up at the last.
pub fn move_selection(current: Option<usize>, len: usize, mv: Move, page: usize) -> Option<usize> {
    let last = len.checked_sub(1)?;
    let page = page.max(1);
    Some(match (mv, current) {
        (Move::First, _) => 0,
        (Move::Last, _) => last,
        (Move::Next | Move::PageNext, None) => 0,
        (Move::Prev | Move::PagePrev, None) => last,
        (Move::Next, Some(i)) => (i + 1).min(last),
        (Move::Prev, Some(i)) => i.saturating_sub(1).min(last),
        (Move::PageNext, Some(i)) => i.saturating_add(page).min(last),
        (Move::PagePrev, Some(i)) => i.saturating_sub(page).min(last),
    })
}

/// Row renderer: given the row index, returns its content.
type RowFn = Rc<dyn Fn(usize, &mut Window, &mut App) -> AnyElement>;

/// Virtualised list entity. Build inside `cx.new(|cx| VirtualList::new(cx, 100_000, |i, _, _| ...))`.
// ponytail: fixed row height (uniform_list); page size is a setting, not measured from the viewport.
pub struct VirtualList {
    count: usize,
    row_height: f32,
    page_size: usize,
    selected: Option<usize>,
    empty: SharedString,
    render_row: RowFn,
    scroll: UniformListScrollHandle,
    focus: FocusHandle,
}

impl EventEmitter<VirtualListEvent> for VirtualList {}

impl Focusable for VirtualList {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl VirtualList {
    /// A list of `count` rows, each drawn by `render_row(index, window, cx)`.
    pub fn new(
        cx: &mut Context<Self>,
        count: usize,
        render_row: impl Fn(usize, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        Self {
            count,
            row_height: 32.,
            page_size: 10,
            selected: None,
            empty: "No items".into(),
            render_row: Rc::new(render_row),
            scroll: UniformListScrollHandle::new(),
            focus: cx.focus_handle(),
        }
    }

    /// Row height in pixels (default 32).
    pub fn row_height(mut self, h: f32) -> Self {
        self.row_height = h;
        self
    }

    /// Rows moved by page up / page down (default 10).
    pub fn page_size(mut self, n: usize) -> Self {
        self.page_size = n;
        self
    }

    /// Text shown when the list has no rows.
    pub fn empty_text(mut self, text: impl Into<SharedString>) -> Self {
        self.empty = text.into();
        self
    }

    /// Currently selected row, if any.
    pub fn selected_index(&self) -> Option<usize> {
        self.selected
    }

    /// Number of rows.
    pub fn count(&self) -> usize {
        self.count
    }

    /// Change the row count (drops a selection that is now out of range).
    pub fn set_count(&mut self, count: usize, cx: &mut Context<Self>) {
        self.count = count;
        if self.selected.is_some_and(|i| i >= count) {
            self.selected = None;
        }
        cx.notify();
    }

    /// Scroll row `index` to the top of the viewport (ignored if out of range).
    pub fn scroll_to(&mut self, index: usize, cx: &mut Context<Self>) {
        if index < self.count {
            self.scroll.scroll_to_item(index, ScrollStrategy::Top);
            cx.notify();
        }
    }

    /// Select row `index`, scroll it into view and emit `Select` (ignored if out of range or unchanged).
    pub fn select(&mut self, index: usize, cx: &mut Context<Self>) {
        if index >= self.count || self.selected == Some(index) {
            return;
        }
        self.selected = Some(index);
        self.scroll.scroll_to_item(index, ScrollStrategy::Nearest);
        cx.emit(VirtualListEvent::Select(index));
        cx.notify();
    }

    fn mv(&mut self, mv: Move, cx: &mut Context<Self>) {
        if let Some(i) = move_selection(self.selected, self.count, mv, self.page_size) {
            self.select(i, cx);
        }
    }
}

impl Render for VirtualList {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let focused = self.focus.is_focused(_window);
        let mut root = div()
            .id("anvil-virtual-list")
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .size_full()
            .overflow_hidden()
            .rounded_lg()
            .bg(theme.surface)
            .border_1()
            .border_color(if focused { theme.primary } else { theme.border })
            .text_color(theme.foreground)
            .on_action(cx.listener(|s, _: &SelectPrev, _, cx| s.mv(Move::Prev, cx)))
            .on_action(cx.listener(|s, _: &SelectNext, _, cx| s.mv(Move::Next, cx)))
            .on_action(cx.listener(|s, _: &SelectFirst, _, cx| s.mv(Move::First, cx)))
            .on_action(cx.listener(|s, _: &SelectLast, _, cx| s.mv(Move::Last, cx)))
            .on_action(cx.listener(|s, _: &PagePrev, _, cx| s.mv(Move::PagePrev, cx)))
            .on_action(cx.listener(|s, _: &PageNext, _, cx| s.mv(Move::PageNext, cx)));

        if self.count == 0 {
            return root
                .flex()
                .items_center()
                .justify_center()
                .text_color(theme.muted)
                .child(self.empty.clone());
        }

        let (view, render_row, selected, h) =
            (cx.entity(), self.render_row.clone(), self.selected, self.row_height);
        let (hover, sel) = (theme.default.opacity(0.4), theme.primary.opacity(0.2));
        let list = uniform_list("anvil-virtual-list-rows", self.count, move |range, window, cx| {
            range
                .map(|ix| {
                    let view = view.clone();
                    let row = div()
                        .id(("anvil-vlist-row", ix))
                        .h(px(h))
                        .w_full()
                        .flex()
                        .items_center()
                        .px_3()
                        .cursor_pointer()
                        .on_click(move |_, window, cx| {
                            view.update(cx, |v, cx| {
                                window.focus(&v.focus, cx);
                                v.select(ix, cx);
                            })
                        })
                        .child(render_row(ix, window, cx));
                    if selected == Some(ix) {
                        row.bg(sel)
                    } else {
                        row.bg(transparent_black()).hover(move |s| s.bg(hover))
                    }
                })
                .collect()
        })
        .track_scroll(&self.scroll)
        .size_full();
        root = root.child(list);
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_at_ends() {
        assert_eq!(move_selection(Some(0), 5, Move::Prev, 3), Some(0));
        assert_eq!(move_selection(Some(4), 5, Move::Next, 3), Some(4));
        assert_eq!(move_selection(Some(2), 5, Move::First, 3), Some(0));
        assert_eq!(move_selection(Some(2), 5, Move::Last, 3), Some(4));
    }

    #[test]
    fn pages_and_clamps() {
        assert_eq!(move_selection(Some(1), 100, Move::PageNext, 10), Some(11));
        assert_eq!(move_selection(Some(95), 100, Move::PageNext, 10), Some(99));
        assert_eq!(move_selection(Some(3), 100, Move::PagePrev, 10), Some(0));
        assert_eq!(move_selection(Some(50), 100, Move::PagePrev, 0), Some(49)); // page 0 acts as 1
        assert_eq!(move_selection(Some(usize::MAX), 5, Move::PageNext, 3), Some(4));
    }

    #[test]
    fn empty_and_unselected() {
        assert_eq!(move_selection(None, 0, Move::Next, 3), None);
        assert_eq!(move_selection(None, 5, Move::Next, 3), Some(0));
        assert_eq!(move_selection(None, 5, Move::Prev, 3), Some(4));
        assert_eq!(move_selection(Some(7), 5, Move::Prev, 3), Some(4)); // stale index past the end clamps
    }
}

#[cfg(test)]
mod ui_tests {
    use super::*;
    use gpui::TestAppContext;

    #[gpui::test]
    fn arrow_keys_move_selection(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let (list, cx) = cx.add_window_view(|_, cx| {
            VirtualList::new(cx, 100, |i, _, _| div().child(i.to_string()).into_any_element())
        });
        list.update_in(cx, |l, window, cx| l.focus_handle(cx).focus(window, cx));
        cx.simulate_keystrokes("down down end up");
        assert_eq!(list.read_with(cx, |l, _| l.selected_index()), Some(98));
    }
}
