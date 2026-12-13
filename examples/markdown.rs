use anvil_ui::markdown;

use anvil_ui::Theme;
use gpui::{App, Bounds, Context, SharedString, Window, WindowBounds, WindowOptions, div, prelude::*, px, size};
use gpui_platform::application;
use markdown::Markdown;

const DOC: &str = r#"# Anvil UI

A **HeroUI-inspired** component library for *GPUI*. ~~Heavy~~ Lightweight, themeable, and `stateless` where it can be.

## Getting started

Add the crate and read the [documentation](https://gpui.rs) or the [source](https://github.com). Inline code like `Theme::dark()` keeps `*stars*` intact, and **bold *nested italic***  works too.

```sh
$ cargo add anvil-ui
```

```rust
use anvil_ui::{Button, Theme};

fn main() {
    // install the dark theme
    let theme = Theme::dark();
    println!("primary = {:?}", theme.primary);
}
```

```toml
[dependencies]
anvil-ui = "0.1"
```

### Features

- Buttons, inputs and **selects**
- Modals, drawers and toasts
- A long bullet that keeps going so that it has to wrap onto a second line inside the fixed gutter, to prove the layout behaves.
- Nested items are flattened:
  - child one
  - child two

#### Roadmap

1. Ship the core
2. Write the docs
3. Collect feedback

Starting somewhere else:

7. Seventh
8. Eighth

- [x] Parser
- [x] Renderer
- [ ] Syntax highlighting for more languages

> Design is not just what it looks like and feels like.
> Design is how it works.
>
> - quotes can hold lists

| Component | Stateless | Notes |
|-----------|-----------|-------|
| Button    | yes       | `RenderOnce` |
| Input     | no        | an **Entity** |
| Markdown  | yes       | this very page |

---

Escaped \*stars\* stay literal, and so do 2 * 3 * 4.
"#;

struct Demo {
    clicked: Option<SharedString>,
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let status = self.clicked.clone().map_or("Click a link".into(), |u| format!("Clicked: {u}"));
        div()
            .id("scroll")
            .size_full()
            .overflow_y_scroll()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(
                div()
                    .w(px(720.))
                    .mx_auto()
                    .py_8()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(div().text_sm().text_color(theme.muted).child(status))
                    .child(Markdown::new("md", DOC).on_link(cx.listener(|this, url: &SharedString, _, cx| {
                        this.clicked = Some(url.clone());
                        cx.notify();
                    }))),
            )
    }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(800.), px(760.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| cx.new(|_| Demo { clicked: None }),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
