//! Keyboard key hint with platform-aware key names.

use gpui::{
    App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, px,
};

use anvil_ui::Theme;

/// Maps a key name to its display label: symbols on macOS, words elsewhere.
fn label(key: &str, mac: bool) -> SharedString {
    let mapped = match key.to_lowercase().as_str() {
        "cmd" | "command" => if mac { "⌘" } else { "Win" },
        "ctrl" => if mac { "⌃" } else { "Ctrl" },
        "shift" => if mac { "⇧" } else { "Shift" },
        "alt" | "option" => if mac { "⌥" } else { "Alt" },
        "enter" => "↵",
        "escape" => "Esc",
        "up" => "↑",
        "down" => "↓",
        "left" => "←",
        "right" => "→",
        _ if key.chars().count() == 1 => return key.to_uppercase().into(),
        _ => return key.to_string().into(),
    };
    mapped.into()
}

/// Keyboard shortcut display, e.g. `Kbd::new(["ctrl", "shift", "p"])`.
#[derive(IntoElement)]
pub struct Kbd {
    keys: Vec<SharedString>,
}

impl Kbd {
    pub fn new(keys: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        Self { keys: keys.into_iter().map(Into::into).collect() }
    }

    /// The platform's primary shortcut modifier followed by `key`: "⌘" + key on macOS, "Ctrl" + key elsewhere.
    pub fn secondary(key: impl Into<SharedString>) -> Self {
        let modifier = if cfg!(target_os = "macos") { "cmd" } else { "ctrl" };
        Self::new([SharedString::from(modifier), key.into()])
    }
}

impl RenderOnce for Kbd {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let mac = cfg!(target_os = "macos");
        // ponytail: no per-platform key-name aliases beyond the list above; unknown names pass through verbatim.
        let mut el = div()
            .flex()
            .items_center()
            .gap_1()
            .px_1p5()
            .h(px(24.))
            .rounded_md()
            .bg(theme.default.opacity(0.4))
            .border_1()
            .border_color(theme.border)
            .shadow_sm()
            .text_xs()
            .font_weight(gpui::FontWeight::MEDIUM)
            .text_color(theme.foreground);
        for (i, key) in self.keys.iter().enumerate() {
            if i > 0 && !mac {
                el = el.child(div().text_color(theme.muted).child("+"));
            }
            el = el.child(label(key, mac));
        }
        el
    }
}
