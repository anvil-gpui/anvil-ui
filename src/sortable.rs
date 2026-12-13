//! Sortable list: drag a grip handle (or alt-up/alt-down) to reorder rows, dnd-kit style.

use gpui::{
    App, Context, DragMoveEvent, EventEmitter, FocusHandle, Focusable, IntoElement, KeyBinding,
    ParentElement, Render, SharedString, StatefulInteractiveElement, Styled, Window, actions, div,
    prelude::*, px,
};

use crate::Theme;

actions!(anvil_sortable, [MoveUp, MoveDown, FocusUp, FocusDown]);

const CONTEXT: &str = "AnvilSortable";

/// Register key bindings; call once at startup (or via `anvil_ui::init`).
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("alt-up", MoveUp, Some(CONTEXT)),
        KeyBinding::new("alt-down", MoveDown, Some(CONTEXT)),
        KeyBinding::new("up", FocusUp, Some(CONTEXT)),
        KeyBinding::new("down", FocusDown, Some(CONTEXT)),
    ]);
}

#[derive(Clone)]
pub struct SortItem {
    pub id: SharedString,
    pub label: SharedString,
    pub description: Option<SharedString>,
    pub disabled: bool,
}

impl SortItem {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self { id: id.into(), label: label.into(), description: None, disabled: false }
    }
    pub fn description(mut self, sub: impl Into<SharedString>) -> Self {
        self.description = Some(sub.into());
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

pub enum SortableEvent {
    /// `to` is the item's final index after the move.
    Reorder { from: usize, to: usize },
    Remove(SharedString),
}

#[derive(Clone)]
struct Dragged {
    from: usize,
    item: SortItem,
}

struct DragPreview(SortItem);

pub struct Sortable {
    items: Vec<SortItem>,
    removable: bool,
    focus: FocusHandle,
    active: usize,
    dragging: Option<usize>,
    /// Hovered row and whether the pointer is in its lower half.
    hover: Option<(usize, bool)>,
}

impl EventEmitter<SortableEvent> for Sortable {}

impl Focusable for Sortable {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

/// Move `v[from]` so it ends up at index `to` (its final position). Out-of-range is a no-op.
/// Final index of an item dragged from `from` and dropped before/after row `row`.
pub fn drop_target(from: usize, row: usize, after: bool) -> usize {
    let slot = row + after as usize;
    if from < slot { slot - 1 } else { slot }
}

pub fn move_item<T>(v: &mut Vec<T>, from: usize, to: usize) {
    if from >= v.len() || to >= v.len() || from == to {
        return;
    }
    let x = v.remove(from);
    v.insert(to, x);
}

impl Sortable {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self { items: Vec::new(), removable: false, focus: cx.focus_handle(), active: 0, dragging: None, hover: None }
    }
    pub fn item(mut self, item: SortItem) -> Self {
        self.items.push(item);
        self
    }
    pub fn items(mut self, items: impl IntoIterator<Item = SortItem>) -> Self {
        self.items.extend(items);
        self
    }
    pub fn removable(mut self, removable: bool) -> Self {
        self.removable = removable;
        self
    }
    pub fn get_items(&self) -> &[SortItem] {
        &self.items
    }

    fn reorder(&mut self, from: usize, to: usize, cx: &mut Context<Self>) {
        // ponytail: disabled rows only refuse to be moved; others may still shift past them.
        if from == to || self.items.get(from).is_none_or(|i| i.disabled) {
            return;
        }
        move_item(&mut self.items, from, to);
        cx.emit(SortableEvent::Reorder { from, to });
        cx.notify();
    }

    fn key_move(&mut self, delta: isize, cx: &mut Context<Self>) {
        let to = self.active as isize + delta;
        if to < 0 || to >= self.items.len() as isize || self.items[to as usize].disabled {
            return;
        }
        self.reorder(self.active, to as usize, cx);
        self.active = to as usize;
    }

    fn drop_on(&mut self, d: &Dragged, cx: &mut Context<Self>) {
        if let Some((i, after)) = self.hover.take() {
            let to = drop_target(d.from, i, after);
            self.reorder(d.from, to, cx);
            self.active = to.min(self.items.len().saturating_sub(1));
        }
        self.dragging = None;
        cx.notify();
    }
}

fn row_body(item: &SortItem, theme: &Theme) -> gpui::Div {
    div()
        .flex()
        .items_center()
        .gap_3()
        .px_3()
        .py_2()
        .rounded_lg()
        .border_1()
        .border_color(theme.border)
        .bg(theme.surface)
        .text_color(theme.foreground)
        .child(div().text_color(theme.muted).child("⋮⋮"))
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .child(div().text_sm().child(item.label.clone()))
                .children(item.description.clone().map(|s| div().text_xs().text_color(theme.muted).child(s))),
        )
}

