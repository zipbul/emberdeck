"""Round 4 required run. Usage: python3 -I r4sim.py <scratch dir>
Per single edit on the 16-document bundle: invalidated claims / documents not buildable, under
 (a) Fable r3: own + direct referenced documents + term set; B2 over referenced documents and every term-defining document
 (b) Codex r3: own + direct referenced + direct incoming referrers, closed under outgoing references, + term set;
     B2 over referenced documents and documents holding items that term definitions reference
 (c) Codex r3 without incoming binding
 (d) Fable r3 with B3' instead of term-defining foundations
Own fingerprint everywhere: the file's text minus `status` and `verified` (Open issues included)."""
import hashlib, importlib.util, json, shutil, sys
from pathlib import Path
HERE = Path(__file__).resolve().parent

def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path); mod = importlib.util.module_from_spec(spec); spec.loader.exec_module(mod); return mod

r2 = load("r2sim", HERE / "r2sim.py")
v, t5 = r2.v, r2.t5
sha = lambda x: hashlib.sha256(json.dumps(x, sort_keys=True).encode()).hexdigest()


def view(root):
    docs, items, foot, issues, terms = v.bundle(root)
    own = {p: sha(t5.set_fm(t5.set_fm(t, "verified", None), "status", None)) for p, t in docs.items()}
    out = {p: set(v.facts(p, docs, items, foot, issues, terms)["ref_docs"]) for p in docs}
    inc = {p: {q for q in docs if p in out[q]} for p in docs}
    termset = sha(sorted((label, path, v.term_fp(label, terms, items, foot)) for label, (_, path) in terms.items()))
    holders = {p for _, p in terms.values()}
    term_item_docs = {items[u][0]["doc"] for line, _ in terms.values() for _, _, u in v.LINK.findall(line) if u in items}
    return {"docs": docs, "own": own, "out": out, "inc": inc, "termset": termset, "holders": holders,
            "term_item_docs": term_item_docs, "valid": not v.validate(docs, items)}


def bound(vw, p, design):
    start = {p} | vw["out"][p] | (vw["inc"][p] if design == "b" else set())
    if design in ("b", "c"):
        todo = list(start)
        while todo:
            for q in vw["out"].get(todo.pop(), ()):
                if q not in start:
                    start.add(q); todo.append(q)
    return {"docs": {q: vw["own"][q] for q in sorted(start)}, "terms": vw["termset"]}


def evaluate(vw, entries, design):
    conf = {p: entries[design].get(p) == bound(vw, p, design) for p in vw["docs"]}
    extra = (vw["holders"] if design == "a" else set()) | vw["term_item_docs"]
    deps = {p: vw["out"][p] | (extra - {p}) for p in vw["docs"]}
    gate = vw["valid"]
    if design == "d":                                  # B3': each term holder's entry saw the current term set
        gate = gate and all(entries[design].get(h, {}).get("terms") == vw["termset"] for h in vw["holders"])
    ok = {p: conf[p] and gate for p in vw["docs"]}
    changed = True
    while changed:
        changed = False
        for p in vw["docs"]:
            if ok[p] and any(not ok.get(q, False) for q in deps[p]):
                ok[p], changed = False, True
    return sum(not c for c in conf.values()), sum(not k for k in ok.values())


def table(base, files, title):
    print(f"== {title}")
    print("| One edit | (a) Fable r3 | (b) Codex r3 | (c) Codex r3, no incoming | (d) Fable r3 + B3' |")
    print("|---|---|---|---|---|")
    edits = list(r2.EDITS) + [
        ("non-term edit in a domain document (unreferenced rule)", None),
        ("an Open issues bullet is added to a domain document", lambda r: (r / "docs/a/a.md").write_text((r / "docs/a/a.md").read_text() + "# Open issues\n\n- Undecided point.\n")),
        ("typo in project.md's Purpose-level text (its description)", lambda r: r2.edit(r, "docs/project.md", "description: A shop.", "description: A  shop.")),
    ]
    def add_feature(r):
        text = (r / "docs/c/f4.md").read_text().replace("c4", "c5")
        text = "\n".join(l.replace("0000000000", "0000000009") if l.startswith("- ID:") else l for l in text.split("\n"))
        (r / "docs/c/f5.md").write_text(text)
    edits = [(n, add_feature if n.startswith("a new feature") else a) for n, a in edits]
    for i, (name, apply) in enumerate(edits):
        if apply is None:
            continue
        r = r2.new(base, f"{title[:3]}{i}", files)
        before = view(r)
        entries = {d: {p: bound(before, p, d) for p in before["docs"]} for d in "abcd"}
        assert all(evaluate(before, entries, d) == (0, 0) for d in "abcd")
        apply(r)
        after = view(r)
        print(f"| {name} | " + " | ".join("{}/{}".format(*evaluate(after, entries, d)) for d in "abcd") + " |")


def main():
    base = Path(sys.argv[1]); shutil.rmtree(base, ignore_errors=True); base.mkdir(parents=True)
    files = r2.bundle16()
    table(base, files, "T1. Terms defined in project.md and the three domain documents (cells: invalidated claims / documents not buildable, of 16)")
    everywhere = {p: (t.replace("# Requirements", f"# Terms\n\n- **term {Path(p).parent.name}{Path(p).stem}**: local term.\n\n# Requirements") if "type: Feature" in t else t) for p, t in files.items()}
    table(base, everywhere, "T2. Every document defines a term (all templates have a Terms section)")

if __name__ == "__main__":
    main()
