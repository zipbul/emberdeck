"""Round 5 runs. Usage: python3 -I r5sim.py <scratch dir>
(c) transitive outgoing binding, no incoming; (d) direct outgoing binding. Both: B3' gate, B2 greatest fixed point."""
import importlib.util, re, shutil, sys
from pathlib import Path
HERE = Path(__file__).resolve().parent

def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path); mod = importlib.util.module_from_spec(spec); spec.loader.exec_module(mod); return mod

r4 = load("r4sim", HERE / "r4sim.py")
r2, v = r4.r2, r4.v


def evaluate(vw, entries, design):
    conf = {p: entries.get(p) == r4.bound(vw, p, design) for p in vw["docs"]}
    gate = vw["valid"] and all(entries.get(h, {}).get("terms") == vw["termset"] for h in vw["holders"])
    ok = {p: conf[p] and gate for p in vw["docs"]}
    changed = True
    while changed:
        changed = False
        for p in vw["docs"]:
            if ok[p] and any(not ok.get(q, False) for q in vw["out"][p]):
                ok[p], changed = False, True
    return conf, ok


def item_id(text, title):
    return re.search(r"## " + re.escape(title) + r"\n\n- ID: (\S+)", text).group(1)


def deep_bundle():
    f = r2.bundle16()
    def link(src, title, target_file, rel):
        nonlocal f
        ref = f"[{title}]({rel}#{item_id(f[target_file], title)})"
        f[src] = f[src].replace("- Rationale: Carries out ", f"- Rationale: Carries out {ref} and ", 1) if "Rationale" in f[src] else f[src]
    def rule_link(src, title, target_file, rel):
        nonlocal f
        ref = f"[{title}]({rel}#{item_id(f[target_file], title)})"
        f[src] = f[src].replace("- Source: internal", f"- Source: internal, see {ref}", 1)
    link("docs/a/f1.md", "Requirement a21", "docs/a/f2.md", "f2.md")       # a/f1 -> a/f2 -> a/f3 -> a.md -> b.md -> c.md
    link("docs/a/f2.md", "Requirement a31", "docs/a/f3.md", "f3.md")
    rule_link("docs/a/a.md", "Rule b1", "docs/b/b.md", "../b/b.md")
    rule_link("docs/b/b.md", "Rule c1", "docs/c/c.md", "../c/c.md")
    link("docs/c/f1.md", "Requirement c21", "docs/c/f2.md", "f2.md")       # cycle c/f1 <-> c/f2
    link("docs/c/f2.md", "Requirement c11", "docs/c/f1.md", "f1.md")
    return f


EDITS = [
    ("typo in a/f1 (top of the chain)", "docs/a/f1.md", "MUST do a11.", "MUST do a11 ."),
    ("typo in a/f3 (referenced by a/f2, which a/f1 references)", "docs/a/f3.md", "MUST do a31.", "MUST do a31 ."),
    ("a rule of c.md changes (end of the chain a -> b -> c)", "docs/c/c.md", "Statement c1.", "Statement c1, changed."),
    ("a rule of b.md changes (middle)", "docs/b/b.md", "Statement b3.", "Statement b3, changed."),
    ("typo in c/f1 (member of the cycle)", "docs/c/f1.md", "MUST do c11.", "MUST do c11 ."),
    ("a project rule changes", "docs/project.md", "Project statement 1.", "Project statement 1, changed."),
    ("a term definition changes", "docs/a/a.md", "definition of a.", "new definition of a."),
]


def main():
    base = Path(sys.argv[1]); shutil.rmtree(base, ignore_errors=True); base.mkdir(parents=True)
    files = deep_bundle()
    print("== b. 16 documents with chains a/f1 -> a/f2 -> a/f3 -> a.md -> b.md -> c.md and a cycle c/f1 <-> c/f2")
    print("| One edit | (c) transitive: invalidated / not buildable | (d) direct: invalidated / not buildable |")
    print("|---|---|---|")
    for i, (name, path, old, new) in enumerate(EDITS):
        r = r2.new(base, f"b{i}", files)
        before = r4.view(r)
        assert before["valid"], v.validate(*v.bundle(r)[:2])
        cells = []
        r2.edit(r, path, old, new)
        after = r4.view(r)
        for d in "cd":
            entries = {p: r4.bound(before, p, d) for p in before["docs"]}
            conf, ok = evaluate(after, entries, d)
            cells.append(f"{sum(not x for x in conf.values())} / {sum(not x for x in ok.values())}")
        print(f"| {name} | {cells[0]} | {cells[1]} |")

    print("== c. The cycle under transitive binding and the greatest fixed point")
    r = r2.new(base, "cycle", files)
    entries = {p: r4.bound(r4.view(r), p, "c") for p in r4.view(r)["docs"]}
    F1, F2 = "docs/c/f1.md", "docs/c/f2.md"
    show = lambda label: print(f"  {label}: " + ", ".join(f"{p[5:-3]} confirmed={c[p]} buildable={k[p]}" for c, k in [evaluate(r4.view(r), entries, 'c')] for p in (F1, F2)))
    show("all confirmed")
    r2.edit(r, F1, "MUST do c11.", "MUST do c11 .")
    show("c/f1 edited")
    entries[F1] = r4.bound(r4.view(r), F1, "c")
    show("c/f1 confirmed again")
    entries[F2] = r4.bound(r4.view(r), F2, "c")
    show("c/f2 confirmed again")

    print("== Last call. A link to another document without `#<uuid>` (format v15: a step may run another use case and link its document)")
    A, B = "docs/a/f1.md", "docs/b/f1.md"
    plain = dict(r2.bundle16())
    plain[A] += "\n# Use cases\n\n## Do the thing\n\n- Actor: user\n\n1. The user runs [the other flow](../b/f1.md).\n"
    r = r2.new(base, "plain", plain)
    before = r4.view(r)
    print("  b/f1 is a dependency of a/f1 in the fingerprint model:", B in before["out"][A])
    r2.edit(r, B, "MUST do b11.", "MUST do something else entirely.")
    for d, label in (("c", "transitive"), ("d", "direct")):
        entries = {p: r4.bound(before, p, d) for p in before["docs"]}
        entries[B] = r4.bound(r4.view(r), B, d)
        conf, ok = evaluate(r4.view(r), entries, d)
        print(f"  {label}: after b/f1 changed and was confirmed again, a/f1 confirmed={conf[A]} buildable={ok[A]}")

if __name__ == "__main__":
    main()
