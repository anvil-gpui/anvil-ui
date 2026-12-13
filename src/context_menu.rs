//! Right-click context menu with submenus, checkbox items, shortcuts and keyboard navigation (Radix style).

use std::{cell::RefCell, collections::HashMap, rc::Rc};

use gpui::{
    AnyElement, App, Bounds, Context, EventEmitter, FocusHandle, Focusable, FontWeight,
    IntoElement, KeyBinding, MouseButton, ParentElement, Pixels, Render, SharedString, Styled,
    Window, actions, anchored, canvas, deferred, div, point, prelude::*, px,
};

actions!(anvil_context_menu, [MoveUp, MoveDown, OpenSub, CloseSub, Activate, Dismiss]);

const CONTEXT: &str = "AnvilContextMenu";

/// Binds the menu keys. Call once at startup.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("up", MoveUp, Some(CONTEXT)),
        KeyBinding::new("down", MoveDown, Some(CONTEXT)),
        KeyBinding::new("right", OpenSub, Some(CONTEXT)),
        KeyBinding::new("left", CloseSub, Some(CONTEXT)),
        KeyBinding::new("enter", Activate, Some(CONTEXT)),
        KeyBinding::new("escape", Dismiss, Some(CONTEXT)),
    ]);
}

#[derive(Clone)]
pub enum MenuItem {
    Action { id: SharedString, label: SharedString, shortcut: Option<&'static str>, danger: bool, disabled: bool },
    Checkbox { id: SharedString, label: SharedString, checked: bool },
    Separator,
    Label(SharedString),
    Submenu { label: SharedString, items: Vec<MenuItem> },
}

impl MenuItem {
    pub fn action(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self::Action { id: id.into(), label: label.into(), shortcut: None, danger: false, disabled: false }
    }
    pub fn checkbox(id: impl Into<SharedString>, label: impl Into<SharedString>, checked: bool) -> Self {
        Self::Checkbox { id: id.into(), label: label.into(), checked }
    }
    pub fn submenu(label: impl Into<SharedString>, items: Vec<MenuItem>) -> Self {
        Self::Submenu { label: label.into(), items }
    }
    pub fn separator() -> Self {
        Self::Separator
    }
    pub fn label(text: impl Into<SharedString>) -> Self {
        Self::Label(text.into())
    }
    /// The builders below only affect `Action` items.
    pub fn shortcut(mut self, s: &'static str) -> Self {
        if let Self::Action { shortcut, .. } = &mut self {
            *shortcut = Some(s);
        }
        self
    }
    pub fn danger(mut self) -> Self {
        if let Self::Action { danger, .. } = &mut self {
            *danger = true;
        }
        self
    }
    pub fn disabled(mut self) -> Self {
        if let Self::Action { disabled, .. } = &mut self {
            *disabled = true;
        }
        self
    }

    fn selectable(&self) -> bool {
        !matches!(self, Self::Separator | Self::Label(_) | Self::Action { disabled: true, .. })
    }
}

/// Next highlightable row from `from` in direction `dir` (+1 / -1), wrapping around. Skips separators, labels and disabled rows.
pub fn next_enabled(items: &[MenuItem], from: Option<usize>, dir: i32) -> Option<usize> {
    let n = items.len() as i32;
    let start = from.map_or(if dir > 0 { -1 } else { n }, |i| i as i32);
    (1..=n)
        .map(|step| (start + dir * step).rem_euclid(n) as usize)
        .find(|&i| items[i].selectable())
}

/// Shared map of on-screen bounds, keyed by (depth, index).
pub(crate) type BoundsMap = Rc<RefCell<HashMap<(usize, usize), Bounds<Pixels>>>>;

pub(crate) fn level<'a>(items: &'a [MenuItem], path: &[usize]) -> &'a [MenuItem] {
    let mut cur = items;
    for &i in path {
        if let Some(MenuItem::Submenu { items, .. }) = cur.get(i) {
            cur = items;
        }
    }
    cur
}

