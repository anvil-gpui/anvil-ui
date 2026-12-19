//! Node graph editor (React Flow style): pannable, zoomable canvas of nodes with ports joined by bezier edges.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    App, Bounds, Context, DispatchPhase, EventEmitter, FocusHandle, Focusable, Hsla, IntoElement, KeyDownEvent,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, PathBuilder, Pixels, Point, Render, ScrollEvent,
    SharedString, Window, canvas, div, fill, point, prelude::*, px, size,
};

use crate::Theme;

const MIN_ZOOM: f32 = 0.25;
const MAX_ZOOM: f32 = 2.0;
const NODE_W: f32 = 180.;
const HEADER: f32 = 28.;
const ROW: f32 = 22.;
const BODY_PAD: f32 = 6.;
const PORT_R: f32 = 5.;
/// Port grab radius and edge hit tolerance, in screen px.
const HIT_PX: f32 = 10.;
const GRID: f32 = 24.;

/// A node: titled card with named input ports on the left and output ports on the right.
#[derive(Clone)]
pub struct Node {
    /// Unique id.
    pub id: usize,
    /// Header title.
    pub title: SharedString,
    /// Top-left in graph coordinates.
    pub position: (f32, f32),
    /// Input port names (left edge).
    pub inputs: Vec<SharedString>,
    /// Output port names (right edge).
    pub outputs: Vec<SharedString>,
    /// Optional one-line body text.
    pub body: Option<SharedString>,
    /// Optional header accent color.
    pub accent: Option<Hsla>,
}

impl Node {
    /// A node with no ports at `position`.
    pub fn new(id: usize, title: impl Into<SharedString>, position: (f32, f32)) -> Self {
        Self { id, title: title.into(), position, inputs: vec![], outputs: vec![], body: None, accent: None }
    }

    /// Append an input port.
    pub fn input(mut self, name: impl Into<SharedString>) -> Self {
        self.inputs.push(name.into());
        self
    }

    /// Append an output port.
    pub fn output(mut self, name: impl Into<SharedString>) -> Self {
        self.outputs.push(name.into());
        self
    }

    /// One-line body text.
    pub fn body(mut self, body: impl Into<SharedString>) -> Self {
        self.body = Some(body.into());
        self
    }

    /// Header accent color.
    pub fn accent(mut self, color: Hsla) -> Self {
        self.accent = Some(color);
        self
    }

    /// Node size (w, h) in graph units.
    pub fn size(&self) -> (f32, f32) {
        let rows = self.inputs.len().max(self.outputs.len()) as f32;
        (NODE_W, HEADER + ROW * rows + if self.body.is_some() { ROW } else { 0. } + BODY_PAD)
    }

    /// Port center in graph coordinates.
    pub fn port_pos(&self, output: bool, index: usize) -> (f32, f32) {
        let x = if output { self.position.0 + NODE_W } else { self.position.0 };
        (x, self.position.1 + HEADER + ROW * (index as f32 + 0.5))
    }
}

/// A connection from an output port to an input port.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Edge {
    /// (node id, output index).
    pub from: (usize, usize),
    /// (node id, input index).
    pub to: (usize, usize),
}

/// What is selected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Selection {
    /// Nothing.
    None,
    /// A node by id.
    Node(usize),
    /// An edge.
    Edge(Edge),
}

/// Emitted by [`NodeGraph`].
pub enum NodeGraphEvent {
    /// A node drag ended (id, new position).
    NodeMoved(usize, (f32, f32)),
    /// An edge was created.
    Connected(Edge),
    /// An edge was removed (deleted, replaced or its node removed).
    Disconnected(Edge),
    /// The selection changed.
    SelectionChanged(Selection),
    /// A node (and its edges) was removed.
    NodeRemoved(usize),
}

/// Pan and zoom: screen = graph * zoom + pan (screen relative to the component's top-left).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    /// Screen offset of the graph origin.
    pub pan: (f32, f32),
    /// Scale, clamped to 0.25..=2.
    pub zoom: f32,
}

/// Graph point -> screen point.
pub fn to_screen(g: (f32, f32), v: View) -> (f32, f32) {
    (g.0 * v.zoom + v.pan.0, g.1 * v.zoom + v.pan.1)
}

/// Screen point -> graph point.
pub fn to_graph(s: (f32, f32), v: View) -> (f32, f32) {
    ((s.0 - v.pan.0) / v.zoom, (s.1 - v.pan.1) / v.zoom)
}

/// View after scaling by `factor` (clamped) keeping the graph point under screen point `at` fixed.
pub fn zoom_at(v: View, at: (f32, f32), factor: f32) -> View {
    let zoom = (v.zoom * factor).clamp(MIN_ZOOM, MAX_ZOOM);
    let g = to_graph(at, v);
    View { pan: (at.0 - g.0 * zoom, at.1 - g.1 * zoom), zoom }
}

