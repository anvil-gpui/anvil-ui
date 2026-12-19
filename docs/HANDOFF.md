# Handoff

Where things stand, for whoever picks this up next. Update at the end of every working session.

_Last updated: 2026-12-19_

## State

- **Library** (`anvil-ui`, this repo): 75 components. The demo (`cargo run --example demo`)
  has a tab per batch; batch 5 is "App shell" (`docs/demo-shell.png`), batch 6 "Site", batch 7 "Tools", batch 8 "Planning", batch 9 "Studio".
- **Site** (`anvil-ui-site`, sibling checkout): GitHub Pages at https://anvil-gpui.github.io/anvil-ui-site/, lists 75 components.
  Source in its `scroll-story/` folder; the repo root is build output (see DECISIONS 2026-12-19).
- Nothing published to crates.io yet; install is via git dependency.

## After every batch

Run `python scripts/gen_llms.py` (set `PYTHONUTF8=1` on Windows). It rewrites `llms.txt`, `llms-full.txt`,
`mcp/components.json`, the site's copies of the llms files and its `scroll-story/public/components.json`.
Then, in `anvil-ui-site/scroll-story`: add a thumbnail per new component in `src/previews.ts`, run `npm run ship`, and commit.
New modules need a `//!` summary line.

## Open checks

- Dropzone: dropping files from Explorer and the file picker are untested by hand (needs a real OS drag).
- Terminal: stick-to-bottom while scrolled up is untested by hand (the demo log is static).
- Batch 9: seen on screen in dark and light, interactions covered by simulated input. Not tried on macOS or Linux,
  or with a real trackpad (Chat scrolling, Node graph zoom).

## Next up

- More flagship candidates: none queued.
- On hold (user, 2026-12-17): shadcn/ui port with a site section; see DECISIONS.
- Month view clips pills when a cell is under ~54px tall; `max_pills` is a fixed cap, not measured.
  Day numbers in cells with events sit a few px higher than in empty cells.
- Gantt: dragging past the task range clips instead of extending it.
- Node graph: no multi-select, minimap or re-wiring by dragging an existing edge; nodes don't come to front on click.
- Chat renders every message each frame; needs virtualising for very long threads.
- Hotkey recorder: no chords ("ctrl-k ctrl-s") and no modifier-only shortcuts.
- Input adornments are text only (no icon/element slot).
- NavigationMenu `active` is builder-only (no setter yet).
- Rich text editor is deferred as its own project (see DECISIONS).
- Custom domain for the site (swap canonical/og URLs in the site's `scroll-story/index.html`, add `CNAME` at the root).
- Clippy is now installed: 10 older lint warnings remain in pre-batch-5 files (style only).
- Harvest `ponytail:` comments (70 or so) into a known-limits list before 0.1 on crates.io.

## How to work here

- Screenshots: `docs/` PNGs are the window client area at 125% scaling; the site uses JPEG copies in `assets/img/`.
  Capture with Win32 `PrintWindow` (flag 3) on the demo's window, not a screen grab: it ignores windows on top.
- Python edits on Windows: set `PYTHONUTF8=1`, or files with non-ASCII glyphs get truncated.
- Rust lives at `~/.cargo/bin` (not on the Bash PATH by default).
- Test interactions with GPUI's own harness (`#[gpui::test]`, `simulate_click`, `simulate_keystrokes`, `debug_bounds`),
  see any `ui_tests` module. Never SendKeys: keystrokes land in whatever window is in front.
- Still look at every example, in light theme too: the tests missed a misplaced spotlight that one screenshot showed.
- `cx.notify()` is ignored while GPUI is drawing (canvas prepaint). Wrap it in `cx.defer`, see `tour.rs`.
- Each component is one file plus one example: `cargo run --example <name>`.
- Org repo actions go through the local `gh` CLI; the GitHub MCP connector gets a 403 on the org.
