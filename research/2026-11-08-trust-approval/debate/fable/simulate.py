"""Debate simulation: designs D0, D1, D2 over every situation, three readers, and an ablation of K2-K5, B0-B3.

Usage: python3 -I simulate.py <scratch dir>
Uses the v14 prototype (copied next to this file under research/). Nothing outside the scratch dir is written.

Designs
  D0  no tool. The confirming agent writes `verified` and removes `status: draft` by hand; a compliant writer puts
      `status: draft` back on the file it edits (best case for D0). No record.
  D1  record only. The tool never edits documents.
  D2  v14 as written: record + the tool writes `status`/`verified`; `sync` rewrites them when run.
Readers
  tool  asks the tool (D1/D2 `status`: buildable?)
  file  reads the document only: OKF 5.4, `status` absent or `stable` = ready for consumption
Truth = v14's conditions as a pure function of the documents and a truthful record (the D1 evaluation).
"""
import copy
import importlib.util
import json
import shutil
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
SIM = HERE / "research/2026-11-08-trust-approval/sim"


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


v = load("v14", SIM / "v14.py")
tv = load("test_v14", SIM / "test_v14.py")
t5 = v.t5
C = tv.C
R, Q, S = tv.R, tv.Q, tv.S
DP, FP, GP = tv.DP, tv.FP, tv.GP
BASE = {DP: tv.DOMAIN, FP: tv.FEATURE, GP: tv.NOTICES}
ALL = ("K1", "K2", "K3", "K4", "K5", "B0", "B1", "B2", "B3")


def evaluate(root, disabled=(), k1="status"):
    """v14 section 5 as a pure function. k1="status": K1 reads only an authored `status` (D1);
    k1="full": v14's K1 (D2). `disabled` switches conditions off for the ablation."""
    if k1 == "full" and not disabled:
        return {p: (r["buildable"][0], r["buildable"][1], r["confirmed"][0]) for p, r in v.evaluate(root).items()}
    docs, items, foot, issues, terms = v.bundle(root)
    rec = v.load(root)
    errs = v.validate(docs, items)
    term_ref_docs = sorted({items[u][0]["doc"] for line, _ in terms.values()
                            for _, _, u in v.LINK.findall(line) if u in items})
    out = {}
    for path, text in docs.items():
        f = v.facts(path, docs, items, foot, issues, terms)
        e = rec["entries"].get(path)
        k = []
        if t5.fm_value(text, "status") not in (None, "stable"):
            k.append("K1")
        if not e:
            k.append("K2")
        else:
            if e["content"] != f["content"] or e["refs"] != f["refs"] or None in f["refs"].values():
                k.append("K3")
            if set(f["bullets"]) - set(e["bullets"]):
                k.append("K4")
            if any(o["seq"] > e["seq"] and path in o["affected"] for o in rec["entries"].values()):
                k.append("K5")
        b = []
        if errs:
            b.append("B0")
        defining = {p for _, p in terms.values()} | {p for p, e2 in rec["entries"].items() if e2["terms"]}
        for d in sorted(defining):
            cur = {lb: v.term_fp(lb, terms, items, foot) for lb, (_, p) in terms.items() if p == d}
            if d not in rec["entries"] or cur != rec["entries"][d]["terms"]:
                b.append("B3")
                break
        k = [x for x in k if x not in disabled]
        b = [x for x in b if x not in disabled]
        out[path] = {"k": k, "b": b, "deps": sorted(set(f["ref_docs"]) | (set(term_ref_docs) - {path}))}
    conf = {p: not r["k"] for p, r in out.items()}
    ok = {p: (conf[p] or "B1" in disabled) and not r["b"] for p, r in out.items()}
    changed = "B2" not in disabled
    while changed:
        changed = False
        for p, r in out.items():
            if ok[p] and any(not ok.get(d, False) for d in r["deps"]):
                ok[p], changed = False, True
                r["b"].append("B2")
    return {p: (ok[p], out[p]["k"] + out[p]["b"], conf[p]) for p in out}


def file_ready(root, path):
    p = root / path
    return p.exists() and t5.fm_value(p.read_text(), "status") in (None, "stable")


def strip_trust(text):
    return t5.set_fm(t5.set_fm(text, "verified", None), "status", None)


