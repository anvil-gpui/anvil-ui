//! Virtualised data grid: sticky header, sorting, row selection, column resize.
use std::cmp::Ordering;
use std::collections::BTreeSet;

use gpui::{
    Context, EventEmitter, MouseButton, MouseMoveEvent, MouseUpEvent, Pixels, SharedString,
    Window, canvas, div, prelude::*, px, uniform_list,
};

use anvil_ui::Theme;

const MIN_COL: f32 = 48.;

pub struct Column {
    key: &'static str,
    title: SharedString,
    width: f32,
    sortable: bool,
    align_right: bool,
}

impl Column {
    pub fn new(key: &'static str, title: impl Into<SharedString>) -> Self {
        Self { key, title: title.into(), width: 140., sortable: false, align_right: false }
    }

    pub fn width(mut self, w: Pixels) -> Self {
        self.width = f32::from(w).max(MIN_COL);
        self
    }

    pub fn sortable(mut self, s: bool) -> Self {
        self.sortable = s;
        self
    }

    pub fn align_right(mut self, r: bool) -> Self {
        self.align_right = r;
        self
    }
}

/// Emitted when the selection changes (original row indices, ascending).
pub enum DataGridEvent {
    SelectionChange(Vec<usize>),
}

/// Row indices of `rows` ordered by column `col`. Numeric if both cells parse as f64,
/// else case-insensitive text. Stable; `desc` reverses the comparison.
pub fn sort_indices(rows: &[Vec<SharedString>], col: usize, desc: bool) -> Vec<usize> {
    let cell = |i: usize| rows[i].get(col).map(|s| s.as_ref()).unwrap_or("");
    let mut idx: Vec<usize> = (0..rows.len()).collect();
    idx.sort_by(|&a, &b| {
        let (x, y) = (cell(a), cell(b));
        let ord = match (x.trim().parse::<f64>(), y.trim().parse::<f64>()) {
            (Ok(p), Ok(q)) => p.partial_cmp(&q).unwrap_or(Ordering::Equal),
            _ => x.to_lowercase().cmp(&y.to_lowercase()),
        };
        if desc { ord.reverse() } else { ord }
    });
    idx
}

// ponytail: no horizontal scroll (columns clip), no keyboard nav, no column reorder, sort is single-column.
pub struct DataGrid {
    columns: Vec<Column>,
    rows: Vec<Vec<SharedString>>,
    view: Vec<usize>,
    sort: Option<(usize, bool)>,
    selected: BTreeSet<usize>,
    anchor: Option<usize>, // view position of the last plain/ctrl click
    resizing: Option<(usize, f32, f32)>, // column, mouse x at start, width at start
    row_height: f32,
    striped: bool,
}

impl EventEmitter<DataGridEvent> for DataGrid {}

impl DataGrid {
    /// Create inside `cx.new(|cx| DataGrid::new(cx).column(..).rows(..))`.
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            columns: vec![],
            rows: vec![],
            view: vec![],
            sort: None,
            selected: BTreeSet::new(),
            anchor: None,
            resizing: None,
            row_height: 36.,
            striped: false,
        }
    }

    pub fn column(mut self, c: Column) -> Self {
        self.columns.push(c);
        self
    }

    pub fn rows(mut self, rows: Vec<Vec<SharedString>>) -> Self {
        self.view = (0..rows.len()).collect();
        self.rows = rows;
        self.sort = None;
        self.selected.clear();
        self
    }

    pub fn row_height(mut self, h: Pixels) -> Self {
        self.row_height = f32::from(h);
        self
    }

    pub fn striped(mut self, s: bool) -> Self {
        self.striped = s;
        self
    }

    /// Selected rows as original indices, ascending.
    pub fn selected_rows(&self) -> Vec<usize> {
        self.selected.iter().copied().collect()
    }

    fn emit_selection(&self, cx: &mut Context<Self>) {
        cx.emit(DataGridEvent::SelectionChange(self.selected_rows()));
        cx.notify();
    }

    fn cycle_sort(&mut self, col: usize, cx: &mut Context<Self>) {
        self.sort = match self.sort {
            Some((c, false)) if c == col => Some((col, true)),
            Some((c, true)) if c == col => None,
            _ => Some((col, false)),
        };
        self.view = match self.sort {
            Some((c, d)) => sort_indices(&self.rows, c, d),
            None => (0..self.rows.len()).collect(),
        };
        cx.notify();
    }

    fn click_row(&mut self, pos: usize, m: gpui::Modifiers, cx: &mut Context<Self>) {
        let orig = self.view[pos];
        if m.shift && let Some(a) = self.anchor {
            let (lo, hi) = (a.min(pos), a.max(pos));
            self.selected = self.view[lo..=hi].iter().copied().collect();
        } else if m.control || m.platform {
            if !self.selected.remove(&orig) {
                self.selected.insert(orig);
            }
            self.anchor = Some(pos);
        } else {
            self.selected = BTreeSet::from([orig]);
            self.anchor = Some(pos);
        }
        self.emit_selection(cx);
    }
}

