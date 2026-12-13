//! Anvil UI: beautiful, themeable components for [GPUI](https://gpui.rs).

extern crate self as anvil_ui; // lets component files use `anvil_ui::` paths

pub mod accordion;
pub mod alert;
pub mod autocomplete;
pub mod avatar;
pub mod badge;
pub mod breadcrumbs;
pub mod button;
pub mod card;
pub mod chart;
pub mod checkbox;
pub mod chip;
pub mod color_picker;
pub mod command;
pub mod data_grid;
pub mod date_picker;
pub mod divider;
pub mod drawer;
pub mod dropdown;
pub mod input;
pub mod kanban;
pub mod kbd;
pub mod link;
pub mod listbox;
pub mod modal;
pub mod pagination;
pub mod popover;
pub mod progress;
pub mod radio;
pub mod resizable;
pub mod select;
pub mod skeleton;
pub mod slider;
pub mod sonner;
pub mod spinner;
pub mod switch;
pub mod table;
pub mod tabs;
pub mod textarea;
pub mod toast;
pub mod tooltip;
pub mod tree;
mod theme;

pub use accordion::Accordion;
pub use alert::Alert;
pub use autocomplete::{Autocomplete, AutocompleteEvent};
pub use avatar::{Avatar, AvatarGroup};
pub use badge::Badge;
pub use breadcrumbs::Breadcrumbs;
pub use button::Button;
pub use card::Card;
pub use chart::{AreaChart, BarChart, LineChart};
pub use checkbox::Checkbox;
pub use chip::Chip;
pub use color_picker::{ColorPicker, ColorPickerEvent};
pub use command::{Command, CommandEvent, CommandItem};
pub use data_grid::{Column, DataGrid, DataGridEvent};
pub use date_picker::{Calendar, Date, DatePicker, DatePickerEvent};
pub use divider::Divider;
pub use drawer::Drawer;
pub use dropdown::Dropdown;
pub use input::{Input, InputEvent};
pub use kanban::{Card as KanbanCard, Kanban, KanbanEvent};
pub use kbd::Kbd;
pub use link::Link;
pub use listbox::Listbox;
pub use modal::Modal;
pub use pagination::Pagination;
pub use popover::Popover;
pub use progress::Progress;
pub use radio::RadioGroup;
pub use resizable::{Panel, PanelGroup, PanelGroupEvent};
pub use select::{Select, SelectEvent};
pub use skeleton::Skeleton;
pub use slider::{Slider, SliderEvent};
pub use sonner::{Notice, Sonner};
pub use spinner::Spinner;
pub use switch::Switch;
pub use table::Table;
pub use tabs::Tabs;
pub use textarea::{Textarea, TextareaEvent};
pub use theme::Theme;
pub use toast::{Toast, Toaster};
pub use tree::{Tree, TreeEvent, TreeNode};

/// Registers Anvil's key bindings. Call once inside `application().run`.
pub fn init(cx: &mut gpui::App) {
    input::bind_keys(cx);
    textarea::bind_keys(cx);
    command::bind_keys(cx);
    autocomplete::bind_keys(cx);
    tree::bind_keys(cx);
}
