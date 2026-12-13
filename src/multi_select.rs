//! Multi-select / tag input (Entity: chips + embedded `Input` + autocomplete-style popup).

use gpui::{
    App, Bounds, Context, Entity, EventEmitter, Focusable, KeyBinding, MouseButton, Pixels, Render,
    SharedString, Subscription, Window, actions, anchored, canvas, deferred, div, prelude::*, px,
};

use anvil_ui::autocomplete::matches;
use anvil_ui::chip::{Color, Size, Variant};
use anvil_ui::{Chip, Input, InputEvent, Theme};

actions!(anvil_multi_select, [Down, Up, Enter, Escape]);

const CONTEXT: &str = "AnvilMultiSelect";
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

/// Indices into `options` that are not in `selected` and match `query` (prefix matches first).
pub fn available(options: &[SharedString], selected: &[SharedString], query: &str) -> Vec<usize> {
    let cand: Vec<usize> = (0..options.len()).filter(|&i| !selected.contains(&options[i])).collect();
    let names: Vec<&str> = cand.iter().map(|&i| options[i].as_ref()).collect();
    matches(query, &names).into_iter().map(|(i, _)| cand[i]).collect()
}

pub enum MultiSelectEvent {
    Change(Vec<SharedString>),
}

#[derive(Clone, Copy)]
enum Row {
    Opt(usize),
    Create,
}

pub struct MultiSelect {
    input: Option<Entity<Input>>, // created lazily so the builders need no `cx`
    _sub: Option<Subscription>,
    label: Option<SharedString>,
    placeholder: SharedString,
    options: Vec<SharedString>,
    values: Vec<SharedString>,
    creatable: bool,
    max: Option<usize>,
    dismissed: bool,
    highlight: usize,
    field_bounds: Bounds<Pixels>,
}

impl EventEmitter<MultiSelectEvent> for MultiSelect {}

impl MultiSelect {
    /// Create inside `cx.new(|cx| MultiSelect::new(cx).options(["A", "B"]))`.
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            input: None,
            _sub: None,
            label: None,
            placeholder: SharedString::default(),
            options: Vec::new(),
            values: Vec::new(),
            creatable: false,
            max: None,
            dismissed: false,
            highlight: 0,
            field_bounds: Bounds::default(),
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// ponytail: the placeholder stays visible even when chips are present (Input has no live placeholder setter)
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn options(mut self, options: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.options = options.into_iter().map(Into::into).collect();
        self
    }

    pub fn selected(mut self, selected: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.values = selected.into_iter().map(Into::into).collect();
        self
    }

    /// Enter on an unknown query adds it as a new option and selects it.
    pub fn creatable(mut self, creatable: bool) -> Self {
        self.creatable = creatable;
        self
    }

    pub fn max_selected(mut self, max: Option<usize>) -> Self {
        self.max = max;
        self
    }

    pub fn values(&self) -> &[SharedString] {
        &self.values
    }

    /// Set programmatically; does not emit `Change`.
    pub fn set_values(&mut self, values: impl IntoIterator<Item = impl Into<SharedString>>, cx: &mut Context<Self>) {
        self.values = values.into_iter().map(Into::into).collect();
        cx.notify();
    }

    fn input(&mut self, cx: &mut Context<Self>) -> Entity<Input> {
        if let Some(i) = &self.input {
            return i.clone();
        }
        let ph = self.placeholder.clone();
        let input = cx.new(|cx| Input::new(cx).placeholder(ph));
        self._sub = Some(cx.subscribe(&input, |this, _, _: &InputEvent, cx| {
            this.dismissed = false;
            this.highlight = 0;
            cx.notify();
        }));
        self.input = Some(input.clone());
        input
    }

    fn query(&self, cx: &App) -> String {
        self.input.as_ref().map(|i| i.read(cx).text().to_string()).unwrap_or_default()
    }

    fn full(&self) -> bool {
        self.max.is_some_and(|m| self.values.len() >= m)
    }

    fn rows(&self, q: &str) -> Vec<Row> {
        if self.full() {
            return Vec::new();
        }
        let mut rows: Vec<Row> =
            available(&self.options, &self.values, q).into_iter().take(MAX_ROWS).map(Row::Opt).collect();
        let t = q.trim();
        let exists = self.options.iter().chain(&self.values).any(|o| o.eq_ignore_ascii_case(t));
        if self.creatable && !t.is_empty() && !exists {
            rows.push(Row::Create);
        }
        rows
    }

    fn emit(&mut self, cx: &mut Context<Self>) {
        cx.emit(MultiSelectEvent::Change(self.values.clone()));
        cx.notify();
    }

    fn add(&mut self, text: SharedString, cx: &mut Context<Self>) {
        if self.full() || self.values.contains(&text) {
            return;
        }
        if !self.options.contains(&text) {
            self.options.push(text.clone());
        }
        self.values.push(text);
        let input = self.input(cx);
        input.update(cx, |i, cx| i.set_text("", cx)); // clears the query, popup stays open
        self.emit(cx);
    }

    fn pick(&mut self, row: Row, q: &str, cx: &mut Context<Self>) {
        match row {
            Row::Opt(i) => self.add(self.options[i].clone(), cx),
            Row::Create => self.add(q.trim().to_string().into(), cx),
        }
    }

