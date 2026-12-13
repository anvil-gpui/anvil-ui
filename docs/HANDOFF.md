# Handoff

Where things stand, for whoever picks this up next. Update at the end of every working session.

_Last updated: 2026-12-14_

## State

- **Library** (`anvil-ui`, this repo): 56 components. Flagship batch 5 (Sidebar, Menubar, File dropzone,
  Stepper, Sortable list) is integrated, builds clean, tested by hand, **not yet committed**.
- **Site** (`anvil-ui-site`, sibling checkout): GitHub Pages at https://anvil-gpui.github.io/anvil-ui-site/, still lists 51 components.
- Nothing published to crates.io yet; install is via git dependency.

## In progress

Batch 5 wrap-up: commit, demo screenshot in `docs/`, site update (count + showcase).
Not verified: dropping files from Explorer onto the Dropzone (needs a real OS drag); the picker and list were not exercised either.

## Next up

- More flagship candidates: timeline, number input, rating, hover card, navigation menu,
  image cropper, terminal view.
- Rich text editor is deferred as its own project (see DECISIONS).
- Custom domain for the site (swap canonical/og:url in `index.html`, add `CNAME`).
- Clippy is now installed: 10 older lint warnings remain in pre-batch-5 files (style only).
- Harvest `ponytail:` comments (70 or so) into a known-limits list before 0.1 on crates.io.

## How to work here

- Rust lives at `~/.cargo/bin` (not on the Bash PATH by default).
- Each component is one file plus one example: `cargo run --example <name>`.
- Org repo actions go through the local `gh` CLI; the GitHub MCP connector gets a 403 on the org.
