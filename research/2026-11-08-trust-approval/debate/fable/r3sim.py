"""Round 3 runs. Usage: python3 -I r3sim.py <scratch dir>"""
import importlib.util, json, shutil, sys
from pathlib import Path
HERE = Path(__file__).resolve().parent

def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path); mod = importlib.util.module_from_spec(spec); spec.loader.exec_module(mod); return mod

r2 = load("r2sim", HERE / "r2sim.py")
sim = load("simulate", HERE / "simulate.py")
v, tv, t5 = r2.v, r2.tv, r2.t5
DP, FP, GP = tv.DP, tv.FP, tv.GP
Z = "1b2c3d4e-0000-4000-8000-000000000009"
DOMAIN2 = tv.DOMAIN.replace("[^crd]: Directive", f"## Cooling-off notice\n\n- ID: {Z}\n- Statement: The shop informs the consumer.\n- Source: Art. 6(1)[^crd]\n\n[^crd]: Directive", 1)


def status(root, entries, design, term_foundations):
    """F evaluation: confirmed = authored status is not deprecated, an entry exists and equals the current fingerprint;
    buildable = B0 and confirmed and every foundation buildable (greatest fixed point)."""
    docs, items, foot, issues, terms = v.bundle(root)
    now = r2.fingerprints(root, design)
    conf = {p: t5.fm_value(docs[p], "status") != "deprecated" and entries.get(p) == now[p] for p in docs}
    term_docs = {p for _, p in terms.values()} | {items[u][0]["doc"] for line, _ in terms.values() for _, _, u in v.LINK.findall(line) if u in items}
    deps = {p: set(v.facts(p, docs, items, foot, issues, terms)["ref_docs"]) | ((term_docs - {p}) if term_foundations else set()) for p in docs}
    ok = {p: conf[p] and not v.validate(docs, items) for p in docs}
    changed = True
    while changed:
        changed = False
        for p in docs:
            if ok[p] and any(not ok.get(d, False) for d in deps[p]):
                ok[p], changed = False, True
    return {p: (conf[p], ok[p]) for p in docs}


