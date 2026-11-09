"""Rewrite the path of every [text](path#{{key}}) link in src/ to point at the document that holds {{key}}'s anchor."""
import pathlib, re, os
src = pathlib.Path(__file__).resolve().parent / "src"
home, title = {}, {}
for p in src.rglob("*.md"):
    for k, t in re.findall(r'<a name="\{\{([a-z0-9-]+)\}\}"></a>(.+)', p.read_text()):
        assert k not in home, k
        home[k], title[k] = p, t.strip()
for p in src.rglob("*.md"):
    if p.name == "log.md":
        continue
    t = p.read_text()
    def fix(m):
        text, k = m.group(1), m.group(2)
        if k not in home:
            raise SystemExit(f"{p.name}: no anchor for {k}")
        target = home[k]
        path = "" if target == p else os.path.relpath(target, p.parent)
        return f"[{title[k]}]({path}#{{{{{k}}}}})"
    t2 = re.sub(r"\[([^\]]+)\]\([^)#]*#\{\{([a-z0-9-]+)\}\}\)", fix, t)
    if t2 != t:
        p.write_text(t2)
print("links fixed")
