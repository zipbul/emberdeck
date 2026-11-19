"""Round 2 runs. Usage: python3 -I r2sim.py <scratch dir>

Designs compared
  V14     the prototype's conditions (selective; K5 with sequence numbers; B3)
  F-item  entry binds: own text (Open issues included), each referenced item's context, the bundle's whole term set
  F-doc   as F-item, but binds the covered content of each referenced document instead of item contexts
  S       Codex's D1-S: entry binds a digest of every Markdown file in the bundle
"""
import hashlib
import importlib.util
import json
import shutil
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
SIM = Path('/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/809f6dcb-2e1a-4a30-8c65-e046445a93dd/scratchpad/debate-fable/research/2026-11-08-trust-approval/sim')


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


v = load("v14", SIM / "v14.py")
tv = load("test_v14", SIM / "test_v14.py")
t5 = v.t5
C = tv.C
DP, FP, GP = tv.DP, tv.FP, tv.GP


def sha(value):
    return hashlib.sha256(json.dumps(value, sort_keys=True).encode()).hexdigest()


def fingerprints(root, design):
    """What one confirmation entry binds, per document, in each design."""
    docs, items, foot, issues, terms = v.bundle(root)
    termset = sha(sorted((label, v.term_fp(label, terms, items, foot)) for label in terms))
    whole = sha({str(p.relative_to(root)): p.read_text() for p in sorted((Path(root) / "docs").rglob("*.md"))})
    out = {}
    for path in docs:
        f = v.facts(path, docs, items, foot, issues, terms)
        own = sha([f["content"], sorted(f["bullets"])])
        if design == "S":
            out[path] = whole
        elif design == "F-item":
            out[path] = sha([own, f["refs"], termset])
        else:
            contents = {d: v.facts(d, docs, items, foot, issues, terms)["content"] for d in f["ref_docs"]}
            out[path] = sha([own, contents, sorted(u for u, c in f["refs"].items() if c is None), termset])
    return out


def new(base, name, files):
    root = base / name
    for rel, text in files.items():
        p = root / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text)
    (root / ".emberdeck").mkdir(exist_ok=True)
    (root / ".emberdeck/config.json").write_text(json.dumps({"writers": [], "confirmers": [C]}))
    return root


def edit(root, path, old, new_):
    p = root / path
    text = p.read_text()
    assert old in text, (path, old)
    p.write_text(text.replace(old, new_))


def restore(root, texts):
    for p, text in texts.items():
        (root / p).write_text(text)


def confirm_record_only(root, path, affected=None, given=None):
    before = {p: (root / p).read_text() for p in v.docs_of(root)}
    v.confirm(root, path, C, given=given, affected=affected)
    restore(root, before)


def buildable_v14(root, path):
    docs = v.docs_of(root)
    shadow = {}
    rec = v.load(root)
    for p in docs:                                   # D1 reading of K1: give every entry its `verified` event
        e = rec["entries"].get(p)
        if e:
            shadow[p] = (root / p).read_text()
            v.set_trust(root, p, f"{{ by: {e['model']}, at: '{e['at']}' }}")
    result = v.evaluate(root)[path]["buildable"]
    restore(root, shadow)
    return result


def part_a(base):
    print("== A. `--given` covering only the document's own content (prototype)")
    r = new(base, "a", {DP: tv.DOMAIN, FP: tv.FEATURE, GP: tv.NOTICES})
    confirm_record_only(r, DP, affected=[])
    docs, items, foot, issues, terms = v.bundle(r)
    given = v.facts(FP, docs, items, foot, issues, terms)["content"]
    edit(r, DP, "The consumer has 14 days to withdraw.", "The consumer has 30 days to withdraw.")
    confirm_record_only(r, DP, affected=[])
    try:
        confirm_record_only(r, FP, given=given)
        print("  the referenced rule changed during the review; confirm with the old token: ACCEPTED;",
              "buildable =", buildable_v14(r, FP))
    except v.Refused as why:
        print("  refused:", why)
    token_before = fingerprints(new(base, "a2", {DP: tv.DOMAIN, FP: tv.FEATURE, GP: tv.NOTICES}), "F-item")[FP]
    r2 = base / "a2"
    edit(r2, DP, "The consumer has 14 days to withdraw.", "The consumer has 30 days to withdraw.")
    print("  a token that hashes everything the entry binds (F-item): changed =",
          token_before != fingerprints(r2, "F-item")[FP])