/// View that centers the graph-space box `(min, max)` in a viewport of `vp` with `pad` px margin.
pub fn fit_view(bbox: ((f32, f32), (f32, f32)), vp: (f32, f32), pad: f32) -> View {
    let (w, h) = ((bbox.1.0 - bbox.0.0).max(1.), (bbox.1.1 - bbox.0.1).max(1.));
    let zoom = ((vp.0 - 2. * pad) / w).min((vp.1 - 2. * pad) / h).clamp(MIN_ZOOM, MAX_ZOOM);
    let c = ((bbox.0.0 + bbox.1.0) / 2., (bbox.0.1 + bbox.1.1) / 2.);
    View { pan: (vp.0 / 2. - c.0 * zoom, vp.1 / 2. - c.1 * zoom), zoom }
}

/// Cubic bezier control points for a wire from output `a` to input `b` (any consistent units).
pub fn curve(a: (f32, f32), b: (f32, f32)) -> [(f32, f32); 4] {
    let dx = ((b.0 - a.0).abs() * 0.5).max(50.);
    [a, (a.0 + dx, a.1), (b.0 - dx, b.1), b]
}

fn bezier(c: &[(f32, f32); 4], t: f32) -> (f32, f32) {
    let u = 1. - t;
    let (w0, w1, w2, w3) = (u * u * u, 3. * u * u * t, 3. * u * t * t, t * t * t);
    (
        w0 * c[0].0 + w1 * c[1].0 + w2 * c[2].0 + w3 * c[3].0,
        w0 * c[0].1 + w1 * c[1].1 + w2 * c[2].1 + w3 * c[3].1,
    )
}

fn seg_dist(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l2 = dx * dx + dy * dy;
    let t = if l2 == 0. { 0. } else { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / l2).clamp(0., 1.) };
    ((p.0 - a.0 - t * dx).powi(2) + (p.1 - a.1 - t * dy).powi(2)).sqrt()
}

/// Distance from `p` to the bezier `c`, approximated by a 32-segment polyline.
pub fn dist_to_curve(p: (f32, f32), c: &[(f32, f32); 4]) -> f32 {
    let mut prev = c[0];
    (1..=32)
        .map(|i| {
            let q = bezier(c, i as f32 / 32.);
            let d = seg_dist(p, prev, q);
            prev = q;
            d
        })
        .fold(f32::MAX, f32::min)
}

/// Topmost (last) node containing graph point `g`: (id, in header).
pub fn hit_node(nodes: &[Node], g: (f32, f32)) -> Option<(usize, bool)> {
    nodes.iter().rev().find_map(|n| {
        let (w, h) = n.size();
        let (dx, dy) = (g.0 - n.position.0, g.1 - n.position.1);
        ((0. ..=w).contains(&dx) && (0. ..=h).contains(&dy)).then_some((n.id, dy < HEADER))
    })
}

/// Port within `radius` (graph units) of `g`: (node id, is_output, index).
pub fn hit_port(nodes: &[Node], g: (f32, f32), radius: f32) -> Option<(usize, bool, usize)> {
    nodes.iter().rev().find_map(|n| {
        [(false, n.inputs.len()), (true, n.outputs.len())].into_iter().find_map(|(out, count)| {
            (0..count).find_map(|i| {
                let p = n.port_pos(out, i);
                ((p.0 - g.0).hypot(p.1 - g.1) <= radius).then_some((n.id, out, i))
            })
        })
    })
}

/// First edge of `curves` (screen-space beziers) within `tol` of `p`.
pub fn hit_edge(curves: &[(Edge, [(f32, f32); 4])], p: (f32, f32), tol: f32) -> Option<Edge> {
    curves.iter().find(|(_, c)| dist_to_curve(p, c) <= tol).map(|(e, _)| *e)
}

enum Drag {
    Pan { m0: (f32, f32), pan0: (f32, f32) },
    Node { id: usize, m0: (f32, f32), pos0: (f32, f32), moved: bool },
    Wire { from: (usize, usize), cursor: (f32, f32) },
}

// ponytail: nodes don't come to front on click, no multi-select, no re-wiring by dragging an existing edge,
// no minimap; edge hit testing is O(edges * 32) per click.
/// Node graph entity. Build with `cx.new(|cx| NodeGraph::new(cx).nodes(..).edges(..))`.
pub struct NodeGraph {
    nodes: Vec<Node>,
    edges: Vec<Edge>,
    view: View,
    selection: Selection,
    drag: Option<Drag>,
    /// Component origin (window px) and size, written during paint.
    origin: Rc<Cell<(f32, f32)>>,
    extent: Rc<Cell<(f32, f32)>>,
    /// A fit asked for before the first paint, when the size is still unknown.
    fit_pending: bool,
    focus: FocusHandle,
}

impl EventEmitter<NodeGraphEvent> for NodeGraph {}

