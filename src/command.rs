//! Command palette (cmdk / Raycast style): a modal search box over grouped, fuzzy-filtered items.

use gpui::{
    AppContext as _, Focusable as _,
    App, Context, Entity, EventEmitter, FontWeight, InteractiveElement, IntoElement, KeyBinding,
    MouseButton, ParentElement, Render, SharedString, StatefulInteractiveElement, Styled,
    Subscription, Window, actions, anchored, black, deferred, div, point, px,
};

use anvil_ui::{Input, InputEvent, Kbd, Theme};

actions!(anvil_command, [SelectPrev, SelectNext, Confirm, Dismiss]);

const CONTEXT: &str = "AnvilCommand";

/// Binds up / down / enter / escape inside the palette. Call once at startup.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("up", SelectPrev, Some(CONTEXT)),
        KeyBinding::new("down", SelectNext, Some(CONTEXT)),
        KeyBinding::new("enter", Confirm, Some(CONTEXT)),
        KeyBinding::new("escape", Dismiss, Some(CONTEXT)),
    ]);
}

/// Fuzzy subsequence match, case-insensitive. `None` = no match; higher = better.
/// Consecutive chars and word starts score extra; a match at index 0 gets a prefix bonus.
// ponytail: greedy first-occurrence match, not the optimal alignment (fzf-style DP).
pub fn score(query: &str, text: &str) -> Option<u32> {
    let text: Vec<char> = text.to_lowercase().chars().collect();
    let mut pos = 0;
    let mut total = 0;
    let mut prev: Option<usize> = None;
    for q in query.to_lowercase().chars().filter(|c| !c.is_whitespace()) {
        let i = pos + text[pos..].iter().position(|&c| c == q)?;
        total += 1;
        if prev.is_some_and(|p| p + 1 == i) {
            total += 5;
        }
        if i == 0 || text[i - 1] == ' ' {
            total += 3;
        }
        if i == 0 {
            total += 5;
        }
        prev = Some(i);
        pos = i + 1;
    }
    Some(total)
}

pub struct CommandItem {
    id: SharedString,
    label: SharedString,
    shortcut: Option<&'static str>,
    keywords: Vec<SharedString>,
}

impl CommandItem {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self { id: id.into(), label: label.into(), shortcut: None, keywords: Vec::new() }
    }

    /// Space-separated key names shown as a `Kbd` chip, e.g. `"ctrl p"`.
    pub fn shortcut(mut self, keys: &'static str) -> Self {
        self.shortcut = Some(keys);
        self
    }

    pub fn keywords(mut self, k: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.keywords = k.into_iter().map(Into::into).collect();
        self
    }

    fn score(&self, query: &str) -> Option<u32> {
        let hay = std::iter::once(self.label.as_ref())
            .chain(self.keywords.iter().map(|k| k.as_ref()))
            .collect::<Vec<_>>()
            .join(" ");
        score(query, &hay)
    }
}

pub enum CommandEvent {
    /// The id of the chosen item.
    Select(SharedString),
}

pub struct Command {
    placeholder: SharedString,
    groups: Vec<(SharedString, Vec<CommandItem>)>,
    input: Option<Entity<Input>>,
    _sub: Option<Subscription>,
    highlighted: usize,
}

impl EventEmitter<CommandEvent> for Command {}

impl Command {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            placeholder: "Type a command or search...".into(),
            groups: Vec::new(),
            input: None,
            _sub: None,
            highlighted: 0,
        }
    }

    pub fn placeholder(mut self, p: impl Into<SharedString>) -> Self {
        self.placeholder = p.into();
        self
    }

    pub fn group(mut self, title: impl Into<SharedString>, items: Vec<CommandItem>) -> Self {
        self.groups.push((title.into(), items));
        self
    }

    pub fn is_open(&self) -> bool {
        self.input.is_some()
    }

    /// Opens with a fresh, focused search box.
    pub fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ph = self.placeholder.clone();
        let input = cx.new(|cx| Input::new(cx).placeholder(ph));
        self._sub = Some(cx.subscribe(&input, |this, _, _: &InputEvent, cx| {
            this.highlighted = 0;
            cx.notify();
        }));
        input.focus_handle(cx).focus(window, cx);
        self.input = Some(input);
        self.highlighted = 0;
        cx.notify();
    }

    pub fn close(&mut self, cx: &mut Context<Self>) {
        self.input = None;
        self._sub = None;
        cx.notify();
    }

    pub fn toggle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_open() { self.close(cx) } else { self.open(window, cx) }
    }

    /// Per group: (group index, matching item indices sorted by score). Empty groups dropped.
    fn visible(&self, cx: &App) -> Vec<(usize, Vec<usize>)> {
        let q = self.input.as_ref().map(|i| i.read(cx).text().to_string()).unwrap_or_default();
        self.groups
            .iter()
            .enumerate()
            .filter_map(|(g, (_, items))| {
                let mut hits: Vec<(usize, u32)> =
                    items.iter().enumerate().filter_map(|(i, it)| Some((i, it.score(&q)?))).collect();
                hits.sort_by(|a, b| b.1.cmp(&a.1)); // stable: ties keep declared order
                (!hits.is_empty()).then(|| (g, hits.into_iter().map(|h| h.0).collect()))
            })
            .collect()
    }

    fn select_at(&mut self, flat: usize, cx: &mut Context<Self>) {
        let vis = self.visible(cx);
        let pick = vis.iter().flat_map(|(g, v)| v.iter().map(move |i| (*g, *i))).nth(flat);
        if let Some((g, i)) = pick {
            let id = self.groups[g].1[i].id.clone();
            self.close(cx);
            cx.emit(CommandEvent::Select(id));
        }
    }

    fn step(&mut self, delta: isize, cx: &mut Context<Self>) {
        let n: usize = self.visible(cx).iter().map(|(_, v)| v.len()).sum();
        if n > 0 {
            self.highlighted = (self.highlighted as isize + delta).rem_euclid(n as isize) as usize;
            cx.notify();
        }
    }
}