impl Render for DataGrid {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let this = cx.entity();
        let last = self.columns.len().saturating_sub(1);

        // Follows the mouse window-wide while a resize handle is held.
        let probe = canvas(|_, _, _| {}, {
            let this = this.clone();
            move |_, _, window, _| {
                let t = this.clone();
                window.on_mouse_event(move |e: &MouseMoveEvent, _, _, cx| {
                    t.update(cx, |s, cx| {
                        if let Some((c, x0, w0)) = s.resizing {
                            s.columns[c].width = (w0 + f32::from(e.position.x) - x0).max(MIN_COL);
                            cx.notify();
                        }
                    })
                });
                window.on_mouse_event(move |_: &MouseUpEvent, _, _, cx| {
                    this.update(cx, |s, _| s.resizing = None)
                });
            }
        })
        .absolute()
        .size_0();

        let cell = |i: usize, w: f32, right: bool| {
            let c = div().h_full().flex().items_center().px_3().overflow_hidden().whitespace_nowrap();
            let c = if i == last { c.flex_1().min_w(px(w)) } else { c.w(px(w)).flex_none() };
            if right { c.justify_end() } else { c }
        };

        let header = div().flex().flex_none().h(px(40.)).bg(theme.surface).border_b_1().border_color(theme.border).children(
            self.columns.iter().enumerate().map(|(i, col)| {
                let arrow = match self.sort {
                    Some((c, d)) if c == i => if d { " ↓" } else { " ↑" },
                    _ => "",
                };
                let mut h = cell(i, col.width, col.align_right)
                    .id((col.key, i))
                    .relative()
                    .text_xs()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(theme.muted)
                    .child(format!("{}{}", col.title, arrow));
                if i != last {
                    h = h.border_r_1().border_color(theme.border);
                }
                if col.sortable {
                    h = h.cursor_pointer().hover(|s| s.text_color(theme.foreground)).on_click(
                        cx.listener(move |this, _, _, cx| this.cycle_sort(i, cx)),
                    );
                }
                h.child(
                    div()
                        .absolute()
                        .top_0()
                        .right_0()
                        .h_full()
                        .w(px(6.))
                        .cursor_col_resize()
                        .hover(|s| s.bg(theme.primary.opacity(0.6)))
                        .on_mouse_down(MouseButton::Left, cx.listener(move |this, e: &gpui::MouseDownEvent, _, cx| {
                            this.resizing = Some((i, f32::from(e.position.x), this.columns[i].width));
                            cx.stop_propagation();
                        })),
                )
            }),
        );

        let body = uniform_list(
            "dg-body",
            self.view.len(),
            cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                let theme = Theme::of(cx);
                range
                    .map(|pos| {
                        let orig = this.view[pos];
                        let sel = this.selected.contains(&orig);
                        let row = &this.rows[orig];
                        let bg = if sel {
                            theme.primary.opacity(0.2)
                        } else if this.striped && pos % 2 == 1 {
                            theme.foreground.opacity(0.03)
                        } else {
                            gpui::transparent_black()
                        };
                        div()
                            .id(("dg-r", pos))
                            .flex()
                            .w_full()
                            .h(px(this.row_height))
                            .bg(bg)
                            .border_b_1()
                            .border_color(theme.border)
                            .cursor_pointer()
                            .hover(|s| if sel { s } else { s.bg(theme.foreground.opacity(0.06)) })
                            .on_click(cx.listener(move |this, e: &gpui::ClickEvent, _, cx| {
                                this.click_row(pos, e.modifiers(), cx)
                            }))
                            .children(this.columns.iter().enumerate().map(|(i, col)| {
                                let c = div().h_full().flex().items_center().px_3().overflow_hidden().whitespace_nowrap().text_sm();
                                let c = if i == last { c.flex_1().min_w(px(col.width)) } else { c.w(px(col.width)).flex_none() };
                                let c = if col.align_right { c.justify_end() } else { c };
                                c.child(row.get(i).cloned().unwrap_or_default())
                            }))
                    })
                    .collect()
            }),
        )
        .flex_1()
        .w_full();

        div()
            .size_full()
            .flex()
            .flex_col()
            .relative()
            .rounded(px(12.))
            .border_1()
            .border_color(theme.border)
            .bg(theme.surface)
            .text_color(theme.foreground)
            .overflow_hidden()
            .child(probe)
            .child(header)
            .child(body)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(v: &[&str]) -> Vec<Vec<SharedString>> {
        v.iter().map(|s| vec![SharedString::from(s.to_string())]).collect()
    }

    #[test]
    fn numeric_aware() {
        let r = rows(&["10", "9", "100"]);
        assert_eq!(sort_indices(&r, 0, false), vec![1, 0, 2]);
        assert_eq!(sort_indices(&r, 0, true), vec![2, 0, 1]);
    }

    #[test]
    fn text_case_insensitive_stable() {
        let r = rows(&["b", "A", "a"]);
        assert_eq!(sort_indices(&r, 0, false), vec![1, 2, 0]);
    }
}
