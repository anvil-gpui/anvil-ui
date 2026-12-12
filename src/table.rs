//! Stateless data table for small datasets.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, FontWeight, IntoElement, ParentElement, Pixels, RenderOnce,
    SharedString, Styled, Window, div, prelude::*, px,
};

use anvil_ui::Theme;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Selection {
    #[default]
    None,
    Single,
    Multiple,
}

#[derive(Clone, Copy, PartialEq)]
pub enum SortDirection {
    Asc,
    Desc,
}

type IndexHandler = Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>;

// ponytail: no virtualization (small datasets only), no keyboard nav, no resizable/sticky columns;
// Multiple only differs from Single in that the caller decides how `selected` evolves.
#[derive(IntoElement)]
pub struct Table {
    id: ElementId,
    columns: Vec<(SharedString, Option<Pixels>)>,
    rows: Vec<Vec<AnyElement>>,
    striped: bool,
    selection: Selection,
    selected: Vec<usize>,
    on_row_click: Option<IndexHandler>,
    sort: Option<(usize, SortDirection)>,
    on_sort: Option<IndexHandler>,
    empty: Option<SharedString>,
    hide_header: bool,
    wrapper: bool,
}

impl Table {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            columns: vec![],
            rows: vec![],
            striped: false,
            selection: Selection::None,
            selected: vec![],
            on_row_click: None,
            sort: None,
            on_sort: None,
            empty: None,
            hide_header: false,
            wrapper: true,
        }
    }

    pub fn column(mut self, label: impl Into<SharedString>) -> Self {
        self.columns.push((label.into(), None));
        self
    }

    /// Column with a fixed width; other columns share the rest equally.
    pub fn column_width(mut self, label: impl Into<SharedString>, width: Pixels) -> Self {
        self.columns.push((label.into(), Some(width)));
        self
    }

    pub fn row(mut self, cells: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.rows.push(cells.into_iter().map(|c| c.into_any_element()).collect());
        self
    }

    pub fn striped(mut self, striped: bool) -> Self {
        self.striped = striped;
        self
    }

    pub fn selection(mut self, selection: Selection) -> Self {
        self.selection = selection;
        self
    }

    pub fn selected(mut self, rows: impl IntoIterator<Item = usize>) -> Self {
        self.selected = rows.into_iter().collect();
        self
    }

    /// Called with the clicked row index.
    pub fn on_row_click(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_row_click = Some(Rc::new(f));
        self
    }

    pub fn sort(mut self, sort: Option<(usize, SortDirection)>) -> Self {
        self.sort = sort;
        self
    }

    /// Called with the clicked column index; the caller sorts its data.
    pub fn on_sort(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_sort = Some(Rc::new(f));
        self
    }

    pub fn empty(mut self, text: impl Into<SharedString>) -> Self {
        self.empty = Some(text.into());
        self
    }

    pub fn hide_header(mut self, hide: bool) -> Self {
        self.hide_header = hide;
        self
    }

    pub fn wrapper(mut self, wrapper: bool) -> Self {
        self.wrapper = wrapper;
        self
    }
}

fn cell(width: Option<Pixels>) -> gpui::Div {
    let c = div().flex().items_center().min_w_0().overflow_hidden();
    match width {
        Some(w) => c.w(w).flex_none(),
        None => c.flex_1(),
    }
}

impl RenderOnce for Table {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let widths: Vec<Option<Pixels>> = self.columns.iter().map(|c| c.1).collect();
        let interactive = self.on_row_click.is_some() || self.selection != Selection::None;

        let mut root = div().id(self.id).flex().flex_col().w_full().text_color(theme.foreground);
        if self.wrapper {
            root = root.bg(theme.surface).rounded_xl().shadow_sm().p_2();
        }

        if !self.hide_header {
            let mut header = div()
                .flex()
                .items_center()
                .h(px(40.))
                .px_3()
                .rounded_lg()
                .bg(theme.default.opacity(0.4))
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme.muted);
            for (i, (label, w)) in self.columns.iter().enumerate() {
                let arrow = match self.sort {
                    Some((c, SortDirection::Asc)) if c == i => " ↑",
                    Some((c, SortDirection::Desc)) if c == i => " ↓",
                    _ => "",
                };
                let mut h = cell(*w).id(("th", i)).child(format!("{}{arrow}", label.to_uppercase()));
                if let Some(f) = self.on_sort.clone() {
                    h = h.cursor_pointer().on_click(move |_, window, cx| f(&i, window, cx));
                }
                header = header.child(h);
            }
            root = root.child(header);
        }

        if self.rows.is_empty() {
            if let Some(text) = self.empty {
                root = root.child(
                    div().py_6().flex().justify_center().text_sm().text_color(theme.muted).child(text),
                );
            }
            return root;
        }

        let last = self.rows.len() - 1;
        for (i, cells) in self.rows.into_iter().enumerate() {
            let selected = self.selection != Selection::None && self.selected.contains(&i);
            let mut row = div().id(("tr", i)).flex().items_center().px_3().py_2p5().text_sm();
            if i != last {
                row = row.border_b_1().border_color(theme.border);
            }
            if selected {
                row = row.bg(theme.primary.opacity(0.15));
            } else if self.striped && i % 2 == 1 {
                row = row.bg(theme.default.opacity(0.1));
            }
            if interactive {
                row = row.cursor_pointer();
                if !selected {
                    let hover = theme.default.opacity(0.2);
                    row = row.hover(move |s| s.bg(hover));
                }
            }
            if let Some(f) = self.on_row_click.clone() {
                row = row.on_click(move |_, window, cx| f(&i, window, cx));
            }
            for (cell_el, w) in cells.into_iter().zip(widths.iter()) {
                row = row.child(cell(*w).child(cell_el));
            }
            root = root.child(row);
        }
        root
    }
}