impl Render for Command {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(input) = self.input.clone() else {
            return div().into_any_element();
        };
        let theme = Theme::of(cx);
        let vp = window.viewport_size();
        let vis = self.visible(cx);
        let total: usize = vis.iter().map(|(_, v)| v.len()).sum();
        let hl = self.highlighted.min(total.saturating_sub(1));

        let mut flat = 0;
        let mut list = div().flex().flex_col().gap_1();
        for (g, idxs) in &vis {
            let (title, items) = &self.groups[*g];
            list = list.child(
                div().px_2().pt_2().pb_1().text_xs().text_color(theme.muted).child(title.clone()),
            );
            for &i in idxs {
                let item = &items[i];
                let n = flat;
                flat += 1;
                list = list.child(
                    div()
                        .id(("anvil-command-item", n))
                        .flex()
                        .items_center()
                        .justify_between()
                        .px_2()
                        .py_2()
                        .rounded_lg()
                        .cursor_pointer()
                        .text_sm()
                        .when_hl(n == hl, theme.default.opacity(0.4))
                        .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                            if *hovered && this.highlighted != n {
                                this.highlighted = n;
                                cx.notify();
                            }
                        }))
                        .on_click(cx.listener(move |this, _, _, cx| this.select_at(n, cx)))
                        .child(item.label.clone())
                        .children(item.shortcut.map(|s| Kbd::new(s.split(' ')))),
                );
            }
        }

        let body = if total == 0 {
            div().py_6().text_sm().text_color(theme.muted).flex().justify_center().child("No results.")
                .into_any_element()
        } else {
            // ponytail: no scroll-into-view when arrow keys move past the visible window.
            div()
                .id("anvil-command-list")
                .max_h(px(340.))
                .overflow_y_scroll()
                .p_2()
                .child(list)
                .into_any_element()
        };

        let panel = div()
            .key_context(CONTEXT)
            .on_action(cx.listener(|this, _: &SelectPrev, _, cx| this.step(-1, cx)))
            .on_action(cx.listener(|this, _: &SelectNext, _, cx| this.step(1, cx)))
            .on_action(cx.listener(|this, _: &Confirm, _, cx| {
                let h = this.highlighted;
                this.select_at(h, cx)
            }))
            .on_action(cx.listener(|this, _: &Dismiss, _, cx| this.close(cx)))
            .flex()
            .flex_col()
            .w(px(560.))
            .bg(theme.surface)
            .text_color(theme.foreground)
            .border_1()
            .border_color(theme.border)
            .rounded_xl()
            .shadow_lg()
            .font_weight(FontWeight::MEDIUM)
            // Swallow presses so the backdrop never sees them.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(div().p_2().border_b_1().border_color(theme.border).child(input))
            .child(body);

        let backdrop = div()
            .id("anvil-command-backdrop")
            .w(vp.width)
            .h(vp.height)
            .pt(vp.height * 0.15)
            .flex()
            .justify_center()
            .items_start()
            .bg(black().opacity(0.5))
            .occlude()
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.close(cx)))
            .child(panel);

        deferred(anchored().position(point(px(0.), px(0.))).child(backdrop))
            .with_priority(100)
            .into_any_element()
    }
}

/// Row highlight helper.
trait WhenHl: Styled + Sized {
    fn when_hl(self, on: bool, bg: gpui::Hsla) -> Self {
        if on { self.bg(bg) } else { self }
    }
}
impl<T: Styled> WhenHl for T {}

#[cfg(test)]
mod tests {
    use super::score;

    #[test]
    fn matching() {
        assert_eq!(score("", "anything"), Some(0));
        assert!(score("xyz", "open file").is_none());
        assert!(score("of", "Open File").is_some());
        assert!(score("fo", "open file").is_none());
    }

    #[test]
    fn ranking() {
        // prefix beats scattered, contiguous beats gapped
        assert!(score("op", "open file") > score("op", "stop it please"));
        assert!(score("set", "settings") > score("set", "s e t"));
        assert!(score("OPEN", "open file").is_some());
    }
}