pub(crate) fn item_mut<'a>(items: &'a mut [MenuItem], path: &[usize]) -> Option<&'a mut MenuItem> {
    let (&i, rest) = path.split_first()?;
    let it = items.get_mut(i)?;
    if rest.is_empty() {
        Some(it)
    } else if let MenuItem::Submenu { items, .. } = it {
        item_mut(items, rest)
    } else {
        None
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ContextMenuEvent {
    Action(SharedString),
    Toggle(SharedString, bool),
}

type Area = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// Right-click menu. Entity: owns the items, open position and highlight.
// ponytail: no type-ahead, no flip-left for submenus near the right edge (only snap_to_window), no open animation, focus is not restored on close.
pub struct ContextMenu {
    items: Vec<MenuItem>,
    area: Option<Area>,
    open: Option<gpui::Point<Pixels>>,
    /// Chain of open submenu indices; the deepest menu is `path.len()`.
    path: Vec<usize>,
    /// Highlighted row in the deepest menu.
    hl: Option<usize>,
    bounds: BoundsMap,
    focus_handle: FocusHandle,
}

impl EventEmitter<ContextMenuEvent> for ContextMenu {}

impl Focusable for ContextMenu {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl ContextMenu {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            items: Vec::new(),
            area: None,
            open: None,
            path: Vec::new(),
            hl: None,
            bounds: Default::default(),
            focus_handle: cx.focus_handle(),
        }
    }

    pub fn items(mut self, items: Vec<MenuItem>) -> Self {
        self.items = items;
        self
    }

    pub fn set_items(&mut self, items: Vec<MenuItem>, cx: &mut Context<Self>) {
        self.items = items;
        self.close(cx);
    }

    /// The region that opens the menu on right-click.
    pub fn area(mut self, f: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
        self.area = Some(Rc::new(f));
        self
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        self.open = None;
        self.path.clear();
        self.hl = None;
        cx.notify();
    }

    fn current(&self) -> &[MenuItem] {
        level(&self.items, &self.path)
    }

    fn step(&mut self, dir: i32, cx: &mut Context<Self>) {
        if let Some(i) = next_enabled(self.current(), self.hl, dir) {
            self.hl = Some(i);
            cx.notify();
        }
    }

    fn enter_sub(&mut self, i: usize, cx: &mut Context<Self>) {
        self.path.push(i);
        self.hl = next_enabled(self.current(), None, 1);
        cx.notify();
    }

    fn hover(&mut self, depth: usize, i: usize, cx: &mut Context<Self>) {
        self.path.truncate(depth);
        if matches!(self.current().get(i), Some(MenuItem::Submenu { .. })) {
            self.enter_sub(i, cx);
        } else {
            self.hl = Some(i);
            cx.notify();
        }
    }

    fn activate(&mut self, depth: usize, i: usize, cx: &mut Context<Self>) {
        let mut full = self.path[..depth].to_vec();
        full.push(i);
        let event = match item_mut(&mut self.items, &full) {
            Some(MenuItem::Action { id, disabled: false, .. }) => ContextMenuEvent::Action(id.clone()),
            Some(MenuItem::Checkbox { id, checked, .. }) => {
                *checked = !*checked;
                ContextMenuEvent::Toggle(id.clone(), *checked)
            }
            Some(MenuItem::Submenu { .. }) => {
                self.path.truncate(depth);
                self.enter_sub(i, cx);
                return;
            }
            _ => return,
        };
        self.close(cx);
        cx.emit(event);
    }

    fn panel(&self, depth: usize, cx: &mut Context<Self>) -> gpui::Div {
        let theme = crate::Theme::of(cx);
        let rows = level(&self.items, &self.path[..depth]).iter().enumerate().map(|(i, item)| {
            let on = if depth < self.path.len() { self.path[depth] == i } else { self.hl == Some(i) };
            let (label, danger, disabled) = match item {
                MenuItem::Separator => return div().my_1().h_px().bg(theme.border).into_any_element(),
                MenuItem::Label(t) => {
                    return div().px_2().py_1().text_xs().text_color(theme.muted).child(t.clone()).into_any_element();
                }
                MenuItem::Action { label, danger, disabled, .. } => (label, *danger, *disabled),
                MenuItem::Checkbox { label, .. } | MenuItem::Submenu { label, .. } => (label, false, false),
            };
            let (fg, hover) = if danger {
                (theme.danger, theme.danger.opacity(0.15))
            } else {
                (theme.foreground, theme.default.opacity(0.4))
            };
            let mut row = div()
                .id(("cm-item", depth * 1000 + i))
                .relative()
                .flex()
                .items_center()
                .gap_2()
                .h(px(32.))
                .px_2()
                .rounded_md()
                .text_sm()
                .text_color(fg)
                .when(on && !disabled, |d| d.bg(hover));
            if let MenuItem::Checkbox { checked, .. } = item {
                row = row.child(div().w(px(14.)).text_xs().child(if *checked { "✓" } else { "" }));
            }
            row = row.child(div().flex_1().child(label.clone()));
            match item {
                MenuItem::Action { shortcut: Some(s), .. } => {
                    row = row.child(div().text_xs().text_color(theme.muted).child(*s));
                }
                MenuItem::Submenu { .. } => {
                    let map = self.bounds.clone();
                    row = row
                        .child(div().text_color(theme.muted).child("›"))
                        .child(
                            canvas(move |b, _, _| { map.borrow_mut().insert((depth, i), b); }, |_, _, _, _| {})
                                .absolute()
                                .size_full(),
                        );
                }
                _ => {}
            }
            if disabled {
                return row.opacity(0.5).cursor_not_allowed().into_any_element();
            }
            row.cursor_pointer()
                .on_hover(cx.listener(move |this, h: &bool, _, cx| {
                    if *h {
                        this.hover(depth, i, cx);
                    }
                }))
                .on_click(cx.listener(move |this, _, _, cx| this.activate(depth, i, cx)))
                .into_any_element()
        });
        div()
            .w(px(220.))
            .p_1()
            .flex()
            .flex_col()
            .bg(theme.surface)
            .text_color(theme.foreground)
            .font_weight(FontWeight::MEDIUM)
            .rounded_xl()
            .shadow_lg()
            .border_1()
            .border_color(theme.border)
            .occlude()
            .children(rows)
    }
}

