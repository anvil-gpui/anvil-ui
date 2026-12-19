//! Hotkey recorder field: click it, press a key combination, and it is captured and shown as key caps.

use std::rc::Rc;

use gpui::{
    App, Context, CursorStyle, EventEmitter, FocusHandle, Focusable, IntoElement, Keystroke,
    ModifiersChangedEvent, MouseButton, MouseDownEvent, OperatingSystem, Modifiers, Render,
    SharedString, Subscription, Window, div, prelude::*, px,
};

use crate::{Kbd, Theme};

/// Emitted when the stored shortcut really changes (record, clear or `set_value`).
pub enum HotkeyEvent {
    /// The new shortcut, `None` when cleared.
    Change(Option<Keystroke>),
}

/// Key-cap labels for a keystroke (modifiers first, then the key): mac symbols when `mac`, else Ctrl/Alt/Shift/Win.
/// An empty key yields only the modifiers, which is how held modifiers are previewed.
pub fn labels(ks: &Keystroke, mac: bool) -> Vec<SharedString> {
    let m = &ks.modifiers;
    let pick = |on: bool, mac_label: &'static str, other: &'static str| {
        on.then(|| SharedString::from(if mac { mac_label } else { other }))
    };
    let mut out: Vec<SharedString> = [
        pick(m.function, "fn", "Fn"),
        pick(m.control, "⌃", "Ctrl"),
        pick(m.alt, "⌥", "Alt"),
        pick(m.shift, "⇧", "Shift"),
        pick(m.platform, "⌘", "Win"),
    ]
    .into_iter()
    .flatten()
    .collect();
    let mut chars = ks.key.chars();
    match (chars.next(), chars.next()) {
        (None, _) => {}
        (Some(c), None) => out.push(c.to_uppercase().to_string().into()),
        (Some(c), Some(_)) => out.push(format!("{}{}", c.to_uppercase(), &ks.key[c.len_utf8()..]).into()),
    }
    out
}

/// A printable key (letter, digit, punctuation, space) with no ctrl/alt/cmd/win modifier: too easy to type by accident.
fn is_bare_printable(ks: &Keystroke) -> bool {
    let m = &ks.modifiers;
    !(m.control || m.alt || m.platform) && (ks.key.chars().count() == 1 || ks.key == "space")
}

fn same(a: &Option<Keystroke>, b: &Option<Keystroke>) -> bool {
    a.as_ref().map(|k| (&k.modifiers, &k.key)) == b.as_ref().map(|k| (&k.modifiers, &k.key))
}

type Validator = Rc<dyn Fn(&Keystroke) -> Option<SharedString>>;

/// Hotkey recorder entity. Build inside `cx.new(|cx| HotkeyRecorder::new(cx).label("Open palette"))`.
// ponytail: only the first non-modifier key is captured (no chords like "ctrl-k ctrl-s"); modifier-only shortcuts can't be recorded.
pub struct HotkeyRecorder {
    value: Option<Keystroke>,
    recording: bool,
    held: Modifiers,
    message: Option<SharedString>,
    label: Option<SharedString>,
    placeholder: SharedString,
    description: Option<SharedString>,
    disabled: bool,
    allow_bare: bool,
    validate: Option<Validator>,
    focus: FocusHandle,
    _intercept: Subscription,
    _blur: Option<Subscription>,
}

impl EventEmitter<HotkeyEvent> for HotkeyRecorder {}

impl Focusable for HotkeyRecorder {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl HotkeyRecorder {
    /// An empty, enabled recorder that rejects bare printable keys.
    pub fn new(cx: &mut Context<Self>) -> Self {
        let weak = cx.weak_entity();
        // The interceptor runs before action dispatch and `stop_propagation` there keeps the app's own bindings from firing.
        let intercept = cx.intercept_keystrokes(move |ev, window, cx| {
            weak.update(cx, |this, cx| this.on_keystroke(&ev.keystroke, window, cx)).ok();
        });
        Self {
            value: None,
            recording: false,
            held: Modifiers::none(),
            message: None,
            label: None,
            placeholder: "Click to record".into(),
            description: None,
            disabled: false,
            allow_bare: false,
            validate: None,
            focus: cx.focus_handle(),
            _intercept: intercept,
            _blur: None,
        }
    }

    /// Label above the field.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Text shown when no shortcut is set (default "Click to record").
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Helper text under the field.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Ignore clicks and keys, dimmed.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Accept printable keys without ctrl/alt/cmd/win (default: rejected; function keys are always allowed).
    pub fn allow_bare_keys(mut self, allow: bool) -> Self {
        self.allow_bare = allow;
        self
    }

