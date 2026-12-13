//! GitHub-style contribution heatmap (stateless; hover state lives in a keyed state).

use std::{collections::BTreeMap, rc::Rc};

use gpui::{
    App, ElementId, Hsla, IntoElement, ParentElement, Pixels, RenderOnce, Styled, Window, deferred,
    div, prelude::*, px, relative, transparent_black,
};

use anvil_ui::Theme;
use anvil_ui::date_picker::Date;
use anvil_ui::date_range::add_days;

const SHORT: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/// Columns of weeks (Sun..Sat), the last containing `end`; days after `end` are `None`.
pub fn grid(end: Date, weeks: usize) -> Vec<[Option<Date>; 7]> {
    let start = add_days(end, -(end.weekday() as i32) - 7 * (weeks as i32 - 1));
    (0..weeks)
        .map(|w| {
            std::array::from_fn(|d| {
                let day = add_days(start, (w * 7 + d) as i32);
                (day <= end).then_some(day)
            })
        })
        .collect()
}

/// 0 only for 0; otherwise 1..levels-1 by quantile of `max`.
pub fn level(v: u32, max: u32, levels: u8) -> u8 {
    if v == 0 || max == 0 || levels < 2 {
        return 0;
    }
    let top = levels as u32 - 1;
    ((v as u64 * top as u64).div_ceil(max as u64) as u32).clamp(1, top) as u8
}

fn thousands(n: u32) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

fn nice(d: Date) -> String {
    format!("{} {}, {}", SHORT[d.month as usize - 1], d.day, d.year)
}

#[derive(IntoElement)]
pub struct Heatmap {
    id: ElementId,
    end: Date,
    weeks: usize,
    values: BTreeMap<Date, u32>,
    levels: u8,
    color: Option<Hsla>,
    cell: Pixels,
    gap: Pixels,
    on_click: Option<Rc<dyn Fn(&(Date, u32), &mut Window, &mut App)>>,
}

