//! Tags input: removable chips plus an inline text field; Enter or comma commits a tag.

use gpui::{
    App, Bounds, Context, Entity, EventEmitter, Focusable, KeyBinding, MouseButton, Pixels, Render,
    SharedString, Subscription, Window, actions, anchored, canvas, deferred, div, prelude::*, px,
};

use crate::chip::{Color, Size, Variant};
use crate::multi_select::available;
use crate::{Chip, Input, InputEvent, Theme};

actions!(anvil_tags_input, [Down, Up, Enter, Escape]);

const CONTEXT: &str = "AnvilTagsInput";
const MAX_ROWS: usize = 6;

/// Binds up/down/enter/escape for focused tag inputs. Call once at startup, after `anvil_ui::init`.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("down", Down, Some(CONTEXT)),
        KeyBinding::new("up", Up, Some(CONTEXT)),
        KeyBinding::new("enter", Enter, Some(CONTEXT)),
        KeyBinding::new("escape", Escape, Some(CONTEXT)),
    ]);
}

/// Pure core: the tag `text` would commit as, or `None` when it is empty after trimming,
/// a duplicate (unless `allow_duplicates`), or `tags` already holds `max` entries.
pub fn commit(tags: &[SharedString], text: &str, max: Option<usize>, allow_duplicates: bool) -> Option<SharedString> {
    let t = text.trim();
    let full = max.is_some_and(|m| tags.len() >= m);
    (!t.is_empty() && !full && (allow_duplicates || !tags.iter().any(|x| x.as_ref() == t))).then(|| t.to_string().into())
}

/// Emitted when the tag list changes.
pub enum TagsInputEvent {
    /// The full new tag list.
    Change(Vec<SharedString>),
}

/// A field of removable tag chips with an inline text caret.
pub struct TagsInput {
    input: Option<Entity<Input>>, // created lazily so the builders need no `cx`
    _sub: Option<Subscription>,
    label: Option<SharedString>,
    description: Option<SharedString>,
    placeholder: SharedString,
    suggestions: Vec<SharedString>,
    tags: Vec<SharedString>,
    max: Option<usize>,
    allow_duplicates: bool,
    disabled: bool,
    dismissed: bool,
    highlight: Option<usize>,
    field_bounds: Bounds<Pixels>,
}

impl EventEmitter<TagsInputEvent> for TagsInput {}

