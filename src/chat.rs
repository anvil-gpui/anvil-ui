//! AI-style chat thread: user bubbles, streamed markdown replies, a growing composer, stick-to-bottom scrolling.

use std::time::Duration;

use gpui::{
    Animation, AnimationExt, App, ClipboardItem, Context, ElementId, EventEmitter, FocusHandle,
    Focusable, KeyBinding, Render, ScrollHandle, SharedString, Window, actions, div, prelude::*, px,
    relative,
};

use crate::{Theme, button, chip::Chip, markdown::Markdown, textarea::Textarea};

actions!(anvil_chat, [Submit]);

const CONTEXT: &str = "AnvilChat";

/// Register the composer keys (Enter sends, Shift+Enter inserts a newline); call once at startup.
pub fn bind_keys(cx: &mut App) {
    // The descendant predicate outranks the plain `AnvilTextarea` Enter binding without touching other textareas.
    let ctx = "AnvilChat > AnvilTextarea";
    cx.bind_keys([
        KeyBinding::new("enter", Submit, Some(ctx)),
        KeyBinding::new("shift-enter", crate::textarea::Newline, Some(ctx)),
    ]);
}

/// Who wrote a message.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Role {
    /// The person using the app; shown as a right-aligned bubble.
    User,
    /// The model; shown full-width as markdown.
    Assistant,
}

/// One message in the thread.
#[derive(Clone, Debug, PartialEq)]
pub struct Message {
    /// Unique within the chat; returned by `push_message` and `start_reply`.
    pub id: u64,
    /// Author.
    pub role: Role,
    /// Raw text (markdown for assistant messages).
    pub text: String,
}

/// Emitted by [`Chat`].
pub enum ChatEvent {
    /// The user sent this (trimmed) text; the message is already in the thread. Respond with `start_reply`.
    Send(SharedString),
    /// The user pressed stop while a reply was streaming. The host ends the reply with `finish_reply`.
    Stop,
}

// Under one slow trackpad tick, or following would grab the view back before the user can scroll away.
const AT_BOTTOM_SLOP: f32 = 1.;

/// True when the scroll position is within a pixel of the end (`offset_y` is <= 0, `max_y` the scroll range).
pub fn at_bottom(offset_y: f32, max_y: f32) -> bool {
    max_y.abs() + offset_y <= AT_BOTTOM_SLOP
}

/// Whether the view keeps following new text: once following it keeps doing so until the user scrolls up
/// (`wheel_up`), and it resumes whenever the view sits at the bottom.
pub fn next_stick(stick: bool, wheel_up: bool, at_bottom: bool) -> bool {
    if wheel_up { false } else { stick || at_bottom }
}

/// Chat thread entity. Build inside `cx.new(|cx| Chat::new(cx).suggestions([...]))`.
// ponytail: renders every message each frame (no virtualisation); the placeholder rebuilds the composer.
pub struct Chat {
    messages: Vec<Message>,
    next_id: u64,
    streaming: Option<u64>,
    composer: gpui::Entity<Textarea>,
    empty_title: SharedString,
    suggestions: Vec<SharedString>,
    scroll: ScrollHandle,
    stick: bool,
    copied: Option<u64>,
}

impl EventEmitter<ChatEvent> for Chat {}

impl Focusable for Chat {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.composer.read(cx).focus_handle(cx)
    }
}

fn new_composer(placeholder: SharedString, cx: &mut Context<Chat>) -> gpui::Entity<Textarea> {
    let t = cx.new(|cx| Textarea::new(cx).placeholder(placeholder).min_rows(1).max_rows(6));
    cx.observe(&t, |_, _, cx| cx.notify()).detach();
    t
}

