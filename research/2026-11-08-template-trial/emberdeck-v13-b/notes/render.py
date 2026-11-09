"""Render notes/src/** into docs/**, replacing {{key}} with the UUID from notes/ids.json."""
import json, pathlib, re, sys
root = pathlib.Path(__file__).resolve().parent
ids = json.loads((root / "ids.json").read_text())
src, out = root / "src", root.parent / "docs"
used = set()
for f in src.rglob("*.md"):
    text = f.read_text()
    def sub(m):
        k = m.group(1)
        if k not in ids:
            sys.exit(f"unknown key {k} in {f}")
        used.add(k)
        return ids[k]
    text = re.sub(r"\{\{([a-z0-9-]+)\}\}", sub, text)
    dst = out / f.relative_to(src)
    dst.parent.mkdir(parents=True, exist_ok=True)
    dst.write_text(text)
unused = set(ids) - used
print("rendered; unused keys:", sorted(unused) or "none")
