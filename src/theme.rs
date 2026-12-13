//! Theme colors used by every component; install with `cx.set_global(Theme::dark())`.

use gpui::{App, Global, Hsla, rgb};

/// Colors used by every Anvil component. Install with [`Theme::light`] / [`Theme::dark`]
/// via `cx.set_global(...)`, or build your own.
#[derive(Clone, Debug)]
pub struct Theme {
    pub background: Hsla,
    pub foreground: Hsla,
    pub muted: Hsla,
    /// Raised panels: cards, popovers, modals.
    pub surface: Hsla,
    pub border: Hsla,
    pub default: Hsla,
    pub default_foreground: Hsla,
    pub primary: Hsla,
    pub primary_foreground: Hsla,
    pub danger: Hsla,
    pub danger_foreground: Hsla,
}

impl Global for Theme {}

impl Theme {
    pub fn light() -> Self {
        Self {
            background: rgb(0xffffff).into(),
            foreground: rgb(0x11181c).into(),
            muted: rgb(0x71717a).into(),
            surface: rgb(0xffffff).into(),
            border: rgb(0xe4e4e7).into(),
            default: rgb(0xd4d4d8).into(),
            default_foreground: rgb(0x11181c).into(),
            primary: rgb(0x006fee).into(),
            primary_foreground: rgb(0xffffff).into(),
            danger: rgb(0xf31260).into(),
            danger_foreground: rgb(0xffffff).into(),
        }
    }

    pub fn dark() -> Self {
        Self {
            background: rgb(0x000000).into(),
            foreground: rgb(0xecedee).into(),
            muted: rgb(0xa1a1aa).into(),
            surface: rgb(0x18181b).into(),
            border: rgb(0x27272a).into(),
            default: rgb(0x3f3f46).into(),
            default_foreground: rgb(0xffffff).into(),
            ..Self::light()
        }
    }

    /// The installed theme, or light if none was set.
    pub fn of(cx: &App) -> Theme {
        cx.try_global::<Theme>().cloned().unwrap_or_else(Theme::light)
    }
}
