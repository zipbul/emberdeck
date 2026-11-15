"""Scenario assertions for trust proposal v11. Usage: python3 -I test_trust11.py <empty scratch dir>"""
import importlib.util
import json
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("ember_trust11", HERE / "ember_trust11.py")
tr = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tr)
t5test = importlib.util.spec_from_file_location("test_trust5", HERE / "test_trust5.py")
base = importlib.util.module_from_spec(t5test)
t5test.loader.exec_module(base)

A, B, C, D4 = base.A, base.B, base.C, "mistral/mistral-large-3"
R, Q, DOMAIN, FEATURE, DP, FP = base.R, base.Q, base.DOMAIN, base.FEATURE, base.DP, base.FP
RESULTS, ROOT = [], None


def ok(name, cond, detail=""):
    RESULTS.append((name, bool(cond)))
    print(("PASS " if cond else "FAIL ") + name + ("" if cond else f"  -- {detail}"))


def sh(repo, *args, check=True):
    r = subprocess.run(["git", "-C", str(repo), *args], capture_output=True, text=True)
    if check and r.returncode:
        raise RuntimeError(f"git {args}: {r.stderr}")
    return r.stdout


def commit(repo, agents, msg="c"):
    sh(repo, "add", "-A")
    trail = [x for a in ([agents] if isinstance(agents, str) else agents or []) for x in ("-m", f"Agent: {a}")]
    if trail:
        trail = ["-m", "\n".join(f"Agent: {a}" for a in ([agents] if isinstance(agents, str) else agents))]
    sh(repo, "commit", "-qm", msg, "--allow-empty", *trail)
    return sh(repo, "rev-parse", "HEAD").strip()


def new_repo(name, files=None, agent=A):
    repo = ROOT / name
    repo.mkdir()
    sh(repo, "init", "-q", "-b", "main")
    sh(repo, "config", "user.name", "t")
    sh(repo, "config", "user.email", "t@t")
    base.write(repo, files or {DP: DOMAIN, FP: FEATURE, "docs/index.md": "# Index\n", "docs/log.md": "# Log\n"})
    commit(repo, agent, "write")
    return repo


edit = base.edit


def head(repo):
    return sh(repo, "rev-parse", "HEAD").strip()


def confirm_all(repo, who=B, paths=(DP, FP)):
    h = head(repo)
    for p in paths:
        tr.confirm(repo, p, h, who)
    return commit(repo, who, "confirm")


def ev(repo, rev="HEAD"):
    return tr.evaluate(repo, rev)


def refused(fn):
    try:
        fn()
        return False
    except tr.Refused:
        return True