    /// Initial shortcut parsed with `Keystroke::parse` syntax (`"ctrl-shift-p"`); an invalid string is ignored.
    pub fn default_value(mut self, shortcut: &str) -> Self {
        // `secondary-` needs a real OS, so it counts as invalid here.
        if let Ok(mut ks) = Keystroke::parse_with_os(shortcut, OperatingSystem::Unknown)
            && !ks.key.is_empty()
        {
            ks.key_char = None;
            self.value = Some(ks);
        }
        self
    }

    /// Conflict check run on each recorded shortcut; a returned message is shown in the danger color and the value is not changed.
    pub fn validate(mut self, f: impl Fn(&Keystroke) -> Option<SharedString> + 'static) -> Self {
        self.validate = Some(Rc::new(f));
        self
    }

    /// The current shortcut.
    pub fn value(&self) -> Option<&Keystroke> {
        self.value.as_ref()
    }

    /// Whether the field is waiting for a key combination.
    pub fn is_recording(&self) -> bool {
        self.recording
    }

    /// Set or clear the shortcut from code; emits `Change` only if it differs.
    pub fn set_value(&mut self, value: Option<Keystroke>, cx: &mut Context<Self>) {
        let value = value.map(|mut k| {
            k.key_char = None;
            k
        });
        if !same(&self.value, &value) {
            self.value = value.clone();
            cx.emit(HotkeyEvent::Change(value));
        }
        cx.notify();
    }

    fn start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled || self.recording {
            return;
        }
        self.focus.focus(window, cx);
        self.recording = true;
        self.held = Modifiers::none();
        self.message = None;
        self._blur = Some(cx.on_focus_out(&self.focus, window, |this, _, _, cx| this.stop(cx)));
        cx.notify();
    }

    fn stop(&mut self, cx: &mut Context<Self>) {
        self.recording = false;
        self.held = Modifiers::none();
        self.message = None;
        self._blur = None;
        cx.notify();
    }

    fn on_keystroke(&mut self, ks: &Keystroke, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled || !self.focus.is_focused(window) {
            return;
        }
        let plain = !ks.modifiers.modified();
        if !self.recording {
            if plain && matches!(ks.key.as_str(), "enter" | "space") {
                self.start(window, cx);
                cx.stop_propagation();
            }
            return;
        }
        cx.stop_propagation();
        if ks.is_modifier_key() {
            self.held = Modifiers::none();
        } else if plain && ks.key == "escape" {
            self.stop(cx);
        } else if plain && matches!(ks.key.as_str(), "backspace" | "delete") {
            self.set_value(None, cx);
            self.stop(cx);
        } else {
            let candidate = Keystroke { modifiers: ks.modifiers, key: ks.key.clone(), key_char: None };
            let reject = if !self.allow_bare && is_bare_printable(&candidate) {
                Some("Add Ctrl, Alt or Win/Cmd".into())
            } else {
                self.validate.as_ref().and_then(|f| f(&candidate))
            };
            if reject.is_some() {
                self.message = reject;
            } else {
                self.set_value(Some(candidate), cx);
                self.stop(cx);
            }
        }
        cx.notify();
    }
}

impl Render for HotkeyRecorder {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let mac = cx.platform_info().is_mac();
        let focused = self.focus.is_focused(window);
        let invalid = self.message.is_some();
        let border = if invalid {
            theme.danger
        } else if self.recording {
            theme.primary
        } else {
            gpui::transparent_black()
        };

        let content = if self.recording {
            let held = labels(&Keystroke { modifiers: self.held, key: String::new(), key_char: None }, mac);
            if held.is_empty() {
                div().text_color(theme.primary).child("Press keys...").into_any_element()
            } else {
                Kbd::new(held).into_any_element()
            }
        } else if let Some(v) = &self.value {
            Kbd::new(labels(v, mac)).into_any_element()
        } else {
            div().text_color(theme.muted).child(self.placeholder.clone()).into_any_element()
        };

        let mut field = div()
            .id("anvil-hotkey")
            .debug_selector(|| "hotkey".into())
            .track_focus(&self.focus)
            .flex()
            .items_center()
            .gap_2()
            .h(px(40.))
            .px_3()
            .rounded(px(12.))
            .border_2()
            .border_color(border)
            .bg(theme.default.opacity(if focused || self.recording { 0.45 } else { 0.3 }))
            .text_size(px(14.))
            .text_color(theme.foreground)
            .child(div().flex_1().min_w_0().flex().overflow_hidden().child(content));