def part_b(base):
    print("== B. Composition: branch A changes a term (no document named affected); branch B makes notices.md use it")
    base_files = {DP: tv.DOMAIN, FP: tv.FEATURE, GP: tv.NOTICES}
    a = new(base, "b-a", base_files)
    b = new(base, "b-b", base_files)
    for r in (a, b):
        confirm_record_only(r, DP, affected=[])
        confirm_record_only(r, FP)
        confirm_record_only(r, GP)
    edit(a, DP, "a day other than Saturday, Sunday or a public holiday.", "Monday to Friday.")
    confirm_record_only(a, DP, affected=[])
    edit(b, GP, "when a refund is sent.", "within 2 working days of a refund being sent.")
    confirm_record_only(b, GP)
    entry = {d: {r_name: fingerprints(r, d) for r_name, r in (("a", a), ("b", b))} for d in ("F-item", "F-doc", "S")}
    m = new(base, "b-merged", {DP: (a / DP).read_text(), FP: (a / FP).read_text(), GP: (b / GP).read_text()})
    rec = v.load(a)
    rec["entries"][GP] = v.load(b)["entries"][GP]
    v.save(m, rec)
    print("  V14 after the merge: notices.md buildable =", buildable_v14(m, GP))
    for d in ("F-item", "F-doc", "S"):
        now = fingerprints(m, d)
        ok = {DP: entry[d]["a"][DP] == now[DP], GP: entry[d]["b"][GP] == now[GP]}
        print(f"  {d}: entry still matches: refund.md = {ok[DP]}, notices.md = {ok[GP]}")
    print("== B2. The K5 merge defect of round 1 (situation 27): A names notices.md affected, B confirms it, equal seq")
    a = new(base, "k-a", base_files)
    b = new(base, "k-b", base_files)
    for r in (a, b):
        confirm_record_only(r, DP, affected=[])
        confirm_record_only(r, FP)
    edit(a, DP, "a day other than Saturday, Sunday or a public holiday.", "Monday to Friday.")
    confirm_record_only(a, DP, affected=[GP])
    confirm_record_only(b, GP)
    entry = {d: {"a": fingerprints(a, d), "b": fingerprints(b, d)} for d in ("F-item", "F-doc", "S")}
    m = new(base, "k-merged", {DP: (a / DP).read_text(), FP: (a / FP).read_text(), GP: (b / GP).read_text()})
    rec = v.load(a)
    rec["entries"][GP] = v.load(b)["entries"][GP]
    v.save(m, rec)
    print("  V14: notices.md buildable =", buildable_v14(m, GP))
    for d in ("F-item", "F-doc", "S"):
        print(f"  {d}: notices.md entry still matches =", entry[d]["b"][GP] == fingerprints(m, d)[GP])


def uid(n):
    return f"1b2c3d4e-0000-4000-8000-{n:012d}"


def bundle16():
    files = {}
    n = 0
    project_rules = []
    body = "---\ntype: Project\ntitle: Shop\ndescription: A shop.\n---\n\n# Terms\n\n- **consumer**: a person who buys.\n- **order**: a purchase.\n\n# Rules\n\n"
    for i in (1, 2):
        n += 1
        project_rules.append((f"Project rule {i}", uid(n)))
        body += f"## Project rule {i}\n\n- ID: {uid(n)}\n- Statement: Project statement {i}.\n- Source: internal\n\n"
    files["docs/project.md"] = body
    for d in ("a", "b", "c"):
        rules = []
        body = f"---\ntype: Domain\ntitle: Domain {d}\ndescription: Domain {d}.\n---\n\n# Terms\n\n- **term {d}**: definition of {d}.\n\n# Rules\n\n"
        for i in (1, 2, 3, 4):
            n += 1
            rules.append((f"Rule {d}{i}", uid(n)))
            body += f"## Rule {d}{i}\n\n- ID: {uid(n)}\n- Statement: Statement {d}{i}.\n- Source: internal\n\n"
        files[f"docs/{d}/{d}.md"] = body
        for f in (1, 2, 3, 4):
            pair = rules[0:2] if f <= 2 else rules[1:3]
            body = f"---\ntype: Feature\ntitle: Feature {d}{f}\ndescription: Feature {d}{f}.\n---\n\n# Requirements\n\n"
            for q in (1, 2):
                n += 1
                refs = f"[{pair[q - 1][0]}]({d}.md#{pair[q - 1][1]})"
                if q == 1:
                    refs += f" and [{project_rules[0][0]}](../project.md#{project_rules[0][1]})"
                body += f"## Requirement {d}{f}{q}\n\n- ID: {uid(n)}\n- Statement: The product MUST do {d}{f}{q}.\n- Rationale: Carries out {refs}.\n\n"
            files[f"docs/{d}/f{f}.md"] = body
    files["docs/index.md"] = "# Bundle\n\n* [Shop](project.md) - A shop.\n"
    files["docs/log.md"] = "# Log\n\n## 2026-11-16\n* **Creation**: bundle created.\n"
    return files