def main():
    global ROOT
    ROOT = Path(sys.argv[1])
    shutil.rmtree(ROOT, ignore_errors=True)
    ROOT.mkdir(parents=True)

    # carried over from v5 (same sequences, new API)
    repo = new_repo("t1")
    confirm_all(repo)
    ok("T1 both confirmed and buildable", all(v["own"][0] and v["buildable"][0] for v in ev(repo).values()), ev(repo))
    repo = new_repo("t2")
    c1 = head(repo)
    edit(repo, FP, "within 14 days", "within 10 days")
    commit(repo, A, "edit")
    for p in (DP, FP):
        tr.confirm(repo, p, c1, B)
    commit(repo, B, "confirm")
    e = ev(repo)
    ok("T2 review of C1 does not cover a later edit (O3)", e[DP]["own"][0] and not e[FP]["own"][0], e)
    repo = new_repo("t3")
    confirm_all(repo)
    tr.drop_raw(repo)
    commit(repo, B, "lose")
    e = ev(repo)
    ok("T3 lost record -> own fails (O2), verified stale", not e[FP]["own"][0] and e[FP]["stale_verified"], e)
    repo = new_repo("t5")
    edit(repo, FP, "within 14 days", "within 13 days")
    h = commit(repo, B, "edit")
    ok("T5 writers A and B refused, C accepted", refused(lambda: tr.confirm(repo, FP, h, A))
       and refused(lambda: tr.confirm(repo, FP, h, B)) and not refused(lambda: tr.confirm(repo, FP, h, C)))
    repo = new_repo("t7")
    edit(repo, FP, "within 14 days", "within 11 days")
    h = commit(repo, None, "no trailer")
    ok("T7 a covered change without a trailer -> unknown -> refused", refused(lambda: tr.confirm(repo, FP, h, C)))
    repo = new_repo("t8")
    h = head(repo)
    ok("T8 same declared model label under another producer refused",
       refused(lambda: tr.confirm(repo, FP, h, "claude-code/Claude-Opus-5.5")))

    # N1 current validation (Codex r2 finding 1)
    repo = new_repo("n1")
    confirm_all(repo)
    edit(repo, FP, "[Withdrawal period](refund.md#", "[WRONG TITLE](missing.md#")
    commit(repo, A, "break reference")
    e = ev(repo)
    ok("N1 broken reference after confirmation: own holds (fingerprint), not buildable (B0)",
       e[FP]["own"][0] and not e[FP]["buildable"][0] and any("B0" in w for w in e[FP]["buildable"][1]), e)

    # N2 squash with two agents; N3 merges
    repo = new_repo("n2")
    edit(repo, FP, "within 14 days", "within 7 days")
    h = commit(repo, [A, B], "squash of A and B")
    ok("N2 every Agent trailer counts: A and B refused, C accepted", refused(lambda: tr.confirm(repo, FP, h, A))
       and refused(lambda: tr.confirm(repo, FP, h, B)) and not refused(lambda: tr.confirm(repo, FP, h, C)))
    repo = new_repo("n3", agent=D4)
    sh(repo, "checkout", "-qb", "x")
    edit(repo, FP, "title: Refund payment", "title: Refund payment to customers")
    commit(repo, A, "x")
    sh(repo, "checkout", "-q", "main")
    sh(repo, "checkout", "-qb", "y")
    edit(repo, FP, "within 14 days", "within 6 days")
    commit(repo, B, "y")
    sh(repo, "merge", "-q", "--no-edit", "x")
    h = head(repo)
    ok("N3a clean merge without a trailer adds no writer: A, B, D4 refused; C accepted",
       refused(lambda: tr.confirm(repo, FP, h, A)) and refused(lambda: tr.confirm(repo, FP, h, B))
       and refused(lambda: tr.confirm(repo, FP, h, D4)) and not refused(lambda: tr.confirm(repo, FP, h, C)))
    repo = new_repo("n3b", agent=D4)
    sh(repo, "checkout", "-qb", "x")
    edit(repo, FP, "within 14 days", "within 5 days")
    commit(repo, A, "x")
    sh(repo, "checkout", "-q", "main")
    edit(repo, FP, "within 14 days", "within 4 days")
    commit(repo, B, "main")
    sh(repo, "merge", "-q", "--no-edit", "x", check=False)
    edit(repo, FP, "<<<<<<< HEAD\n", "")
    p = repo / FP
    lines = [l for l in p.read_text().splitlines() if not l.startswith(("=======", ">>>>>>>"))
             and "within 5 days" not in l]
    p.write_text("\n".join(lines).replace("within 4 days", "within 3 days") + "\n")
    sh(repo, "add", "-A")
    sh(repo, "commit", "-qm", "merge resolved by hand")
    h = head(repo)
    ok("N3b a conflict resolution without a trailer makes writers unknown -> refused",
       refused(lambda: tr.confirm(repo, FP, h, C)))

    # N4 rebased baseline; N5 shallow clone
    repo = new_repo("n4")
    confirm_all(repo, who=C)
    edit(repo, FP, "within 14 days", "within 2 days")
    commit(repo, B, "edit")
    rec = tr.read_raw(repo)
    rec["docs"][FP]["commit"] = "0" * 40
    tr.write_raw(repo, rec)
    commit(repo, C, "rewrite record")
    h = head(repo)
    ok("N4 baseline not in history: the window starts at creation, so A (original writer) is refused",
       refused(lambda: tr.confirm(repo, FP, h, A)))
    repo = new_repo("n5")
    clone = ROOT / "n5-shallow"
    subprocess.run(["git", "clone", "-q", "--depth", "1", f"file://{repo}", str(clone)], check=True)
    sh(clone, "config", "user.name", "t")
    sh(clone, "config", "user.email", "t@t")
    ok("N5 shallow clone: writers unknown -> refused", refused(lambda: tr.confirm(clone, FP, head(clone), C)))

    # N6 Open issues per v15 rule 8b; add-then-delete does not restore
    issue = f"\n# Open issues\n\n- Is day 14 inclusive? Candidates: yes, no. Affects: [Refund due date](#{Q})\n"
    repo = new_repo("n6", {DP: DOMAIN, FP: FEATURE + issue})
    confirm_all(repo)
    ok("N6a a document with an open reading can be confirmed (rule 8b is the confirmer's judgement)",
       ev(repo)[FP]["buildable"][0], ev(repo))
    (repo / FP).write_text((repo / FP).read_text() + "- Another question. Affects: [Refund due date](#" + Q + ")\n")
    commit(repo, A, "add")
    (repo / FP).write_text((repo / FP).read_text().replace("- Another question. Affects: [Refund due date](#" + Q + ")\n", ""))
    commit(repo, A, "delete without answer")
    e = ev(repo)
    ok("N6b a bullet added and deleted since the reviewed commit still withdraws own confirmation (O4)",
       not e[FP]["own"][0] and any("O4" in w for w in e[FP]["own"][1]) and e[FP]["stale_verified"], e)

    # N7 term reviews bound to transitions (Codex reproduction)
    repo = new_repo("n7")
    confirm_all(repo)
    edit(repo, DP, "Saturday, Sunday or a public holiday", "Sunday or a public holiday")
    commit(repo, A, "term A->B")
    e = ev(repo)
    ok("N7a0 the term lives in the domain: the domain's own confirmation fails; the feature waits (B3)",
       not e[DP]["own"][0] and any("B3" in w for w in e[FP]["buildable"][1]), e)
    tr.term_review(repo, "working day", B, [])
    tr.confirm(repo, DP, head(repo), B)
    commit(repo, B, "review A->B, reconfirm domain")
    ok("N7a reviewed transition naming nobody, domain reconfirmed: both buildable",
       all(v["buildable"][0] for v in ev(repo).values()), ev(repo))
    edit(repo, DP, "Sunday or a public holiday", "a public holiday")
    commit(repo, A, "term B->C")
    edit(repo, FP, "within 14 days", "within 15 days")
    commit(repo, A, "feature edit")
    tr.confirm(repo, FP, head(repo), B)
    commit(repo, B, "feature reconfirmed under C")
    edit(repo, DP, "other than a public holiday.", "other than Sunday or a public holiday.")
    commit(repo, A, "term C->B")
    e = ev(repo)
    ok("N7b old A->B review is not reused for the feature's C->B change (B3)",
       not e[FP]["buildable"][0] and any("B3" in w for w in e[FP]["buildable"][1]), e)

    # N8 term reviewer independence covers referenced items' citations; removed term
    tdom = DOMAIN.replace("- **working day**: a day other than Saturday, Sunday or a public holiday.",
                          f"- **working day**: a day counted as in [Withdrawal period](#{R}).")
    repo = new_repo("n8", {DP: tdom, FP: FEATURE}, agent=D4)
    confirm_all(repo)
    edit(repo, DP, "dir/2011/83/oj\n", "dir/2011/83/oj/eng\n")
    commit(repo, A, "source changed by A")
    ok("N8a the writer of a referenced item's citation change cannot review the term",
       refused(lambda: tr.term_review(repo, "working day", A, [])))
    repo = new_repo("n8b")
    confirm_all(repo)
    edit(repo, DP, "- **working day**: a day other than Saturday, Sunday or a public holiday.\n", "")
    commit(repo, A, "term removed")
    ok("N8b a removed term needs a known reviewer", refused(lambda: tr.term_review(repo, "working day", None, [])))

    # N9 references from a use case only
    uc = FEATURE + f"\n# Use cases\n\n## Get a refund\n\n- Actor: Customer\n\n1. The customer withdraws within the [Withdrawal period](refund.md#{R}).\n"
    uc = uc.replace(f"- Rationale: Carries out [Withdrawal period](refund.md#{R}).", "- Rationale: Shop policy.")
    no_terms = DOMAIN.replace("# Terms\n\n- **working day**: a day other than Saturday, Sunday or a public holiday.\n\n", "")
    repo = new_repo("n9", {DP: no_terms, FP: uc})
    tr.confirm(repo, FP, head(repo), B)
    commit(repo, B, "feature only")
    e = ev(repo)
    ok("N9 a reference made only from a use case still makes the domain a dependency (B2)",
       not e[FP]["buildable"][0] and any("B2" in w for w in e[FP]["buildable"][1]), e)

    # N10 exact event; N11 withdraw and restore
    repo = new_repo("n10")
    confirm_all(repo)
    edit(repo, FP, "by: openai/gpt-5.5,", "by: openai/gpt-5.5-different,")
    commit(repo, A, "tamper")
    ok("N10 a verified event that differs from the record -> own fails (O1)", not ev(repo)[FP]["own"][0], ev(repo))
    repo = new_repo("n11")
    confirm_all(repo)
    edit(repo, DP, "description: Refund rules.", "description: Refund rules.\nstatus: deprecated")
    commit(repo, A, "withdraw")
    edit(repo, DP, "description: Refund rules.\nstatus: deprecated", "description: Refund rules.")
    commit(repo, A, "restore")
    e = ev(repo)
    ok("N11 withdrawn then restored -> own fails until confirmed again (O4)", not e[DP]["own"][0], e)

    # N12 retitle: domain reconfirmed restores the feature without its own reconfirmation
    repo = new_repo("n12")
    confirm_all(repo)
    edit(repo, DP, "## Withdrawal period", "## Withdrawal deadline")
    edit(repo, FP, "[Withdrawal period]", "[Withdrawal deadline]")
    commit(repo, A, "retitle")
    e = ev(repo)
    ok("N12a retitle: domain own fails; feature own holds, not buildable (B2)", not e[DP]["own"][0]
       and e[FP]["own"][0] and not e[FP]["buildable"][0], e)
    tr.confirm(repo, DP, head(repo), B)
    commit(repo, B, "reconfirm domain")
    ok("N12b domain reconfirmed -> feature buildable again; its verified was never stale",
       ev(repo)[FP]["buildable"][0] and not ev(repo)[FP]["stale_verified"], ev(repo))


    # R. Codex round-3 findings
    repo = new_repo("r1")
    confirm_all(repo)
    edit(repo, DP, "Saturday, Sunday or a public holiday", "Sunday or a public holiday")
    commit(repo, A, "term A->B")
    tr.term_review(repo, "working day", B, [])
    tr.confirm(repo, DP, head(repo), B)
    commit(repo, B, "review, reconfirm domain")
    edit(repo, DP, "Sunday or a public holiday", "Saturday, Sunday or a public holiday")
    commit(repo, A, "term back to A")
    edit(repo, FP, "within 14 days", "within 16 days")
    commit(repo, A, "feature F2")
    tr.term_review(repo, "working day", B, [])
    tr.confirm(repo, DP, head(repo), B)
    tr.confirm(repo, FP, head(repo), B)
    commit(repo, B, "F2 confirmed under A")
    edit(repo, DP, "Saturday, Sunday or a public holiday", "Sunday or a public holiday")
    commit(repo, A, "term A->B again")
    tr.confirm(repo, DP, head(repo), B)
    commit(repo, B, "domain reconfirmed")
    e = ev(repo)
    ok("R1 an old A->B review does not cover F2's baseline (Codex r3 #1)",
       not e[FP]["buildable"][0] and any("B3" in w for w in e[FP]["buildable"][1]), e)

    repo = new_repo("r2")
    confirm_all(repo)
    edit(repo, DP, "Saturday, Sunday or a public holiday", "Sunday or a public holiday")
    commit(repo, A, "term A->B")
    tr.term_review(repo, "working day", B, [FP])
    commit(repo, B, "review names F")
    edit(repo, DP, "Sunday or a public holiday", "Saturday, Sunday or a public holiday")
    commit(repo, A, "term back to A")
    e = ev(repo)
    ok("R2 a naming review stays a withdrawal after the term is reverted (Codex r3 #2)",
       not e[FP]["own"][0] and any("O5" in w for w in e[FP]["own"][1]) and e[FP]["stale_verified"], e)

    repo = new_repo("r3")
    confirm_all(repo)
    rec = tr.read_raw(repo)
    rec["docs"][FP]["by"] = A
    tr.write_raw(repo, rec)
    edit(repo, FP, "by: openai/gpt-5.5,", "by: anthropic/claude-opus-5.5,")
    commit(repo, A, "hand-edited record")
    e = ev(repo)
    ok("R3 a hand-edited record naming the writer as confirmer fails (O6, recomputed) (Codex r3 #3)",
       not e[FP]["own"][0] and any("O6" in w for w in e[FP]["own"][1]) and not e[FP]["buildable"][0], e)

    tf = FEATURE.replace(f"- Rationale: Carries out [Withdrawal period](refund.md#{R}).", "- Rationale: Shop policy.")
    tf = tf.replace("within 14 days", "within 14 working days")
    repo = new_repo("r4", {DP: DOMAIN, FP: tf})
    tr.confirm(repo, FP, head(repo), B)
    commit(repo, B, "feature only")
    e = ev(repo)
    ok("R4 a feature is not buildable while a term-defining document is not (B4) (Codex r3 #4)",
       e[FP]["own"][0] and not e[FP]["buildable"][0], e)

    repo = new_repo("r5", agent=D4)
    sh(repo, "checkout", "-qb", "x")
    edit(repo, FP, "within 14 days", "within 5 days")
    commit(repo, A, "x")
    sh(repo, "checkout", "-q", "main")
    edit(repo, FP, "within 14 days", "within 4 days")
    commit(repo, B, "main")
    sh(repo, "merge", "-q", "--no-edit", "x", check=False)
    sh(repo, "checkout", "--ours", FP)
    sh(repo, "add", "-A")
    sh(repo, "commit", "-qm", "conflict resolved by taking ours, no trailer")
    ok("R5 a conflict resolved by taking one side without a trailer is unknown -> refused (Codex r3 #5)",
       refused(lambda: tr.confirm(repo, FP, head(repo), C)))

    repo = new_repo("r6")
    confirm_all(repo)
    edit(repo, FP, "description: Paying the customer back.", "description: Paying the customer back.\nverified: { by: x/y, at: '2026-01-01T00:00:00Z' }")
    commit(repo, A, "second verified key")
    ok("R6 a second `verified` key fails O1 (Codex r3 #6)", not ev(repo)[FP]["own"][0], ev(repo))

    repo = new_repo("r7")
    sh(repo, "mv", FP, "docs/refund/payment.md")
    commit(repo, C, "C moves the feature")
    ok("R7 after a move, the item's original writer is still a writer (traced by UUID): A refused",
       refused(lambda: tr.confirm(repo, "docs/refund/payment.md", head(repo), A)))


    # C. Codex round-4 findings
    repo = new_repo("c1")
    confirm_all(repo)
    edit(repo, FP, "within 14 days", "within 17 days")
    commit(repo, B, "B edits after confirming")
    e = ev(repo)
    ok("C1 the record keeps no fingerprints; the baseline is recomputed from the reviewed commit (O3) (Codex r4 #1a)",
       not e[FP]["own"][0] and any("O3" in w for w in e[FP]["own"][1])
       and set(tr.read_raw(repo)["docs"][FP]) == {"commit", "by", "at", "sources"}, e)

    repo = new_repo("c2")
    old = head(repo)
    confirm_all(repo)
    edit(repo, DP, "Saturday, Sunday or a public holiday", "Sunday or a public holiday")
    commit(repo, A, "term A->B")
    tr.confirm(repo, DP, head(repo), B)
    rec = tr.read_raw(repo)
    rec["term_reviews"].append({"term": "working day", "commit": old, "by": C,
                                "examined": {FP: rec["docs"][FP]["commit"]}, "affected": []})
    tr.write_raw(repo, rec)
    commit(repo, B, "forged review bound to the old snapshot")
    e = ev(repo)
    ok("C2 a review's end point is recomputed at its commit: a review made at the old snapshot covers nothing (B3) (Codex r4 #1b)",
       not e[FP]["buildable"][0] and any("B3" in w for w in e[FP]["buildable"][1]), e)

    repo = new_repo("c3")
    confirm_all(repo)
    edit(repo, DP, "Saturday, Sunday or a public holiday", "Sunday or a public holiday")
    commit(repo, A, "term A->B")
    tr.term_review(repo, "working day", B, [FP])
    commit(repo, B, "review names F")
    edit(repo, DP, "Sunday or a public holiday", "Saturday, Sunday or a public holiday")
    commit(repo, A, "term back")
    rec = tr.read_raw(repo)
    rec["term_reviews"] = []
    tr.write_raw(repo, rec)
    commit(repo, A, "review deleted from the record")
    e = ev(repo)
    ok("C3 deleting a naming review from the record does not restore F: reviews come from record history (Codex r4 #2)",
       not e[FP]["own"][0] and any("O5" in w for w in e[FP]["own"][1]), e)

    repo = new_repo("c4")
    q1, q2 = "1b2c3d4e-0000-4000-8000-000000000011", "1b2c3d4e-0000-4000-8000-000000000012"
    split_doc = f"""---
type: Feature
title: Refund timing
description: Split from refund payment.
status: draft
---

# Requirements

## Refund sent

- ID: {q1}
- Statement: The product MUST send the refund within 14 days of the withdrawal.
- Rationale: Carries out [Withdrawal period](refund.md#{R}).

## Refund notice

- ID: {q2}
- Statement: The product MUST email the customer when the refund is sent.
- Rationale: Shop policy.
"""
    base.write(repo, {"docs/refund/timing.md": split_doc, FP: None,
                      "docs/log.md": f"# Log\n\n## 2026-11-11\n* **Removal**: `{Q}` split into `{q1}` and `{q2}`.\n"})
    commit(repo, C, "C splits Q into a new document")
    ok("C4 split items under new IDs keep the original writer through log.md lineage: A refused (Codex r4 #3)",
       refused(lambda: tr.confirm(repo, "docs/refund/timing.md", head(repo), A))
       and not refused(lambda: tr.confirm(repo, "docs/refund/timing.md", head(repo), B)))

    prose = FEATURE.replace("# Requirements", "# Purpose\n\nA writes this purpose.\n\n# Requirements")
    repo = new_repo("c5", {DP: DOMAIN, FP: prose})
    sh(repo, "mv", FP, "docs/refund/payment.md")
    edit(repo, "docs/refund/payment.md", f"- ID: {Q}", "- ID: 1b2c3d4e-0000-4000-8000-000000000013")
    base.write(repo, {"docs/log.md": f"# Log\n\n## 2026-11-11\n* **Removal**: `{Q}` re-created.\n"})
    commit(repo, C, "C moves the document in one commit")
    ok("C5 a document moved in one commit keeps its earlier writers (prose included): A refused",
       refused(lambda: tr.confirm(repo, "docs/refund/payment.md", head(repo), A)))

    repo = new_repo("c6")
    confirm_all(repo)
    edit(repo, FP, "within 14 days", "within 18 days")
    commit(repo, B, "B edits")
    edit(repo, FP, "within 18 days", "within 14 days")
    commit(repo, A, "A restores the reviewed text")
    e = ev(repo)
    ok("C6 historical independence: the reviewed text restored, B's confirmation of it holds (documented choice)",
       e[FP]["own"][0], e)

    loop = DOMAIN.replace("- Source: Art. 9(1)[^crd]", f"- Source: Art. 9(1)[^crd]\n- Rationale: Paid by [Refund due date](refund-payment.md#{Q}); Art. 13[^crd].")
    other = "docs/refund/other.md"
    third = f"---\ntype: Feature\ntitle: Other\ndescription: x.\nstatus: draft\n---\n\n# Requirements\n\n## Other\n\n- ID: 1b2c3d4e-0000-4000-8000-000000000021\n- Statement: The product MUST log refunds.\n- Rationale: Shop policy.\n"
    repo = new_repo("c7", {DP: loop, FP: FEATURE, other: third})
    h = head(repo)
    tr.confirm(repo, DP, h, B)
    tr.confirm(repo, other, h, B)
    commit(repo, B, "domain and other confirmed; feature stays draft")
    e = ev(repo)
    ok("C7 B4 needs term documents own-confirmed only: a draft feature the domain references does not block an unrelated document",
       not e[DP]["buildable"][0] and e[other]["buildable"][0], e)


    # D. Codex round-5 findings
    SW, SN = "1b2c3d4e-0000-4000-8000-000000000031", "1b2c3d4e-0000-4000-8000-000000000032"
    f_doc = f"---\ntype: Feature\ntitle: Service\ndescription: x.\nstatus: draft\n---\n\n# Requirements\n\n## Service window\n\n- ID: {SW}\n- Statement: The product MUST accept requests from 08:00 to 18:00.\n- Rationale: Shop policy.\n"
    t_doc = f"---\ntype: Domain\ntitle: Terms\ndescription: x.\nstatus: draft\n---\n\n# Terms\n\n- **service hours**: the interval in [Service window](f.md#{SW}).\n"
    d_doc = f"---\ntype: Feature\ntitle: Notices\ndescription: x.\nstatus: draft\n---\n\n# Requirements\n\n## Notice\n\n- ID: {SN}\n- Statement: The product MUST send a notice for requests received during service hours.\n- Rationale: Shop policy.\n"
    repo = ROOT / "d1"
    repo.mkdir()
    sh(repo, "init", "-q", "-b", "main")
    sh(repo, "config", "user.name", "t")
    sh(repo, "config", "user.email", "t@t")
    base.write(repo, {"docs/svc/f.md": f_doc, "docs/index.md": "# Index\n", "docs/log.md": "# Log\n"})
    commit(repo, A, "A writes F")
    base.write(repo, {"docs/svc/t.md": t_doc})
    commit(repo, B, "B writes the term")
    base.write(repo, {"docs/svc/d.md": d_doc})
    commit(repo, C, "C writes D")
    h = head(repo)
    tr.confirm(repo, "docs/svc/t.md", h, A)
    tr.confirm(repo, "docs/svc/d.md", h, A)
    commit(repo, A, "A confirms T and D")
    e = ev(repo)
    ok("D1 a document using a term whose definition references an unconfirmed item is not buildable (Codex r5 #1)",
       e["docs/svc/t.md"]["own"][0] and e["docs/svc/d.md"]["own"][0] and not e["docs/svc/d.md"]["buildable"][0], e)

    repo = ROOT / "d2"
    repo.mkdir()
    sh(repo, "init", "-q", "-b", "main")
    sh(repo, "config", "user.name", "t")
    sh(repo, "config", "user.email", "t@t")
    base.write(repo, {"docs/svc/d.md": d_doc, "docs/index.md": "# Index\n", "docs/log.md": "# Log\n"})
    commit(repo, C, "C writes D")
    tr.confirm(repo, "docs/svc/d.md", head(repo), B)
    commit(repo, B, "D confirmed before the term exists")
    base.write(repo, {"docs/svc/f.md": f_doc})
    commit(repo, A, "A writes F")
    base.write(repo, {"docs/svc/t.md": t_doc})
    commit(repo, B, "B adds the term referencing F's item")
    ok("D2 the author of an item a new term references cannot review the term (Codex r5 #2)",
       refused(lambda: tr.term_review(repo, "service hours", A, [])))

    repo = new_repo("d3")
    confirm_all(repo)
    sh(repo, "checkout", "-qb", "side")
    edit(repo, DP, "Saturday, Sunday or a public holiday", "Sunday or a public holiday")
    commit(repo, A, "term A->B on side")
    tr.term_review(repo, "working day", B, [FP])
    commit(repo, B, "review names F on side")
    edit(repo, DP, "Sunday or a public holiday", "Saturday, Sunday or a public holiday")
    commit(repo, A, "term back on side")
    sh(repo, "checkout", "-q", "main")
    sh(repo, "merge", "-q", "-s", "ours", "--no-edit", "side")
    e = ev(repo)
    rec_now = tr.read_raw(repo)
    ok("D3 a merge that keeps main's record still finds the side branch's naming review (Codex r5 #3)",
       rec_now["term_reviews"] == [] and not e[FP]["own"][0] and any("O5" in w for w in e[FP]["own"][1]), e)


    # E. Codex round-6 finding: constituents removed later keep their writers
    def e_repo(name, t_text):
        repo = ROOT / name
        repo.mkdir()
        sh(repo, "init", "-q", "-b", "main")
        sh(repo, "config", "user.name", "t")
        sh(repo, "config", "user.email", "t@t")
        base.write(repo, {"docs/svc/f.md": f_doc, "docs/index.md": "# Index\n", "docs/log.md": "# Log\n"})
        commit(repo, A, "A writes F")
        base.write(repo, {"docs/svc/t.md": t_text})
        commit(repo, B, "B writes the term")
        base.write(repo, {"docs/svc/d.md": d_doc})
        commit(repo, C, "C writes D")
        tr.confirm(repo, "docs/svc/d.md", head(repo), B)
        commit(repo, B, "B confirms D")
        return repo

    repo = e_repo("e1", t_doc)
    edit(repo, "docs/svc/f.md", "from 08:00 to 18:00", "from 09:00 to 17:00")
    commit(repo, A, "A changes the referenced item")
    edit(repo, "docs/svc/t.md", f"the interval in [Service window](f.md#{SW}).", "from 09:00 to 17:00.")
    commit(repo, B, "B replaces the reference with a literal")
    ok("E1 reference removed later: its item's writer still cannot review the term (Codex r6)",
       refused(lambda: tr.term_review(repo, "service hours", A, [])))

    repo = e_repo("e2", t_doc)
    edit(repo, "docs/svc/f.md", "from 08:00 to 18:00", "from 09:00 to 17:00")
    commit(repo, A, "A changes the referenced item")
    edit(repo, "docs/svc/t.md", f"- **service hours**: the interval in [Service window](f.md#{SW}).\n", "")
    commit(repo, B, "B removes the term")
    ok("E2 term removed: the referenced item's writer still cannot review the removal (Codex r6)",
       refused(lambda: tr.term_review(repo, "service hours", A, [])))

    cited = (f"---\ntype: Domain\ntitle: Terms\ndescription: x.\nstatus: draft\n---\n\n# Terms\n\n"
             f"- **service hours**: 08:00 to 18:00[^pol].\n\n[^pol]: Shop policy https://example.org/v1\n")
    repo = e_repo("e3", cited)
    edit(repo, "docs/svc/t.md", "example.org/v1", "example.org/v2")
    commit(repo, A, "A changes the cited footnote")
    edit(repo, "docs/svc/t.md", "08:00 to 18:00[^pol].", "08:00 to 18:00.")
    commit(repo, B, "B drops the citation")
    ok("E3 citation removed later: the footnote's writer still cannot review the term (Codex r6)",
       refused(lambda: tr.term_review(repo, "service hours", A, []))
       and not refused(lambda: tr.term_review(repo, "service hours", "google/gemini-3-pro", [])))


    # Q. platform facts: GitHub squash messages, shallow CI clones, parallel branches
    repo = new_repo("q1", agent=D4)
    sh(repo, "checkout", "-qb", "pr")
    edit(repo, FP, "within 14 days", "within 13 days")
    commit(repo, A, "edit by A")
    edit(repo, FP, "within 13 days", "within 12 days")
    commit(repo, B, "edit by B")
    msg = sh(repo, "log", "--format=* %s%n%n%b", "main..pr")
    sh(repo, "checkout", "-q", "main")
    sh(repo, "merge", "-q", "--squash", "pr")
    sh(repo, "commit", "-qm", "PR title (#1)", "-m", msg)
    h = head(repo)
    ok("Q1 GitHub-style squash (PR title + list of commit messages), document created by D4: A's and B's Agent lines in the body count; A, B refused, C accepted",
       refused(lambda: tr.confirm(repo, FP, h, A)) and refused(lambda: tr.confirm(repo, FP, h, B))
       and not refused(lambda: tr.confirm(repo, FP, h, C)))

    repo = new_repo("q2")
    sh(repo, "checkout", "-qb", "pr")
    edit(repo, FP, "within 14 days", "within 13 days")
    commit(repo, A, "edit by A")
    sh(repo, "checkout", "-q", "main")
    sh(repo, "merge", "-q", "--squash", "pr")
    sh(repo, "commit", "-qm", "PR title only (#2)")
    squash = head(repo)
    ok("Q2a squash with the title only: provenance unknown, confirmation refused",
       refused(lambda: tr.confirm(repo, FP, squash, C)))
    sh(repo, "commit", "-q", "--allow-empty", "-m", "Declare provenance", "-m", f"Agent-Of: {squash} {A}",
       "-m", f"Agent: {B}")
    h = head(repo)
    ok("Q2b a later Agent-Of declaration attributes it: the declared writer refused, an independent model accepted (no permanent lock)",
       refused(lambda: tr.confirm(repo, FP, h, A)) and not refused(lambda: tr.confirm(repo, FP, h, C)))

    repo = new_repo("q3")
    clone = ROOT / "q3-shallow"
    subprocess.run(["git", "clone", "-q", "--depth", "1", f"file://{repo}", str(clone)], check=True)
    try:
        tr.evaluate(clone)
        got = "no error"
    except tr.HistoryRequired as e:
        got = str(e)
    ok("Q3 a shallow clone (actions/checkout default) gives an explicit full-history error", "full history" in got, got)

    repo = new_repo("q4", {DP: DOMAIN, FP: FEATURE, "docs/refund/other.md": base.FEATURE.replace(Q, "1b2c3d4e-0000-4000-8000-000000000041").replace("title: Refund payment", "title: Other"),
                           "docs/index.md": "# Index\n", "docs/log.md": "# Log\n"})
    sh(repo, "checkout", "-qb", "pr1")
    tr.confirm(repo, FP, head(repo), B)
    commit(repo, B, "confirm feature")
    sh(repo, "checkout", "-q", "main")
    sh(repo, "checkout", "-qb", "pr2")
    tr.confirm(repo, "docs/refund/other.md", head(repo), B)
    commit(repo, B, "confirm other")
    sh(repo, "checkout", "-q", "main")
    sh(repo, "merge", "-q", "--no-edit", "pr1")
    r = subprocess.run(["git", "-C", str(repo), "merge", "-q", "--no-edit", "pr2"], capture_output=True, text=True)
    e = ev(repo)
    ok("Q4 two branches confirming different documents merge without conflict; both confirmations hold",
       r.returncode == 0 and e[FP]["own"][0] and e["docs/refund/other.md"]["own"][0], (r.stdout + r.stderr, e))

    repo = new_repo("q5")
    sh(repo, "checkout", "-qb", "pr")
    edit(repo, FP, "within 14 days", "within 13 days")
    commit(repo, B, "edit by B")
    sh(repo, "checkout", "-q", "main")
    base.write(repo, {"docs/notes.txt": "x\n"})
    commit(repo, C, "unrelated")
    sh(repo, "checkout", "-q", "pr")
    sh(repo, "rebase", "-q", "main")
    h = head(repo)
    ok("Q5 a rebased branch keeps its Agent lines: B refused, D4 accepted",
       refused(lambda: tr.confirm(repo, FP, h, B)) and not refused(lambda: tr.confirm(repo, FP, h, D4)))


    # S. Codex round 8
    repo = new_repo("s1")
    sh(repo, "checkout", "-qb", "pr")
    edit(repo, FP, "within 14 days", "within 13 days")
    commit(repo, A, "edit on the branch")
    confirm_all(repo)
    sh(repo, "checkout", "-q", "main")
    sh(repo, "merge", "-q", "--squash", "pr")
    sh(repo, "commit", "-qm", "squash of the PR", "-m", f"Agent: {A}\nAgent: {B}")
    e = ev(repo)
    ok("S1a confirmations made on a branch that is squash-merged fail safely on main (reviewed commit not in main's history)",
       not e[FP]["own"][0], e)
    h = head(repo)
    ok("S1b the squash commit names A and B, so B (the branch's confirmer) now counts as a writer and is refused on main",
       refused(lambda: tr.confirm(repo, FP, h, B)))
    confirm_all(repo, who=C)
    ok("S1c a third model confirms against the integrated commit, and it holds", all(v["own"][0] for v in ev(repo).values()),
       ev(repo))

    repo = new_repo("s2")
    confirm_all(repo)
    sh(repo, "checkout", "-qb", "pr")
    edit(repo, DP, "description: Refund rules.", "description: Refund rules.\nstatus: deprecated")
    commit(repo, A, "withdraw")
    edit(repo, DP, "description: Refund rules.\nstatus: deprecated", "description: Refund rules.")
    commit(repo, A, "undo")
    e = ev(repo)
    ok("S2 the gate on the source branch, before a squash, sees the withdrawal and its undo (O4)",
       not e[DP]["own"][0] and any("O4" in w for w in e[DP]["own"][1]), e)

    repo = new_repo("s3")
    confirm_all(repo)
    tr._write_event(repo, {"type": "confirmation", "path": FP, "seq": 9 * 10**18, "commit": head(repo), "by": C,
                           "at": "2099-01-01T00:00:00Z", "sources": {}})
    commit(repo, C, "a later event the document does not name")
    e = ev(repo)
    ok("S3a the event named by `verified` is used, not the latest one", e[FP]["own"][0], e)
    edit(repo, FP, "by: openai/gpt-5.5,", "by: nobody/none,")
    commit(repo, A, "verified names no event")
    ok("S3b `verified` naming no event: O2", not ev(repo)[FP]["own"][0], ev(repo))

    repo = new_repo("s4", agent=D4)
    edit(repo, FP, "within 14 days", "within 13 days")
    sh(repo, "add", "-A")
    sh(repo, "commit", "-qm", "edit", "-m", "Agent: malformed")
    bad = head(repo)
    ok("S4a a malformed `Agent:` line is not a declaration: provenance unknown, refused",
       refused(lambda: tr.confirm(repo, FP, bad, C)))
    sh(repo, "commit", "-q", "--allow-empty", "-m", "declare", "-m", f"Agent-Of: {bad} {A}\nAgent: {B}")
    h = head(repo)
    ok("S4b an Agent-Of declaration repairs it: A refused, C accepted",
       refused(lambda: tr.confirm(repo, FP, h, A)) and not refused(lambda: tr.confirm(repo, FP, h, C)))

    repo = new_repo("s5", agent=D4)
    edit(repo, FP, "within 14 days", "within 13 days")
    x = commit(repo, A, "edit by A")
    tree = sh(repo, "rev-parse", x + "^{tree}").strip()
    parent = sh(repo, "rev-parse", x + "^").strip()
    fake = sh(repo, "commit-tree", tree, "-p", parent, "-m", "edit", "-m", f"Agent: {B}").strip()
    sh(repo, "replace", x, fake)
    ok("S5 git replacement objects are ignored: A, the real writer, is still refused",
       refused(lambda: tr.confirm(repo, FP, x, A)))


    repo = new_repo("s6")
    tr._write_event(repo, {"type": "confirmation", "path": FP, "seq": 9 * 10**18, "commit": head(repo), "by": C,
                           "at": "2099-01-01T00:00:00Z", "sources": {}})
    commit(repo, C, "an old event with a high sequence number")
    edit(repo, FP, "within 14 days", "within 13 days")
    commit(repo, A, "edit")
    reviewed = head(repo)
    confirm_all(repo, who=B)
    rec = tr.read_raw(repo)
    ok("S6 a new confirmation records itself, not an existing high-sequence event (Codex r9)",
       rec["docs"][FP]["by"] == B and rec["docs"][FP]["commit"] == reviewed and ev(repo)[FP]["own"][0],
       (rec["docs"].get(FP), ev(repo)[FP]))

    failed = [n for n, good in RESULTS if not good]
    print(f"\n{len(RESULTS) - len(failed)}/{len(RESULTS)} passed")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
