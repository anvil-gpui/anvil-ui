//! Kanban board with native drag and drop between columns (dnd-kit style).

use gpui::{
    Context, EventEmitter, IntoElement, ParentElement, Render, SharedString, Styled, Window,
    div, prelude::*, px,
};

use crate::Theme;

#[derive(Clone)]
pub struct Card {
    pub id: SharedString,
    pub title: SharedString,
    pub tag: Option<SharedString>,
}

impl Card {
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self { id: id.into(), title: title.into(), tag: None }
    }
    pub fn tag(mut self, tag: impl Into<SharedString>) -> Self {
        self.tag = Some(tag.into());
        self
    }
}

pub struct KanbanColumn {
    pub id: SharedString,
    pub title: SharedString,
    pub cards: Vec<Card>,
}

pub enum KanbanEvent {
    Move { card: SharedString, to_column: usize, to_index: usize },
}

/// Payload carried by the native drag.
#[derive(Clone)]
struct DraggedCard {
    card: Card,
}

struct DragPreview(Card);

pub struct Kanban {
    columns: Vec<KanbanColumn>,
    dragging: Option<SharedString>,
}

impl EventEmitter<KanbanEvent> for Kanban {}

/// Move a card; `to.1` is an index in the destination list before removal (insert-before
/// semantics), so a same-column move to a later slot is shifted down by one.
pub fn move_card(cols: &mut Vec<Vec<Card>>, from: (usize, usize), to: (usize, usize)) {
    if from.0 >= cols.len() || to.0 >= cols.len() || from.1 >= cols[from.0].len() {
        return;
    }
    let card = cols[from.0].remove(from.1);
    let mut idx = to.1;
    if from.0 == to.0 && from.1 < idx {
        idx -= 1;
    }
    let dest = &mut cols[to.0];
    dest.insert(idx.min(dest.len()), card);
}

impl Kanban {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self { columns: Vec::new(), dragging: None }
    }

    pub fn column(mut self, id: impl Into<SharedString>, title: impl Into<SharedString>, cards: Vec<Card>) -> Self {
        self.columns.push(KanbanColumn { id: id.into(), title: title.into(), cards });
        self
    }

    pub fn columns(&self) -> &[KanbanColumn] {
        &self.columns
    }

    fn drop_card(&mut self, d: &DraggedCard, to_col: usize, to_idx: Option<usize>, cx: &mut Context<Self>) {
        let Some((fc, fi)) = self.columns.iter().enumerate().find_map(|(c, col)| {
            col.cards.iter().position(|k| k.id == d.card.id).map(|i| (c, i))
        }) else {
            return;
        };
        let to_idx = to_idx.unwrap_or(self.columns[to_col].cards.len());
        let mut cols: Vec<Vec<Card>> = self.columns.iter().map(|c| c.cards.clone()).collect();
        move_card(&mut cols, (fc, fi), (to_col, to_idx));
        let final_idx = cols[to_col].iter().position(|k| k.id == d.card.id).unwrap_or(0);
        for (col, cards) in self.columns.iter_mut().zip(cols) {
            col.cards = cards;
        }
        cx.emit(KanbanEvent::Move { card: d.card.id.clone(), to_column: to_col, to_index: final_idx });
        cx.notify();
    }
}

fn card_body(card: &Card, theme: &Theme) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .p_3()
        .rounded_lg()
        .border_1()
        .border_color(theme.border)
        .bg(theme.surface)
        .shadow_sm()
        .text_color(theme.foreground)
        .child(div().text_sm().child(card.title.clone()))
        .children(card.tag.clone().map(|t| {
            div()
                .self_start()
                .px_2()
                .rounded_full()
                .text_xs()
                .bg(theme.primary.opacity(0.2))
                .text_color(theme.primary)
                .child(t)
        }))
}

impl Render for DragPreview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        card_body(&self.0, &theme).w(px(240.)).shadow_lg().opacity(0.9)
    }
}

impl Render for Kanban {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        // ponytail: no auto-scroll while dragging, no keyboard drag, no drop-position indicator line.
        let dragging = if cx.has_active_drag() { self.dragging.clone() } else { None };
        let this = cx.entity();
        let columns = self.columns.iter().enumerate().map(|(ci, col)| {
            let cards = col.cards.iter().enumerate().map(|(i, card)| {
                let payload = DraggedCard { card: card.clone() };
                let is_src = dragging.as_ref() == Some(&card.id);
                let body = if is_src {
                    card_body(card, &theme).opacity(0.4).border_dashed().border_color(theme.primary).shadow_none()
                } else {
                    card_body(card, &theme)
                };
                let this = this.clone();
                div()
                    .id(SharedString::from(format!("kb-card-{}", card.id)))
                    .cursor_grab()
                    .on_drag(payload, move |d, _, _, cx| {
                        let id = d.card.id.clone();
                        this.update(cx, |k, _| k.dragging = Some(id));
                        cx.new(|_| DragPreview(d.card.clone()))
                    })
                    .on_drop(cx.listener(move |this, d: &DraggedCard, _, cx| {
                        this.drop_card(d, ci, Some(i), cx);
                    }))
                    .child(body)
            });
            let theme2 = theme.clone();
            div()
                .id(SharedString::from(format!("kb-col-{}", col.id)))
                .w(px(272.))
                .flex_none()
                .flex()
                .flex_col()
                .gap_2()
                .p_3()
                .rounded_xl()
                .border_1()
                .border_color(gpui::transparent_black())
                .bg(theme.default.opacity(0.2))
                .drag_over::<DraggedCard>(move |s, _, _, _| s.border_color(theme2.primary))
                .on_drop(cx.listener(move |this, d: &DraggedCard, _, cx| {
                    this.drop_card(d, ci, None, cx);
                }))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .px_1()
                        .pb_1()
                        .text_color(theme.foreground)
                        .child(div().text_sm().font_weight(gpui::FontWeight::SEMIBOLD).child(col.title.clone()))
                        .child(div().text_xs().text_color(theme.muted).child(col.cards.len().to_string())),
                )
                .children(cards)
                .child(div().min_h(px(24.)).flex_1())
        });
        div().flex().gap_4().items_start().children(columns)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(id: &str) -> Card {
        Card::new(id.to_string(), id.to_string())
    }
    fn ids(v: &[Card]) -> String {
        v.iter().map(|k| k.id.to_string()).collect::<Vec<_>>().join("")
    }

    #[test]
    fn same_column_shift() {
        let mut cols = vec![vec![c("a"), c("b"), c("c")], vec![c("x")]];
        move_card(&mut cols, (0, 0), (0, 2)); // before c
        assert_eq!(ids(&cols[0]), "bac");
        move_card(&mut cols, (0, 2), (0, 0)); // c to front
        assert_eq!(ids(&cols[0]), "cba");
        move_card(&mut cols, (0, 0), (0, 3)); // append
        assert_eq!(ids(&cols[0]), "bac");
    }

    #[test]
    fn cross_column() {
        let mut cols = vec![vec![c("a"), c("b")], vec![c("x")]];
        move_card(&mut cols, (0, 0), (1, 0));
        assert_eq!((ids(&cols[0]), ids(&cols[1])), ("b".into(), "ax".into()));
        move_card(&mut cols, (1, 1), (0, 9));
        assert_eq!((ids(&cols[0]), ids(&cols[1])), ("bx".into(), "a".into()));
    }
}
