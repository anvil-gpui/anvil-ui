//! Tree view (react-arborist / VS Code explorer style), virtualised with `uniform_list`.

use std::collections::HashSet;

use gpui::{
    App, Context, EventEmitter, FocusHandle, Focusable, InteractiveElement, IntoElement,
    KeyBinding, ParentElement, Render, ScrollStrategy, SharedString, StatefulInteractiveElement,
    Styled, UniformListScrollHandle, Window, actions, div, px, uniform_list,
};

use anvil_ui::Theme;

actions!(anvil_tree, [Up, Down, Left, Right, Confirm]);

const CONTEXT: &str = "AnvilTree";
const ROW_H: f32 = 28.;
const INDENT: f32 = 16.;

/// Binds up / down / left / right / enter inside the tree. Call once at startup.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("up", Up, Some(CONTEXT)),
        KeyBinding::new("down", Down, Some(CONTEXT)),
        KeyBinding::new("left", Left, Some(CONTEXT)),
        KeyBinding::new("right", Right, Some(CONTEXT)),
        KeyBinding::new("enter", Confirm, Some(CONTEXT)),
    ]);
}

pub struct TreeNode {
    pub id: SharedString,
    pub label: SharedString,
    pub children: Vec<TreeNode>,
}

impl TreeNode {
    pub fn leaf(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self { id: id.into(), label: label.into(), children: Vec::new() }
    }

    pub fn branch(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        children: Vec<TreeNode>,
    ) -> Self {
        Self { id: id.into(), label: label.into(), children }
    }
}

pub enum TreeEvent {
    Select(SharedString),
}

/// Depth-first list of the visible nodes with their depth.
pub fn flatten<'a>(
    nodes: &'a [TreeNode],
    expanded: &HashSet<SharedString>,
) -> Vec<(usize, &'a TreeNode)> {
    fn go<'a>(
        nodes: &'a [TreeNode],
        expanded: &HashSet<SharedString>,
        depth: usize,
        out: &mut Vec<(usize, &'a TreeNode)>,
    ) {
        for n in nodes {
            out.push((depth, n));
            if expanded.contains(&n.id) {
                go(&n.children, expanded, depth + 1, out);
            }
        }
    }
    let mut out = Vec::new();
    go(nodes, expanded, 0, &mut out);
    out
}

// ponytail: no drag-and-drop, rename, multi-select or type-ahead; the flat list is rebuilt
// (and its rows cloned) on every render, fine for 10^4 rows, cache it for much more.
pub struct Tree {
    nodes: Vec<TreeNode>,
    expanded: HashSet<SharedString>,
    selected: Option<SharedString>,
    focus: FocusHandle,
    scroll: UniformListScrollHandle,
}

impl EventEmitter<TreeEvent> for Tree {}

impl Focusable for Tree {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

struct Row {
    depth: usize,
    id: SharedString,
    label: SharedString,
    branch: bool,
    open: bool,
    selected: bool,
}

impl Tree {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            nodes: Vec::new(),
            expanded: HashSet::new(),
            selected: None,
            focus: cx.focus_handle(),
            scroll: UniformListScrollHandle::new(),
        }
    }

    pub fn nodes(mut self, nodes: Vec<TreeNode>) -> Self {
        self.nodes = nodes;
        self
    }

    pub fn expanded(mut self, ids: impl IntoIterator<Item = &'static str>) -> Self {
        self.expanded = ids.into_iter().map(SharedString::from).collect();
        self
    }

    pub fn selected(&self) -> Option<SharedString> {
        self.selected.clone()
    }

    pub fn is_expanded(&self, id: &str) -> bool {
        self.expanded.contains(id)
    }

    fn select(&mut self, id: SharedString, cx: &mut Context<Self>) {
        self.selected = Some(id);
        cx.notify();
    }

    /// (depth, id, is_branch) of every visible row.
    fn flat(&self) -> Vec<(usize, SharedString, bool)> {
        flatten(&self.nodes, &self.expanded)
            .into_iter()
            .map(|(d, n)| (d, n.id.clone(), !n.children.is_empty()))
            .collect()
    }

    fn click(&mut self, id: SharedString, branch: bool, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus, cx);
        if branch {
            if !self.expanded.remove(&id) {
                self.expanded.insert(id.clone());
            }
        } else {
            cx.emit(TreeEvent::Select(id.clone()));
        }
        self.select(id, cx);
    }

    fn move_to(&mut self, ix: usize, flat: &[(usize, SharedString, bool)], cx: &mut Context<Self>) {
        self.scroll.scroll_to_item(ix, ScrollStrategy::Center);
        self.select(flat[ix].1.clone(), cx);
    }

    fn cursor(&self, flat: &[(usize, SharedString, bool)]) -> Option<usize> {
        let sel = self.selected.as_ref()?;
        flat.iter().position(|r| &r.1 == sel)
    }

    fn step(&mut self, delta: isize, cx: &mut Context<Self>) {
        let flat = self.flat();
        if flat.is_empty() {
            return;
        }
        let ix = match self.cursor(&flat) {
            Some(i) => (i as isize + delta).clamp(0, flat.len() as isize - 1) as usize,
            None => 0,
        };
        self.move_to(ix, &flat, cx);
    }

    fn right(&mut self, cx: &mut Context<Self>) {
        let flat = self.flat();
        let Some(i) = self.cursor(&flat) else { return self.step(1, cx) };
        let (_, id, branch) = &flat[i];
        if !*branch {
            return;
        }
        if self.expanded.insert(id.clone()) {
            cx.notify();
        } else if i + 1 < flat.len() {
            self.move_to(i + 1, &flat, cx);
        }
    }

    fn left(&mut self, cx: &mut Context<Self>) {
        let flat = self.flat();
        let Some(i) = self.cursor(&flat) else { return };
        let (depth, id, _) = &flat[i];
        if self.expanded.remove(id) {
            cx.notify();
        } else if let Some(p) = flat[..i].iter().rposition(|r| r.0 + 1 == *depth) {
            self.move_to(p, &flat, cx);
        }
    }
}