impl Focusable for NodeGraph {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl NodeGraph {
    /// An empty graph at zoom 1.
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            nodes: vec![],
            edges: vec![],
            view: View { pan: (0., 0.), zoom: 1. },
            selection: Selection::None,
            drag: None,
            origin: Rc::default(),
            extent: Rc::default(),
            fit_pending: false,
            focus: cx.focus_handle(),
        }
    }

    /// Initial nodes.
    pub fn nodes(mut self, nodes: Vec<Node>) -> Self {
        self.nodes = nodes;
        self
    }

    /// Initial edges (not validated).
    pub fn edges(mut self, edges: Vec<Edge>) -> Self {
        self.edges = edges;
        self
    }

    /// The nodes.
    pub fn get_nodes(&self) -> &[Node] {
        &self.nodes
    }

    /// The edges.
    pub fn get_edges(&self) -> &[Edge] {
        &self.edges
    }

    /// Current selection.
    pub fn selection(&self) -> Selection {
        self.selection
    }

    /// Current pan and zoom.
    pub fn view(&self) -> View {
        self.view
    }

    /// Add a node.
    pub fn add_node(&mut self, node: Node, cx: &mut Context<Self>) {
        self.nodes.push(node);
        cx.notify();
    }

    /// Remove a node and its edges (emitting `Disconnected` per edge, then `NodeRemoved`).
    pub fn remove_node(&mut self, id: usize, cx: &mut Context<Self>) {
        if !self.nodes.iter().any(|n| n.id == id) {
            return;
        }
        self.nodes.retain(|n| n.id != id);
        let (gone, kept): (Vec<Edge>, Vec<Edge>) =
            self.edges.iter().partition(|e| e.from.0 == id || e.to.0 == id);
        self.edges = kept;
        for e in gone {
            cx.emit(NodeGraphEvent::Disconnected(e));
        }
        cx.emit(NodeGraphEvent::NodeRemoved(id));
        if matches!(self.selection, Selection::Node(n) if n == id)
            || matches!(self.selection, Selection::Edge(e) if e.from.0 == id || e.to.0 == id)
        {
            self.select(Selection::None, cx);
        }
        cx.notify();
    }

    /// Connect output `from` to input `to`. Rejects self connections, duplicates and unknown ports;
    /// an input holds one edge, so an existing one is replaced. Returns whether an edge was added.
    pub fn connect(&mut self, from: (usize, usize), to: (usize, usize), cx: &mut Context<Self>) -> bool {
        let port_ok = |id: usize, out: bool, i: usize| {
            self.nodes.iter().any(|n| n.id == id && i < if out { n.outputs.len() } else { n.inputs.len() })
        };
        let edge = Edge { from, to };
        if from.0 == to.0 || self.edges.contains(&edge) || !port_ok(from.0, true, from.1) || !port_ok(to.0, false, to.1)
        {
            return false;
        }
        if let Some(i) = self.edges.iter().position(|e| e.to == to) {
            let old = self.edges.remove(i);
            cx.emit(NodeGraphEvent::Disconnected(old));
            if self.selection == Selection::Edge(old) {
                self.select(Selection::None, cx);
            }
        }
        self.edges.push(edge);
        cx.emit(NodeGraphEvent::Connected(edge));
        cx.notify();
        true
    }

    /// Zoom and pan so every node is visible. Before the first paint it waits until the size is known.
    pub fn fit_to_view(&mut self, cx: &mut Context<Self>) {
        self.fit_pending = self.extent.get().0 <= 0.;
        if self.fit_pending {
            return;
        }
        if self.nodes.is_empty() {
            self.view = View { pan: (0., 0.), zoom: 1. };
        } else {
            let (mut lo, mut hi) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
            for n in &self.nodes {
                let (w, h) = n.size();
                lo = (lo.0.min(n.position.0), lo.1.min(n.position.1));
                hi = (hi.0.max(n.position.0 + w), hi.1.max(n.position.1 + h));
            }
            self.view = fit_view((lo, hi), self.extent.get(), 40.);
        }
        cx.notify();
    }

    fn select(&mut self, s: Selection, cx: &mut Context<Self>) {
        if self.selection != s {
            self.selection = s;
            cx.emit(NodeGraphEvent::SelectionChanged(s));
        }
    }

    fn local(&self, p: Point<Pixels>) -> (f32, f32) {
        let o = self.origin.get();
        (f32::from(p.x) - o.0, f32::from(p.y) - o.1)
    }

    fn curve_graph(&self, e: &Edge) -> Option<[(f32, f32); 4]> {
        let a = self.nodes.iter().find(|n| n.id == e.from.0)?.port_pos(true, e.from.1);
        let b = self.nodes.iter().find(|n| n.id == e.to.0)?.port_pos(false, e.to.1);
        Some(curve(a, b))
    }

    fn curves_screen(&self) -> Vec<(Edge, [(f32, f32); 4])> {
        self.edges
            .iter()
            .filter_map(|e| {
                let c = self.curve_graph(e)?;
                Some((*e, c.map(|p| to_screen(p, self.view))))
            })
            .collect()
    }

    fn mouse_down(&mut self, e: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
        let m = self.local(e.position);
        let g = to_graph(m, self.view);
        if let Some((id, true, idx)) = hit_port(&self.nodes, g, HIT_PX / self.view.zoom) {
            self.drag = Some(Drag::Wire { from: (id, idx), cursor: m });
        } else if let Some((id, header)) = hit_node(&self.nodes, g) {
            self.select(Selection::Node(id), cx);
            if header {
                let pos0 = self.nodes.iter().find(|n| n.id == id).map_or((0., 0.), |n| n.position);
                self.drag = Some(Drag::Node { id, m0: m, pos0, moved: false });
            }
        } else if let Some(edge) = hit_edge(&self.curves_screen(), m, HIT_PX) {
            self.select(Selection::Edge(edge), cx);
        } else {
            self.select(Selection::None, cx);
            self.drag = Some(Drag::Pan { m0: m, pan0: self.view.pan });
        }
        cx.notify();
    }

    fn mouse_move(&mut self, e: &MouseMoveEvent, cx: &mut Context<Self>) {
        let m = self.local(e.position);
        let zoom = self.view.zoom;
        match &mut self.drag {
            Some(Drag::Pan { m0, pan0 }) => self.view.pan = (pan0.0 + m.0 - m0.0, pan0.1 + m.1 - m0.1),
            Some(Drag::Node { id, m0, pos0, moved }) => {
                *moved |= m != *m0;
                let p = (pos0.0 + (m.0 - m0.0) / zoom, pos0.1 + (m.1 - m0.1) / zoom);
                if let Some(n) = self.nodes.iter_mut().find(|n| n.id == *id) {
                    n.position = p;
                }
            }
            Some(Drag::Wire { cursor, .. }) => *cursor = m,
            None => return,
        }
        cx.notify();
    }

    fn mouse_up(&mut self, e: &MouseUpEvent, cx: &mut Context<Self>) {
        let m = self.local(e.position);
        match self.drag.take() {
            Some(Drag::Node { id, moved: true, .. }) => {
                if let Some(n) = self.nodes.iter().find(|n| n.id == id) {
                    cx.emit(NodeGraphEvent::NodeMoved(id, n.position));
                }
            }
            Some(Drag::Wire { from, .. }) => {
                if let Some((id, false, idx)) =
                    hit_port(&self.nodes, to_graph(m, self.view), HIT_PX / self.view.zoom)
                {
                    self.connect(from, (id, idx), cx);
                }
            }
            _ => {}
        }
        cx.notify();
    }

    fn key_down(&mut self, e: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        if !matches!(e.keystroke.key.as_str(), "delete" | "backspace") {
            return;
        }
        match self.selection {
            Selection::Node(id) => self.remove_node(id, cx),
            Selection::Edge(edge) => {
                self.edges.retain(|x| *x != edge);
                cx.emit(NodeGraphEvent::Disconnected(edge));
                self.select(Selection::None, cx);
                cx.notify();
            }
            Selection::None => {}
        }
    }

    fn zoom_by(&mut self, factor: f32, at: (f32, f32), cx: &mut Context<Self>) {
        self.view = zoom_at(self.view, at, factor);
        cx.notify();
    }

    fn zoom_center(&mut self, factor: f32, cx: &mut Context<Self>) {
        let c = self.extent.get();
        self.zoom_by(factor, (c.0 / 2., c.1 / 2.), cx);
    }
}