class World:
    """One bundle per design, driven by the same steps."""

    def __init__(self, base, name, files=None):
        self.roots = {}
        for d in ("D0", "D1", "D2"):
            root = base / name / d
            for rel, text in (files or BASE).items():
                q = root / rel
                q.parent.mkdir(parents=True, exist_ok=True)
                q.write_text(text)
            (root / ".emberdeck").mkdir()
            (root / ".emberdeck/config.json").write_text(json.dumps({"writers": [], "confirmers": [C]}))
            self.roots[d] = root
        self.notes = []

    def docs(self, d):
        return {p: (self.roots[d] / p).read_text() for p in v.docs_of(self.roots[d])}

    def confirm(self, path, affected=None, given=None, only=("D0", "D1", "D2")):
        for d in only:
            root = self.roots[d]
            if d == "D0":
                if (root / path).exists():
                    v.set_trust(root, path, f"{{ by: {C}, at: 'by-hand' }}")
                continue
            before = self.docs(d)
            try:
                v.confirm(root, path, C, given=given.get(d) if isinstance(given, dict) else given, affected=affected)
            except v.Refused as why:
                self.notes.append(f"{d}: confirm {path} refused: {why}")
                continue
            if d == "D1":
                for p, text in before.items():
                    (root / p).write_text(text)

    def confirm_all(self, **kw):
        self.confirm(DP, affected=[], **kw)
        self.confirm(FP, **kw)
        self.confirm(GP, **kw)

    def edit(self, path, old, new, compliant=True):
        for d, root in self.roots.items():
            p = root / path
            text = p.read_text()
            assert old in text, (path, old)
            text = text.replace(old, new)
            if d == "D0" and compliant:
                text = t5.set_fm(t5.set_fm(text, "verified", None), "status", "draft")
            p.write_text(text)

    def hand(self, path, key, value):
        for root in self.roots.values():
            p = root / path
            p.write_text(t5.set_fm(p.read_text(), key, value))

    def write(self, path, text):
        for root in self.roots.values():
            p = root / path
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_text(text)

    def delete(self, path):
        for root in self.roots.values():
            (root / path).unlink()

    def move(self, a, b, copy_=False):
        for root in self.roots.values():
            (root / b).parent.mkdir(parents=True, exist_ok=True)
            (shutil.copy if copy_ else shutil.move)(root / a, root / b)

    def sync(self):
        v.sync(self.roots["D2"])

    def fingerprint(self, path):
        out = {}
        for d in ("D1", "D2"):
            docs, items, foot, issues, terms = v.bundle(self.roots[d])
            out[d] = v.facts(path, docs, items, foot, issues, terms)["content"]
        return out

    def read(self, targets):
        rows = []
        truth_all = evaluate(self.roots["D1"])
        d2 = evaluate(self.roots["D2"], k1="full")
        d2_file_before = {p: file_ready(self.roots["D2"], p) for p in targets}
        shadow = self.roots["D2"].parent / "D2-synced"
        shutil.rmtree(shadow, ignore_errors=True)
        shutil.copytree(self.roots["D2"], shadow)
        v.sync(shadow)
        for p in targets:
            truth = truth_all.get(p, (False, ["gone"], False))
            rows.append({
                "doc": p, "truth": truth[0], "why": truth[1],
                "D0 file": file_ready(self.roots["D0"], p),
                "D1 tool": truth[0],
                "D1 file": file_ready(self.roots["D1"], p),
                "D2 tool": d2.get(p, (False,))[0],
                "D2 file": d2_file_before[p],
                "D2 file+sync": file_ready(shadow, p),
            })
        return rows


SCENARIOS = []


def scenario(name, targets=(DP, FP, GP)):
    def wrap(fn):
        SCENARIOS.append((name, targets, fn))
        return fn
    return wrap


@scenario("01 new documents from the template, never confirmed")
def s01(w):
    pass


@scenario("02 all confirmed, nothing changed")
def s02(w):
    w.confirm_all()


@scenario("03 a compliant writer edits a confirmed document (own content)", (FP,))
def s03(w):
    w.confirm_all()
    w.edit(FP, "within 14 working days", "within 10 working days")


@scenario("04 a writer who forgets the instruction edits a confirmed document", (FP,))
def s04(w):
    w.confirm_all()
    w.edit(FP, "within 14 working days", "within 10 working days", compliant=False)


@scenario("05 an edit lands while the review is in progress, then the result is recorded", (FP,))
def s05(w):
    w.confirm(DP, affected=[])
    w.confirm(GP)
    given = w.fingerprint(FP)
    w.edit(FP, "within 14 working days", "within 10 working days", compliant=False)
    w.confirm(FP, given=given)


@scenario("06 a referenced item's content changes (other document)", (FP,))
def s06(w):
    w.confirm_all()
    w.edit(DP, "The consumer has 14 days to withdraw.", "The consumer has 30 days to withdraw.")
    w.confirm(DP, affected=[], only=("D0", "D1", "D2"))


@scenario("07 a referenced item is retitled; the reference text is not updated yet", (DP, FP))
def s07(w):
    w.confirm_all()
    w.edit(DP, "## Withdrawal period", "## Right of withdrawal")