        if self.disabled {
            field = field.opacity(0.5).cursor_not_allowed();
        } else {
            field = field
                .cursor(CursorStyle::PointingHand)
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _: &MouseDownEvent, window, cx| this.start(window, cx)))
                .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                    if this.recording {
                        this.stop(cx);
                    }
                }))
                .on_modifiers_changed(cx.listener(|this, e: &ModifiersChangedEvent, _, cx| {
                    if this.recording {
                        this.held = e.modifiers;
                        cx.notify();
                    }
                }));
            if self.value.is_some() {
                field = field.child(
                    div()
                        .id("anvil-hotkey-clear")
                        .debug_selector(|| "hotkey-clear".into())
                        .flex_none()
                        .px_1()
                        .text_color(theme.muted)
                        .cursor(CursorStyle::PointingHand)
                        .hover(|s| s.text_color(theme.foreground))
                        .child("×")
                        .on_mouse_down(MouseButton::Left, cx.listener(|this, _: &MouseDownEvent, _, cx| {
                            cx.stop_propagation();
                            this.set_value(None, cx);
                            this.stop(cx);
                        })),
                );
            }
        }

        let note = self
            .message
            .clone()
            .map(|m| (m, theme.danger))
            .or_else(|| self.description.clone().map(|d| (d, theme.muted)));

        div()
            .flex()
            .flex_col()
            .gap_1p5()
            .w_full()
            .children(self.label.clone().map(|l| {
                div().text_sm().text_color(if invalid { theme.danger } else { theme.foreground }).child(l)
            }))
            .child(field)
            .children(note.map(|(text, color)| div().text_xs().text_color(color).child(text)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ks(s: &str) -> Keystroke {
        Keystroke::parse_with_os(s, OperatingSystem::Windows).unwrap()
    }

    fn strs(v: Vec<SharedString>) -> Vec<String> {
        v.into_iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn labels_per_platform() {
        assert_eq!(strs(labels(&ks("ctrl-shift-p"), false)), ["Ctrl", "Shift", "P"]);
        assert_eq!(strs(labels(&ks("ctrl-alt-win-f5"), false)), ["Ctrl", "Alt", "Win", "F5"]);
        assert_eq!(strs(labels(&ks("cmd-alt-space"), true)), ["⌥", "⌘", "Space"]);
        assert_eq!(strs(labels(&ks("ctrl-shift-p"), true)), ["⌃", "⇧", "P"]);
        let mods_only = Keystroke { modifiers: Modifiers { control: true, ..Default::default() }, key: String::new(), key_char: None };
        assert_eq!(strs(labels(&mods_only, false)), ["Ctrl"]);
    }

    #[test]
    fn unparse_round_trips() {
        for os in [OperatingSystem::Windows, OperatingSystem::Linux, OperatingSystem::Mac] {
            for s in ["ctrl-shift-p", "alt-f4", "ctrl-alt-enter", "shift-win-k"] {
                let k = Keystroke::parse_with_os(s, os).unwrap();
                assert_eq!(Keystroke::parse_with_os(&k.unparse(os), os).unwrap(), k, "{s} on {os:?}");
            }
        }
        assert_eq!(ks("ctrl-shift-p").unparse(OperatingSystem::Windows), "ctrl-shift-p");
    }

    #[test]
    fn bare_printable_rules() {
        assert!(is_bare_printable(&ks("a")));
        assert!(is_bare_printable(&ks("shift-a")));
        assert!(is_bare_printable(&ks("space")));
        assert!(!is_bare_printable(&ks("f5")));
        assert!(!is_bare_printable(&ks("ctrl-a")));
        assert!(!is_bare_printable(&ks("alt-a")));
        assert!(!is_bare_printable(&ks("win-a")));
    }
}

#[cfg(test)]
mod ui_tests {
    use super::*;
    use gpui::{Entity, KeyBinding, TestAppContext, VisualTestContext, actions};
    use std::{cell::RefCell, rc::Rc};

    actions!(hotkey_test, [Hit]);

    struct Host {
        rec: Entity<HotkeyRecorder>,
        other: FocusHandle,
        hits: usize,
    }

    impl Render for Host {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .on_action(cx.listener(|this, _: &Hit, _, _| this.hits += 1))
                .child(self.rec.clone())
                .child(div().id("other").track_focus(&self.other).size(px(40.)))
        }
    }

    type Changes = Rc<RefCell<Vec<Option<String>>>>;

    fn setup(
        cx: &mut TestAppContext,
        build: impl FnOnce(HotkeyRecorder) -> HotkeyRecorder + 'static,
    ) -> (Entity<Host>, Changes, &mut VisualTestContext) {
        cx.update(|cx| {
            crate::init(cx);
            cx.bind_keys([KeyBinding::new("ctrl-k", Hit, None)]);
        });
        let changes: Changes = Rc::default();
        let log = changes.clone();
        let (host, vcx) = cx.add_window_view(move |_, cx| {
            let rec = cx.new(|cx| build(HotkeyRecorder::new(cx)));
            cx.subscribe(&rec, move |_, _, HotkeyEvent::Change(k), _| {
                log.borrow_mut().push(k.as_ref().map(|k| k.unparse(OperatingSystem::Windows)));
            })
            .detach();
            Host { rec, other: cx.focus_handle(), hits: 0 }
        });
        (host, changes, vcx)
    }

    fn click(vcx: &mut VisualTestContext, selector: &'static str) {
        let b = vcx.debug_bounds(selector).unwrap_or_else(|| panic!("no {selector}"));
        vcx.simulate_click(b.center(), Modifiers::none());
    }

    fn value(host: &Entity<Host>, vcx: &mut VisualTestContext) -> Option<String> {
        host.read_with(vcx, |h, cx| h.rec.read(cx).value().map(|k| k.unparse(OperatingSystem::Windows)))
    }

    fn recording(host: &Entity<Host>, vcx: &mut VisualTestContext) -> bool {
        host.read_with(vcx, |h, cx| h.rec.read(cx).is_recording())
    }

    #[gpui::test]
    fn click_then_record(cx: &mut TestAppContext) {
        let (host, changes, vcx) = setup(cx, |r| r);
        click(vcx, "hotkey");
        assert!(recording(&host, vcx));
        vcx.simulate_keystrokes("ctrl-shift-p");
        assert!(!recording(&host, vcx));
        assert_eq!(value(&host, vcx).as_deref(), Some("ctrl-shift-p"));
        assert_eq!(*changes.borrow(), [Some("ctrl-shift-p".to_string())]);
    }

    #[gpui::test]
    fn recorded_keys_do_not_trigger_bindings(cx: &mut TestAppContext) {
        let (host, _, vcx) = setup(cx, |r| r);
        host.update_in(vcx, |h, window, cx| h.rec.read(cx).focus_handle(cx).focus(window, cx));
        vcx.simulate_keystrokes("ctrl-k");
        assert_eq!(host.read_with(vcx, |h, _| h.hits), 1, "binding works while not recording");
        click(vcx, "hotkey");
        vcx.simulate_keystrokes("ctrl-k");
        assert_eq!(value(&host, vcx).as_deref(), Some("ctrl-k"));
        assert_eq!(host.read_with(vcx, |h, _| h.hits), 1, "recording ctrl-k must not fire the action");
        vcx.simulate_keystrokes("ctrl-k");
        assert_eq!(host.read_with(vcx, |h, _| h.hits), 2, "binding works again after recording");
    }

    #[gpui::test]
    fn enter_starts_recording_when_focused(cx: &mut TestAppContext) {
        let (host, _, vcx) = setup(cx, |r| r);
        host.update_in(vcx, |h, window, cx| h.rec.read(cx).focus_handle(cx).focus(window, cx));
        vcx.simulate_keystrokes("enter");
        assert!(recording(&host, vcx));
        // Enter is swallowed as the trigger, not recorded; the next key is.
        vcx.simulate_keystrokes("alt-f4");
        assert_eq!(value(&host, vcx).as_deref(), Some("alt-f4"));
        vcx.simulate_keystrokes("space");
        assert!(recording(&host, vcx));
    }

    #[gpui::test]
    fn escape_keeps_old_value(cx: &mut TestAppContext) {
        let (host, changes, vcx) = setup(cx, |r| r.default_value("ctrl-shift-p"));
        click(vcx, "hotkey");
        vcx.simulate_keystrokes("escape");
        assert!(!recording(&host, vcx));
        assert_eq!(value(&host, vcx).as_deref(), Some("ctrl-shift-p"));
        assert!(changes.borrow().is_empty());
    }

    #[gpui::test]
    fn backspace_clears_and_clear_button_works(cx: &mut TestAppContext) {
        let (host, changes, vcx) = setup(cx, |r| r.default_value("ctrl-shift-p"));
        click(vcx, "hotkey");
        vcx.simulate_keystrokes("backspace");
        assert_eq!(value(&host, vcx), None);
        assert_eq!(*changes.borrow(), [None]);

        host.update(vcx, |h, cx| h.rec.update(cx, |r, cx| r.set_value(Some(Keystroke::parse("ctrl-j").unwrap()), cx)));
        vcx.run_until_parked();
        click(vcx, "hotkey-clear");
        assert_eq!(value(&host, vcx), None);
        assert!(!recording(&host, vcx), "clear button must not start recording");
        assert_eq!(changes.borrow().len(), 3);
    }

    #[gpui::test]
    fn bare_key_rejected_unless_allowed(cx: &mut TestAppContext) {
        let (host, changes, vcx) = setup(cx, |r| r);
        click(vcx, "hotkey");
        vcx.simulate_keystrokes("a");
        assert_eq!(value(&host, vcx), None);
        assert!(recording(&host, vcx), "stays recording so the user can retry");
        assert!(host.read_with(vcx, |h, cx| h.rec.read(cx).message.is_some()));
        vcx.simulate_keystrokes("f5");
        assert_eq!(value(&host, vcx).as_deref(), Some("f5"), "function keys are allowed bare");
        assert_eq!(changes.borrow().len(), 1);

        let (host, _, vcx) = setup(cx, |r| r.allow_bare_keys(true));
        click(vcx, "hotkey");
        vcx.simulate_keystrokes("a");
        assert_eq!(value(&host, vcx).as_deref(), Some("a"));
    }

    #[gpui::test]
    fn validator_message_blocks_change(cx: &mut TestAppContext) {
        let (host, changes, vcx) = setup(cx, |r| {
            r.default_value("ctrl-s")
                .validate(|k| (k.key == "q" && k.modifiers.control).then(|| "Taken by Quit".into()))
        });
        click(vcx, "hotkey");
        vcx.simulate_keystrokes("ctrl-q");
        assert_eq!(value(&host, vcx).as_deref(), Some("ctrl-s"));
        assert_eq!(host.read_with(vcx, |h, cx| h.rec.read(cx).message.clone()), Some("Taken by Quit".into()));
        assert!(changes.borrow().is_empty());
        vcx.simulate_keystrokes("ctrl-w");
        assert_eq!(value(&host, vcx).as_deref(), Some("ctrl-w"));
        assert_eq!(host.read_with(vcx, |h, cx| h.rec.read(cx).message.clone()), None);
    }

    #[gpui::test]
    fn same_value_emits_nothing(cx: &mut TestAppContext) {
        let (host, changes, vcx) = setup(cx, |r| r.default_value("ctrl-p"));
        click(vcx, "hotkey");
        vcx.simulate_keystrokes("ctrl-p");
        assert_eq!(value(&host, vcx).as_deref(), Some("ctrl-p"));
        assert!(changes.borrow().is_empty());
    }

    #[gpui::test]
    fn invalid_default_is_ignored(cx: &mut TestAppContext) {
        let (host, _, vcx) = setup(cx, |r| r.default_value("ctrl-a-b"));
        assert_eq!(value(&host, vcx), None);
        let (host, _, vcx) = setup(cx, |r| r.default_value(""));
        assert_eq!(value(&host, vcx), None);
    }

    #[gpui::test]
    fn disabled_ignores_clicks(cx: &mut TestAppContext) {
        let (host, changes, vcx) = setup(cx, |r| r.disabled(true));
        click(vcx, "hotkey");
        assert!(!recording(&host, vcx));
        vcx.simulate_keystrokes("ctrl-j");
        assert_eq!(value(&host, vcx), None);
        assert!(changes.borrow().is_empty());
    }

    #[gpui::test]
    fn blur_cancels(cx: &mut TestAppContext) {
        let (host, changes, vcx) = setup(cx, |r| r.default_value("ctrl-s"));
        vcx.update(|window, _| window.activate_window()); // focus-out events need an active window
        vcx.run_until_parked();
        click(vcx, "hotkey");
        assert!(recording(&host, vcx));
        host.update_in(vcx, |h, window, cx| h.other.focus(window, cx));
        vcx.update(|window, cx| window.draw(cx).clear(cx)); // focus events fire on draw
        assert!(!recording(&host, vcx));
        assert_eq!(value(&host, vcx).as_deref(), Some("ctrl-s"));
        assert!(changes.borrow().is_empty());
    }

    #[gpui::test]
    fn click_elsewhere_cancels(cx: &mut TestAppContext) {
        let (host, _, vcx) = setup(cx, |r| r);
        click(vcx, "hotkey");
        vcx.simulate_click(gpui::point(px(400.), px(400.)), Modifiers::none());
        assert!(!recording(&host, vcx));
    }
}
