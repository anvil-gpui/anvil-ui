//! Anvil UI: beautiful, themeable components for [GPUI](https://gpui.rs).

extern crate self as anvil_ui; // lets component files use `anvil_ui::` paths

pub mod badge;
pub mod button;
pub mod card;
pub mod checkbox;
pub mod input;
pub mod modal;
pub mod switch;
mod theme;
pub mod tooltip;

pub use badge::Badge;
pub use button::Button;
pub use card::Card;
pub use checkbox::Checkbox;
pub use input::{Input, InputEvent};
pub use modal::Modal;
pub use switch::Switch;
pub use theme::Theme;

/// Registers Anvil's key bindings. Call once inside `application().run`.
pub fn init(cx: &mut gpui::App) {
    input::bind_keys(cx);
}