@scenario("08 retitled, owner confirmed again, reference text updated", (DP, FP))
def s08(w):
    w.confirm_all()
    w.edit(DP, "## Withdrawal period", "## Right of withdrawal")
    w.edit(FP, "[Withdrawal period]", "[Right of withdrawal]", compliant=False)
    w.confirm(DP, affected=[])


@scenario("09 a referenced document stops being confirmed, its item unchanged (bullet added there)", (DP, FP))
def s09(w):
    w.confirm_all()
    w.edit(DP, "[^crd]: Directive", "# Open issues\n\n- Is the period counted in calendar days?\n\n[^crd]: Directive")


@scenario("10 an Open issues bullet is added to a confirmed document", (GP,))
def s10(w):
    w.confirm_all()
    w.write(GP, tv.NOTICES + "\n# Open issues\n\n- Which address is used?\n")


@scenario("11 an Open issues bullet present at confirmation is removed", (GP,))
def s11(w):
    w.write(GP, tv.NOTICES + "\n# Open issues\n\n- Which address is used?\n")
    w.confirm_all()
    w.edit(GP, "\n# Open issues\n\n- Which address is used?\n", "", compliant=False)


@scenario("12 a term definition is changed")
def s12(w):
    w.confirm_all()
    w.edit(DP, "a day other than Saturday, Sunday or a public holiday.", "Monday to Friday.")


@scenario("13 a term definition is added")
def s13(w):
    w.confirm_all()
    w.edit(DP, "- **working day**", "- **refund**: money paid back.\n- **working day**")


@scenario("14 the only term definition is removed")
def s14(w):
    w.confirm_all()
    w.edit(DP, "- **working day**: a day other than Saturday, Sunday or a public holiday.\n", "")


@scenario("15 a term definition is moved to another document")
def s15(w):
    w.confirm_all()
    w.edit(DP, "- **working day**: a day other than Saturday, Sunday or a public holiday.\n", "")
    w.write(GP, tv.NOTICES.replace("# Requirements", "# Terms\n\n- **working day**: a day other than Saturday, Sunday or a public holiday.\n\n# Requirements"))


@scenario("16 a term changed, defining document confirmed again naming notices.md as affected")
def s16(w):
    w.confirm_all()
    w.edit(DP, "a day other than Saturday, Sunday or a public holiday.", "Monday to Friday.")
    w.confirm(DP, affected=[GP])


@scenario("17 a referenced document is withdrawn (`status: deprecated`)", (DP, FP))
def s17(w):
    w.confirm_all()
    w.hand(DP, "status", "deprecated")


@scenario("18 a confirmed document is moved to another path", ("docs/refund/notices-v2.md",))
def s18(w):
    w.confirm_all()
    w.move(GP, "docs/refund/notices-v2.md")


@scenario("19 a confirmed document is copied to another path", ("docs/refund/notices-copy.md",))
def s19(w):
    w.confirm_all()
    w.move(GP, "docs/refund/notices-copy.md", copy_=True)


@scenario("20 a referenced document is deleted", (FP,))
def s20(w):
    w.confirm_all()
    w.delete(DP)


@scenario("21 an agent writes `verified` and removes `status` itself, no review", (GP,))
def s21(w):
    w.confirm(DP, affected=[])
    w.confirm(FP)
    w.sync()
    w.hand(GP, "status", None)
    w.hand(GP, "verified", f"{{ by: {C}, at: '2026-11-13T00:00:09Z' }}")


@scenario("22 the record is deleted")
def s22(w):
    w.confirm_all()
    for d in ("D1", "D2"):
        (w.roots[d] / ".emberdeck/record.json").unlink()


@scenario("23 the record is stale: restored from before a document changed and was confirmed again", (FP,))
def s23(w):
    w.confirm_all()
    old = {d: (w.roots[d] / ".emberdeck/record.json").read_text() for d in ("D1", "D2")}
    w.edit(FP, "within 14 working days", "within 10 working days", compliant=False)
    w.confirm(FP)
    for d in ("D1", "D2"):
        (w.roots[d] / ".emberdeck/record.json").write_text(old[d])


@scenario("24 the review is skipped: an agent runs the confirm step on an unreviewed, wrong document", (FP,))
def s24(w):
    w.confirm(DP, affected=[])
    w.confirm(GP)
    w.edit(FP, "within 14 working days", "within 140 working days", compliant=False)
    w.confirm(FP)


@scenario("25 git merge: branch A edits a document's body, branch B confirms the old text; merge keeps both", (FP,))
def s25(w):
    w.confirm(DP, affected=[])
    w.confirm(GP)
    w.sync()
    w.confirm(FP)                                             # branch B: record entry + (D0, D2) frontmatter
    w.edit(FP, "within 14 working days", "within 10 working days", compliant=False)   # branch A: body lines only


