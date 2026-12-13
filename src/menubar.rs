//! Desktop-style menu bar (File / Edit / View) with dropdowns, built on `context_menu::MenuItem`.

use gpui::{
    App, Context, EventEmitter, FocusHandle, Focusable, FontWeight, IntoElement, KeyBinding,
    MouseButton, MouseDownEvent, ParentElement, Render, SharedString, Styled, Window, actions,
    anchored, canvas, deferred, div, point, prelude::*, px,
};

pub use crate::context_menu::MenuItem;
use crate::context_menu::{BoundsMap, item_mut, level, next_enabled};

actions!(anvil_menubar, [Up, Down, Left, Right, Activate, Dismiss]);

const CONTEXT: &str = "AnvilMenubar";
/// Marker used in the bounds map: `(NONE, i)` = trigger i, `(depth, NONE)` = panel at depth.
const NONE: usize = usize::MAX;

/// Binds the menubar keys. Call once at startup.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("up", Up, Some(CONTEXT)),
        KeyBinding::new("down", Down, Some(CONTEXT)),
        KeyBinding::new("left", Left, Some(CONTEXT)),
        KeyBinding::new("right", Right, Some(CONTEXT)),
        KeyBinding::new("enter", Activate, Some(CONTEXT)),
        KeyBinding::new("escape", Dismiss, Some(CONTEXT)),
    ]);
}

#[derive(Clone, Debug, PartialEq)]
pub enum MenubarEvent {
    Action(SharedString),
    Toggle(SharedString, bool),
}

/// Horizontal menu bar. Entity: owns the menus, which one is open, and the highlight.
// ponytail: copies ContextMenu's row rendering (its panel() is private); no type-ahead, no mnemonics,
// no flip-left for submenus at the right edge, stale submenu bounds linger until close (harmless).
pub struct Menubar {
    menus: Vec<(SharedString, Vec<MenuItem>)>,
    open: Option<usize>,
    /// Chain of open submenu indices; the deepest panel is `path.len()`.
    path: Vec<usize>,
    hl: Option<usize>,
    bounds: BoundsMap,
    focus_handle: FocusHandle,
}

impl EventEmitter<MenubarEvent> for Menubar {}