impl Render for NodeGraph {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let this = cx.entity();
        let v = self.view;
        let z = v.zoom;
        let curves: Vec<([(f32, f32); 4], bool)> =
            self.curves_screen().into_iter().map(|(e, c)| (c, self.selection == Selection::Edge(e))).collect();
        let wire = match &self.drag {
            Some(Drag::Wire { from, cursor }) => self
                .nodes
                .iter()
                .find(|n| n.id == from.0)
                .map(|n| curve(to_screen(n.port_pos(true, from.1), v), *cursor)),
            _ => None,
        };
        let (origin, extent) = (self.origin.clone(), self.extent.clone());
        let (dot, edge_c, sel_c) = (theme.muted.opacity(0.4), theme.muted, theme.primary);

        let (t, fit_pending, ext) = (this.clone(), self.fit_pending, extent.clone());
        let layer = canvas(
            move |b: Bounds<Pixels>, _, cx| {
                origin.set((f32::from(b.origin.x), f32::from(b.origin.y)));
                ext.set((f32::from(b.size.width), f32::from(b.size.height)));
                if fit_pending {
                    // Deferred: GPUI ignores `notify` while it is drawing.
                    let t = t.clone();
                    cx.defer(move |cx| t.update(cx, |s, cx| s.fit_to_view(cx)));
                }
            },
            move |b: Bounds<Pixels>, _, window, _| {
                let at = |p: (f32, f32)| point(b.origin.x + px(p.0), b.origin.y + px(p.1));
                let mut step = GRID * z;
                while step < 18. {
                    step *= 2.;
                }
                let (w, h) = extent.get();
                let (mut x, y0) = (v.pan.0.rem_euclid(step), v.pan.1.rem_euclid(step));
                while x < w {
                    let mut y = y0;
                    while y < h {
                        window.paint_quad(fill(Bounds::new(at((x - 1., y - 1.)), size(px(2.), px(2.))), dot));
                        y += step;
                    }
                    x += step;
                }
                let mut stroke = |c: &[(f32, f32); 4], color: Hsla, width: f32| {
                    let mut pb = PathBuilder::stroke(px(width));
                    pb.move_to(at(c[0]));
                    pb.cubic_bezier_to(at(c[3]), at(c[1]), at(c[2]));
                    if let Ok(p) = pb.build() {
                        window.paint_path(p, color);
                    }
                };
                for (c, sel) in &curves {
                    if *sel {
                        stroke(c, sel_c, 3.);
                    } else {
                        stroke(c, edge_c, 2.);
                    }
                }
                if let Some(c) = &wire {
                    stroke(c, sel_c, 2.);
                }
                // Window-wide so drags survive leaving the element and end on mouse up anywhere.
                let t = this.clone();
                window.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| {
                    if phase == DispatchPhase::Bubble {
                        t.update(cx, |s, cx| s.mouse_move(e, cx));
                    }
                });
                let t = this.clone();
                window.on_mouse_event(move |e: &MouseUpEvent, phase, _, cx| {
                    if phase == DispatchPhase::Bubble {
                        t.update(cx, |s, cx| s.mouse_up(e, cx));
                    }
                });
            },
        )
        .absolute()
        .size_full();

        let nodes = self.nodes.iter().map(|n| {
            let selected = self.selection == Selection::Node(n.id);
            let (w, h) = n.size();
            let (sx, sy) = to_screen(n.position, v);
            let accent = n.accent.unwrap_or(theme.primary);
            let label = |text: SharedString, i: usize, out: bool| {
                let d = div()
                    .absolute()
                    .top(px((HEADER + ROW * i as f32) * z))
                    .h(px(ROW * z))
                    .w(px((NODE_W / 2. - 14.) * z))
                    .flex()
                    .items_center()
                    .text_color(theme.muted)
                    .text_size(px(11. * z))
                    .child(div().min_w_0().truncate().child(text));
                if out { d.right(px(12. * z)).justify_end() } else { d.left(px(12. * z)) }
            };
            let port = |out: bool, i: usize| {
                let (x, y) = n.port_pos(out, i);
                div()
                    .absolute()
                    .left(px((x - n.position.0 - PORT_R) * z))
                    .top(px((y - n.position.1 - PORT_R) * z))
                    .size(px(2. * PORT_R * z))
                    .rounded_full()
                    .bg(if out { accent } else { theme.default })
                    .border_1()
                    .border_color(theme.border)
            };
            let mut card = div()
                .absolute()
                .left(px(sx))
                .top(px(sy))
                .w(px(w * z))
                .h(px(h * z))
                .rounded(px(8. * z))
                .bg(theme.surface)
                .border_1()
                .border_color(if selected { theme.primary } else { theme.border })
                .child(
                    div()
                        .h(px(HEADER * z))
                        .px(px(10. * z))
                        .flex()
                        .items_center()
                        .rounded_t(px(7. * z))
                        .bg(accent.opacity(0.25))
                        .text_color(theme.foreground)
                        .text_size(px(12. * z))
                        .child(div().min_w_0().truncate().child(n.title.clone())),
                );
            for (i, name) in n.inputs.iter().enumerate() {
                card = card.child(label(name.clone(), i, false)).child(port(false, i));
            }
            for (i, name) in n.outputs.iter().enumerate() {
                card = card.child(label(name.clone(), i, true)).child(port(true, i));
            }
            if let Some(body) = &n.body {
                let rows = n.inputs.len().max(n.outputs.len()) as f32;
                card = card.child(
                    div()
                        .absolute()
                        .left(px(10. * z))
                        .right(px(10. * z))
                        .top(px((HEADER + ROW * rows) * z))
                        .h(px(ROW * z))
                        .flex()
                        .items_center()
                        .text_color(theme.foreground.opacity(0.8))
                        .text_size(px(11. * z))
                        .child(div().min_w_0().truncate().child(body.clone())),
                );
            }
            card
        });

        let button = |text: &'static str, f: fn(&mut Self, &mut Context<Self>)| {
            div()
                .h(px(28.))
                .min_w(px(28.))
                .px_2()
                .flex()
                .items_center()
                .justify_center()
                .rounded_md()
                .bg(theme.surface)
                .border_1()
                .border_color(theme.border)
                .text_color(theme.foreground)
                .text_sm()
                .cursor_pointer()
                .hover(|s| s.bg(theme.default.opacity(0.5)))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |s, _: &MouseDownEvent, _, cx| {
                        f(s, cx);
                        cx.stop_propagation();
                    }),
                )
                .child(text)
        };

        div()
            .id("anvil-node-graph")
            .debug_selector(|| "node-graph".into())
            .key_context("AnvilNodeGraph")
            .track_focus(&self.focus)
            .relative()
            .size_full()
            .overflow_hidden()
            .bg(theme.background)
            .on_mouse_down(MouseButton::Left, cx.listener(Self::mouse_down))
            .on_scroll(cx.listener(|s, e: &ScrollEvent, _, cx| {
                let dy = f32::from(e.delta.pixel_delta(px(20.)).y);
                let at = s.local(e.position);
                s.zoom_by((dy * 0.002).exp(), at, cx);
                cx.stop_propagation();
            }))
            .on_key_down(cx.listener(Self::key_down))
            .child(layer)
            .children(nodes)
            .child(
                div()
                    .absolute()
                    .right_3()
                    .bottom_3()
                    .flex()
                    .gap_1()
                    .child(button("+", |s, cx| s.zoom_center(1.25, cx)))
                    .child(button("\u{2212}", |s, cx| s.zoom_center(0.8, cx)))
                    .child(button("Fit", |s, cx| s.fit_to_view(cx))),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: (f32, f32), b: (f32, f32)) -> bool {
        (a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3
    }

    #[test]
    fn coordinate_round_trip() {
        let v = View { pan: (30., -12.), zoom: 1.5 };
        assert!(close(to_graph(to_screen((10., 20.), v), v), (10., 20.)));
        assert!(close(to_screen((10., 20.), v), (45., 18.)));
    }

    #[test]
    fn zoom_keeps_cursor_point_fixed_and_clamps() {
        let v = View { pan: (50., 20.), zoom: 1. };
        let at = (300., 200.);
        let g = to_graph(at, v);
        let v2 = zoom_at(v, at, 1.5);
        assert!(close(to_screen(g, v2), at));
        assert_eq!(zoom_at(v, at, 100.).zoom, MAX_ZOOM);
        assert_eq!(zoom_at(v, at, 0.001).zoom, MIN_ZOOM);
    }

    #[test]
    fn fit_centers_box() {
        let v = fit_view(((0., 0.), (400., 200.)), (500., 300.), 50.);
        assert_eq!(v.zoom, 1.);
        assert!(close(to_screen((200., 100.), v), (250., 150.)));
        assert_eq!(fit_view(((0., 0.), (1., 1.)), (500., 300.), 0.).zoom, MAX_ZOOM);
    }

    #[test]
    fn edge_hit_by_distance() {
        let c = curve((0., 0.), (200., 100.));
        assert!(dist_to_curve((0., 0.), &c) < 0.5);
        assert!(dist_to_curve((200., 100.), &c) < 0.5);
        let mid = bezier(&c, 0.5);
        assert!(dist_to_curve((mid.0, mid.1 + 3.), &c) < 3.5);
        assert!(dist_to_curve((100., -80.), &c) > 20.);
        let e = Edge { from: (1, 0), to: (2, 0) };
        let curves = [(e, c)];
        assert_eq!(hit_edge(&curves, (mid.0, mid.1 + 4.), 8.), Some(e));
        assert_eq!(hit_edge(&curves, (mid.0, mid.1 + 40.), 8.), None);
    }

    #[test]
    fn node_and_port_hits() {
        let n = vec![Node::new(1, "A", (100., 100.)).input("in").output("out").body("x")];
        assert_eq!(hit_node(&n, (110., 110.)), Some((1, true)));
        assert_eq!(hit_node(&n, (110., 140.)), Some((1, false)));
        assert_eq!(hit_node(&n, (50., 50.)), None);
        assert_eq!(hit_port(&n, (280., 100. + HEADER + ROW / 2. + 2.), 8.), Some((1, true, 0)));
        assert_eq!(hit_port(&n, (100., 100. + HEADER + ROW / 2.), 8.), Some((1, false, 0)));
        assert_eq!(hit_port(&n, (190., 140.), 8.), None);
    }
}

