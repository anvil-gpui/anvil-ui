use anvil_ui::tree;

use anvil_ui::Theme;
use gpui::{
    App, AppContext as _, Bounds, Context, Entity, SharedString, Subscription, Window,
    WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;
use tree::{Tree, TreeEvent, TreeNode};

struct Demo {
    tree: Entity<Tree>,
    status: SharedString,
    _sub: Subscription,
}

fn repo() -> Vec<TreeNode> {
    let src = [
        "lib.rs", "theme.rs", "button.rs", "checkbox.rs", "input.rs", "modal.rs", "select.rs",
        "slider.rs", "table.rs", "tabs.rs", "tooltip.rs", "tree.rs",
    ];
    let big = (0..5_000).map(|i| TreeNode::leaf(format!("big/file_{i}.txt"), format!("file_{i}.txt")));
    vec![
        TreeNode::branch(
            "src",
            "src",
            src.iter().map(|f| TreeNode::leaf(format!("src/{f}"), *f)).collect(),
        ),
        TreeNode::branch(
            "examples",
            "examples",
            vec![TreeNode::leaf("examples/demo.rs", "demo.rs"), TreeNode::leaf("examples/tree.rs", "tree.rs")],
        ),
        TreeNode::branch("docs", "docs", vec![TreeNode::leaf("docs/guide.md", "guide.md")]),
        TreeNode::branch("big", "big (5,000 files)", big.collect()),
        TreeNode::leaf("Cargo.toml", "Cargo.toml"),
        TreeNode::leaf("README.md", "README.md"),
    ]
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let sel = self.tree.read(cx).selected();
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_3()
            .p_6()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("Tree"))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .rounded_lg()
                    .border_1()
                    .border_color(theme.border)
                    .bg(theme.surface)
                    .py_1()
                    .child(self.tree.clone()),
            )
            .child(div().text_sm().text_color(theme.muted).child(format!(
                "selected: {}   src open: {}   last Select: {}",
                sel.as_deref().unwrap_or("-"),
                self.tree.read(cx).is_expanded("src"),
                self.status
            )))
    }
}

fn main() {
    application().run(|cx: &mut App| {
        anvil_ui::init(cx);
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(420.), px(560.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| {
                cx.new(|cx| {
                    let tree = cx.new(|cx| Tree::new(cx).nodes(repo()).expanded(["src"]));
                    let _sub = cx.subscribe(&tree, |this: &mut Demo, _, ev: &TreeEvent, cx| {
                        let TreeEvent::Select(id) = ev;
                        this.status = id.clone();
                        cx.notify();
                    });
                    Demo { tree, status: "-".into(), _sub }
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