impl Focusable for Menubar {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Menubar {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            menus: Vec::new(),
            open: None,
            path: Vec::new(),
            hl: None,
            bounds: Default::default(),
            focus_handle: cx.focus_handle(),
        }
    }

    /// Adds a top-level menu.
    pub fn menu(mut self, label: impl Into<SharedString>, items: Vec<MenuItem>) -> Self {
        self.menus.push((label.into(), items));
        self
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        self.open = None;
        self.path.clear();
        self.hl = None;
        self.bounds.borrow_mut().clear();
        cx.notify();
    }

    fn open_menu(&mut self, i: usize, keyboard: bool, cx: &mut Context<Self>) {
        self.open = Some(i);
        self.path.clear();
        self.hl = if keyboard { next_enabled(&self.menus[i].1, None, 1) } else { None };
        cx.notify();
    }

    fn current(&self) -> &[MenuItem] {
        self.open.map_or(&[], |m| level(&self.menus[m].1, &self.path))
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
        let Some(m) = self.open else { return };
        let mut full = self.path[..depth].to_vec();
        full.push(i);
        let event = match item_mut(&mut self.menus[m].1, &full) {
            Some(MenuItem::Action { id, disabled: false, .. }) => MenubarEvent::Action(id.clone()),
            Some(MenuItem::Checkbox { id, checked, .. }) => {
                *checked = !*checked;
                MenubarEvent::Toggle(id.clone(), *checked)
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

    /// Move to the neighbouring top-level menu (wrapping).
    fn shift_menu(&mut self, dir: isize, cx: &mut Context<Self>) {
        let n = self.menus.len() as isize;
        if let (Some(m), true) = (self.open, n > 0) {
            self.open_menu((m as isize + dir).rem_euclid(n) as usize, true, cx);
        }
    }

    fn panel(&self, depth: usize, m: usize, cx: &mut Context<Self>) -> gpui::Div {
        let theme = crate::Theme::of(cx);
        let rows = level(&self.menus[m].1, &self.path[..depth]).iter().enumerate().map(|(i, item)| {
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
                .id(("mb-item", depth * 1000 + i))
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
                    row = row.child(div().text_color(theme.muted).child("›")).child(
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
        let map = self.bounds.clone();
        div()
            .relative()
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
            .child(
                canvas(move |b, _, _| { map.borrow_mut().insert((depth, NONE), b); }, |_, _, _, _| {})
                    .absolute()
                    .size_full(),
            )
            .children(rows)
    }
}

impl Render for Menubar {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = crate::Theme::of(cx);
        let mut bar = div()
            .id("menubar")
            .track_focus(&self.focus_handle)
            .key_context(CONTEXT)
            .on_action(cx.listener(|this, _: &Down, _, cx| this.step(1, cx)))
            .on_action(cx.listener(|this, _: &Up, _, cx| this.step(-1, cx)))
            .on_action(cx.listener(|this, _: &Right, _, cx| {
                match this.hl.filter(|&i| matches!(this.current().get(i), Some(MenuItem::Submenu { .. }))) {
                    Some(i) => this.enter_sub(i, cx),
                    None => this.shift_menu(1, cx),
                }
            }))
            .on_action(cx.listener(|this, _: &Left, _, cx| match this.path.pop() {
                Some(i) => {
                    this.hl = Some(i);
                    cx.notify();
                }
                None => this.shift_menu(-1, cx),
            }))
            .on_action(cx.listener(|this, _: &Activate, _, cx| {
                if let Some(i) = this.hl {
                    this.activate(this.path.len(), i, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &Dismiss, _, cx| this.close(cx)))
            .relative()
            .flex()
            .items_center()
            .gap_1()
            .p_1()
            .bg(theme.surface)
            .border_1()
            .border_color(theme.border)
            .rounded_lg()
            .text_sm()
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme.foreground);

        for (i, (label, _)) in self.menus.iter().enumerate() {
            let map = self.bounds.clone();
            bar = bar.child(
                div()
                    .id(("mb-trigger", i))
                    .relative()
                    .h(px(28.))
                    .px_3()
                    .flex()
                    .items_center()
                    .rounded_md()
                    .cursor_pointer()
                    .when(self.open == Some(i), |d| d.bg(theme.default.opacity(0.4)))
                    .child(label.clone())
                    .child(
                        canvas(move |b, _, _| { map.borrow_mut().insert((NONE, i), b); }, |_, _, _, _| {})
                            .absolute()
                            .size_full(),
                    )
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, window, cx| {
                            if this.open == Some(i) {
                                this.close(cx);
                            } else {
                                this.open_menu(i, false, cx);
                                window.focus(&this.focus_handle, cx);
                            }
                            window.prevent_default();
                        }),
                    )
                    // Key menubar behaviour: while any menu is open, hovering another trigger switches to it.
                    .on_hover(cx.listener(move |this, h: &bool, _, cx| {
                        if *h && this.open.is_some() && this.open != Some(i) {
                            this.open_menu(i, false, cx);
                        }
                    })),
            );
        }

        let Some(m) = self.open else { return bar };
        let Some(tb) = self.bounds.borrow().get(&(NONE, m)).copied() else { return bar };

        // No backdrop (it would block trigger hover); close on any press outside our panels/triggers.
        let first = self.panel(0, m, cx).on_mouse_down_out(cx.listener(|this, e: &MouseDownEvent, _, cx| {
            if !this.bounds.borrow().values().any(|b| b.contains(&e.position)) {
                this.close(cx);
            }
        }));
        bar = bar.child(
            deferred(anchored().position(point(tb.left(), tb.bottom() + px(4.))).snap_to_window().child(first))
                .with_priority(11),
        );
        for depth in 1..=self.path.len() {
            // Row bounds come from the previous paint; the submenu appears once they exist.
            let Some(b) = self.bounds.borrow().get(&(depth - 1, self.path[depth - 1])).copied() else { continue };
            let at = point(b.right() - px(2.), b.top() - px(4.));
            let panel = self.panel(depth, m, cx);
            bar = bar.child(deferred(anchored().position(at).snap_to_window().child(panel)).with_priority(11 + depth));
        }
        bar
    }
}