impl TagsInput {
    /// Create inside `cx.new(|cx| TagsInput::new(cx).label("Tags"))`.
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            input: None,
            _sub: None,
            label: None,
            description: None,
            placeholder: SharedString::default(),
            suggestions: Vec::new(),
            tags: Vec::new(),
            max: None,
            allow_duplicates: false,
            disabled: false,
            dismissed: false,
            highlight: None,
            field_bounds: Bounds::default(),
        }
    }

    /// Label above the field.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Helper text below the field.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// ponytail: the placeholder stays visible even when tags are present (Input has no live placeholder setter)
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Suggestions shown under the field, filtered by the typed text.
    pub fn suggestions(mut self, s: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.suggestions = s.into_iter().map(Into::into).collect();
        self
    }

    /// Initial tags.
    pub fn tags(mut self, tags: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.tags = tags.into_iter().map(Into::into).collect();
        self
    }

    /// Maximum number of tags (`None` for unlimited).
    pub fn max_tags(mut self, max: Option<usize>) -> Self {
        self.max = max;
        self
    }

    /// Allow the same tag more than once (default false).
    pub fn allow_duplicates(mut self, allow: bool) -> Self {
        self.allow_duplicates = allow;
        self
    }

    /// Disabled fields cannot be edited and their tags cannot be removed.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The current tags.
    pub fn values(&self) -> &[SharedString] {
        &self.tags
    }

    /// Set programmatically; does not emit `Change`.
    pub fn set_values(&mut self, tags: impl IntoIterator<Item = impl Into<SharedString>>, cx: &mut Context<Self>) {
        self.tags = tags.into_iter().map(Into::into).collect();
        cx.notify();
    }

    fn input(&mut self, cx: &mut Context<Self>) -> Entity<Input> {
        if let Some(i) = &self.input {
            return i.clone();
        }
        let (ph, disabled) = (self.placeholder.clone(), self.disabled);
        let input = cx.new(|cx| Input::new(cx).variant(crate::input::Variant::Underlined).placeholder(ph).disabled(disabled));
        self._sub = Some(cx.subscribe(&input, |this, input, _: &InputEvent, cx| {
            this.dismissed = false;
            this.highlight = None;
            let text = input.read(cx).text().to_string();
            if let Some((head, rest)) = text.rsplit_once(',') {
                // comma commits everything before it (pasted "a,b,c" commits a and b)
                for piece in head.split(',') {
                    this.add(piece, cx);
                }
                input.update(cx, |i, cx| i.set_text(rest.to_string(), cx));
            }
            cx.notify();
        }));
        self.input = Some(input.clone());
        input
    }

    fn query(&self, cx: &App) -> String {
        self.input.as_ref().map(|i| i.read(cx).text().to_string()).unwrap_or_default()
    }

    fn full(&self) -> bool {
        self.max.is_some_and(|m| self.tags.len() >= m)
    }

    fn rows(&self, q: &str) -> Vec<SharedString> {
        if self.full() {
            return Vec::new();
        }
        available(&self.suggestions, &self.tags, q).into_iter().take(MAX_ROWS).map(|i| self.suggestions[i].clone()).collect()
    }

    fn add(&mut self, text: &str, cx: &mut Context<Self>) -> bool {
        let Some(tag) = commit(&self.tags, text, self.max, self.allow_duplicates) else {
            return false;
        };
        self.tags.push(tag);
        cx.emit(TagsInputEvent::Change(self.tags.clone()));
        cx.notify();
        true
    }

    fn clear_text(&mut self, cx: &mut Context<Self>) {
        let input = self.input(cx);
        input.update(cx, |i, cx| i.set_text("", cx));
    }

    fn remove(&mut self, i: usize, cx: &mut Context<Self>) {
        if !self.disabled && i < self.tags.len() {
            self.tags.remove(i);
            cx.emit(TagsInputEvent::Change(self.tags.clone()));
            cx.notify();
        }
    }

    fn down(&mut self, _: &Down, _: &mut Window, cx: &mut Context<Self>) {
        let n = self.rows(&self.query(cx)).len();
        self.dismissed = false;
        self.highlight = match self.highlight {
            _ if n == 0 => None,
            None => Some(0),
            Some(h) => Some((h + 1).min(n - 1)),
        };
        cx.notify();
    }

    fn up(&mut self, _: &Up, _: &mut Window, cx: &mut Context<Self>) {
        self.highlight = self.highlight.and_then(|h| h.checked_sub(1));
        cx.notify();
    }

    fn enter(&mut self, _: &Enter, _: &mut Window, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        let q = self.query(cx);
        let picked = self.highlight.filter(|_| !self.dismissed).and_then(|h| self.rows(&q).get(h).cloned());
        self.add(picked.as_deref().unwrap_or(&q), cx);
        if !self.full() || picked.is_some() || self.tags.iter().any(|t| t.as_ref() == q.trim()) {
            self.clear_text(cx);
        }
    }

    fn escape(&mut self, _: &Escape, _: &mut Window, cx: &mut Context<Self>) {
        self.dismissed = true;
        cx.notify();
    }

    /// Captured before Input's own handler: backspace on empty text removes the last tag.
    fn backspace(&mut self, _: &crate::input::Backspace, _: &mut Window, cx: &mut Context<Self>) {
        if !self.disabled && self.query(cx).is_empty() && !self.tags.is_empty() {
            self.remove(self.tags.len() - 1, cx);
        } else {
            cx.propagate();
        }
    }
}

