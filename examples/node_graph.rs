//! Node graph demo: an image-processing pipeline with a readout of the last event.
use anvil_ui::Theme;
use anvil_ui::node_graph::{Edge, Node, NodeGraph, NodeGraphEvent};
use gpui::{
    App, Bounds, Context, Entity, SharedString, Window, WindowBounds, WindowOptions, div, hsla, prelude::*, px,
    size,
};
use gpui_platform::application;

struct Demo {
    graph: Entity<NodeGraph>,
    last: SharedString,
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().flex_1().min_h_0().child(self.graph.clone()))
            .child(
                div()
                    .px_3()
                    .py_1()
                    .text_sm()
                    .text_color(theme.muted)
                    .border_t_1()
                    .border_color(theme.border)
                    .child(self.last.clone()),
            )
    }
}

fn main() {
    application().run(|cx: &mut App| {
        anvil_ui::init(cx);
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(1000.), px(640.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| {
                cx.new(|cx| {
                    let blue = hsla(0.6, 0.8, 0.6, 1.);
                    let green = hsla(0.38, 0.6, 0.5, 1.);
                    let orange = hsla(0.08, 0.9, 0.6, 1.);
                    let nodes = vec![
                        Node::new(1, "Load Image", (40., 60.)).output("image").body("photo.png").accent(blue),
                        Node::new(2, "Blur", (300., 20.)).input("image").output("image").body("radius 4px").accent(green),
                        Node::new(3, "Threshold", (300., 200.)).input("image").output("mask").body("level 0.5").accent(green),
                        Node::new(4, "Sharpen", (300., 380.)).input("image").output("image").accent(green),
                        Node::new(5, "Blend", (580., 200.))
                            .input("a")
                            .input("b")
                            .input("mask")
                            .output("out")
                            .accent(orange),
                        Node::new(6, "Save", (840., 220.)).input("image").body("out.png").accent(blue),
                    ];
                    let e = |a, ai, b, bi| Edge { from: (a, ai), to: (b, bi) };
                    let edges = vec![
                        e(1, 0, 2, 0),
                        e(1, 0, 3, 0),
                        e(1, 0, 4, 0),
                        e(2, 0, 5, 0),
                        e(4, 0, 5, 1),
                        e(3, 0, 5, 2),
                        e(5, 0, 6, 0),
                    ];
                    let graph = cx.new(|cx| NodeGraph::new(cx).nodes(nodes).edges(edges));
                    cx.subscribe(&graph, |d: &mut Demo, g, ev: &NodeGraphEvent, cx| {
                        let title = |id: usize| {
                            g.read(cx)
                                .get_nodes()
                                .iter()
                                .find(|n| n.id == id)
                                .map_or("?".to_string(), |n| n.title.to_string())
                        };
                        d.last = match ev {
                            NodeGraphEvent::NodeMoved(id, p) => format!("Moved {} to ({:.0}, {:.0})", title(*id), p.0, p.1),
                            NodeGraphEvent::Connected(e) => format!("Connected {} -> {}", title(e.from.0), title(e.to.0)),
                            NodeGraphEvent::Disconnected(e) => {
                                format!("Disconnected {} -> {}", title(e.from.0), title(e.to.0))
                            }
                            NodeGraphEvent::SelectionChanged(s) => format!("Selection: {s:?}"),
                            NodeGraphEvent::NodeRemoved(id) => format!("Removed node {id}"),
                        }
                        .into();
                        cx.notify();
                    })
                    .detach();
                    graph.update(cx, |g, cx| g.fit_to_view(cx));
                    Demo { graph, last: "Drag nodes, wire ports, scroll to zoom, Delete removes selection".into() }
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