def main():
    base = Path(sys.argv[1]); shutil.rmtree(base, ignore_errors=True); base.mkdir(parents=True)
    files = {DP: DOMAIN2, FP: tv.FEATURE, GP: tv.NOTICES}

    print("== R1. Composition without terms: A changes an item of refund.md that the feature does NOT reference; B changes the feature")
    a, b = r2.new(base, "r1-a", files), r2.new(base, "r1-b", files)
    r2.edit(a, DP, "The shop informs the consumer.", "The shop informs the consumer within 14 days of the refund.")
    r2.edit(b, FP, "within 14 working days of the withdrawal.", "within 14 working days of the withdrawal, never earlier than day 20.")
    entry = {d: {DP: r2.fingerprints(a, d)[DP], FP: r2.fingerprints(b, d)[FP]} for d in ("F-item", "F-doc")}
    m = r2.new(base, "r1-m", {DP: (a / DP).read_text(), FP: (b / FP).read_text(), GP: tv.NOTICES})
    for d in ("F-item", "F-doc"):
        now = r2.fingerprints(m, d)
        print(f"  {d}: after the merge refund.md entry matches = {entry[d][DP] == now[DP]}, refund-payment.md entry matches = {entry[d][FP] == now[FP]}")

    print("== R2. Chain A -> B -> C under F-doc: an item of C changes")
    A, B, Cd = "docs/x/a.md", "docs/x/b.md", "docs/x/c.md"
    y, x, q = "1b2c3d4e-0000-4000-8000-000000000021", "1b2c3d4e-0000-4000-8000-000000000022", "1b2c3d4e-0000-4000-8000-000000000023"
    chain = {
        Cd: f"---\ntype: Domain\ntitle: C\ndescription: C.\n---\n\n# Rules\n\n## Rule y\n\n- ID: {y}\n- Statement: Y holds.\n- Source: internal\n",
        B: f"---\ntype: Domain\ntitle: B\ndescription: B.\n---\n\n# Decisions\n\n## Decision x\n\n- ID: {x}\n- Statement: X is chosen.\n- Rationale: Follows [Rule y](c.md#{y}).\n- Alternatives: not recorded\n",
        A: f"---\ntype: Feature\ntitle: A\ndescription: A.\n---\n\n# Requirements\n\n## Requirement q\n\n- ID: {q}\n- Statement: The product MUST do q.\n- Rationale: Carries out [Decision x](b.md#{x}).\n",
    }
    r = r2.new(base, "r2", chain)
    entries = dict(r2.fingerprints(r, "F-doc"))
    show = lambda label: print(f"  {label}: " + ", ".join(f"{Path(p).stem} confirmed={c} buildable={k}" for p, (c, k) in sorted(status(r, entries, "F-doc", True).items())))
    show("all confirmed")
    r2.edit(r, Cd, "Y holds.", "Y holds on working days only.")
    show("y changed")
    entries[Cd] = r2.fingerprints(r, "F-doc")[Cd]
    show("C confirmed again")
    entries[B] = r2.fingerprints(r, "F-doc")[B]
    show("B confirmed again (its text unchanged)")

    print("== R3. A term-defining document that was never confirmed (2.7)")
    r = r2.new(base, "r3", {DP: tv.DOMAIN, GP: tv.NOTICES})
    entries = {GP: r2.fingerprints(r, "F-doc")[GP]}
    for flag in (False, True):
        c, k = status(r, entries, "F-doc", flag)[GP]
        print(f"  notices.md, term foundations in B2 = {flag}: confirmed={c} buildable={k}")

    print("== R4. Codex's token (conservative.py): does confirming one document change another document's token?")
    cv = load("conservative", HERE / "codex-copy/conservative.py")
    r = r2.new(base, "r4", {DP: tv.DOMAIN, FP: tv.FEATURE, GP: tv.NOTICES})
    (r / "docs/log.md").write_text("# Log\n")
    f_before = r2.fingerprints(r, "F-doc")[GP]
    before = cv.token(r, FP)
    cv.confirm(r, DP, cv.token(r, DP))
    print("  token of refund-payment.md changed after confirming refund.md =", before != cv.token(r, FP))
    before = cv.token(r, GP)
    (r / "docs/log.md").write_text("# Log\n\n## 2026-11-17\n* **Update**: x.\n")
    print("  token of notices.md changed after a log.md line =", before != cv.token(r, GP))
    print("  F-doc token of notices.md changed by the same two events =", f_before != r2.fingerprints(r, "F-doc")[GP])

    print("== R5. What an OKF consumer without emberdeck reads, over the 53 document rows of round 1")
    rows = n_conf = n_build = conf_not_build = not_conf_reads_stable = 0
    for index, (name, targets, fn) in enumerate(sim.SCENARIOS):
        w = sim.World(base, f"s{index:02d}"); fn(w)
        res = sim.evaluate(w.roots["D1"])
        for p in targets:
            ok, why, conf = res.get(p, (False, ["gone"], False))
            rows += 1; n_conf += conf; n_build += ok
            conf_not_build += conf and not ok
            authored = t5.fm_value((w.roots["D1"] / p).read_text(), "status") if (w.roots["D1"] / p).exists() else None
            not_conf_reads_stable += (not conf) and authored in (None, "stable")
    print(f"  rows {rows}; confirmed {n_conf}; buildable {n_build}; confirmed but not buildable {conf_not_build}")
    print(f"  no document writes (F r2): unconfirmed yet reads `stable` = {not_conf_reads_stable}; confirmed yet reads `unverified` = {n_conf}")
    print(f"  D3 once `check` passes: unconfirmed yet reads `stable` = 0; confirmed yet `unverified` = 0; reads stable+verified but not buildable = {conf_not_build}")

main()
