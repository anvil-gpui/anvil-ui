# Handoff

Where things stand, for whoever picks this up next. Update at the end of every working session.

_Last updated: 2026-12-15_

## State

- **Library** (`anvil-ui`, this repo): 61 components. The demo (`cargo run --example demo`)
  has a tab per batch; batch 5 is "App shell" (`docs/demo-shell.png`), batch 6 is "Site".
- **Site** (`anvil-ui-site`, sibling checkout): GitHub Pages at https://anvil-gpui.github.io/anvil-ui-site/, lists 56 components.
  The flagship showcase shows boards, planner and app shell (the content screenshot was swapped out).
- Nothing published to crates.io yet; install is via git dependency.

## After every batch

Run `python scripts/gen_llms.py` (set `PYTHONUTF8=1` on Windows). It rewrites `llms.txt`, `llms-full.txt`,
`mcp/components.json` and the site's copies of the llms files. New modules need a `//!` summary line.

## Open checks

- Dropzone: dropping files from Explorer and the file picker are untested by hand (needs a real OS drag).
- Site (anvil-ui-site) still says 56 components; it needs batch 6 and a "Site" tab screenshot.
  The generator already rewrote the site's llms copies.

## Next up

- More flagship candidates: image cropper, terminal view.
- Input has no prefix/suffix slot; NumberInput's "$" price case waits on it.
- NavigationMenu `active` is builder-only (no setter yet).
- Rich text editor is deferred as its own project (see DECISIONS).
- Custom domain for the site (swap canonical/og:url in `index.html`, add `CNAME`).
- Clippy is now installed: 10 older lint warnings remain in pre-batch-5 files (style only).
- Harvest `ponytail:` comments (70 or so) into a known-limits list before 0.1 on crates.io.

## How to work here

- Screenshots: `docs/` PNGs are the window client area at 125% scaling; the site uses JPEG copies in `assets/img/`.
- Python edits on Windows: set `PYTHONUTF8=1`, or files with non-ASCII glyphs get truncated.
- Rust lives at `~/.cargo/bin` (not on the Bash PATH by default).
- Each component is one file plus one example: `cargo run --example <name>`.
- Org repo actions go through the local `gh` CLI; the GitHub MCP connector gets a 403 on the org.
