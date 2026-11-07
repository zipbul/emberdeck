#!/usr/bin/env python3
"""Expand authoring placeholders into v7 ID lines and references.
usage: expand_refs.py TEMPLATE OUT KEYS.tsv
  @@ID:K@@          -> <a name="U"></a>U
  @@K@@             -> [U](#U)            (K owned by OUT)
  @@K|path@@        -> [U](path#U)        (K owned by another doc, path relative to OUT)
KEYS.tsv: `K<TAB>U` lines. Prints counts of expanded IDs and references."""
import re, sys
from pathlib import Path
tpl, out, keys = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3])
K = dict(l.split("\t") for l in keys.read_text().split("\n") if l.strip())
n = {"id": 0, "same": 0, "cross": 0}
def sub(m):
    body = m.group(1)
    if body.startswith("ID:"):
        u = K[body[3:]]; n["id"] += 1
        return f'<a name="{u}"></a>{u}'
    k, _, path = body.partition("|")
    u = K[k]
    n["cross" if path else "same"] += 1
    return f"[{u}]({path}#{u})"
text = re.sub(r"@@([^@]+)@@", sub, tpl.read_text())
assert "@@" not in text
out.write_text(text); print(n)
