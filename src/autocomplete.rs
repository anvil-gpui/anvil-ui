//! Autocomplete / combobox (Entity: embeds an `Input` and owns the popup state).

use std::ops::Range;

use gpui::{
    App, Bounds, Context, Entity, EventEmitter, FontWeight, KeyBinding, Pixels, Render,
    SharedString, Subscription, Window, actions, anchored, canvas, deferred, div, prelude::*,
};

use anvil_ui::{Input, InputEvent, Theme};

actions!(anvil_autocomplete, [Down, Up, Enter, Escape]);

const CONTEXT: &str = "AnvilAutocomplete";
const MAX_ROWS: usize = 8;

/// Binds up/down/enter/escape. Call once at startup, after `anvil_ui::init`.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("down", Down, Some(CONTEXT)),
        KeyBinding::new("up", Up, Some(CONTEXT)),
        KeyBinding::new("enter", Enter, Some(CONTEXT)),
        KeyBinding::new("escape", Escape, Some(CONTEXT)),
    ]);
}

/// Case-insensitive substring matches as `(item index, byte range of the match)`, prefix matches first.
/// An empty query matches everything with an empty range.
// ponytail: ASCII-only case folding (keeps byte offsets valid); no fuzzy matching or ranking beyond prefix
pub fn matches<S: AsRef<str>>(query: &str, items: &[S]) -> Vec<(usize, Range<usize>)> {
    let q = query.to_ascii_lowercase();
    let mut out: Vec<_> = items
        .iter()
        .enumerate()
        .filter_map(|(i, s)| {
            let at = s.as_ref().to_ascii_lowercase().find(&q)?;
            Some((i, at..at + q.len()))
        })
        .collect();
    out.sort_by_key(|(_, r)| r.start != 0); // stable: prefix matches first, order otherwise kept
    out
}

/// Emitted with the picked (or custom) text.
pub enum AutocompleteEvent {
    Change(SharedString),
}

pub struct Autocomplete {
    input: Option<Entity<Input>>, // created lazily so the builders below need no `cx`
    _sub: Option<Subscription>,
    label: Option<SharedString>,
    placeholder: SharedString,
    items: Vec<SharedString>,
    allow_custom: bool,
    disabled: bool,
    value: Option<SharedString>,
    dismissed: bool,
    picking: bool,
    highlight: usize,
    field_bounds: Bounds<Pixels>,
}

impl EventEmitter<AutocompleteEvent> for Autocomplete {}

impl Autocomplete {
    /// Create inside `cx.new(|cx| Autocomplete::new(cx).items(["A", "B"]))`.
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            input: None,
            _sub: None,
            label: None,
            placeholder: SharedString::default(),
            items: Vec::new(),
            allow_custom: false,
            disabled: false,
            value: None,
            dismissed: false,
            picking: false,
            highlight: 0,
            field_bounds: Bounds::default(),
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.items = items.into_iter().map(Into::into).collect();
        self
    }

    /// Enter on a non-matching query accepts the typed text.
    pub fn allow_custom(mut self, allow: bool) -> Self {
        self.allow_custom = allow;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn value(&self) -> Option<SharedString> {
        self.value.clone()
    }

    /// Set programmatically; does not emit `Change`.
    pub fn set_value(&mut self, value: Option<SharedString>, cx: &mut Context<Self>) {
        let input = self.input(cx);
        self.picking = true;
        self.dismissed = true;
        input.update(cx, |i, cx| i.set_text(value.clone().unwrap_or_default(), cx));
        self.value = value;
        cx.notify();
    }

    fn input(&mut self, cx: &mut Context<Self>) -> Entity<Input> {
        if let Some(i) = &self.input {
            return i.clone();
        }
        let (label, ph, disabled) = (self.label.clone(), self.placeholder.clone(), self.disabled);
        let input = cx.new(|cx| {
            let i = Input::new(cx).placeholder(ph).disabled(disabled);
            match label {
                Some(l) => i.label(l),
                None => i,
            }
        });
        self._sub = Some(cx.subscribe(&input, |this, _, _: &InputEvent, cx| {
            if std::mem::take(&mut this.picking) {
                return; // our own set_text
            }
            this.dismissed = false;
            this.highlight = 0;
            this.value = None;
            cx.notify();
        }));
        self.input = Some(input.clone());
        input
    }

    fn query(&self, cx: &App) -> String {
        self.input.as_ref().map(|i| i.read(cx).text().to_string()).unwrap_or_default()
    }

    fn pick(&mut self, text: SharedString, cx: &mut Context<Self>) {
        let input = self.input(cx);
        self.picking = true;
        self.dismissed = true;
        input.update(cx, |i, cx| i.set_text(text.clone(), cx));
        self.value = Some(text.clone());
        cx.emit(AutocompleteEvent::Change(text));
        cx.notify();
    }

    fn down(&mut self, _: &Down, _: &mut Window, cx: &mut Context<Self>) {
        if self.dismissed {
            self.dismissed = false;
        } else {
            let n = matches(&self.query(cx), &self.items).len().min(MAX_ROWS);
            self.highlight = (self.highlight + 1).min(n.saturating_sub(1));
        }
        cx.notify();
    }

    fn up(&mut self, _: &Up, _: &mut Window, cx: &mut Context<Self>) {
        self.highlight = self.highlight.saturating_sub(1);
        cx.notify();
    }

    fn enter(&mut self, _: &Enter, _: &mut Window, cx: &mut Context<Self>) {
        let q = self.query(cx);
        let hit = (!self.dismissed)
            .then(|| matches(&q, &self.items).get(self.highlight).map(|(i, _)| self.items[*i].clone()))
            .flatten();
        if let Some(item) = hit {
            self.pick(item, cx);
        } else if self.allow_custom && !q.trim().is_empty() {
            self.pick(q.into(), cx);
        }
    }

    fn escape(&mut self, _: &Escape, _: &mut Window, cx: &mut Context<Self>) {
        self.dismissed = true;
        cx.notify();
    }
}