#[cfg(test)]
mod ui_tests {
    use super::*;
    use gpui::{Entity, Modifiers, ScrollDelta, TestAppContext, TouchPhase, VisualTestContext};
    use std::cell::RefCell;

    fn close(a: (f32, f32), b: (f32, f32)) -> bool {
        (a.0 - b.0).abs() < 1e-2 && (a.1 - b.1).abs() < 1e-2
    }

    fn nodes() -> Vec<Node> {
        vec![
            Node::new(1, "A", (50., 50.)).output("o0").output("o1"),
            Node::new(2, "B", (350., 50.)).input("i0").input("i1").output("o"),
            Node::new(3, "C", (350., 250.)).input("i0"),
        ]
    }

    type Log = Rc<RefCell<Vec<String>>>;

    fn setup(cx: &mut TestAppContext) -> (Entity<NodeGraph>, &mut VisualTestContext, Log) {
        cx.update(crate::init);
        let (g, cx) = cx.add_window_view(|_, cx| NodeGraph::new(cx).nodes(nodes()));
        let log: Log = Rc::default();
        let l = log.clone();
        cx.update(|_, app| {
            app.subscribe(&g, move |_, e: &NodeGraphEvent, _| {
                l.borrow_mut().push(
                    match e {
                        NodeGraphEvent::NodeMoved(..) => "moved",
                        NodeGraphEvent::Connected(_) => "connected",
                        NodeGraphEvent::Disconnected(_) => "disconnected",
                        NodeGraphEvent::SelectionChanged(_) => "selection",
                        NodeGraphEvent::NodeRemoved(_) => "removed",
                    }
                    .into(),
                );
            })
            .detach();
        });
        (g, cx, log)
    }

