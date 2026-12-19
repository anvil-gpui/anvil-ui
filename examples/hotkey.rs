//! Hotkey recorder demo: a small keyboard-shortcuts settings panel with a conflict validator and a readout.
use std::{cell::RefCell, rc::Rc};

use anvil_ui::Theme;
use anvil_ui::hotkey::{HotkeyEvent, HotkeyRecorder};
use gpui::{
    App, Bounds, Context, Entity, OperatingSystem, SharedString, Window, WindowBounds, WindowOptions,
    div, prelude::*, px, size,
};
use gpui_platform::application;

type Taken = Rc<RefCell<Vec<(&'static str, Option<String>)>>>;

struct Demo {
    recorders: Vec<Entity<HotkeyRecorder>>,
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
            .p_6()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("Keyboard shortcuts"))
            .children(self.recorders.iter().cloned())
            .child(div().text_sm().text_color(theme.muted).child(self.last.clone()))
    }
}

fn main() {
    application().run(|cx: &mut App| {
        anvil_ui::init(cx);
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(560.), px(460.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| {
                cx.new(|cx| {
                    // (name, default); the last recorder checks the others for conflicts.
                    let rows = [
                        ("Command palette", "ctrl-shift-p"),
                        ("Quick open", "ctrl-p"),
                        ("Toggle sidebar", "ctrl-b"),
                        ("Rename symbol", "f2"),
                    ];
                    let taken: Taken =
                        Rc::new(RefCell::new(rows.iter().map(|(n, d)| (*n, Some(d.to_string()))).collect()));
                    let os = OperatingSystem::Unknown;
                    let mut recorders = vec![];
                    for (i, (name, default)) in rows.into_iter().enumerate() {
                        let taken_for_check = taken.clone();
                        let rec = cx.new(|cx| {
                            let r = HotkeyRecorder::new(cx).label(name).default_value(default);
                            if i == 3 {
                                r.description("Warns when the shortcut is already used above.").validate(move |k| {
                                    let s = k.unparse(os);
                                    taken_for_check.borrow().iter().take(3).find(|(_, v)| v.as_deref() == Some(&s)).map(
                                        |(n, _)| SharedString::from(format!("Already used by \"{n}\"")),
                                    )
                                })
                            } else {
                                r
                            }
                        });
                        let taken = taken.clone();
                        cx.subscribe(&rec, move |this: &mut Demo, _, HotkeyEvent::Change(k), cx| {
                            let text = k.as_ref().map(|k| k.unparse(os));
                            this.last = format!("{name}: {}", text.as_deref().unwrap_or("cleared")).into();
                            taken.borrow_mut()[i].1 = text;
                            cx.notify();
                        })
                        .detach();
                        recorders.push(rec);
                    }
                    Demo { recorders, last: "No changes yet".into() }
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
