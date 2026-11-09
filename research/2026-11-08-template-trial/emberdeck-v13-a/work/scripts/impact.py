"""Change impact (v14 Checks): list items and use cases in work/src that reference any of the given slugs."""
import os, re, sys
changed = set(sys.argv[1:])
SRC = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "src")
for dp, _, fs in os.walk(SRC):
    for f in sorted(fs):
        rel = os.path.relpath(os.path.join(dp, f), SRC)
        if rel == "log.md":
            continue
        section, unit, hits = None, None, {}
        for ln in open(os.path.join(dp, f), encoding="utf-8"):
            if ln.startswith("# "):
                section, unit = ln[2:].strip(), None
                continue
            m = re.match(r"^## (?:\{\{id:([a-z0-9-]+)\}\})?(.+)$", ln)
            if m:
                unit = m.group(1) or ("use case: " + m.group(2).strip())
                continue
            if section == "Open issues":
                unit = "open issues"
            for r in re.findall(r"\{\{ref:([a-z0-9-]+)\}\}", ln):
                if r in changed and unit and unit not in changed:
                    hits.setdefault(unit, set()).add(r)
        for u, rs in hits.items():
            print(f"{rel:26} {u:45} <- {sorted(rs)}")
