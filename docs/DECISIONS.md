# Decisions

One entry per decision, newest first. Never rewrite an old entry: add a new one that supersedes it.

## 2026-12-19: Interactions are tested with GPUI's harness
`gpui` with `test-support` is now a dev-dependency, so clicks, keys, drags and scrolling run off screen in
`cargo test --lib`. It replaces driving a real window with OS keystrokes, which leaked into other apps.

## 2026-12-19: Flagship batch 9 picks
Node graph (React Flow), Chat (assistant-ui), Tour (driver.js), Hotkey recorder (react-hotkeys-hook recorder),
Donut chart (shadcn charts). Chosen for AI and creative tools, the apps people build with GPUI. Chat only shows a
thread: the host owns the model call and streams text in. `Role` and `Message` stay under `chat::`, and `Node` and
`Edge` under `node_graph::`, because the names are too general for the crate root.

## 2026-12-19: Scroll-story site replaces the first landing page
The user built a new site where scrolling writes a real `main.rs` and the app assembles beside it. Source is in
`anvil-ui-site/scroll-story` (Vite + TypeScript); the built files are committed at that repo's root because Pages
serves it without a build step. Component data and counts come from `gen_llms.py`, so nothing is counted by hand.

## 2026-12-17: shadcn/ui port on hold
Idea from the user: port shadcn/ui to GPUI with its own section on the site. On hold, nothing built. Two shapes were
weighed: a `Theme::shadcn()` preset (zinc palette, smaller radii) that restyles every existing component, cheap and
one codebase; or a separate shadcn-API component set, much bigger and prone to drift. The preset was the recommended
first step. Other GPUI libraries (Longbridge gpui-component, which is already shadcn-styled, and newer ones) cover
much of that ground, so a port would need a clear angle to stand apart.

## 2026-12-17: Flagship batch 8 picks
Month view (FullCalendar), Gantt chart (frappe-gantt), Tags input (Mantine), Virtual list (TanStack Virtual): the four
ideas queued in HANDOFF, plus Input prefix/suffix text slots. `MonthView` is not called `Calendar` because the date
picker already exports that name. VirtualList builds on GPUI's `uniform_list` (fixed row height). Adornments are text
only for now; an element slot would need a render closure.

## 2026-12-16: Flagship batch 7 picks
Image cropper (react-easy-crop), Terminal view (xterm.js as an output pane), JSON viewer (react-json-view),
Segmented control (Mantine), Time picker (HeroUI TimeInput + Mantine). The last two roadmap candidates plus three gaps:
data inspection, toolbar toggles, time entry. Terminal is read-only (no PTY). The JSON viewer has its own small
parser so the library stays free of serde_json. The monospace font const now lives in `code_block` and is shared.

## 2026-12-15: Flagship batch 6 picks
Timeline (Mantine), Number input (HeroUI/Mantine), Rating (Mantine), Hover card (Radix), Navigation menu (Radix).
The five smallest left on the candidate list; image cropper and terminal view are bigger and wait.
NumberInput wraps an `Input` entity instead of re-implementing editing; HoverCard reuses `popover::Placement`.

## 2026-12-14: Flagship batch 5 picks
Sidebar (shadcn), Menubar (Radix), File dropzone (react-dropzone), Stepper (Mantine), Sortable list (dnd-kit).
Chosen as the app-shell and form pieces still missing after batch 4. Menubar reuses `context_menu`; Sortable reuses the Kanban drag pattern.

## 2026-12-14: Own MCP server instead of mcpdoc; docs generated from source
Agents get `llms.txt`, `llms-full.txt` and an `anvil-ui-mcp` stdio server (workspace crate `mcp/`, serde_json only).
mcpdoc (the usual llms.txt-over-MCP bridge) was archived in Sep 2026, and a server with the docs compiled in
works offline and always matches the built version. All three outputs come from `scripts/gen_llms.py`, which reads
each module's `//!` line, public items with their `///` docs, and its example. No hand-written API docs to drift.

## 2026-12-14: Builders' own checks are not trusted
Three builders said clippy came back clean when it was not installed. The integrator re-runs build, clippy and tests,
then checks each example by hand before calling a batch done.

## 2026-12-14: Keep handoff, decisions and history docs
`docs/HANDOFF.md`, `docs/DECISIONS.md`, `docs/HISTORY.md`, updated with every batch.

## 2026-12-13: Rich text editor deferred
Too large for a batch; it gets its own project later.

## 2026-12-13: Parallel builds, one file per agent
Components are built by parallel agents, each owning `src/<name>.rs` + `examples/<name>.rs`, then reviewed and integrated in one place.
Module stubs go into `src/lib.rs` up front so agents never edit shared files. About 5 at a time: cargo builds share one target lock and the machine has 16 GB RAM.

## 2026-12-13: Basic components first, then flagship tier
Port the whole basic HeroUI-style set before richer "flagship" ports of popular React components (cmdk, TanStack Table, Sonner, ...).

## 2026-12-13: Crate name `anvil-ui`, GPUI 0.3 from crates.io
`anvil` is taken on crates.io. App startup comes from the separate `gpui_platform` crate (dev-dependency for examples).

## 2026-12-13: Design follows HeroUI
Theme tokens and variants follow HeroUI (MIT), not affiliated. Goal: beat existing GPUI component libraries on design quality while GPUI is young.

## 2026-12-13: Site on GitHub Pages for now
Custom domain later.
