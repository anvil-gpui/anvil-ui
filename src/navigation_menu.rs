//! Website-style top navigation: plain links and hover/click triggers that open mega-menu panels.

use std::time::Duration;

use gpui::{
    App, Context, EventEmitter, FocusHandle, Focusable, FontWeight, IntoElement, KeyBinding,
    ParentElement, Render, SharedString, Styled, Window, actions, anchored, canvas, deferred, div,
    point, prelude::*, px,
};

actions!(anvil_navigation_menu, [Dismiss]);

const CONTEXT: &str = "AnvilNavigationMenu";
const CLOSE_DELAY: Duration = Duration::from_millis(200);
const COLUMN_W: f32 = 240.;

/// Binds the navigation menu keys (Escape closes). Call once at startup.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([KeyBinding::new("escape", Dismiss, Some(CONTEXT))]);
}

/// Events emitted by [`NavigationMenu`].
#[derive(Clone, Debug, PartialEq)]
pub enum NavigationMenuEvent {
    /// A link was chosen; carries its id.
    Select(SharedString),
}

/// A link in a panel (or a top-level plain link): id, title and optional description.
#[derive(Clone)]
pub struct NavLink {
    id: SharedString,
    title: SharedString,
    description: Option<SharedString>,
}

impl NavLink {
    /// Creates a link with the id emitted on select and the title shown.
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self { id: id.into(), title: title.into(), description: None }
    }

    /// Adds a muted description line under the title.
    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }
}

enum Item {
    Link(NavLink),
    Trigger { label: SharedString, links: Vec<NavLink>, columns: usize },
}

/// Top navigation bar. Entity: owns the items, which panel is open, and the close timer.
// ponytail: no keyboard navigation inside panels and no viewport animation; add arrow-key
// focus movement / size transitions if needed. Opening focuses the menu so Escape works.
pub struct NavigationMenu {
    items: Vec<Item>,
    open: Option<usize>,
    active: Option<SharedString>,
    /// Bumped on every hover change; a pending close only fires if it still matches.
    generation: usize,
    /// Bounds of the open trigger, recorded at paint so the panel can anchor below it.
    trigger_bounds: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<usize, gpui::Bounds<gpui::Pixels>>>>,
    focus_handle: FocusHandle,
}

impl EventEmitter<NavigationMenuEvent> for NavigationMenu {}

impl Focusable for NavigationMenu {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl NavigationMenu {
    /// Create inside `cx.new(|cx| NavigationMenu::new(cx).link(..).menu(..))`.
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            items: Vec::new(),
            open: None,
            active: None,
            generation: 0,
            trigger_bounds: Default::default(),
            focus_handle: cx.focus_handle(),
        }
    }

    /// Adds a plain top-level link.
    pub fn link(mut self, id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        self.items.push(Item::Link(NavLink::new(id, label)));
        self
    }

    /// Adds a trigger whose panel shows `links` (2 columns unless [`columns`](Self::columns) follows).
    pub fn menu(mut self, label: impl Into<SharedString>, links: Vec<NavLink>) -> Self {
        self.items.push(Item::Trigger { label: label.into(), links, columns: 2 });
        self
    }

    /// Sets the column count of the most recently added panel.
    pub fn columns(mut self, n: usize) -> Self {
        if let Some(Item::Trigger { columns, .. }) = self.items.last_mut() {
            *columns = n.max(1);
        }
        self
    }

    /// Marks the link with this id as the current page.
    pub fn active(mut self, id: impl Into<SharedString>) -> Self {
        self.active = Some(id.into());
        self
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        self.generation += 1;
        self.open = None;
        cx.notify();
    }

    fn open_at(&mut self, i: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.generation += 1;
        self.open = Some(i);
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    /// Called when the pointer enters or leaves any trigger/panel; leaving starts the close timer.
    fn hovered(&mut self, on: bool, cx: &mut Context<Self>) {
        self.generation += 1;
        if on || self.open.is_none() {
            return;
        }
        let generation = self.generation;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(CLOSE_DELAY).await;
            this.update(cx, |t, cx| {
                if t.generation == generation {
                    t.close(cx);
                }
            })
            .ok();
        })
        .detach();
    }

    fn select(&mut self, id: SharedString, cx: &mut Context<Self>) {
        self.close(cx);
        cx.emit(NavigationMenuEvent::Select(id));
    }
}

