//! Anvil UI: beautiful, themeable components for [GPUI](https://gpui.rs).

pub mod button;
pub mod input;
mod theme;

pub use button::Button;
pub use input::{Input, InputEvent};
pub use theme::Theme;

/// Registers Anvil's key bindings. Call once inside `application().run`.
pub fn init(cx: &mut gpui::App) {
    input::bind_keys(cx);
}
