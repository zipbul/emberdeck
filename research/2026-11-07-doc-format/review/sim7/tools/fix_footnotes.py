#!/usr/bin/env python3
"""v7 rule 8: rewrite every footnote definition as `[^id]: <sources[].title> <sources[].resource>`.
usage: fix_footnotes.py DOCS_DIR   (prints one line per rewritten definition)"""
import re, sys
from pathlib import Path
import yaml
root = Path(sys.argv[1]); n = 0
for p in sorted(root.rglob("*.md")):
    t = p.read_text()
    m = re.match(r"^---\n(.*?)\n---\n", t, re.S)
    if not m:
        continue
    srcs = {s["id"]: s for s in (yaml.safe_load(m.group(1)).get("sources") or [])}
    def fix(mm):
        global n
        s = srcs.get(mm.group(1))
        if s is None:
            return mm.group(0)
        new = f"[^{mm.group(1)}]: {s['title']} {s['resource']}"
        if new != mm.group(0):
            n += 1; print(p.relative_to(root), mm.group(1))
        return new
    p.write_text(re.sub(r"^\[\^([^\]]+)\]: .*$", fix, t, flags=re.M))
print(n, "footnote definitions rewritten")