impl Render for ContextMenu {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut root = div().on_mouse_down(
            MouseButton::Right,
            cx.listener(|this, e: &gpui::MouseDownEvent, window, cx| {
                this.open = Some(e.position);
                this.path.clear();
                this.hl = None;
                window.focus(&this.focus_handle, cx);
                // keep a focusable ancestor from taking focus back on this press
                window.prevent_default();
                cx.notify();
            }),
        );
        if let Some(area) = self.area.clone() {
            root = root.child(area(window, cx));
        }
        let Some(pos) = self.open else { return root };

        let vp = window.viewport_size();
        // Full-window layer: any press outside the menus closes it.
        let backdrop = div()
            .w(vp.width)
            .h(vp.height)
            .occlude()
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.close(cx)))
            .on_mouse_down(MouseButton::Right, cx.listener(|this, _, _, cx| this.close(cx)));
        root = root.child(deferred(anchored().position(point(px(0.), px(0.))).child(backdrop)).with_priority(10));

        let first = self
            .panel(0, cx)
            .track_focus(&self.focus_handle)
            .key_context(CONTEXT)
            .on_action(cx.listener(|this, _: &MoveUp, _, cx| this.step(-1, cx)))
            .on_action(cx.listener(|this, _: &MoveDown, _, cx| this.step(1, cx)))
            .on_action(cx.listener(|this, _: &OpenSub, _, cx| {
                if let Some(i) = this.hl.filter(|&i| matches!(this.current().get(i), Some(MenuItem::Submenu { .. }))) {
                    this.enter_sub(i, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &CloseSub, _, cx| {
                if let Some(i) = this.path.pop() {
                    this.hl = Some(i);
                    cx.notify();
                }
            }))
            .on_action(cx.listener(|this, _: &Activate, _, cx| {
                if let Some(i) = this.hl {
                    this.activate(this.path.len(), i, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &Dismiss, _, cx| this.close(cx)));
        root = root.child(deferred(anchored().position(pos).snap_to_window().child(first)).with_priority(11));

        for depth in 1..=self.path.len() {
            // Row bounds come from the previous paint; the submenu appears once they exist.
            let Some(b) = self.bounds.borrow().get(&(depth - 1, self.path[depth - 1])).copied() else { continue };
            let at = point(b.right() - px(2.), b.top() - px(4.));
            let panel = self.panel(depth, cx);
            root = root.child(deferred(anchored().position(at).snap_to_window().child(panel)).with_priority(11 + depth));
        }
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items() -> Vec<MenuItem> {
        vec![
            MenuItem::label("L"),
            MenuItem::action("a", "A"),
            MenuItem::action("b", "B").disabled(),
            MenuItem::separator(),
            MenuItem::checkbox("c", "C", false),
        ]
    }

    #[test]
    fn skips_non_selectable_and_wraps() {
        let it = items();
        assert_eq!(next_enabled(&it, None, 1), Some(1));
        assert_eq!(next_enabled(&it, Some(1), 1), Some(4));
        assert_eq!(next_enabled(&it, Some(4), 1), Some(1));
        assert_eq!(next_enabled(&it, Some(1), -1), Some(4));
        assert_eq!(next_enabled(&it, None, -1), Some(4));
    }

    #[test]
    fn empty_or_all_disabled() {
        assert_eq!(next_enabled(&[], None, 1), None);
        assert_eq!(next_enabled(&[MenuItem::separator()], None, 1), None);
    }
}