    /// Window position of a graph point.
    fn at(g: &Entity<NodeGraph>, cx: &mut VisualTestContext, p: (f32, f32)) -> Point<Pixels> {
        let o = cx.debug_bounds("node-graph").unwrap().origin;
        let s = to_screen(p, g.read_with(cx, |g, _| g.view));
        point(o.x + px(s.0), o.y + px(s.1))
    }

    fn port(g: &Entity<NodeGraph>, cx: &mut VisualTestContext, id: usize, out: bool, i: usize) -> Point<Pixels> {
        let p = g.read_with(cx, |g, _| g.nodes.iter().find(|n| n.id == id).unwrap().port_pos(out, i));
        at(g, cx, p)
    }

    fn drag(cx: &mut VisualTestContext, a: Point<Pixels>, b: Point<Pixels>) {
        cx.simulate_mouse_down(a, MouseButton::Left, Modifiers::default());
        cx.simulate_mouse_move(b, MouseButton::Left, Modifiers::default());
        cx.simulate_mouse_up(b, MouseButton::Left, Modifiers::default());
    }

    fn pos(g: &Entity<NodeGraph>, cx: &mut VisualTestContext, id: usize) -> (f32, f32) {
        g.read_with(cx, |g, _| g.nodes.iter().find(|n| n.id == id).unwrap().position)
    }