impl Render for DragPreview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        row_body(&self.0, &theme).w(px(320.)).shadow_lg().opacity(0.9)
    }
}

impl Render for Sortable {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let drag_live = cx.has_active_drag();
        let this = cx.entity();
        let focused = self.focus.contains_focused(window, cx);
        let rows = self.items.iter().enumerate().map(|(i, item)| {
            let is_src = drag_live && self.dragging == Some(i);
            let mut body = row_body(item, &theme);
            if is_src {
                body = body.opacity(0.4).border_dashed().border_color(theme.primary);
            } else if focused && self.active == i {
                body = body.border_color(theme.primary);
            }
            if item.disabled {
                body = body.opacity(0.5);
            }
            if self.removable {
                let id = item.id.clone();
                body = body.child(
                    div()
                        .id(SharedString::from(format!("sort-rm-{}", item.id)))
                        .cursor_pointer()
                        .px_1()
                        .text_color(theme.danger)
                        .child("✕")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(ix) = this.items.iter().position(|k| k.id == id) {
                                this.items.remove(ix);
                                cx.emit(SortableEvent::Remove(id.clone()));
                                cx.notify();
                            }
                        })),
                );
            }
            let payload = Dragged { from: i, item: item.clone() };
            let handle = this.clone();
            // Drag starts from the whole row except the remove button; ponytail: not handle-only.
            let mut row = div()
                .id(SharedString::from(format!("sort-row-{}", item.id)))
                .relative()
                .child(body)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.active = i;
                    window.focus(&this.focus, cx);
                    cx.notify();
                }))
                .on_drag_move(cx.listener(move |this, e: &DragMoveEvent<Dragged>, _, cx| {
                    if !e.bounds.contains(&e.event.position) {
                        return;
                    }
                    let after = e.event.position.y > e.bounds.center().y;
                    if this.hover != Some((i, after)) {
                        this.hover = Some((i, after));
                        cx.notify();
                    }
                }))
                .on_drop(cx.listener(|this, d: &Dragged, _, cx| this.drop_on(d, cx)));
            if !item.disabled {
                row = row.cursor_grab().on_drag(payload, move |d, _, _, cx| {
                    let from = d.from;
                    handle.update(cx, |s, _| s.dragging = Some(from));
                    cx.new(|_| DragPreview(d.item.clone()))
                });
            }
            if let (true, Some((h, after))) = (drag_live, self.hover)
                && h == i
                && self.dragging != Some(i)
            {
                let line = div().absolute().left_0().right_0().h(px(2.)).bg(theme.primary);
                row = row.child(if after { line.bottom(px(-3.)) } else { line.top(px(-3.)) });
            }
            row
        });
        div()
            .id("sortable")
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .flex()
            .flex_col()
            .gap_1p5()
            .on_action(cx.listener(|s, _: &MoveUp, _, cx| s.key_move(-1, cx)))
            .on_action(cx.listener(|s, _: &MoveDown, _, cx| s.key_move(1, cx)))
            .on_action(cx.listener(|s, _: &FocusUp, _, cx| {
                s.active = s.active.saturating_sub(1);
                cx.notify();
            }))
            .on_action(cx.listener(|s, _: &FocusDown, _, cx| {
                s.active = (s.active + 1).min(s.items.len().saturating_sub(1));
                cx.notify();
            }))
            .children(rows)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn move_item_cases() {
        let mut v = vec!['a', 'b', 'c', 'd'];
        move_item(&mut v, 0, 2); // later
        assert_eq!(v, ['b', 'c', 'a', 'd']);
        move_item(&mut v, 3, 0); // to front
        assert_eq!(v, ['d', 'b', 'c', 'a']);
        move_item(&mut v, 1, 1); // same position
        assert_eq!(v, ['d', 'b', 'c', 'a']);
        move_item(&mut v, 1, 9); // out of range
        move_item(&mut v, 9, 0);
        assert_eq!(v, ['d', 'b', 'c', 'a']);
    }

    #[test]
    fn drop_slot_math() {
        assert_eq!(drop_target(0, 0, false), 0); // before self: no-op
        assert_eq!(drop_target(0, 0, true), 0); // after self: no-op
        assert_eq!(drop_target(0, 2, true), 2); // down, after row 2
        assert_eq!(drop_target(3, 1, false), 1); // up, before row 1
        assert_eq!(drop_target(3, 1, true), 2); // up, after row 1
    }
}
