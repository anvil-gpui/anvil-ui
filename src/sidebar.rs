//! App sidebar (shadcn/ui style): header, labelled groups, nested items, icon rail, footer.

use std::collections::HashSet;

use gpui::{
    AnyElement, Context, EventEmitter, InteractiveElement, IntoElement, ParentElement, Render,
    SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};

use anvil_ui::Theme;

const WIDTH: f32 = 248.;
const RAIL: f32 = 56.;

/// One row. Give it `children` to make it a collapsible parent (one level deep).
pub struct SidebarItem {
    id: SharedString,
    icon: SharedString,
    label: SharedString,
    badge: Option<usize>,
    children: Vec<SidebarItem>,
}

impl SidebarItem {
    /// `icon` is a short glyph / emoji / text.
    pub fn new(
        id: impl Into<SharedString>,
        icon: impl Into<SharedString>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self { id: id.into(), icon: icon.into(), label: label.into(), badge: None, children: vec![] }
    }

    pub fn badge(mut self, n: usize) -> Self {
        self.badge = Some(n);
        self
    }

    pub fn children(mut self, children: Vec<SidebarItem>) -> Self {
        self.children = children;
        self
    }
}

pub struct SidebarGroup {
    label: SharedString,
    items: Vec<SidebarItem>,
}

impl SidebarGroup {
    pub fn new(label: impl Into<SharedString>, items: Vec<SidebarItem>) -> Self {
        Self { label: label.into(), items }
    }
}

pub enum SidebarEvent {
    Select(SharedString),
    Toggle(bool),
}

type Slot = Box<dyn Fn(bool) -> AnyElement>;

// ponytail: no keyboard nav, no hover tooltips in rail mode, instant width switch (no animation),
// ids must be unique across all items; add focus + bind_keys if keyboard use matters.
pub struct Sidebar {
    groups: Vec<SidebarGroup>,
    selected: Option<SharedString>,
    open: HashSet<SharedString>,
    collapsed: bool,
    header: Option<Slot>,
    footer: Option<Slot>,
}

impl EventEmitter<SidebarEvent> for Sidebar {}

impl Sidebar {
    pub fn new() -> Self {
        Self {
            groups: vec![],
            selected: None,
            open: HashSet::new(),
            collapsed: false,
            header: None,
            footer: None,
        }
    }

    pub fn groups(mut self, groups: Vec<SidebarGroup>) -> Self {
        self.groups = groups;
        self
    }

    pub fn selected(mut self, id: impl Into<SharedString>) -> Self {
        self.selected = Some(id.into());
        self
    }