impl Render for NavigationMenu {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = crate::Theme::of(cx);
        let mut bar = div()
            .id("navigation-menu")
            .track_focus(&self.focus_handle)
            .key_context(CONTEXT)
            .on_action(cx.listener(|this, _: &Dismiss, _, cx| this.close(cx)))
            .relative()
            .flex()
            .items_center()
            .gap_1()
            .text_sm()
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme.foreground);

        for (i, item) in self.items.iter().enumerate() {
            let open = self.open == Some(i);
            let base = div()
                .id(("nav-item", i))
                .relative()
                .h(px(36.))
                .px_3()
                .flex()
                .items_center()
                .gap_1()
                .rounded_md()
                .cursor_pointer()
                .hover(|d| d.bg(theme.default.opacity(0.4)));
            bar = bar.child(match item {
                Item::Link(l) => {
                    let id = l.id.clone();
                    base.when(self.active.as_ref() == Some(&l.id), |d| d.bg(theme.default.opacity(0.4)))
                        .child(l.title.clone())
                        .on_hover(cx.listener(move |this, h: &bool, _, cx| {
                            // Hovering a plain link while a panel is open dismisses it (after the delay).
                            if !*h || this.open.is_some() {
                                this.hovered(*h, cx);
                            }
                        }))
                        .on_click(cx.listener(move |this, _, _, cx| this.select(id.clone(), cx)))
                }
                Item::Trigger { label, links, .. } => {
                    let map = self.trigger_bounds.clone();
                    let current = links.iter().any(|l| self.active.as_ref() == Some(&l.id));
                    base.when(open || current, |d| d.bg(theme.default.opacity(0.4)))
                        .child(label.clone())
                        .child(div().text_xs().text_color(theme.muted).child(if open { "▴" } else { "▾" }))
                        .child(
                            canvas(move |b, _, _| { map.borrow_mut().insert(i, b); }, |_, _, _, _| {})
                                .absolute()
                                .size_full(),
                        )
                        .on_hover(cx.listener(move |this, h: &bool, window, cx| {
                            if *h {
                                this.open_at(i, window, cx);
                            } else {
                                this.hovered(false, cx);
                            }
                        }))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            if this.open == Some(i) {
                                this.close(cx);
                            } else {
                                this.open_at(i, window, cx);
                            }
                        }))
                }
            });
        }

        let Some(i) = self.open else { return bar };
        let Some(Item::Trigger { links, columns, .. }) = self.items.get(i) else { return bar };
        let Some(tb) = self.trigger_bounds.borrow().get(&i).copied() else { return bar };

        let cells = links.iter().enumerate().map(|(k, l)| {
            let id = l.id.clone();
            div()
                .id(("nav-link", i * 1000 + k))
                .flex()
                .flex_col()
                .gap_1()
                .p_2()
                .rounded_md()
                .cursor_pointer()
                .hover(|d| d.bg(theme.default.opacity(0.4)))
                .when(self.active.as_ref() == Some(&l.id), |d| d.bg(theme.default.opacity(0.4)))
                .child(div().text_sm().font_weight(FontWeight::MEDIUM).child(l.title.clone()))
                .when_some(l.description.clone(), |d, t| {
                    d.child(div().text_xs().font_weight(FontWeight::NORMAL).text_color(theme.muted).child(t))
                })
                .on_click(cx.listener(move |this, _, _, cx| this.select(id.clone(), cx)))
        });
        let panel = div()
            .id("nav-panel")
            .w(px(COLUMN_W * *columns as f32 + 16.))
            .p_2()
            .grid()
            .grid_cols(*columns as u16)
            .gap_1()
            .bg(theme.surface)
            .text_color(theme.foreground)
            .rounded_xl()
            .shadow_lg()
            .border_1()
            .border_color(theme.border)
            .occlude()
            .on_hover(cx.listener(|this, h: &bool, _, cx| this.hovered(*h, cx)))
            .children(cells);
        bar.child(
            deferred(anchored().position(point(tb.left(), tb.bottom() + px(4.))).snap_to_window().child(panel))
                .with_priority(11),
        )
    }
}
