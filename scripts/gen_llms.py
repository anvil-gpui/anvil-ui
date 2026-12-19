"""Generate llms.txt, llms-full.txt and mcp/components.json from src/ and examples/.

Run from the repo root after adding or changing components:  python scripts/gen_llms.py
"""

import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RAW = "https://raw.githubusercontent.com/anvil-gpui/anvil-ui/main"
PUB = re.compile(r"^\s*pub (fn|struct|enum|type|trait|const) ")


def read(p: Path) -> str:
    return p.read_text(encoding="utf-8")


def api(src: str) -> str:
    """Public items with their /// docs: full bodies for structs/enums, signatures for fns."""
    lines, out, docs, impl = src.splitlines(), [], [], None
    i = 0
    while i < len(lines):
        line, s = lines[i], lines[i].strip()
        if line.startswith("#[cfg(test)]"):
            break
        if line.startswith("impl"):
            impl, docs = line.rstrip(" {"), []
        elif s.startswith("///"):
            docs.append(line)
        elif PUB.match(line):
            if line.startswith("    "):
                if impl and impl != "printed":  # method: show which impl it belongs to, once
                    out.append(f"{impl}:")
                    impl = "printed"
            else:
                impl = None
            block = [line]
            kind = PUB.match(line).group(1)
            if kind in ("struct", "enum") and line.rstrip().endswith("{"):
                indent = len(line) - len(line.lstrip())
                while not (lines[i].strip() == "}" and len(lines[i]) - len(lines[i].lstrip()) == indent):
                    i += 1
                    block.append(lines[i])
                if kind == "struct":  # private fields are noise to a caller
                    body, pend = [], []
                    for b in block[1:-1]:
                        t = b.strip()
                        if t.startswith("///"):
                            pend.append(b)
                        else:
                            body += pend + [b] if t.startswith("pub ") else []
                            pend = []
                    block = [block[0], *body, block[-1]] if body else [block[0].rstrip(" {") + " { /* private */ }"]
            else:  # signature only, up to the body
                while not re.search(r"[{;]\s*$", lines[i]):
                    i += 1
                    block.append(lines[i])
                block[-1] = re.sub(r"\s*\{\s*$", ";", block[-1])
            out += docs + block
            docs = []
        elif s and not s.startswith(("#[", "//")):
            docs = []
        i += 1
    return "\n".join(out)


def kind(src: str) -> str:
    if re.search(r"impl\s+Render\s+for", src):
        return "entity: create with cx.new(...), keep the Entity in your view, subscribe to its events"
    if re.search(r"impl\s+RenderOnce\s+for", src):
        return "element: build it inline in render(); state lives in your view"
    return "helpers"


def main() -> None:
    comps = []
    for f in sorted((ROOT / "src").glob("*.rs")):
        name = f.stem
        if name == "lib":
            continue
        src = read(f)
        summary = " ".join(l[3:].strip() for l in src.splitlines() if l.startswith("//!"))
        ex = ROOT / "examples" / f"{name}.rs"
        comps.append({
            "name": name,
            "summary": summary,
            "kind": kind(src),
            "api": api(src),
            "example": read(ex) if ex.exists() else "",
            "see": "" if ex.exists() else "No standalone example: see the setup snippet at the top and examples/demo.rs (Basics tab).",
        })

    readme = read(ROOT / "README.md")
    usage = readme[readme.index("```toml"):readme.index("![")].strip()
    intro = (
        "# Anvil UI\n\n"
        "> Themed, typed UI components for GPUI (the Rust UI framework behind Zed), version 0.1, "
        f"{len(comps) - 1} components. Builder APIs, HeroUI-inspired design, light and dark themes.\n\n"
        "Key facts for writing code with Anvil UI:\n"
        "- Call `anvil_ui::init(cx)` once at startup (key bindings) and install a theme: `cx.set_global(Theme::dark())`.\n"
        "- Two kinds of component. Elements (Button, Badge, Card, ...) are built inline each render. "
        "Entities (Input, Select, DataGrid, ...) are created once with `cx.new(...)`, stored in your view, "
        "and report changes through `cx.subscribe(&entity, |this, _, event, cx| ...)`.\n"
        "- Every component has a runnable example: `cargo run --example <name>`.\n"
        "- Built on gpui 0.3 from crates.io; app startup uses the `gpui_platform` crate.\n\n"
        f"{usage}\n"
    )

    index = intro + "\n## Components\n\n" + "\n".join(
        f"- [{c['name']}]({RAW}/src/{c['name']}.rs): {c['summary']}"
        + (f" Example: {RAW}/examples/{c['name']}.rs" if c["example"] else "")
        for c in comps
    ) + (
        "\n\n## Optional\n\n"
        f"- [Full API reference]({RAW}/llms-full.txt): every public type and method, one section per component\n"
        f"- [README]({RAW}/README.md)\n"
        f"- [Demo app]({RAW}/examples/demo.rs): all components together\n"
    )
    full = intro + "".join(
        f"\n## {c['name']}\n\n{c['summary']}\n\nKind: {c['kind']}\n\n```rust\n{c['api']}\n```\n"
        + (f"\nExample: {RAW}/examples/{c['name']}.rs\n" if c["example"] else f"\n{c['see']}\n")
        for c in comps
    )
    (ROOT / "llms.txt").write_text(index, encoding="utf-8", newline="\n")
    (ROOT / "llms-full.txt").write_text(full, encoding="utf-8", newline="\n")
    (ROOT / "mcp" / "components.json").write_text(
        json.dumps({"intro": intro, "components": comps}, ensure_ascii=False, indent=1),
        encoding="utf-8", newline="\n",
    )
    site = ROOT.parent / "anvil-ui-site"  # sibling checkout, served at the site root
    if site.is_dir():
        (site / "llms.txt").write_text(index, encoding="utf-8", newline="\n")
        (site / "llms-full.txt").write_text(full, encoding="utf-8", newline="\n")
    public = site / "scroll-story" / "public"  # source of the site's component index and counts
    if public.is_dir():
        index_data = [
            {"name": c["name"], "summary": c["summary"], "kind": c["kind"].split(":")[0], "api": c["api"]}
            for c in comps
            if c["name"] != "theme"
        ]
        (public / "components.json").write_text(
            json.dumps(index_data, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n"
        )
    print(f"{len(comps)} modules -> llms.txt ({len(index)} B), llms-full.txt ({len(full)} B)")


if __name__ == "__main__":
    main()