    fn remove(&mut self, i: usize, cx: &mut Context<Self>) {
        if i < self.values.len() {
            self.values.remove(i);
            self.emit(cx);
        }
    }

    fn down(&mut self, _: &Down, _: &mut Window, cx: &mut Context<Self>) {
        if self.dismissed {
            self.dismissed = false;
        } else {
            let n = self.rows(&self.query(cx)).len();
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
        if let (false, Some(row)) = (self.dismissed, self.rows(&q).get(self.highlight).copied()) {
            self.pick(row, &q, cx);
        }
    }

    fn escape(&mut self, _: &Escape, _: &mut Window, cx: &mut Context<Self>) {
        self.dismissed = true;
        cx.notify();
    }

    /// Captured before Input's own handler: backspace on an empty query removes the last chip.
    fn backspace(&mut self, _: &anvil_ui::input::Backspace, _: &mut Window, cx: &mut Context<Self>) {
        if self.query(cx).is_empty() && !self.values.is_empty() {
            self.values.pop();
            self.emit(cx);
        } else {
            cx.propagate();
        }
    }
}

impl Render for MultiSelect {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let this = cx.entity();
        let input = self.input(cx);
        let focused = input.read(cx).focus_handle(cx).is_focused(window);
        let q = self.query(cx);

        // ponytail: popup capped at 8 rows with no scrolling; no flip-above near the window bottom
        let popup = (focused && !self.dismissed).then(|| {
            let rows: Vec<_> = self
                .rows(&q)
                .into_iter()
                .enumerate()
                .map(|(n, row)| {
                    let text: SharedString = match row {
                        Row::Opt(i) => self.options[i].clone(),
                        Row::Create => format!("Create \"{}\"", q.trim()).into(),
                    };
                    let (this, q) = (this.clone(), q.clone());
                    div()
                        .id(("anvil-ms-opt", n))
                        .px_2()
                        .py_1p5()
                        .rounded_lg()
                        .text_sm()
                        .whitespace_nowrap()
                        .cursor_pointer()
                        .when(matches!(row, Row::Create), |d| d.text_color(theme.primary))
                        .when(n == self.highlight, |d| d.bg(theme.default.opacity(0.4)))
                        .hover(move |s| s.bg(theme.default.opacity(0.4)))
                        .on_click(move |_, _, cx| this.update(cx, |s, cx| s.pick(row, &q, cx)))
                        .child(text)
                })
                .collect();
            let note = if self.full() { Some("Limit reached") } else { rows.is_empty().then_some("No options") };
            let bounds = self.field_bounds;
            let out = this.clone();
            deferred(
                anchored().snap_to_window().child(
                    div()
                        .id("anvil-ms-popup")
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
                        .children(note.map(|n| div().px_2().py_1p5().text_sm().text_color(theme.muted).child(n)))
                        .children(rows),
                ),
            )
            .with_priority(100)
        });

        let chips: Vec<_> = self
            .values
            .iter()
            .enumerate()
            .map(|(i, v)| {
                let this = this.clone();
                Chip::new(("anvil-ms-chip", i), v.clone())
                    .variant(Variant::Flat)
                    .color(Color::Primary)
                    .size(Size::Sm)
                    .on_close(move |_, cx| this.update(cx, |s, cx| s.remove(i, cx)))
            })
            .collect();

        let clear = (!self.values.is_empty()).then(|| {
            let this = this.clone();
            div()
                .id("anvil-ms-clear")
                .flex()
                .items_center()
                .justify_center()
                .size_5()
                .ml_auto()
                .rounded_full()
                .text_color(theme.muted)
                .cursor_pointer()
                .hover(move |s| s.bg(theme.default.opacity(0.5)).text_color(theme.foreground))
                .on_click(move |_, _, cx| {
                    cx.stop_propagation();
                    this.update(cx, |s, cx| {
                        s.values.clear();
                        s.emit(cx);
                    })
                })
                .child("×")
        });

        let focus = input.read(cx).focus_handle(cx);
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
            .children(self.label.clone().map(|l| div().text_sm().text_color(theme.foreground).child(l)))
            .child(
                div()
                    .relative()
                    .child(
                        div()
                            .id("anvil-ms-field")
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
                            .cursor_text()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |s, _, window, cx| {
                                    focus.focus(window, cx);
                                    s.dismissed = false;
                                    cx.notify();
                                }),
                            )
                            .children(chips)
                            // ponytail: Input is cropped (underline hidden) rather than restyled; borderless Input variant would be cleaner
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(80.))
                                    .h(px(32.))
                                    .overflow_hidden()
                                    .child(div().mt(px(-4.)).child(input)),
                            )
                            .children(clear),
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
                    .child(div().absolute().top(gpui::relative(1.)).left_0().children(popup)),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<SharedString> {
        v.iter().map(|x| SharedString::from(x.to_string())).collect()
    }

    #[test]
    fn available_filters() {
        let o = s(&["Rust", "Go", "Zig", "Gleam"]);
        assert_eq!(available(&o, &s(&["Go"]), ""), vec![0, 2, 3]); // selected hidden
        assert_eq!(available(&o, &[], "g"), vec![1, 3, 2]); // prefix first, then substring
        assert!(available(&o, &[], "zzz").is_empty());
    }
}
