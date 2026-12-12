# Anvil UI

Beautiful, themeable UI components for [GPUI](https://gpui.rs), the GPU-accelerated Rust UI framework behind Zed.

> Early days. APIs will change.

```toml
[dependencies]
anvil-ui = { git = "https://github.com/anvil-gpui/anvil-ui" }
```

```rust
use anvil_ui::{Button, Input, Theme, button::{Color, Variant}};

anvil_ui::init(cx); // key bindings for Input
cx.set_global(Theme::dark());

Button::new("save", "Save")
    .color(Color::Primary)
    .variant(Variant::Solid)
    .on_click(|_, _, _| println!("saved"));

// Input is an entity: keep it in your view, read it with `.read(cx).text()`
let email = cx.new(|cx| Input::new(cx).label("Email").placeholder("you@example.com"));
```

Run the demo:

```sh
cargo run --example demo
```

## Components

- [x] Button (solid, bordered, flat, ghost · default, primary, danger · sm, md, lg)
- [x] Input (flat, bordered, faded, underlined · sm, md, lg · label, description, error)
- [ ] Checkbox
- [ ] Switch
- [ ] Card
- [ ] Badge
- [ ] Tooltip
- [ ] Modal

Design inspired by HeroUI (MIT). Not affiliated with HeroUI.

## License

Licensed under either of [Apache License 2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT) at your option.
