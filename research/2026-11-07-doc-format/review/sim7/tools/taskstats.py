#!/usr/bin/env python3
"""Per-commit bundle statistics and per-task deltas.
usage: taskstats.py REPO   (reads docs/ at every commit on HEAD's first-parent chain)

Per commit: lines, items, examples, open issues, terms, references.
Per task (commit vs parent): items added / removed / edited (same ID, changed text; link paths are
normalised so a pure move is not an edit), references added / removed (keyed by owning context and
target UUID, paths ignored), terms added / removed (keyed by doc and name), open issues and examples added / removed.
"""
import collections
import re
import subprocess
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from check import load, REF  # noqa: E402

UUIDP = r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}"


def snapshot(repo, rev):
    tmp = Path(tempfile.mkdtemp())
    tar = subprocess.run(["git", "-C", repo, "archive", rev, "docs"], capture_output=True, check=True).stdout
    subprocess.run(["tar", "-x", "-C", str(tmp)], input=tar, check=True)
    root = tmp / "docs"
    docs = load(root)
    items, refs, terms, issues, examples = {}, collections.Counter(), set(), set(), set()
    lines = sum(d.nlines for d in docs.values())
    log_lines = (root / "log.md").read_text().count("\n") + 1
    idx_lines = (root / "index.md").read_text().count("\n") + 1
    for d in docs.values():
        name = Path(d.rel).stem
        ctx = f"{name}:purpose"
        for i, text, sec in d.prose:
            m = re.match(rf'^- ID: <a name="({UUIDP})"', text)
            if text.startswith("# "):
                ctx = f"{name}:{sec}"
            if text.startswith("## "):
                ctx = f"{name}:{sec}:{text[3:]}"
            if m:
                ctx = m.group(1)
            if sec == "Open issues" and text.startswith("- "):
                norm = re.sub(r"\]\([^)#]*#", "](#", text)
                issues.add((name, norm))
                c = f"{name}:issue:{len(issues)}"
                for u in REF.findall(text):
                    refs[(f"{name}:issue:{text[:40]}", u[0])] += 1
                continue
            for u in REF.findall(text):
                if not text.startswith("- ID: "):
                    refs[(ctx, u[0])] += 1
        for it in d.items:
            body = " | ".join(f"{k}: {v}" for k, v in it["fields"].items() if k != "ID")
            items[it["id"]] = (it["kind"], it["title"], re.sub(r"\]\([^)#]*#", "](#", body), name)
        for names, _, line in d.terms:
            terms.add((name, line))
        for ex in d.examples:
            examples.add((name, ex["title"]))
    return dict(lines=lines, log=log_lines, index=idx_lines, docs=len(docs), items=items, refs=refs,
                terms=terms, issues=issues, examples=examples)


def summary(s):
    req = sum(1 for v in s["items"].values() if v[0] == "requirement")
    return (f"docs {s['docs']}, concept-doc lines {s['lines']}, index {s['index']}, log {s['log']}, "
            f"requirements {req}, decisions {len(s['items']) - req}, examples {len(s['examples'])}, "
            f"open issues {len(s['issues'])}, term bullets {len(s['terms'])}, references {sum(s['refs'].values())}")


def main():
    repo = sys.argv[1]
    revs = subprocess.run(["git", "-C", repo, "rev-list", "--reverse", "--first-parent", "HEAD"],
                          capture_output=True, text=True, check=True).stdout.split()
    prev = None
    for rev in revs:
        msg = subprocess.run(["git", "-C", repo, "log", "-1", "--format=%s", rev],
                             capture_output=True, text=True).stdout.strip()
        s = snapshot(repo, rev)
        print(f"== {rev[:7]} {msg}\n   {summary(s)}")
        if prev:
            a, b = prev["items"], s["items"]
            added = [k for k in b if k not in a]
            removed = [k for k in a if k not in b]
            edited = [k for k in b if k in a and (a[k][1], a[k][2]) != (b[k][1], b[k][2])]
            ra, rb = prev["refs"], s["refs"]
            radd = sum((rb - ra).values())
            rrem = sum((ra - rb).values())
            print(f"   items +{len(added)} -{len(removed)} ~{len(edited)}; references +{radd} -{rrem}; "
                  f"terms +{len(s['terms'] - prev['terms'])} -{len(prev['terms'] - s['terms'])}; "
                  f"open issues +{len(s['issues'] - prev['issues'])} -{len(prev['issues'] - s['issues'])}; "
                  f"examples +{len(s['examples'] - prev['examples'])} -{len(prev['examples'] - s['examples'])}")
            for k in added:
                print(f"     + {b[k][0]} {k[:8]} {b[k][3]}: {b[k][1]}")
            for k in removed:
                print(f"     - {a[k][0]} {k[:8]} {a[k][3]}: {a[k][1]}")
            for k in edited:
                print(f"     ~ {b[k][0]} {k[:8]} {b[k][3]}: {b[k][1]}" + (f"  (was: {a[k][1]})" if a[k][1] != b[k][1] else ""))
        prev = s


if __name__ == "__main__":
    main()