    fn connect_drag(g: &Entity<NodeGraph>, cx: &mut VisualTestContext, from: (usize, usize), to: (usize, usize)) {
        let (a, b) = (port(g, cx, from.0, true, from.1), port(g, cx, to.0, false, to.1));
        drag(cx, a, b);
    }

    #[gpui::test]
    fn node_drag_at_zoom_1_and_other_zoom(cx: &mut TestAppContext) {
        let (g, cx, log) = setup(cx);
        let start = at(&g, cx, (80., 60.)); // A header
        drag(cx, start, start + point(px(40.), px(20.)));
        assert!(close(pos(&g, cx, 1), (90., 70.)));
        assert!(log.borrow().contains(&"moved".to_string()));

        g.update(cx, |g, cx| g.zoom_by(2., (0., 0.), cx));
        cx.run_until_parked();
        let start = at(&g, cx, (100., 80.));
        drag(cx, start, start + point(px(40.), px(20.)));
        // 40px on screen at zoom 2 is 20 graph units
        assert!(close(pos(&g, cx, 1), (110., 80.)), "{:?}", pos(&g, cx, 1));
    }

    #[gpui::test]
    fn drag_empty_canvas_pans(cx: &mut TestAppContext) {
        let (g, cx, _) = setup(cx);
        let a = at(&g, cx, (600., 500.));
        drag(cx, a, a + point(px(30.), px(-10.)));
        assert!(close(g.read_with(cx, |g, _| g.view.pan), (30., -10.)));
        assert!(close(pos(&g, cx, 1), (50., 50.)));
    }

    #[gpui::test]
    fn wheel_zoom_keeps_cursor_fixed(cx: &mut TestAppContext) {
        let (g, cx, _) = setup(cx);
        let p = at(&g, cx, (500., 400.));
        let before = g.read_with(cx, |g, _| to_graph(g.local(p), g.view));
        cx.simulate_event(ScrollEvent {
            position: p,
            delta: ScrollDelta::Pixels(point(px(0.), px(100.))),
            modifiers: Modifiers::default(),
            touch_phase: TouchPhase::Moved,
            source: Default::default(),
        });
        let (z, after) = g.read_with(cx, |g, _| (g.view.zoom, to_graph(g.local(p), g.view)));
        assert!(z > 1.1, "{z}");
        assert!(close(before, after));
    }

