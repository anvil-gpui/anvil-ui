//! Anvil UI: beautiful, themeable components for [GPUI](https://gpui.rs).

extern crate self as anvil_ui; // lets component files use `anvil_ui::` paths

pub mod accordion;
pub mod avatar;
pub mod badge;
pub mod button;
pub mod card;
pub mod checkbox;
pub mod divider;
pub mod dropdown;
pub mod input;
pub mod modal;
pub mod progress;
pub mod radio;
pub mod select;
pub mod slider;
pub mod spinner;
pub mod switch;
pub mod tabs;
pub mod toast;
mod theme;
pub mod tooltip;

pub use accordion::Accordion;
pub use avatar::{Avatar, AvatarGroup};
pub use badge::Badge;
pub use button::Button;
pub use card::Card;
pub use checkbox::Checkbox;
pub use divider::Divider;
pub use dropdown::Dropdown;
pub use input::{Input, InputEvent};
pub use modal::Modal;
pub use progress::Progress;
pub use radio::RadioGroup;
pub use select::{Select, SelectEvent};
pub use slider::{Slider, SliderEvent};
pub use spinner::Spinner;
pub use switch::Switch;
pub use tabs::Tabs;
pub use theme::Theme;
pub use toast::{Toast, Toaster};

/// Registers Anvil's key bindings. Call once inside `application().run`.
pub fn init(cx: &mut gpui::App) {
    input::bind_keys(cx);
}