impl Chat {
    /// An empty thread with a "Message" placeholder.
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            messages: vec![],
            next_id: 1,
            streaming: None,
            composer: new_composer("Message".into(), cx),
            empty_title: "How can I help?".into(),
            suggestions: vec![],
            scroll: ScrollHandle::new(),
            stick: true,
            copied: None,
        }
    }

    /// Composer placeholder text.
    pub fn placeholder(mut self, text: impl Into<SharedString>, cx: &mut Context<Self>) -> Self {
        self.composer = new_composer(text.into(), cx);
        self
    }

    /// Title shown while the thread is empty.
    pub fn empty_title(mut self, title: impl Into<SharedString>) -> Self {
        self.empty_title = title.into();
        self
    }

    /// Suggestion chips shown while the thread is empty; clicking one sends it.
    pub fn suggestions(mut self, items: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.suggestions = items.into_iter().map(Into::into).collect();
        self
    }

    /// Seed the thread with a message.
    pub fn message(mut self, role: Role, text: impl Into<String>) -> Self {
        self.add(role, text.into());
        self
    }

    /// The thread so far.
    pub fn messages(&self) -> &[Message] {
        &self.messages
    }

    /// True while a reply is streaming.
    pub fn is_streaming(&self) -> bool {
        self.streaming.is_some()
    }

    fn add(&mut self, role: Role, text: String) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.messages.push(Message { id, role, text });
        id
    }

    /// Append a message without emitting anything; returns its id.
    pub fn push_message(&mut self, role: Role, text: impl Into<String>, cx: &mut Context<Self>) -> u64 {
        let id = self.add(role, text.into());
        cx.notify();
        id
    }

    /// Remove every message and end any streaming reply.
    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.messages.clear();
        self.streaming = None;
        self.copied = None;
        self.stick = true;
        cx.notify();
    }

    /// Begin an empty assistant reply (shows a typing indicator); returns its id.
    /// Ends a reply that was still streaming.
    pub fn start_reply(&mut self, cx: &mut Context<Self>) -> u64 {
        if let Some(old) = self.streaming {
            self.finish_reply(old, cx);
        }
        let id = self.add(Role::Assistant, String::new());
        self.streaming = Some(id);
        self.stick = true;
        cx.notify();
        id
    }

    /// Append text to the streaming reply `id`. Ignored for unknown or finished ids.
    pub fn push_delta(&mut self, id: u64, text: &str, cx: &mut Context<Self>) {
        if self.streaming != Some(id) {
            return;
        }
        if let Some(m) = self.messages.iter_mut().find(|m| m.id == id) {
            m.text.push_str(text);
            cx.notify();
        }
    }

    /// End the streaming reply `id` (re-enables sending), dropping it if no text arrived. Ignored for any other id.
    pub fn finish_reply(&mut self, id: u64, cx: &mut Context<Self>) {
        if self.streaming == Some(id) {
            self.streaming = None;
            self.messages.retain(|m| m.id != id || !m.text.is_empty());
            cx.notify();
        }
    }

    /// Add a user message and emit `Send`; false when blank or a reply is streaming.
    fn send(&mut self, text: &str, cx: &mut Context<Self>) -> bool {
        let text = text.trim();
        if text.is_empty() || self.streaming.is_some() {
            return false;
        }
        self.add(Role::User, text.to_string());
        self.stick = true;
        cx.emit(ChatEvent::Send(text.to_string().into()));
        cx.notify();
        true
    }

    fn submit(&mut self, _: &Submit, _: &mut Window, cx: &mut Context<Self>) {
        let text = self.composer.read(cx).text().to_string();
        if self.send(&text, cx) {
            self.composer.update(cx, |t, cx| t.set_text("", cx));
        }
    }

    fn copy(&mut self, id: u64, text: String, window: &mut Window, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        self.copied = Some(id);
        cx.notify();
        cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(1500)).await;
            this.update(cx, |t, cx| {
                if t.copied == Some(id) {
                    t.copied = None;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    fn typing_indicator(theme: &Theme) -> impl IntoElement {
        let dot = |i: usize| {
            div().size(px(6.)).rounded_full().bg(theme.muted).with_animation(
                ("chat-dot", i),
                Animation::new(Duration::from_millis(1200)).repeat(),
                move |el, t| {
                    let phase = (t * 3. - i as f32).rem_euclid(3.);
                    el.opacity(if phase < 1. { 1. - 0.6 * phase } else { 0.4 })
                },
            )
        };
        div().flex().gap_1().py_2().child(dot(0)).child(dot(1)).child(dot(2))
    }
}

impl Render for Chat {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let max = self.scroll.max_offset().y.into();
        let bottom = at_bottom(self.scroll.offset().y.into(), max);
        self.stick = next_stick(self.stick, false, bottom);
        if self.stick {
            self.scroll.scroll_to_bottom();
        }
        let show_jump = !self.stick && max > 0.;

        let mut list = div().flex().flex_col().gap_5().w_full().max_w(px(760.)).mx_auto().p_4();
        if self.messages.is_empty() {
            let mut chips = div().flex().flex_wrap().justify_center().gap_2();
            for (i, s) in self.suggestions.iter().enumerate() {
                let text = s.clone();
                chips = chips.child(div().debug_selector(move || format!("chat-suggest-{i}")).child(
                    Chip::new(("chat-suggest", i), s.clone()).on_click(cx.listener(move |this, _, _, cx| {
                        this.send(&text, cx);
                    })),
                ));
            }
            list = list.child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_4()
                    .py_12()
                    .child(div().text_2xl().font_weight(gpui::FontWeight::SEMIBOLD).child(self.empty_title.clone()))
                    .child(chips),
            );
        }
        for m in &self.messages {
            let id = m.id;
            list = list.child(match m.role {
                Role::User => div()
                    .flex()
                    .justify_end()
                    .child(
                        div()
                            .max_w(relative(0.8))
                            .min_w_0()
                            .px_4()
                            .py_2()
                            .rounded_2xl()
                            .bg(theme.primary)
                            .text_color(theme.primary_foreground)
                            .child(m.text.clone()),
                    )
                    .into_any_element(),
                Role::Assistant if self.streaming == Some(id) && m.text.is_empty() => Self::typing_indicator(&theme).into_any_element(),
                Role::Assistant => {
                    let text = m.text.clone();
                    let copied = self.copied == Some(id);
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .min_w_0()
                        .child(Markdown::new(ElementId::NamedInteger("chat-md".into(), id), m.text.clone()))
                        .child(
                            div()
                                .id(("chat-copy", id))
                                .debug_selector(move || format!("chat-copy-{id}"))
                                .self_start()
                                .px_2()
                                .py_0p5()
                                .rounded_md()
                                .text_xs()
                                .text_color(if copied { theme.primary } else { theme.muted })
                                .cursor_pointer()
                                .hover(|s| s.bg(theme.default.opacity(0.3)))
                                .child(if copied { "Copied" } else { "Copy" })
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.copy(id, text.clone(), window, cx)
                                })),
                        )
                        .into_any_element()
                }
            });
        }

        let streaming = self.streaming.is_some();
        let blank = self.composer.read(cx).text().trim().is_empty();
        let this = cx.entity();
        let action = if streaming {
            button::Button::new("chat-stop", "Stop")
                .color(button::Color::Danger)
                .on_click(move |_, _, cx| this.update(cx, |_, cx| cx.emit(ChatEvent::Stop)))
        } else {
            button::Button::new("chat-send", "Send")
                .color(button::Color::Primary)
                .disabled(blank)
                .on_click(move |_, window, cx| {
                    this.update(cx, |t, cx| t.submit(&Submit, window, cx));
                })
        };

        div()
            .key_context(CONTEXT)
            .on_action(cx.listener(Self::submit))
            .size_full()
            .flex()
            .flex_col()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .id("chat-scroll")
                            .size_full()
                            .overflow_y_scroll()
                            .track_scroll(&self.scroll)
                            .on_scroll(cx.listener(|this, e: &gpui::ScrollEvent, _, cx| {
                                let up = f32::from(e.delta.pixel_delta(px(16.)).y) > 0.;
                                this.stick = next_stick(this.stick, up, false);
                                cx.notify();
                            }))
                            .child(list),
                    )
                    .children(show_jump.then(|| {
                        div().absolute().bottom_3().left_0().right_0().flex().justify_center().child(
                            div().debug_selector(|| "chat-jump".into()).child(
                                button::Button::new("chat-jump-btn", "Jump to latest")
                                    .variant(button::Variant::Bordered)
                                    .size(button::Size::Sm)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.stick = true;
                                        cx.notify();
                                    })),
                            ),
                        )
                    })),
            )
            .child(
                div().w_full().max_w(px(760.)).mx_auto().p_4().pt_0().child(
                    div()
                        .flex()
                        .items_end()
                        .gap_2()
                        .child(div().flex_1().min_w_0().child(self.composer.clone()))
                        .child(div().debug_selector(|| "chat-action".into()).child(action)),
                ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bottom_detection() {
        assert!(at_bottom(0., 0.));
        assert!(at_bottom(-100., 100.));
        assert!(at_bottom(-99.5, 100.));
        assert!(!at_bottom(-98., 100.));
        assert!(!at_bottom(-50., 100.));
        assert!(!at_bottom(0., 100.));
    }

    #[test]
    fn stick_rules() {
        assert!(!next_stick(true, true, true)); // wheel up always releases
        assert!(next_stick(true, false, false)); // growing content keeps following
        assert!(!next_stick(false, false, false)); // released stays released
        assert!(next_stick(false, false, true)); // back at the bottom resumes
    }
}

#[cfg(test)]
mod ui_tests {
    use super::*;
    use gpui::{Entity, TestAppContext, VisualTestContext};

    #[derive(Default)]
    struct Log {
        sent: Vec<String>,
        stops: usize,
    }

    fn setup<'a>(cx: &'a mut TestAppContext, suggestions: &[&'static str]) -> (Entity<Chat>, Entity<std::cell::RefCell<Log>>, &'a mut VisualTestContext) {
        cx.update(|cx| {
            crate::init(cx);
            bind_keys(cx);
        });
        let sugg = suggestions.to_vec();
        let (chat, cx) = cx.add_window_view(move |_, cx| Chat::new(cx).suggestions(sugg));
        let log = cx.new(|_| std::cell::RefCell::new(Log::default()));
        let l = log.clone();
        cx.update(|window, cx| {
            cx.subscribe(&chat, move |_, ev: &ChatEvent, cx| {
                let mut g = l.read(cx).borrow_mut();
                match ev {
                    ChatEvent::Send(t) => g.sent.push(t.to_string()),
                    ChatEvent::Stop => g.stops += 1,
                }
            })
            .detach();
            chat.read(cx).focus_handle(cx).focus(window, cx);
        });
        (chat, log, cx)
    }

    fn sent(log: &Entity<std::cell::RefCell<Log>>, cx: &mut VisualTestContext) -> Vec<String> {
        log.read_with(cx, |l, _| l.borrow().sent.clone())
    }

    fn composer_text(chat: &Entity<Chat>, cx: &mut VisualTestContext) -> String {
        chat.read_with(cx, |c, cx| c.composer.read(cx).text().to_string())
    }

    fn click(cx: &mut VisualTestContext, selector: &'static str) {
        let b = cx.debug_bounds(selector).expect(selector);
        cx.simulate_click(b.center(), gpui::Modifiers::none());
    }

    #[gpui::test]
    fn enter_sends_once_and_clears(cx: &mut TestAppContext) {
        let (chat, log, cx) = setup(cx, &[]);
        cx.simulate_input("hello");
        cx.simulate_keystrokes("enter");
        assert_eq!(sent(&log, cx), vec!["hello"]);
        assert_eq!(composer_text(&chat, cx), "");
        assert_eq!(chat.read_with(cx, |c, _| c.messages().len()), 1);
        cx.simulate_keystrokes("enter");
        assert_eq!(sent(&log, cx).len(), 1);
    }

    #[gpui::test]
    fn shift_enter_inserts_newline(cx: &mut TestAppContext) {
        let (chat, log, cx) = setup(cx, &[]);
        cx.simulate_input("a");
        cx.simulate_keystrokes("shift-enter");
        cx.simulate_input("b");
        assert!(sent(&log, cx).is_empty());
        assert_eq!(composer_text(&chat, cx), "a\nb");
    }

    #[gpui::test]
    fn blank_text_does_not_send(cx: &mut TestAppContext) {
        let (chat, log, cx) = setup(cx, &[]);
        cx.simulate_input("   ");
        cx.simulate_keystrokes("enter");
        assert!(sent(&log, cx).is_empty());
        assert!(chat.read_with(cx, |c, _| c.messages().is_empty()));
    }

    #[gpui::test]
    fn enter_while_streaming_does_not_send(cx: &mut TestAppContext) {
        let (chat, log, cx) = setup(cx, &[]);
        chat.update(cx, |c, cx| c.start_reply(cx));
        cx.simulate_input("hi");
        cx.simulate_keystrokes("enter");
        assert!(sent(&log, cx).is_empty());
        assert_eq!(composer_text(&chat, cx), "hi");
    }

    #[gpui::test]
    fn stop_button_emits_stop(cx: &mut TestAppContext) {
        let (chat, log, cx) = setup(cx, &[]);
        chat.update(cx, |c, cx| c.start_reply(cx));
        cx.run_until_parked();
        click(cx, "chat-action");
        assert_eq!(log.read_with(cx, |l, _| l.borrow().stops), 1);
    }

    #[gpui::test]
    fn send_button_sends(cx: &mut TestAppContext) {
        let (_chat, log, cx) = setup(cx, &[]);
        cx.simulate_input("via button");
        cx.run_until_parked();
        click(cx, "chat-action");
        assert_eq!(sent(&log, cx), vec!["via button"]);
    }

    #[gpui::test]
    fn deltas_go_to_the_right_message_and_stop_after_finish(cx: &mut TestAppContext) {
        let (chat, _log, cx) = setup(cx, &[]);
        let a = chat.update(cx, |c, cx| c.push_message(Role::Assistant, "old", cx));
        let r = chat.update(cx, |c, cx| c.start_reply(cx));
        chat.update(cx, |c, cx| {
            c.push_delta(r, "he", cx);
            c.push_delta(r, "llo", cx);
            c.push_delta(a, "X", cx); // not streaming
            c.push_delta(999, "X", cx); // unknown
        });
        chat.update(cx, |c, cx| c.finish_reply(r, cx));
        chat.update(cx, |c, cx| c.push_delta(r, "late", cx));
        chat.read_with(cx, |c, _| {
            let t: Vec<_> = c.messages().iter().map(|m| m.text.as_str()).collect();
            assert_eq!(t, ["old", "hello"]);
            assert!(!c.is_streaming());
        });
    }

    #[gpui::test]
    fn suggestion_click_sends(cx: &mut TestAppContext) {
        let (_chat, log, cx) = setup(cx, &["Explain Rust"]);
        cx.run_until_parked();
        click(cx, "chat-suggest-0");
        assert_eq!(sent(&log, cx), vec!["Explain Rust"]);
    }

    #[gpui::test]
    fn reply_stopped_before_any_text_leaves_nothing_behind(cx: &mut TestAppContext) {
        let (chat, _, cx) = setup(cx, &[]);
        chat.update(cx, |c, cx| {
            let a = c.start_reply(cx);
            c.finish_reply(a, cx);
            assert!(c.messages().is_empty());
            c.start_reply(cx);
            let b = c.start_reply(cx); // replaces the empty one still streaming
            c.push_delta(b, "hi", cx);
            c.finish_reply(b, cx);
            assert_eq!(c.messages().len(), 1);
        });
    }

    #[gpui::test]
    fn scrolling_up_stops_following_until_jump(cx: &mut TestAppContext) {
        let (chat, _, cx) = setup(cx, &[]);
        cx.simulate_resize(gpui::size(px(500.), px(400.)));
        let id = chat.update(cx, |c, cx| {
            for i in 0..30 {
                c.push_message(Role::User, format!("message {i}"), cx);
            }
            c.start_reply(cx)
        });
        let distance = |cx: &mut VisualTestContext| {
            chat.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
            chat.read_with(cx, |c, _| f32::from(c.scroll.max_offset().y + c.scroll.offset().y))
        };
        let grow = |cx: &mut VisualTestContext| {
            chat.update(cx, |c, cx| c.push_delta(id, "line\n\nline\n\nline\n\n", cx));
            cx.run_until_parked();
        };
        grow(cx);
        assert!(distance(cx) <= 1., "follows new text");
        assert!(cx.debug_bounds("chat-jump").is_none());

        // A slow trackpad tick must be enough to let go.
        cx.simulate_event(gpui::ScrollEvent {
            position: gpui::point(px(200.), px(100.)),
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(2.))),
            modifiers: Default::default(),
            touch_phase: gpui::TouchPhase::Moved,
            source: Default::default(),
        });
        grow(cx);
        assert!(distance(cx) > 20., "stays where the user scrolled");

        let jump = cx.debug_bounds("chat-jump").expect("jump button").center();
        cx.simulate_click(jump, Default::default());
        assert!(distance(cx) <= 1.);
        assert!(cx.debug_bounds("chat-jump").is_none());
    }

    #[gpui::test]
    fn copy_puts_the_markdown_on_the_clipboard(cx: &mut TestAppContext) {
        let (chat, _, cx) = setup(cx, &[]);
        let id = chat.update(cx, |c, cx| c.push_message(Role::Assistant, "**bold** reply", cx));
        cx.run_until_parked();
        assert_eq!(id, 1);
        let b = cx.debug_bounds("chat-copy-1").unwrap().center();
        cx.simulate_click(b, Default::default());
        assert_eq!(cx.read_from_clipboard().and_then(|c| c.text()).as_deref(), Some("**bold** reply"));
        assert_eq!(chat.read_with(cx, |c, _| c.copied), Some(1));
    }
}
