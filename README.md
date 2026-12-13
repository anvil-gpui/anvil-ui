# Anvil UI

Beautiful, themeable UI components for [GPUI](https://gpui.rs), the GPU-accelerated Rust UI framework behind Zed.

> Early days. APIs will change.

```toml
[dependencies]
anvil-ui = { git = "https://github.com/anvil-gpui/anvil-ui" }
```

```rust
use anvil_ui::{Button, Input, Theme, button::{Color, Variant}};

anvil_ui::init(cx); // key bindings for Input, Textarea, Command, Autocomplete, Tree, Context menu, Multi-select, OTP input, Menubar and Sortable list
cx.set_global(Theme::dark());

Button::new("save", "Save")
    .color(Color::Primary)
    .variant(Variant::Solid)
    .on_click(|_, _, _| println!("saved"));

// Input is an entity: keep it in your view, read it with `.read(cx).text()`
let email = cx.new(|cx| Input::new(cx).label("Email").placeholder("you@example.com"));
```

![Anvil UI demo](docs/demo.png)
![Anvil UI demo, second page](docs/demo-more.png)
![Anvil UI demo, third page](docs/demo-data.png)
![Anvil UI demo, flagship page](docs/demo-flagship.png)
![Anvil UI demo, boards page](docs/demo-boards.png)
![Anvil UI demo, content page](docs/demo-content.png)
![Anvil UI demo, docs page](docs/demo-docs.png)
![Anvil UI demo, planner page](docs/demo-planner.png)
![Anvil UI demo, app shell page](docs/demo-shell.png)

Run the demo:

```sh
cargo run --example demo
```

## Components

- [x] Button (solid, bordered, flat, ghost · default, primary, danger · sm, md, lg · tooltip)
- [x] Input (flat, bordered, faded, underlined · sm, md, lg · label, description, error)
- [x] Checkbox (default, primary, danger · sm, md, lg)
- [x] Switch (default, primary, danger · sm, md, lg)
- [x] Card (header, body, footer · shadow, bordered)
- [x] Badge (solid, flat, bordered, dot · default, primary, danger · sm, md, lg)
- [x] Tooltip (default, primary, danger)
- [x] Modal (title, body, footer · sm, md, lg)
- [x] Select (flat, bordered, faded, underlined · sm, md, lg)
- [x] Dropdown (items, shortcuts, danger items, separators)
- [x] Radio group (vertical, horizontal · default, primary, danger · sm, md, lg)
- [x] Slider (min, max, step · default, primary, danger · sm, md, lg)
- [x] Tabs (solid, bordered, light, underlined · sm, md, lg · full width)
- [x] Accordion (light, shadow, bordered, splitted)
- [x] Progress (default, primary, danger · sm, md, lg · label, value)
- [x] Spinner (default, primary, danger · sm, md, lg)
- [x] Toast (default, primary, danger · auto-dismiss)
- [x] Avatar and avatar group (initials or image · sm, md, lg · bordered)
- [x] Divider (horizontal, vertical, labelled)
- [x] Textarea (flat, bordered, faded, underlined · sm, md, lg · min and max rows)
- [x] Date picker and calendar (flat, bordered, faded)
- [x] Link (default, primary, danger · sm, md, lg · underline, external)
- [x] Breadcrumbs (light, solid, bordered · collapse with max items)
- [x] Pagination (flat, bordered, light · siblings, boundaries)
- [x] Table (sorting, single selection, striped, empty state)
- [x] Listbox (sections, descriptions, single and multiple selection)
- [x] Alert (flat, solid, bordered, faded · closable)
- [x] Skeleton (pulse, loaded)
- [x] Drawer (left, right, top, bottom · sm, md, lg, full)
- [x] Popover (bottom, top, right)
- [x] Chip (solid, flat, bordered, dot · closable, selectable)
- [x] Kbd (platform-aware key names)

### Flagship

- [x] Command palette (fuzzy search, groups, shortcuts, keyboard navigation), in the style of cmdk
- [x] Autocomplete (match highlighting, keyboard navigation, custom values)
- [x] Resizable panels (nested groups, min and max sizes, double-click reset), in the style of react-resizable-panels
- [x] Color picker (saturation square, hue strip, hex field, swatches), in the style of react-colorful
- [x] Data grid (100k rows virtualised, sorting, multi-select, column resize), in the style of TanStack Table
- [x] Toast stack (stacked cards, hover to expand, actions, loading to success), in the style of Sonner
- [x] Kanban board (native drag and drop between columns), in the style of dnd-kit
- [x] Tree view (virtualised, indent guides, keyboard navigation), in the style of react-arborist
- [x] Charts (line, area, bar · hover tooltip, grow-in animation), in the style of Recharts
- [x] Context menu (right-click, submenus, checkbox items, shortcuts, keyboard navigation), in the style of Radix ContextMenu
- [x] Multi-select (closable chips, creatable options, selection limit, backspace to remove), in the style of react-select
- [x] Date range picker (two months, hover preview, presets, apply and clear), in the style of react-day-picker
- [x] Code block (Rust, TOML, JSON and shell highlighting, line numbers, highlighted lines, copy button), in the style of Shiki
- [x] Carousel (drag to snap, arrows, dots, loop, autoplay, several slides per view), in the style of Embla
- [x] Markdown viewer (headings, lists, task lists, tables, quotes, links, highlighted code), in the style of react-markdown
- [x] Diff viewer (unified and split, collapsed context, changed-span highlight), in the style of react-diff-viewer
- [x] Week scheduler (drag to move, resize and create, overlapping events, now line), in the style of react-big-calendar
- [x] Contribution heatmap (month labels, hover tooltip, legend), in the style of react-activity-calendar
- [x] OTP input (grouped slots, paste, masked, invalid state), in the style of input-otp
- [x] Sidebar (groups, badges, collapsible sub-items, icon rail), in the style of shadcn/ui Sidebar
- [x] Menubar (hover to switch menus, submenus, checkbox items, shortcuts, keyboard navigation), in the style of Radix Menubar
- [x] File dropzone (OS drag and drop, file picker, type and count limits, per-file progress), in the style of react-dropzone
- [x] Stepper (horizontal and vertical, error state, jump back), in the style of Mantine Stepper
- [x] Sortable list (drag handle, drop indicator, alt+arrow reordering, pinned rows), in the style of dnd-kit Sortable

Each component has its own example, named after its file in `src/`: `cargo run --example select`, `cargo run --example toast`, and so on.

Design inspired by HeroUI (MIT). Not affiliated with HeroUI.

## Use with AI agents

Coding agents can learn the whole API without reading the source:

- [`llms.txt`](llms.txt): an index of every component, following the [llms.txt](https://llmstxt.org) convention. It is also served at https://anvil-gpui.github.io/anvil-ui-site/llms.txt.
- [`llms-full.txt`](llms-full.txt): every public type, builder method and event, one section per component.
- An MCP server, `anvil-ui-mcp`, with two tools: `list_components` and `get_component`. The second returns a component's API and its complete example. The docs are compiled in, so it works offline and matches the version you built.

```sh
cargo install --git https://github.com/anvil-gpui/anvil-ui anvil-ui-mcp
claude mcp add anvil-ui -- anvil-ui-mcp            # Claude Code
```

For Cursor, Claude Desktop and other clients, add it to the MCP config:

```json
{ "mcpServers": { "anvil-ui": { "command": "anvil-ui-mcp" } } }
```

After changing components, regenerate all three outputs with `python scripts/gen_llms.py`.

## License

Licensed under either of [Apache License 2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT) at your option.