impl Render for Autocomplete {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let this = cx.entity();
        let input = self.input(cx);
        let focused = gpui::Focusable::focus_handle(input.read(cx), cx).is_focused(window);

        // ponytail: popup capped at 8 rows with no scrolling; no flip-above near the window bottom
        let popup = (focused && !self.dismissed && !self.disabled).then(|| {
            let q = self.query(cx);
            let found: Vec<_> = matches(&q, &self.items).into_iter().take(MAX_ROWS).collect();
            let rows: Vec<_> = found
                .iter()
                .enumerate()
                .map(|(row, (i, r))| {
                    let item = self.items[*i].clone();
                    let (before, mid, after) = (
                        SharedString::from(item[..r.start].to_string()),
                        SharedString::from(item[r.clone()].to_string()),
                        SharedString::from(item[r.end..].to_string()),
                    );
                    let this = this.clone();
                    div()
                        .id(("anvil-ac-opt", row))
                        .flex()
                        .whitespace_nowrap()
                        .px_2()
                        .py_1p5()
                        .rounded_lg()
                        .text_sm()
                        .cursor_pointer()
                        .when(row == self.highlight, |d| d.bg(theme.default.opacity(0.4)))
                        .hover(move |s| s.bg(theme.default.opacity(0.4)))
                        .on_click(move |_, _, cx| this.update(cx, |s, cx| s.pick(item.clone(), cx)))
                        .child(before)
                        .child(div().text_color(theme.primary).font_weight(FontWeight::MEDIUM).child(mid))
                        .child(after)
                })
                .collect();
            let bounds = self.field_bounds;
            let out = this.clone();
            deferred(
                anchored().snap_to_window().child(
                    div()
                        .id("anvil-ac-popup")
                        .mt_1()
                        .min_w(bounds.size.width)
                        .flex()
                        .flex_col()
                        .p_1()
                        .bg(theme.surface)
                        .text_color(theme.foreground)
                        .border_1()
                        .border_color(theme.border)
                        .rounded_xl()
                        .shadow_lg()
                        .occlude()
                        .on_mouse_down_out(move |e, _, cx| {
                            if !bounds.contains(&e.position) {
                                out.update(cx, |s, cx| {
                                    s.dismissed = true;
                                    cx.notify();
                                });
                            }
                        })
                        .when(rows.is_empty(), |d| {
                            d.child(div().px_2().py_1p5().text_sm().text_color(theme.muted).child("No matches"))
                        })
                        .children(rows),
                ),
            )
            .with_priority(100)
        });

        div()
            .key_context(CONTEXT)
            .on_action(cx.listener(Self::down))
            .on_action(cx.listener(Self::up))
            .on_action(cx.listener(Self::enter))
            .on_action(cx.listener(Self::escape))
            .w_full()
            .child(
                div()
                    .relative()
                    // clicking the field again re-opens a dismissed popup
                    .on_mouse_down(
                        gpui::MouseButton::Left,
                        cx.listener(|s, _, _, cx| {
                            s.dismissed = false;
                            cx.notify();
                        }),
                    )
                    .child(input)
                    .child(
                        canvas(
                            {
                                let this = this.clone();
                                move |b, _, cx| this.update(cx, |s, _| s.field_bounds = b)
                            },
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .size_full(),
                    )
                    .child(div().absolute().top(gpui::relative(1.)).left_0().children(popup)),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matching() {
        let items = ["Cat", "Scat", "Dog", "CATFISH"];
        let m = matches("cat", &items);
        assert_eq!(m, vec![(0, 0..3), (3, 0..3), (1, 1..4)]); // prefixes first, original order kept
        assert!(matches("zzz", &items).is_empty());
        assert_eq!(matches("", &items).len(), 4);
    }
}
