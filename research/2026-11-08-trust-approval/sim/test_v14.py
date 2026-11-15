"""Scenarios for trust proposal v14 (sim/v14.py): every lifecycle row and every case raised in the v12-v14 reviews.
Usage: python3 -I test_v14.py <empty scratch dir>"""
import importlib.util
import json
import shutil
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("v14", HERE / "v14.py")
v = importlib.util.module_from_spec(spec)
spec.loader.exec_module(v)

W, C, C2 = "anthropic/claude-opus-5.5", "openai/gpt-5.5", "google/gemini-3-pro"
R = "1b2c3d4e-0000-4000-8000-000000000001"
Q = "1b2c3d4e-0000-4000-8000-000000000003"
S = "1b2c3d4e-0000-4000-8000-000000000005"
DP, FP, GP = "docs/refund/refund.md", "docs/refund/refund-payment.md", "docs/refund/notices.md"
DOMAIN = f"""---
type: Domain
title: Refund
description: Refund rules.
sources:
  - id: crd
    resource: https://eur-lex.europa.eu/eli/dir/2011/83/oj
    title: Directive 2011/83/EU
---

# Terms

- **working day**: a day other than Saturday, Sunday or a public holiday.

# Rules

## Withdrawal period

- ID: {R}
- Statement: The consumer has 14 days to withdraw.
- Source: Art. 9(1)[^crd]

[^crd]: Directive 2011/83/EU https://eur-lex.europa.eu/eli/dir/2011/83/oj
"""
FEATURE = f"""---
type: Feature
title: Refund payment
description: Paying the customer back.
---

# Requirements

## Refund due date

- ID: {Q}
- Statement: The product MUST send the refund within 14 working days of the withdrawal.
- Rationale: Carries out [Withdrawal period](refund.md#{R}).
"""
NOTICES = f"""---
type: Feature
title: Notices
description: Customer notices.
---

# Requirements

## Notice sent

- ID: {S}
- Statement: The product MUST email a notice when a refund is sent.
- Rationale: Shop policy.
"""
RESULTS, ROOT = [], None


def ok(name, cond, detail=""):
    RESULTS.append((name, bool(cond)))
    print(("PASS " if cond else "FAIL ") + name + ("" if cond else f"  -- {detail}"))


def new(name, files=None):
    root = ROOT / name
    for rel, text in (files or {DP: DOMAIN, FP: FEATURE, GP: NOTICES}).items():
        p = root / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text)
    (root / ".emberdeck").mkdir()
    (root / ".emberdeck/config.json").write_text(json.dumps({"writers": [W], "confirmers": [C, C2]}))
    return root


def edit(root, path, old, new_):
    p = root / path
    t = p.read_text()
    assert old in t, old
    p.write_text(t.replace(old, new_))


def ev(root):
    return v.evaluate(root)


def conf(e, p):
    return e[p]["confirmed"][0]


def build(e, p):
    return e[p]["buildable"][0]


def refused(fn):
    try:
        fn()
        return False
    except v.Refused:
        return True


def confirm_all(root, model=C, paths=(DP, FP, GP), affected=()):
    for p in paths:
        v.confirm(root, p, model, affected=list(affected) if p == DP else None)