    #[gpui::test]
    fn connecting_ports_and_replacing_input(cx: &mut TestAppContext) {
        let (g, cx, log) = setup(cx);
        connect_drag(&g, cx, (1, 0), (2, 0));
        assert_eq!(g.read_with(cx, |g, _| g.edges.clone()), vec![Edge { from: (1, 0), to: (2, 0) }]);
        // duplicate is rejected
        connect_drag(&g, cx, (1, 0), (2, 0));
        assert_eq!(g.read_with(cx, |g, _| g.edges.len()), 1);
        // a second source replaces the input's edge
        connect_drag(&g, cx, (1, 1), (2, 0));
        assert_eq!(g.read_with(cx, |g, _| g.edges.clone()), vec![Edge { from: (1, 1), to: (2, 0) }]);
        assert_eq!(log.borrow().iter().filter(|e| *e == "disconnected").count(), 1);
        // releasing on empty canvas connects nothing
        let a = port(&g, cx, 1, true, 0);
        let empty = at(&g, cx, (600., 500.));
        drag(cx, a, empty);
        assert_eq!(g.read_with(cx, |g, _| g.edges.len()), 1);
    }

    #[gpui::test]
    fn self_connection_rejected(cx: &mut TestAppContext) {
        let (g, cx, _) = setup(cx);
        g.update(cx, |g, cx| g.add_node(Node::new(4, "D", (50., 300.)).input("i").output("o"), cx));
        cx.run_until_parked();
        connect_drag(&g, cx, (4, 0), (4, 0));
        assert!(g.read_with(cx, |g, _| g.edges.is_empty()));
        assert!(!g.update(cx, |g, cx| g.connect((4, 0), (4, 0), cx)));
    }

    #[gpui::test]
    fn delete_node_removes_its_edges(cx: &mut TestAppContext) {
        let (g, cx, log) = setup(cx);
        connect_drag(&g, cx, (1, 0), (2, 0));
        connect_drag(&g, cx, (2, 0), (3, 0));
        assert_eq!(g.read_with(cx, |g, _| g.edges.len()), 2);
        let header = at(&g, cx, (380., 60.));
        cx.simulate_click(header, Modifiers::default());
        assert_eq!(g.read_with(cx, |g, _| g.selection), Selection::Node(2));
        cx.simulate_keystrokes("delete");
        g.read_with(cx, |g, _| {
            assert!(g.nodes.iter().all(|n| n.id != 2));
            assert!(g.edges.is_empty());
            assert_eq!(g.selection, Selection::None);
        });
        assert!(log.borrow().contains(&"removed".to_string()));
    }

    #[gpui::test]
    fn click_selects_edge_then_empty_clears(cx: &mut TestAppContext) {
        let (g, cx, _) = setup(cx);
        connect_drag(&g, cx, (1, 0), (2, 0));
        let e = g.read_with(cx, |g, _| g.edges[0]);
        let c = g.read_with(cx, |g, _| g.curve_graph(&e).unwrap());
        let mid = bezier(&c, 0.5);
        let on_edge = at(&g, cx, (mid.0, mid.1 + 3.));
        cx.simulate_click(on_edge, Modifiers::default());
        assert_eq!(g.read_with(cx, |g, _| g.selection), Selection::Edge(e));
        cx.simulate_keystrokes("backspace");
        assert!(g.read_with(cx, |g, _| g.edges.is_empty()));
        let empty = at(&g, cx, (600., 500.));
        g.update(cx, |g, cx| g.select(Selection::Node(1), cx));
        cx.simulate_click(empty, Modifiers::default());
        assert_eq!(g.read_with(cx, |g, _| g.selection), Selection::None);
    }

    #[gpui::test]
    fn fit_shows_all_nodes(cx: &mut TestAppContext) {
        let (g, cx, _) = setup(cx);
        g.update(cx, |g, cx| g.fit_to_view(cx));
        let (v, ext) = g.read_with(cx, |g, _| (g.view, g.extent.get()));
        for n in nodes() {
            let (w, h) = n.size();
            let (a, b) = (to_screen(n.position, v), to_screen((n.position.0 + w, n.position.1 + h), v));
            assert!(a.0 >= 0. && a.1 >= 0. && b.0 <= ext.0 && b.1 <= ext.1, "{a:?} {b:?} {ext:?}");
        }
    }

    #[gpui::test]
    fn fit_before_first_paint_uses_the_real_size(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let (g, cx) = cx.add_window_view(|_, cx| {
            let mut g = NodeGraph::new(cx).nodes(nodes());
            g.fit_to_view(cx);
            g
        });
        cx.run_until_parked();
        let first = g.read_with(cx, |g, _| g.view);
        g.update(cx, |g, cx| g.fit_to_view(cx));
        assert_eq!(first, g.read_with(cx, |g, _| g.view));
        assert_ne!(first, View { pan: (0., 0.), zoom: 1. });
    }
}