impl Heatmap {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            end: Date::today(),
            weeks: 53,
            values: BTreeMap::new(),
            levels: 5,
            color: None,
            cell: px(11.),
            gap: px(3.),
            on_click: None,
        }
    }
    pub fn end(mut self, end: Date) -> Self {
        self.end = end;
        self
    }
    pub fn weeks(mut self, weeks: usize) -> Self {
        self.weeks = weeks.max(1);
        self
    }
    /// Repeated dates are summed.
    pub fn values(mut self, values: impl IntoIterator<Item = (Date, u32)>) -> Self {
        for (d, v) in values {
            *self.values.entry(d).or_default() += v;
        }
        self
    }
    pub fn levels(mut self, levels: u8) -> Self {
        self.levels = levels.max(2);
        self
    }
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
    pub fn cell(mut self, cell: Pixels) -> Self {
        self.cell = cell;
        self
    }
    pub fn gap(mut self, gap: Pixels) -> Self {
        self.gap = gap;
        self
    }
    pub fn on_click(mut self, f: impl Fn(&(Date, u32), &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Heatmap {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let color = self.color.unwrap_or(theme.primary);
        let hover = window.use_keyed_state(self.id.clone(), cx, |_, _| None::<Date>);
        let hovered = *hover.read(cx);
        let cols = grid(self.end, self.weeks);
        let max = cols.iter().flatten().flatten().map(|d| self.values.get(d).copied().unwrap_or(0)).max().unwrap_or(0);
        let total: u32 = cols.iter().flatten().flatten().map(|d| self.values.get(d).copied().unwrap_or(0)).sum();
        let (cell, gap, levels) = (self.cell, self.gap, self.levels);
        // mix over the empty-cell colour so level 1 never reads darker than level 0
        let fill = move |l: u8| {
            if l == 0 {
                theme.default
            } else {
                let (a, b, t) = (theme.default.to_rgb(), color.to_rgb(), l as f32 / (levels - 1) as f32);
                let mix = |x: f32, y: f32| x + (y - x) * t;
                gpui::Rgba { r: mix(a.r, b.r), g: mix(a.g, b.g), b: mix(a.b, b.b), a: 1. }.into()
            }
        };

        // month labels: above the first column of each month
        let mut prev = 0u8;
        let months = cols.iter().enumerate().map(|(i, c)| {
            let m = c[0].map_or(0, |d| d.month);
            // skip a first label that a new month would crowd within two columns
            let soon = (1..=2).any(|k| cols.get(i + k).and_then(|c| c[0]).is_some_and(|d| d.month != m));
            let show = m != prev && !(i == 0 && soon);
            prev = m;
            div().w(cell).mr(gap).flex_none().h(px(14.)).whitespace_nowrap().text_xs().text_color(theme.muted)
                .children(show.then(|| SHORT[m as usize - 1]))
        });

        let columns = cols.iter().map(|c| {
            div().flex().flex_col().gap(gap).children(c.iter().map(|day| {
                let Some(d) = *day else { return div().size(cell).into_any_element() };
                let v = self.values.get(&d).copied().unwrap_or(0);
                let on = hovered == Some(d);
                let (h1, on_click) = (hover.clone(), self.on_click.clone());
                let mut el = div()
                    .id((self.id.clone(), d.to_string()))
                    .relative()
                    .size(cell)
                    .rounded_sm()
                    .border_1()
                    .border_color(if on { theme.foreground } else { transparent_black() })
                    .bg(fill(level(v, max, levels)))
                    .on_hover(move |over, _, cx| {
                        h1.update(cx, |s, cx| {
                            if *over {
                                *s = Some(d);
                            } else if *s == Some(d) {
                                *s = None;
                            }
                            cx.notify();
                        })
                    });
                if let Some(f) = on_click {
                    el = el.cursor_pointer().on_click(move |_, w, cx| f(&(d, v), w, cx));
                }
                if on {
                    let text = format!("{} on {}", if v == 1 { "1 contribution".into() } else { format!("{} contributions", thousands(v)) }, nice(d));
                    el = el.child(deferred(
                        div().absolute().bottom(relative(1.)).mb(px(6.)).left(cell / 2. - px(80.)).w(px(160.)).flex().justify_center().child(
                            div().px_2().py_1().rounded_md().bg(theme.foreground).text_color(theme.background).text_xs().whitespace_nowrap().child(text),
                        ),
                    ));
                }
                el.into_any_element()
            }))
        });

        let weekdays = (0..7).map(|i| {
            div().h(cell).flex().items_center().text_xs().text_color(theme.muted).children(
                [None, Some("Mon"), None, Some("Wed"), None, Some("Fri"), None][i],
            )
        });

        let legend = (0..levels).map(|l| div().size(cell).rounded_sm().bg(fill(l)));
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        div().flex().flex_col().gap(gap).flex_none().mt(px(14.) + gap).w(px(28.)).children(weekdays),
                    )
                    .child(
                        div().flex().flex_col().gap(gap).child(div().flex().children(months)).child(div().flex().gap(gap).children(columns)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_xs()
                    .text_color(theme.muted)
                    .child(format!(
                        "{} contributions in the last {}",
                        thousands(total),
                        if self.weeks >= 52 { "year".to_string() } else { format!("{} weeks", self.weeks) }
                    ))
                    .child(div().flex().items_center().gap(gap).child("Less").children(legend).child("More")),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_shape() {
        let end = Date::new(2026, 12, 9); // Wednesday
        let g = grid(end, 3);
        assert_eq!(g.len(), 3);
        assert!(g.iter().all(|c| c[0].is_none_or(|d| d.weekday() == 0)));
        assert_eq!(g[2][3], Some(end));
        assert_eq!(g[2][4], None);
        assert_eq!(g[0][0], Some(Date::new(2026, 11, 22)));
        assert_eq!(g[1][0], Some(Date::new(2026, 11, 29)));
    }

    #[test]
    fn levels() {
        assert_eq!(level(0, 10, 5), 0);
        assert_eq!(level(1, 10, 5), 1);
        assert_eq!(level(10, 10, 5), 4);
        assert_eq!(level(5, 10, 5), 2);
        assert_eq!(level(3, 0, 5), 0);
        assert_eq!(thousands(1234567), "1,234,567");
    }
}