impl Render for Tree {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let rows: Vec<Row> = flatten(&self.nodes, &self.expanded)
            .into_iter()
            .map(|(depth, n)| Row {
                depth,
                id: n.id.clone(),
                label: n.label.clone(),
                branch: !n.children.is_empty(),
                open: self.expanded.contains(&n.id),
                selected: self.selected.as_ref() == Some(&n.id),
            })
            .collect();
        let tree = cx.entity();
        let (border, fg, primary, hover) =
            (theme.border, theme.foreground, theme.primary, theme.default.opacity(0.4));

        let list = uniform_list("anvil-tree", rows.len(), move |range, _, _| {
            range
                .map(|ix| {
                    let r = &rows[ix];
                    let (id, branch) = (r.id.clone(), r.branch);
                    let tree = tree.clone();
                    let mut row = div()
                        .id(("tree-row", ix))
                        .relative()
                        .flex()
                        .items_center()
                        .gap_1()
                        .h(px(ROW_H))
                        .pl(px(8. + r.depth as f32 * INDENT))
                        .pr_2()
                        .mx_1()
                        .rounded(px(6.))
                        .text_sm()
                        .cursor_pointer()
                        .text_color(fg)
                        .on_click(move |_, window, cx| {
                            tree.update(cx, |t, cx| t.click(id.clone(), branch, window, cx))
                        });
                    row = if r.selected {
                        row.bg(primary.opacity(0.2)).text_color(primary)
                    } else {
                        row.hover(move |s| s.bg(hover))
                    };
                    // faint guide line under the chevron of every ancestor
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
                    let chevron = if !r.branch { "" } else if r.open { "▾" } else { "▸" };
                    row.child(div().w(px(16.)).flex_none().text_center().child(chevron))
                        .child(div().flex_none().child(if r.branch { "📁" } else { "📄" }))
                        .child(div().truncate().child(r.label.clone()))
                })
                .collect()
        })
        .track_scroll(&self.scroll)
        .size_full();

        div()
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .size_full()
            .on_action(cx.listener(|t, _: &Up, _, cx| t.step(-1, cx)))
            .on_action(cx.listener(|t, _: &Down, _, cx| t.step(1, cx)))
            .on_action(cx.listener(|t, _: &Left, _, cx| t.left(cx)))
            .on_action(cx.listener(|t, _: &Right, _, cx| t.right(cx)))
            .on_action(cx.listener(|t, _: &Confirm, _, cx| {
                if let Some(id) = t.selected.clone() {
                    cx.emit(TreeEvent::Select(id));
                }
            }))
            .child(list)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<TreeNode> {
        vec![
            TreeNode::branch("a", "a", vec![TreeNode::branch("a/b", "b", vec![TreeNode::leaf("a/b/c", "c")])]),
            TreeNode::leaf("d", "d"),
        ]
    }

    fn ids(nodes: &[TreeNode], open: &[&'static str]) -> Vec<(usize, String)> {
        let open = open.iter().map(|s| SharedString::from(*s)).collect();
        flatten(nodes, &open).into_iter().map(|(d, n)| (d, n.id.to_string())).collect()
    }

    #[test]
    fn flatten_respects_expansion() {
        let n = sample();
        assert_eq!(ids(&n, &[]), vec![(0, "a".into()), (0, "d".into())]);
        assert_eq!(ids(&n, &["a"]).len(), 3);
        assert_eq!(
            ids(&n, &["a", "a/b"]),
            vec![(0, "a".into()), (1, "a/b".into()), (2, "a/b/c".into()), (0, "d".into())]
        );
        // a collapsed parent hides an expanded child
        assert_eq!(ids(&n, &["a/b"]).len(), 2);
    }
}
