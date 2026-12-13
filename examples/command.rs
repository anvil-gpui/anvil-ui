use anvil_ui::command;

use anvil_ui::{Button, Theme};
use command::{Command, CommandEvent, CommandItem};
use gpui::{
    App, Bounds, Context, Entity, KeyBinding, SharedString, Window, WindowBounds, WindowOptions,
    actions, div, prelude::*, px, size,
};
use gpui_platform::application;

actions!(command_example, [TogglePalette]);

#[cfg(target_os = "macos")]
const TOGGLE_KEY: &str = "cmd-k";
#[cfg(not(target_os = "macos"))]
const TOGGLE_KEY: &str = "ctrl-k";

struct Demo {
    cmd: Entity<Command>,
    last: SharedString,
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .on_action(cx.listener(|this, _: &TogglePalette, w, cx| {
                this.cmd.update(cx, |c, cx| c.toggle(w, cx))
            }))
            .child(div().text_xl().child("Command"))
            .child(
                Button::new("open", "Open command palette")
                    .on_click(cx.listener(|this, _, w, cx| {
                        this.cmd.update(cx, |c, cx| c.open(w, cx))
                    })),
            )
            .child(div().text_sm().text_color(theme.muted).child(format!("Last selected: {}", self.last)))
            .child(self.cmd.clone())
    }
}

fn main() {
    application().run(|cx: &mut App| {
        anvil_ui::init(cx);
        cx.bind_keys([KeyBinding::new(TOGGLE_KEY, TogglePalette, None)]);
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(760.), px(520.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| {
                let cmd = cx.new(|cx| {
                    Command::new(cx)
                        .placeholder("Type a command or search...")
                        .group("Suggestions", vec![
                            CommandItem::new("calendar", "Calendar").shortcut("ctrl c"),
                            CommandItem::new("search-emoji", "Search Emoji").keywords(["smile"]),
                            CommandItem::new("calculator", "Calculator").shortcut("ctrl shift c"),
                        ])
                        .group("Files", vec![
                            CommandItem::new("new-file", "New File").shortcut("ctrl n"),
                            CommandItem::new("open-file", "Open File").shortcut("ctrl o"),
                            CommandItem::new("save", "Save").shortcut("ctrl s").keywords(["write"]),
                        ])
                        .group("Settings", vec![
                            CommandItem::new("profile", "Profile").shortcut("ctrl p"),
                            CommandItem::new("theme", "Change Theme").keywords(["dark", "light"]),
                            CommandItem::new("keys", "Keyboard Shortcuts").shortcut("ctrl ,"),
                        ])
                });
                cx.new(|cx| {
                    cx.subscribe(&cmd, |this: &mut Demo, _, e: &CommandEvent, cx| {
                        let CommandEvent::Select(id) = e;
                        this.last = id.clone();
                        cx.notify();
                    })
                    .detach();
                    Demo { cmd, last: "(none)".into() }
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