impl Render for TagsInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let this = cx.entity();
        let input = self.input(cx);
        let focus = input.read(cx).focus_handle(cx);
        let focused = focus.is_focused(window);
        let q = self.query(cx);

        // ponytail: popup capped at 6 rows with no scrolling; no flip-above near the window bottom
        let popup = (focused && !self.dismissed && !self.disabled).then(|| {
            let rows: Vec<_> = self
                .rows(&q)
                .into_iter()
                .enumerate()
                .map(|(n, text)| {
                    let this = this.clone();
                    let t = text.clone();
                    div()
                        .id(("anvil-tags-opt", n))
                        .px_2()
                        .py_1p5()
                        .rounded_lg()
                        .text_sm()
                        .whitespace_nowrap()
                        .cursor_pointer()
                        .when(self.highlight == Some(n), |d| d.bg(theme.default.opacity(0.4)))
                        .hover(move |s| s.bg(theme.default.opacity(0.4)))
                        .on_click(move |_, _, cx| {
                            this.update(cx, |s, cx| {
                                s.add(&t, cx);
                                s.clear_text(cx);
                            })
                        })
                        .child(text)
                })
                .collect();
            let bounds = self.field_bounds;
            let out = this.clone();
            (!rows.is_empty()).then(|| {
                deferred(
                    anchored().snap_to_window().child(
                        div()
                            .id("anvil-tags-popup")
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
                            .children(rows),
                    ),
                )
                .with_priority(100)
            })
        });

        let disabled = self.disabled;
        let chips: Vec<_> = self
            .tags
            .iter()
            .enumerate()
            .map(|(i, v)| {
                let this = this.clone();
                let chip = Chip::new(("anvil-tags-chip", i), v.clone())
                    .variant(Variant::Flat)
                    .color(Color::Primary)
                    .size(Size::Sm)
                    .disabled(disabled);
                if disabled { chip } else { chip.on_close(move |_, cx| this.update(cx, |s, cx| s.remove(i, cx))) }
            })
            .collect();

        let f = focus.clone();
        div()
            .key_context(CONTEXT)
            .on_action(cx.listener(Self::down))
            .on_action(cx.listener(Self::up))
            .on_action(cx.listener(Self::enter))
            .on_action(cx.listener(Self::escape))
            .capture_action(cx.listener(Self::backspace))
            .w_full()
            .flex()
            .flex_col()
            .gap_1p5()
            .when(disabled, |d| d.opacity(0.5))
            .children(self.label.clone().map(|l| div().text_sm().text_color(theme.foreground).child(l)))
            .child(
                div()
                    .relative()
                    .child(
                        div()
                            .id("anvil-tags-field")
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_1()
                            .w_full()
                            .min_h(px(40.))
                            .px_2()
                            .py_1()
                            .rounded_xl()
                            .border_2()
                            .border_color(gpui::transparent_black())
                            .bg(theme.default.opacity(if focused { 0.45 } else { 0.3 }))
                            .when(disabled, |d| d.cursor_not_allowed())
                            .when(!disabled, |d| {
                                d.cursor_text().on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |s, _, window, cx| {
                                        f.focus(window, cx);
                                        s.dismissed = false;
                                        cx.notify();
                                    }),
                                )
                            })
                            .children(chips)
                            // ponytail: Input is cropped (underline hidden) rather than restyled, same as MultiSelect
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(80.))
                                    .h(px(32.))
                                    .overflow_hidden()
                                    .child(div().mt(px(-4.)).child(input)),
                            ),
                    )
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
                    .child(div().absolute().top(gpui::relative(1.)).left_0().children(popup.flatten())),
            )
            .children(self.description.clone().map(|d| div().text_xs().text_color(theme.muted).child(d)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<SharedString> {
        v.iter().map(|x| SharedString::from(x.to_string())).collect()
    }

    #[test]
    fn commit_rules() {
        let t = s(&["a", "b"]);
        assert_eq!(commit(&t, "  c ", None, false).as_deref(), Some("c")); // trimmed
        assert_eq!(commit(&t, "   ", None, false), None); // empty
        assert_eq!(commit(&t, "a", None, false), None); // duplicate
        assert_eq!(commit(&t, "a", None, true).as_deref(), Some("a")); // allowed
        assert_eq!(commit(&t, "c", Some(2), false), None); // full
        assert_eq!(commit(&t, "c", Some(3), false).as_deref(), Some("c"));
    }
}

#[cfg(test)]
mod ui_tests {
    use super::*;

    #[gpui::test]
    fn comma_enter_and_backspace_edit_tags(cx: &mut gpui::TestAppContext) {
        cx.update(crate::init);
        let (t, cx) = cx.add_window_view(|_, cx| TagsInput::new(cx));
        cx.run_until_parked();
        let values = |cx: &mut gpui::VisualTestContext| {
            t.read_with(cx, |t, _| t.values().iter().map(|v| v.to_string()).collect::<Vec<_>>())
        };
        t.update_in(cx, |t, window, cx| t.input.as_ref().unwrap().read(cx).focus_handle(cx).focus(window, cx));
        cx.simulate_input("rust,go");
        assert_eq!(values(cx), ["rust"]);
        cx.simulate_keystrokes("enter");
        assert_eq!(values(cx), ["rust", "go"]);
        cx.simulate_input("x");
        cx.simulate_keystrokes("backspace"); // deletes the typed letter, not a tag
        assert_eq!(values(cx), ["rust", "go"]);
        cx.simulate_keystrokes("backspace");
        assert_eq!(values(cx), ["rust"]);
    }
}
