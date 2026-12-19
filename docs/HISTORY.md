# History

What shipped, newest first. Commit hashes are in this repo unless marked _site_.

## 2026-12-19
- Flagship batch 9: Node graph, Chat, Tour, Hotkey recorder, Donut chart (75 total).
  New "Studio" demo tab and `docs/demo-studio.png`.
  Fixed in review: Tour spotlighted the area below its target, had square corners, and kept lighting targets that had
  gone; Node graph fitted to a guessed size on launch; Chat snapped back when scrolling up slowly and left a dead
  typing indicator when stopped before any text; Hotkey recorder kept recording after its clear button was clicked.
- Simulated-input tests, also covering the batch 8 checks left open (Gantt drag, Month view buttons, Tags input
  comma and Backspace, Virtual list arrow keys). All passed without code fixes.
- `gen_llms.py` also writes the site's `scroll-story/public/components.json`, which feeds its component index and counts.
- _site_ New scroll-story site, with metadata, share image and FAQ, opened as a PR to replace the landing page.

## 2026-12-17
- `3b643b3` Flagship batch 8: Month view, Gantt chart, Tags input, Virtual list (70 total), plus Input
  `start_content`/`end_content` text adornments (NumberInput forwards them; the "$" price case works).
  New "Planning" demo tab and `docs/demo-planning.png`.
  Fixed in review: Gantt duplicated the day-count math (now shares `date_range`'s); Tags input showed a nested box
  (inner Input now Underlined); `tags_input` and `virtual_list` key bindings moved into `anvil_ui::init`.
- _site_ `9f346c3` Site updated to 70 components with the Planning tab screenshot.

## 2026-12-16
- `2876401` Flagship batch 7: Image cropper, Terminal view, JSON viewer, Segmented control, Time picker (66 total).
  New "Tools" demo tab and `docs/demo-tools.png`.
  Fixed in review: Time picker ignored all keys (handlers were not on the focused element);
  Terminal dropped ANSI escapes split across two pushes (now carried over, with a test).
- Terminal: malformed or overlong escape sequences are now dropped instead of buffered without limit (security review).
- _site_ `6197f28` Site updated to 66 components with the Tools tab screenshot.

## 2026-12-15
- `564a2b0` Flagship batch 6: Timeline, Number input, Rating, Hover card, Navigation menu (61 total).
  New "Site" demo tab; all five checked by hand in the demo (hover, click, arrow keys, Escape).
- Hover card example and demo: text column now shrinks so the bio wraps inside the card.
- _site_ `36be563` Site updated to 61 components with the Site tab screenshot (`docs/demo-site.png`).

## 2026-12-14
- AI agent support: `llms.txt`, `llms-full.txt`, `anvil-ui-mcp` server, generator script; `//!` docs on every module; site serves both files.
- `e9e9024` Flagship batch 5: Sidebar, Menubar, File dropzone, Stepper, Sortable list (56 total).
  Menubar shares `level`/`item_mut`/`BoundsMap` with Context menu. Sortable's drop math is a tested `drop_target` fn.
- Clippy installed and run for the first time; new files are clean.
- Added HANDOFF, DECISIONS and HISTORY docs.
- _site_ Site updated to 56 components with the app shell screenshot.

## 2026-12-13
- `d1d8a69` Flagship batch 4: Markdown, Diff view, Scheduler, Heatmap, OTP input (51 total).
- `3021116` Flagship batch 3: Context menu, Multi-select, Date range picker, Code block, Carousel.
- `2b4274f` Flagship batch 2: Data grid, Sonner toast stack, Kanban, Tree view, Charts.
- `fbecd5d` Flagship batch 1: Command palette, Autocomplete, Resizable panels, Color picker.
- `2e93a93` Basic set finished (32): Textarea, DatePicker, Table, Listbox, Pagination, Popover, Drawer, Alert, Breadcrumbs, Chip, Kbd, Link, Skeleton.
- `8ef479d` Select, Dropdown, Radio, Slider, Tabs, Accordion, Progress, Spinner, Toast, Avatar, Divider.
- `51451cb` Checkbox, Switch, Card, Badge, Tooltip, Modal.
- `8034740` Input.
- `68d7689` Initial commit: Theme and Button on GPUI 0.3.
- _site_ Landing page launched on GitHub Pages; updated after each batch (latest `c27f597`).
