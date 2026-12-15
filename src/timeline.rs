//! Timeline (Mantine style): vertical list of events with bullets on a connecting line.

use anvil_ui::Theme;
use gpui::{
    AnyElement, App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div,
    px,
};

/// One event in a [`Timeline`].
#[derive(IntoElement)]
pub struct TimelineItem {
    title: SharedString,
    description: Option<SharedString>,
    time: Option<SharedString>,
    bullet: Option<SharedString>,
    body: Option<AnyElement>,
}

impl TimelineItem {
    /// Creates an item with a title.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self { title: title.into(), description: None, time: None, bullet: None, body: None }
    }

    /// Muted text under the title.
    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// Small timestamp line under the description.
    pub fn time(mut self, text: impl Into<SharedString>) -> Self {
        self.time = Some(text.into());
        self
    }

    /// Glyph drawn inside the bullet (e.g. "✓"). ponytail: text glyph, not an icon; swap for svg() if a font lacks it.
    pub fn bullet(mut self, glyph: impl Into<SharedString>) -> Self {
        self.bullet = Some(glyph.into());
        self
    }

    /// Custom element shown under the description (cards, links, ...).
    pub fn body(mut self, body: impl IntoElement) -> Self {
        self.body = Some(body.into_any_element());
        self
    }
}

impl RenderOnce for TimelineItem {
    // Rendered by Timeline, which owns the bullet/line layout; standalone it is just the text block.
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        div()
            .flex()
            .flex_col()
            .gap_0p5()
            .child(div().text_sm().font_weight(gpui::FontWeight::MEDIUM).child(self.title))
            .children(self.description.map(|d| div().text_sm().text_color(theme.muted).child(d)))
            .children(self.time.map(|t| div().text_xs().text_color(theme.muted).child(t)))
            .children(self.body.map(|b| div().mt_1().child(b)))
    }
}

/// Vertical timeline; stateless, rebuilt each render.
#[derive(IntoElement)]
pub struct Timeline {
    items: Vec<TimelineItem>,
    active: Option<usize>,
    bullet_size: f32,
    line_width: f32,
    align_right: bool,
    reverse_active: bool,
}

impl Timeline {
    /// Creates an empty timeline with nothing active.
    pub fn new() -> Self {
        Self { items: vec![], active: None, bullet_size: 20., line_width: 2., align_right: false, reverse_active: false }
    }

    /// Appends an item.
    pub fn item(mut self, item: TimelineItem) -> Self {
        self.items.push(item);
        self
    }

    /// Items up to and including index `i` are highlighted (counted from the end with `reverse_active`).
    pub fn active(mut self, i: usize) -> Self {
        self.active = Some(i);
        self
    }

    /// Bullet diameter in px (default 20).
    pub fn bullet_size(mut self, px: f32) -> Self {
        self.bullet_size = px;
        self
    }

    /// Connector line width in px (default 2).
    pub fn line_width(mut self, px: f32) -> Self {
        self.line_width = px;
        self
    }

    /// Puts bullets on the right and right-aligns the text.
    pub fn align_right(mut self, right: bool) -> Self {
        self.align_right = right;
        self
    }

    /// Counts `active` from the last item upward (Mantine `reverseActive`).
    pub fn reverse_active(mut self, reverse: bool) -> Self {
        self.reverse_active = reverse;
        self
    }
}

impl Default for Timeline {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for Timeline {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let n = self.items.len();
        let (active, reverse) = (self.active, self.reverse_active);
        let is_active = |i: usize| match active {
            None => false,
            Some(a) if reverse => i + a + 1 >= n,
            Some(a) => i <= a,
        };
        let (size, lw, right) = (self.bullet_size, self.line_width, self.align_right);
        let mut root = div().flex().flex_col();
        for (i, mut item) in self.items.into_iter().enumerate() {
            let on = is_active(i);
            let glyph = item.bullet.take();
            let bullet = div()
                .size(px(size))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .border_2()
                .text_xs()
                .border_color(if on { theme.primary } else { theme.default })
                .children(glyph);
            let bullet = if on {
                bullet.bg(theme.primary).text_color(theme.primary_foreground)
            } else {
                bullet.bg(theme.background).text_color(theme.muted)
            };
            let last = i + 1 == n;
            // ponytail: line sits under the bullet and stretches with the text column; extremely tall bodies are fine, no min height.
            let line = (!last).then(|| {
                div().w(px(lw)).flex_1().bg(if on && is_active(i + 1) { theme.primary } else { theme.default })
            });
            let rail = div().flex().flex_col().items_center().flex_none().child(bullet).children(line);
            let mut text = div().flex_1().flex().flex_col().pb_6().child(item);
            if last {
                text = text.pb_0();
            }
            if right {
                text = text.items_end().text_right();
            }
            let row = div().flex().gap_3();
            root = root.child(if right { row.child(text).child(rail) } else { row.child(rail).child(text) });
        }
        root
    }
}
