#!/usr/bin/env python3
"""Mechanically convert the v5 sim5 bundle to proposal v7, in place.

usage: convert7.py DOCS_DIR

Only the mechanical part of v7 is done here. Judgment calls (rule 6 public interface, rule 7 security and
compatibility placement, Terms scope) are left to the simulation author.

- `- ID: <uuid>` becomes `- ID: <a name="<uuid>"></a><uuid>` (rule 1).
- `[<uuid>](/x.md)` becomes `[<uuid>](#<uuid>)` in the owning doc, else `[<uuid>](<relative>#<uuid>)` (rule 2).
- Other `/`-rooted doc links become relative.
- `Illustrates: ...` paragraphs become `- Illustrates: ...` bullets.
- `# Open questions` becomes `# Open issues`; a bullet `- <refs>: <text>` becomes `- <text> Affects: <refs>`.
"""
import os
import re
import sys
from pathlib import Path

UUID = r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}"
ID_LINE = re.compile(rf"^- ID: ({UUID})$", re.M)
UUID_LINK = re.compile(rf"\[({UUID})\]\((/[^)\s]+)\)")
ROOT_LINK = re.compile(r"\[([^\]]+)\]\((/[^)\s#]+)(#[^)\s]*)?\)")
OQ_BULLET = re.compile(rf"^- ((?:\[{UUID}\]\([^)]*\)(?:, )?)+): (.*)$")


def rel(from_doc: Path, target: str, root: Path) -> str:
    return os.path.relpath(root / target.lstrip("/"), from_doc.parent).replace(os.sep, "/")


def convert(path: Path, root: Path) -> None:
    text = path.read_text()
    me = "/" + path.relative_to(root).as_posix()
    text = ID_LINE.sub(lambda m: f'- ID: <a name="{m[1]}"></a>{m[1]}', text)
    text = UUID_LINK.sub(
        lambda m: f"[{m[1]}](#{m[1]})" if m[2] == me else f"[{m[1]}]({rel(path, m[2], root)}#{m[1]})", text)
    text = ROOT_LINK.sub(lambda m: f"[{m[1]}]({rel(path, m[2], root)}{m[3] or ''})", text)
    text = re.sub(r"^Illustrates: ", "- Illustrates: ", text, flags=re.M)
    out, in_oq = [], False
    for line in text.split("\n"):
        if line.startswith("# "):
            in_oq = line == "# Open questions"
            if in_oq:
                line = "# Open issues"
        elif in_oq and (m := OQ_BULLET.match(line)):
            line = f"- {m[2]} Affects: {m[1]}"
        out.append(line)
    path.write_text("\n".join(out))


def main() -> None:
    root = Path(sys.argv[1]).resolve()
    for p in sorted(root.rglob("*.md")):
        convert(p, root)


if __name__ == "__main__":
    main()