@scenario("26 git revert of an edit after `sync` had run", (FP,))
def s26(w):
    w.confirm_all()
    w.edit(FP, "within 14 working days", "within 10 working days")
    w.sync()
    w.edit(FP, "within 10 working days", "within 14 working days", compliant=False)


@scenario("27 git merge: A re-confirms the term document naming notices.md affected; B confirms notices.md; same sequence number", (GP,))
def s27(w):
    w.confirm(DP, affected=[])
    w.confirm(FP)
    base = {d: copy.deepcopy(v.load(w.roots[d])) for d in ("D1", "D2")}
    w.edit(DP, "a day other than Saturday, Sunday or a public holiday.", "Monday to Friday.")
    w.confirm(DP, affected=[GP])                              # branch A
    a = {d: v.load(w.roots[d]) for d in ("D1", "D2")}
    for d in ("D1", "D2"):
        v.save(w.roots[d], base[d])                           # branch B starts from the base record
    w.confirm(GP)                                             # branch B: reviewed against the OLD definition
    for d in ("D1", "D2"):
        merged = v.load(w.roots[d])
        merged["entries"][DP] = a[d]["entries"][DP]           # union of both branches' entries
        v.save(w.roots[d], merged)
    w.notes.append("sequence numbers: " + str({p: e["seq"] for p, e in v.load(w.roots["D1"])["entries"].items()}))


@scenario("28 an unrelated new document breaks a decidable check (duplicate ID)")
def s28(w):
    w.confirm_all()
    w.write("docs/refund/new.md", tv.NOTICES.replace("title: Notices", "title: New"))


@scenario("29 a confirmed document is reformatted: one trailing space added, meaning unchanged", (GP,))
def s29(w):
    w.confirm_all()
    w.edit(GP, "Shop policy.", "Shop policy. ", compliant=False)


@scenario("30 the document copied into a second bundle without its record", (GP,))
def s30(w):
    w.confirm_all()
    for d in ("D1", "D2"):
        (w.roots[d] / ".emberdeck/record.json").write_text(json.dumps({"entries": {}, "clock": 0}))


@scenario("31 a term changed and nothing else: is a document that does not use the term held back?", (GP,))
def s31(w):
    w.confirm_all()
    w.edit(DP, "a day other than Saturday, Sunday or a public holiday.", "Monday to Friday.")


COLS = ["D0 file", "D1 tool", "D1 file", "D2 tool", "D2 file", "D2 file+sync"]


def verdict(said, truth):
    if said == truth:
        return "ok"
    return "UNSAFE" if said and not truth else "blocked"


def main():
    base = Path(sys.argv[1])
    shutil.rmtree(base, ignore_errors=True)
    base.mkdir(parents=True)
    totals = {c: {"UNSAFE": 0, "blocked": 0, "ok": 0} for c in COLS}
    worlds = []
    print("| # scenario | doc | truth (failed) | " + " | ".join(COLS) + " |")
    print("|---|---|---|" + "---|" * len(COLS))
    for index, (name, targets, fn) in enumerate(SCENARIOS):
        w = World(base, f"s{index:02d}")
        fn(w)
        worlds.append((name, targets, w))
        for row in w.read(targets):
            cells = []
            for c in COLS:
                r = verdict(row[c], row["truth"])
                totals[c][r] += 1
                cells.append(r)
            why = ",".join(row["why"]) or "-"
            print(f"| {name} | {Path(row['doc']).name} | {'yes' if row['truth'] else 'no'} ({why}) | " + " | ".join(cells) + " |")
        for note in w.notes:
            print(f"|   note | | {note} | " + " | " * (len(COLS) - 1) + " |")
    print()
    print("Totals per reader (document rows):")
    for c in COLS:
        print(f"  {c:13s} UNSAFE {totals[c]['UNSAFE']:2d}  blocked {totals[c]['blocked']:2d}  ok {totals[c]['ok']:2d}")
    print()
    print("Ablation on the D1 evaluation: rows that turn from 'no' to 'yes' when one condition is switched off")
    for cond in ALL:
        flips = []
        for name, targets, w in worlds:
            full = evaluate(w.roots["D1"])
            cut = evaluate(w.roots["D1"], disabled={cond})
            for p in targets:
                if p in full and not full[p][0] and cut[p][0]:
                    flips.append(f"{name[:2]}:{Path(p).name}")
        print(f"  without {cond}: {len(flips):2d} rows  {' '.join(flips)}")


if __name__ == "__main__":
    main()