    /// Ids of parents that start expanded.
    pub fn expanded(mut self, ids: impl IntoIterator<Item = &'static str>) -> Self {
        self.open = ids.into_iter().map(SharedString::from).collect();
        self
    }

    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }

    /// Header content; the closure receives whether the rail is collapsed.
    pub fn header(mut self, f: impl Fn(bool) -> AnyElement + 'static) -> Self {
        self.header = Some(Box::new(f));
        self
    }

    pub fn footer(mut self, f: impl Fn(bool) -> AnyElement + 'static) -> Self {
        self.footer = Some(Box::new(f));
        self
    }

    pub fn selected_id(&self) -> Option<&SharedString> {
        self.selected.as_ref()
    }

    pub fn is_collapsed(&self) -> bool {
        self.collapsed
    }

    pub fn set_collapsed(&mut self, collapsed: bool, cx: &mut Context<Self>) {
        if self.collapsed != collapsed {
            self.collapsed = collapsed;
            cx.emit(SidebarEvent::Toggle(collapsed));
            cx.notify();
        }
    }

    fn click(&mut self, id: SharedString, parent: bool, cx: &mut Context<Self>) {
        // an expanded parent only folds; in rail mode (children hidden) it selects like a leaf
        if parent && !self.collapsed {
            if !self.open.remove(&id) {
                self.open.insert(id);
            }
        } else {
            self.selected = Some(id.clone());
            cx.emit(SidebarEvent::Select(id));
        }
        cx.notify();
    }

    fn row(&self, item: &SidebarItem, nested: bool, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let parent = !item.children.is_empty();
        let rail = self.collapsed;
        let open = self.open.contains(&item.id);
        let active = self.selected.as_ref() == Some(&item.id);
        let has_active = parent && item.children.iter().any(|c| self.selected.as_ref() == Some(&c.id));
        let (primary, hover) = (theme.primary, theme.default.opacity(0.4));
        let id = item.id.clone();

        let mut row = div()
            .id(item.id.clone())
            .flex()
            .items_center()
            .gap_2()
            .h(px(34.))
            .px_2()
            .rounded(px(8.))
            .text_sm()
            .cursor_pointer()
            .text_color(if active || (rail && has_active) { primary } else { theme.foreground })
            .on_click(cx.listener(move |s, _, _, cx| s.click(id.clone(), parent, cx)));
        row = if active { row.bg(primary.opacity(0.15)) } else { row.hover(move |s| s.bg(hover)) };
        row = if rail { row.justify_center() } else { row };

        row = row.child(div().w(px(20.)).flex_none().text_center().child(item.icon.clone()));
        if !rail {
            row = row.child(div().flex_1().truncate().child(item.label.clone()));
            if let Some(n) = item.badge {
                row = row.child(
                    div()
                        .px_1p5()
                        .rounded_full()
                        .text_xs()
                        .bg(theme.default)
                        .text_color(theme.default_foreground)
                        .child(n.to_string()),
                );
            }
            if parent {
                row = row.child(div().text_color(theme.muted).child(if open { "▾" } else { "▸" }));
            }
        }

        if nested {
            // indent + guide line
            return div().ml_4().border_l_1().border_color(theme.border).pl_1().child(row).into_any_element();
        }
        let mut col = div().flex().flex_col().gap_0p5().child(row);
        if parent && open && !rail {
            for c in &item.children {
                col = col.child(self.row(c, true, theme, cx));
            }
        }
        col.into_any_element()
    }
}

impl Default for Sidebar {
    fn default() -> Self {
        Self::new()
    }
}

impl Render for Sidebar {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let rail = self.collapsed;

        let mut body = div().id("anvil-sidebar-body").flex_1().overflow_y_scroll().flex().flex_col().gap_3().p_2();
        let groups = std::mem::take(&mut self.groups);
        for g in &groups {
            let mut col = div().flex().flex_col().gap_0p5();
            if !rail {
                col = col.child(
                    div().px_2().py_1().text_xs().text_color(theme.muted).child(g.label.clone()),
                );
            }
            for item in &g.items {
                col = col.child(self.row(item, false, &theme, cx));
            }
            body = body.child(col);
        }
        self.groups = groups;

        let toggle = div()
            .id("anvil-sidebar-toggle")
            .flex_none()
            .size(px(28.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(6.))
            .cursor_pointer()
            .text_color(theme.muted)
            .hover(|s| s.bg(theme.default.opacity(0.4)))
            .child(if rail { "»" } else { "«" })
            .on_click(cx.listener(|s, _, _, cx| s.set_collapsed(!s.collapsed, cx)));

        let mut top = div().flex().items_center().gap_2().p_2().h(px(48.)).border_b_1().border_color(theme.border);
        if let Some(h) = &self.header {
            top = top.child(div().flex_1().min_w_0().overflow_hidden().child(h(rail)));
        } else {
            top = top.child(div().flex_1());
        }
        // in rail mode the toggle takes the whole (narrow) header
        top = if rail { div().flex().justify_center().items_center().h(px(48.)).border_b_1().border_color(theme.border).child(toggle) } else { top.child(toggle) };

        let mut root = div()
            .flex()
            .flex_col()
            .flex_none()
            .h_full()
            .w(px(if rail { RAIL } else { WIDTH }))
            .bg(theme.surface)
            .border_r_1()
            .border_color(theme.border)
            .text_color(theme.foreground)
            .child(top)
            .child(body);
        if let Some(f) = &self.footer {
            root = root.child(div().p_2().border_t_1().border_color(theme.border).child(f(rail)));
        }
        root
    }
}