EDITS = [
    ("typo in one feature's requirement", lambda r: edit(r, "docs/a/f1.md", "MUST do a11.", "MUST do a11 .")),
    ("a domain rule changes (2 features reference it)", lambda r: edit(r, "docs/a/a.md", "Statement a1.", "Statement a1, changed.")),
    ("a domain rule nobody references changes", lambda r: edit(r, "docs/a/a.md", "Statement a4.", "Statement a4, changed.")),
    ("a project rule changes (12 features reference it)", lambda r: edit(r, "docs/project.md", "Project statement 1.", "Project statement 1, changed.")),
    ("a term definition changes", lambda r: edit(r, "docs/a/a.md", "definition of a.", "new definition of a.")),
    ("an Open issues bullet is added to a feature", lambda r: edit(r, "docs/b/f1.md", "- Rationale: Carries out [Rule b2]", "- Rationale: Carries out [Rule b2]", ) or (r / "docs/b/f1.md").write_text((r / "docs/b/f1.md").read_text() + "# Open issues\n\n- Undecided point.\n")),
    ("a new feature document is added", lambda r: (r / "docs/c/f5.md").write_text((r / "docs/c/f4.md").read_text().replace("c4", "c5").replace("0000000000", "0000000009"))),
    ("an entry is appended to log.md", lambda r: (r / "docs/log.md").write_text((r / "docs/log.md").read_text() + "* **Update**: something.\n")),
    ("index.md gets another entry", lambda r: (r / "docs/index.md").write_text((r / "docs/index.md").read_text() + "* [Domain a](a/a.md) - Domain a.\n")),
    ("a domain rule is retitled and its 2 reference texts follow", lambda r: [edit(r, p, "Rule a1", "Rule a-one") for p in ("docs/a/a.md", "docs/a/f1.md", "docs/a/f2.md")]),
]
SESSION = [1, 0, 0, 0, 5, 4, 6, 7, 7, 9]     # indexes into EDITS; index 0 is applied to three different features


def part_c(base):
    print("== C. Re-reviews demanded: 16 concept documents (1 project, 3 domains, 12 features), index.md, log.md")
    files = bundle16()
    designs = ("V14", "F-item", "F-doc", "S")

    def stale(root, before, design):
        if design == "V14":
            res = v.evaluate(root)
            return {p for p, r in res.items() if not r["confirmed"][0]}
        now = fingerprints(root, design)
        return {p for p in now if before[design].get(p) != now[p]}

    def fresh(name):
        r = new(base, name, files)
        for p in sorted(v.docs_of(r)):
            v.confirm(r, p, C, affected=[])
        assert all(x["buildable"][0] for x in v.evaluate(r).values())
        return r, {d: fingerprints(r, d) for d in designs if d != "V14"}

    print("| One edit from a fully confirmed bundle | V14 | F-item | F-doc | S |")
    print("|---|---|---|---|---|")
    for i, (name, apply) in enumerate(EDITS):
        r, before = fresh(f"c{i}")
        apply(r)
        print(f"| {name} | " + " | ".join(str(len(stale(r, before, d))) for d in designs) + " |")
    typo_targets = ["docs/a/f1.md", "docs/a/f2.md", "docs/a/f3.md"]
    for mode in ("restore after every edit", "one review round at the end"):
        totals = dict.fromkeys(designs, 0)
        r, before = fresh("session-" + mode[:3])
        typo = 0
        for step in SESSION:
            if step == 0:
                target = typo_targets[typo]
                typo += 1
                tag = target.split("/")[1] + target[-4]
                edit(r, target, f"MUST do {tag}1.", f"MUST do {tag}1 .")
            else:
                EDITS[step][1](r)
            if mode.startswith("restore"):
                for d in designs:
                    totals[d] += len(stale(r, before, d))
                for p in sorted(v.docs_of(r)):
                    v.confirm(r, p, C, affected=[])
                before = {d: fingerprints(r, d) for d in designs if d != "V14"}
        if not mode.startswith("restore"):
            for d in designs:
                totals[d] = len(stale(r, before, d))
        print(f"  session of {len(SESSION)} edits, {mode}: " + ", ".join(f"{d} {totals[d]}" for d in designs))


def main():
    base = Path(sys.argv[1])
    shutil.rmtree(base, ignore_errors=True)
    base.mkdir(parents=True)
    part_a(base)
    part_b(base)
    part_c(base)


if __name__ == "__main__":
    main()
