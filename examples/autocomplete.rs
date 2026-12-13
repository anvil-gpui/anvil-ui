use anvil_ui::autocomplete;

use anvil_ui::Theme;
use autocomplete::{Autocomplete, AutocompleteEvent};
use gpui::{
    App, Bounds, Context, Entity, SharedString, Window, WindowBounds, WindowOptions, div, prelude::*,
    px, size,
};
use gpui_platform::application;

struct Demo {
    animal: Option<SharedString>,
    language: Option<SharedString>,
    _animal_ac: Entity<Autocomplete>,
    _language_ac: Entity<Autocomplete>,
    _disabled_ac: Entity<Autocomplete>,
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let show = |v: &Option<SharedString>| v.clone().unwrap_or("none".into());
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("Autocomplete"))
            .child(self._animal_ac.clone())
            .child(self._language_ac.clone())
            .child(self._disabled_ac.clone())
            .child(
                div()
                    .text_sm()
                    .text_color(theme.muted)
                    .child(format!("Animal: {}   Language: {}", show(&self.animal), show(&self.language))),
            )
    }
}

fn main() {
    application().run(|cx: &mut App| {
        anvil_ui::init(cx);
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(420.), px(520.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| {
                cx.new(|cx| {
                    let animal_ac = cx.new(|cx| {
                        Autocomplete::new(cx).label("Favourite animal").placeholder("Search animals").items([
                            "Aardvark", "Badger", "Cat", "Dog", "Elephant", "Fox", "Giraffe", "Hedgehog",
                            "Iguana", "Jaguar", "Koala", "Lemur", "Meerkat", "Narwhal", "Otter", "Panda",
                            "Quokka", "Raccoon", "Sloth", "Tiger",
                        ])
                    });
                    let language_ac = cx.new(|cx| {
                        Autocomplete::new(cx)
                            .label("Language")
                            .placeholder("Pick or type your own")
                            .items(["Rust", "Go", "Python", "TypeScript", "C", "C++", "Zig"])
                            .allow_custom(true)
                    });
                    animal_ac.update(cx, |a, cx| a.set_value(Some("Cat".into()), cx));
                    let disabled_ac = cx.new(|cx| Autocomplete::new(cx).label("Disabled").disabled(true));
                    cx.subscribe(&animal_ac, |this: &mut Demo, _, e: &AutocompleteEvent, cx| {
                        let AutocompleteEvent::Change(v) = e;
                        this.animal = Some(v.clone());
                        cx.notify();
                    })
                    .detach();
                    cx.subscribe(&language_ac, |this: &mut Demo, _, e: &AutocompleteEvent, cx| {
                        let AutocompleteEvent::Change(v) = e;
                        this.language = Some(v.clone());
                        cx.notify();
                    })
                    .detach();
                    let animal = animal_ac.read(cx).value();
                    Demo { animal, language: None, _animal_ac: animal_ac, _language_ac: language_ac, _disabled_ac: disabled_ac }
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