def main():
    global ROOT
    ROOT = Path(sys.argv[1])
    shutil.rmtree(ROOT, ignore_errors=True)
    ROOT.mkdir(parents=True)

    r = new("a")
    e = ev(r)
    ok("A1 a new document from the template has no `status`: OKF would read it as stable, emberdeck as not confirmed",
       v.t5.fm_value((r / FP).read_text(), "status") is None and not conf(e, FP), e[FP])
    v.sync(r)
    ok("A2 sync writes `status: draft` on every unconfirmed document", all(
        v.t5.fm_value((r / p).read_text(), "status") == "draft" for p in (DP, FP, GP)))
    confirm_all(r)
    e = ev(r)
    ok("A3 confirmed by a confirmer model: all confirmed and buildable", all(conf(e, p) and build(e, p) for p in e), e)
    ok("A4 a writer model cannot confirm (role checked when recording)", refused(lambda: v.confirm(r, FP, W)))
    r0 = new("a0")
    ok("A0 a first confirmation of a term-defining document must also name affected documents (no previous entry = no terms)",
       refused(lambda: v.confirm(r0, DP, C)))
    (r / ".emberdeck/config.json").write_text(json.dumps({"writers": [W, C], "confirmers": [C2]}))
    ok("A5 a later role change does not withdraw past confirmations", conf(ev(r), FP), ev(r)[FP])

    r = new("b")
    confirm_all(r)
    edit(r, FP, "within 14 working days", "within 10 working days")
    e = ev(r)
    ok("B1 own content changes: not confirmed (K3)", not conf(e, FP) and "K3" in e[FP]["confirmed"][1], e[FP])
    r = new("b2")
    confirm_all(r)
    edit(r, DP, "has 14 days to withdraw", "has fourteen days to withdraw")
    e = ev(r)
    ok("B2 a referenced item's context changes: the referencing document is not confirmed (K3)",
       not conf(e, FP) and "K3" in e[FP]["confirmed"][1], e[FP])

    r = new("c")
    confirm_all(r)
    edit(r, DP, "## Withdrawal period", "## Withdrawal deadline")
    e = ev(r)
    ok("C1 retitle of a referenced item: referencing document still confirmed; owner not (K3); referencing not buildable (B0 label, B2)",
       conf(e, FP) and not conf(e, DP) and not build(e, FP) and "B0" in e[FP]["buildable"][1], e)
    edit(r, FP, "[Withdrawal period]", "[Withdrawal deadline]")
    v.confirm(r, DP, C)
    e = ev(r)
    ok("C2 label updated (outside covered content's fingerprint) and owner reconfirmed: buildable again without reconfirming the feature",
       conf(e, FP) and build(e, FP), e[FP])

    r = new("d")
    confirm_all(r)
    v.set_trust(r, DP, None)
    e = ev(r)
    ok("D1 a referenced document stops being confirmed, content unchanged: referencing stays confirmed, not buildable (B2)",
       conf(e, FP) and not build(e, FP) and "B2" in e[FP]["buildable"][1], e[FP])

    r = new("e")
    confirm_all(r)
    (r / FP).write_text((r / FP).read_text() + f"\n# Open issues\n\n- Is day 14 inclusive? Affects: [Refund due date](#{Q})\n")
    e = ev(r)
    ok("E1 an Open issues bullet is added: not confirmed (K4)", not conf(e, FP) and "K4" in e[FP]["confirmed"][1], e[FP])
    r = new("e2", {DP: DOMAIN, FP: FEATURE + f"\n# Open issues\n\n- Known gap: refunds on day 16. Affects: [Refund due date](#{Q})\n", GP: NOTICES})
    confirm_all(r)
    edit(r, FP, f"- Known gap: refunds on day 16. Affects: [Refund due date](#{Q})\n", "")
    ok("E2 removing a bullet (a fixed gap) keeps the confirmation", conf(ev(r), FP), ev(r)[FP])

    r = new("f")
    confirm_all(r)
    edit(r, DP, "Saturday, Sunday or a public holiday", "Sunday or a public holiday")
    e = ev(r)
    ok("F1 a term definition changes: the defining document is not confirmed (K3) and nothing is buildable (B3)",
       not conf(e, DP) and not any(build(e, p) for p in e), e)
    ok("F2 reconfirming the defining document without naming affected documents is refused (section 2)",
       refused(lambda: v.confirm(r, DP, C)))
    v.confirm(r, DP, C, affected=[FP])
    e = ev(r)
    ok("F3 reconfirmed, naming the feature: the feature loses `verified` at once; the unrelated document is buildable again",
       not conf(e, FP) and v.t5.fm_value((r / FP).read_text(), "verified") is None and build(e, GP), e)
    v.confirm(r, FP, C)
    ok("F4 the named feature reconfirmed: buildable", build(ev(r), FP), ev(r)[FP])

    r = new("g")
    confirm_all(r)
    edit(r, DP, "- **working day**: a day other than Saturday, Sunday or a public holiday.\n", "")
    ok("G1 the last term definition removed: still a difference, the confirmer must name affected documents",
       refused(lambda: v.confirm(r, DP, C)))
    v.confirm(r, DP, C, affected=[FP])
    e = ev(r)
    ok("G2 the naming is recorded and acted on (Codex v14 line-73 case)", not conf(e, FP) and build(e, GP), e)

    r = new("h")
    confirm_all(r)
    edit(r, DP, "Saturday, Sunday or a public holiday", "Sunday or a public holiday")
    v.confirm(r, DP, C, affected=[FP])
    edit(r, DP, "description: Refund rules.", "description: Refund rules for the shop.")
    v.confirm(r, DP, C2)
    e = ev(r)
    ok("H1 Fable F1 sequence: the domain reconfirmed later naming none; the feature stays unconfirmed",
       not conf(e, FP), e[FP])

    r = new("i")
    confirm_all(r)
    edit(r, DP, "Saturday, Sunday or a public holiday", "Sunday or a public holiday")
    v.confirm(r, DP, C, affected=[])
    edit(r, DP, "description: Refund rules.", "description: Refund rules for the shop.")
    e = ev(r)
    ok("I1 editing a non-term part of the defining document does not block the bundle (B3 per definition; Fable v11 M1)",
       build(e, GP) and not conf(e, DP), e)

    moved = DOMAIN.replace("# Terms\n\n- **working day**: a day other than Saturday, Sunday or a public holiday.\n\n", "")
    r = new("j")
    confirm_all(r)
    (r / DP).write_text(moved)
    (r / GP).write_text(NOTICES.replace("# Requirements", "# Terms\n\n- **working day**: a day other than Saturday, Sunday or a public holiday.\n\n# Requirements"))
    e = ev(r)
    ok("J1 a term moved between documents: both changed (K3), bundle held back (B3)",
       not conf(e, DP) and not conf(e, GP) and not any(build(e, p) for p in e), e)

    r = new("k")
    confirm_all(r)
    edit(r, DP, "description: Refund rules.", "description: Refund rules.\nstatus: deprecated")
    e = ev(r)
    ok("K1 withdrawn: not confirmed (K1); referencing document not buildable (B2)",
       not conf(e, DP) and not build(e, FP), e)

    r = new("l")
    confirm_all(r)
    (r / "docs/refund/payment.md").write_text((r / FP).read_text())
    e = ev(r)
    ok("L1 a copy at another path is not confirmed (K2)", not conf(e, "docs/refund/payment.md")
       and "K2" in e["docs/refund/payment.md"]["confirmed"][1], e["docs/refund/payment.md"])

    mutual = DOMAIN.replace("- Source: Art. 9(1)[^crd]", f"- Source: Art. 9(1)[^crd]\n- Rationale: Paid out by [Refund due date](refund-payment.md#{Q}); Art. 13[^crd].")
    r = new("m", {DP: mutual, FP: FEATURE, GP: NOTICES})
    confirm_all(r)
    e = ev(r)
    ok("M1 documents referencing each other are buildable together (greatest fixed point)", build(e, DP) and build(e, FP), e)

    tref = DOMAIN.replace("- **working day**: a day other than Saturday, Sunday or a public holiday.",
                          f"- **notice day**: the day in [Notice sent](notices.md#{S}).")
    r = new("n", {DP: tref, FP: FEATURE, GP: NOTICES})
    confirm_all(r, paths=(DP, FP))
    e = ev(r)
    ok("N1 a term definition references an item in an unconfirmed document: nothing is buildable (B2 via the term)",
       not build(e, FP) and "B2" in e[FP]["buildable"][1], e[FP])

    r = new("o")
    given = v.facts(FP, *v.bundle(r))["content"]
    edit(r, FP, "within 14 working days", "within 9 working days")
    ok("O1 the document changed after it was given to the confirming agent: the result is not recorded (section 4)",
       refused(lambda: v.confirm(r, FP, C, given=given)))

    r = new("p")
    confirm_all(r)
    edit(r, DP, "## Withdrawal period\n\n- ID: " + R, "## Withdrawal period\n\n- ID: 1b2c3d4e-0000-4000-8000-0000000000ff")
    e = ev(r)
    ok("P1 a referenced item that no longer exists: K3 fails (and B0)", not conf(e, FP) and "K3" in e[FP]["confirmed"][1], e[FP])

    r = new("q")
    confirm_all(r)
    edit(r, FP, "by: openai/gpt-5.5,", "by: x/forged,")
    ok("Q1 a `verified` event that does not match the entry: not confirmed (K1)", not conf(ev(r), FP), ev(r)[FP])

    failed = [n for n, good in RESULTS if not good]
    print(f"\n{len(RESULTS) - len(failed)}/{len(RESULTS)} passed")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
