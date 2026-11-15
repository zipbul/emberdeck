"""Scenario assertions for trust proposal v5. Usage: python3 -I test_trust5.py <empty scratch dir>"""
import importlib.util
import json
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("ember_trust5", HERE / "ember_trust5.py")
tr = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tr)

A, B, C = "anthropic/claude-opus-5.5", "openai/gpt-5.5", "google/gemini-3-pro"
R = "1b2c3d4e-0000-4000-8000-000000000001"
Q = "1b2c3d4e-0000-4000-8000-000000000003"
DOMAIN = f"""---
type: Domain
title: Refund
description: Refund rules.
sources:
  - id: crd
    resource: https://eur-lex.europa.eu/eli/dir/2011/83/oj
    title: Directive 2011/83/EU
status: draft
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
status: draft
---

# Requirements

## Refund due date

- ID: {Q}
- Statement: The product MUST send the refund within 14 days of the withdrawal.
- Rationale: Carries out [Withdrawal period](refund.md#{R}).
"""
DP, FP = "docs/refund/refund.md", "docs/refund/refund-payment.md"
RESULTS, ROOT = [], None


def ok(name, cond, detail=""):
    RESULTS.append((name, bool(cond)))
    print(("PASS " if cond else "FAIL ") + name + ("" if cond else f"  -- {detail}"))


def sh(repo, *args):
    r = subprocess.run(["git", "-C", str(repo), "-c", "user.name=t", "-c", "user.email=t@t", *args],
                       capture_output=True, text=True)
    if r.returncode:
        raise RuntimeError(f"git {args}: {r.stderr}")
    return r.stdout


def write(repo, files):
    for rel, text in files.items():
        p = repo / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        if text is None:
            p.unlink()
        else:
            p.write_text(text)


def commit(repo, agent, msg="c"):
    sh(repo, "add", "-A")
    args = ["commit", "-qm", msg, "--allow-empty"] + (["-m", f"Agent: {agent}"] if agent else [])
    sh(repo, *args)
    return sh(repo, "rev-parse", "HEAD").strip()


def new_repo(name, files=None, agent=A):
    repo = ROOT / name
    repo.mkdir()
    sh(repo, "init", "-q")
    write(repo, files or {DP: DOMAIN, FP: FEATURE, "docs/index.md": "# Index\n", "docs/log.md": "# Log\n"})
    commit(repo, agent, "write")
    return repo


def edit(repo, path, old, new):
    p = repo / path
    t = p.read_text()
    assert old in t, old
    p.write_text(t.replace(old, new))


def confirm_all(repo, who=B):
    head = sh(repo, "rev-parse", "HEAD").strip()
    for p in (DP, FP):
        tr.confirm(repo, p, head, who)
    return commit(repo, who, "confirm")


def state(repo, rev="HEAD"):
    return tr.confirmed(repo, rev)[0]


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

    # T1 basic
    repo = new_repo("t1")
    ok("T1a draft documents are not confirmed", not any(v[0] for v in state(repo).values()), state(repo))
    confirm_all(repo)
    ok("T1b confirmed by an independent model", all(v[0] for v in state(repo).values()), state(repo))

    # T2 race: review of C1, edit committed as C2 before the record lands
    repo = new_repo("t2")
    c1 = sh(repo, "rev-parse", "HEAD").strip()
    edit(repo, FP, "within 14 days", "within 10 days")
    commit(repo, A, "edit")
    for p in (DP, FP):
        tr.confirm(repo, p, c1, B)
    commit(repo, B, "confirm")
    s = state(repo)
    ok("T2 confirmation of the reviewed commit does not cover a later edit (P3)",
       s[DP][0] and not s[FP][0] and any("P3" in w for w in s[FP][1]), s)

    # T3 record lost; T4 move
    repo = new_repo("t3")
    confirm_all(repo)
    (repo / tr.RECORD).unlink()
    commit(repo, B, "lose record")
    s, stale = tr.confirmed(repo)
    ok("T3 lost record -> not confirmed (P2), and `verified` reported stale",
       not s[FP][0] and FP in stale, (s, stale))
    repo = new_repo("t4")
    confirm_all(repo)
    sh(repo, "mv", FP, "docs/refund/payment.md")
    commit(repo, A, "move")
    s = state(repo)
    ok("T4 moved document is confirmed again (P2)", not s["docs/refund/payment.md"][0], s)

    # T5 several writers; T6 confirmer edits; T7 unknown writer; T8 identities
    repo = new_repo("t5")
    edit(repo, FP, "within 14 days", "within 13 days")
    commit(repo, B, "edit by B")
    head = sh(repo, "rev-parse", "HEAD").strip()
    ok("T5a a writer of the window cannot confirm (A wrote, B edited; A refused)",
       refused(lambda: tr.confirm(repo, FP, head, A)))
    ok("T5b B refused too", refused(lambda: tr.confirm(repo, FP, head, B)))
    tr.confirm(repo, FP, head, C)
    ok("T5c a third model confirms", json.loads((repo / tr.RECORD).read_text())["docs"][FP]["writers"] == sorted([A, B]))
    repo = new_repo("t6")
    edit(repo, FP, "within 14 days", "within 12 days")
    commit(repo, B, "B fixes while reviewing")
    head = sh(repo, "rev-parse", "HEAD").strip()
    ok("T6 a confirmer that edited covered content is a writer and is refused",
       refused(lambda: tr.confirm(repo, FP, head, B)))
    repo = new_repo("t7")
    edit(repo, FP, "within 14 days", "within 11 days")
    commit(repo, None, "no trailer")
    head = sh(repo, "rev-parse", "HEAD").strip()
    ok("T7 a covered change without an agent trailer makes writers unknown: refused",
       refused(lambda: tr.confirm(repo, FP, head, C)))
    repo = new_repo("t8")
    head = sh(repo, "rev-parse", "HEAD").strip()
    ok("T8a same model under another producer string is refused",
       refused(lambda: tr.confirm(repo, FP, head, "claude-code/Claude-Opus-5.5")))
    ok("T8b an id without `/` is unknown and refused", refused(lambda: tr.confirm(repo, FP, head, "gpt")))

    # T9 window: B confirmed A's text; A edits; B may confirm again, A may not
    repo = new_repo("t9")
    confirm_all(repo)
    edit(repo, FP, "within 14 days", "within 9 days")
    head = commit(repo, A, "A edits")
    ok("T9a after a confirmation, the window holds only the new edit's writer: A refused",
       refused(lambda: tr.confirm(repo, FP, head, A)))
    tr.confirm(repo, FP, head, B)
    ok("T9b B may confirm the new revision", True)

    # T10 Open issues
    repo = new_repo("t10")
    confirm_all(repo)
    (repo / FP).write_text((repo / FP).read_text() + f"\n# Open issues\n\n- Is day 14 inclusive? Affects: [Refund due date](#{Q})\n")
    commit(repo, A, "question")
    s = state(repo)
    ok("T10a an added Open issues bullet withdraws confirmation (P4)", not s[FP][0] and any("P4" in w for w in s[FP][1]), s)
    repo = new_repo("t10b", {DP: DOMAIN, FP: FEATURE + f"\n# Open issues\n\n- Known gap: refunds go out on day 16 today. Affects: [Refund due date](#{Q})\n"})
    confirm_all(repo)
    edit(repo, FP, "- Known gap: refunds go out on day 16 today. Affects: [Refund due date](#" + Q + ")\n", "")
    commit(repo, A, "gap fixed")
    ok("T10b removing a bullet keeps confirmation", state(repo)[FP][0], state(repo))

    # T11 dependencies
    repo = new_repo("t11")
    head = sh(repo, "rev-parse", "HEAD").strip()
    tr.confirm(repo, FP, head, B)
    commit(repo, B, "confirm feature only")
    s = state(repo)
    ok("T11a feature confirmed but its domain draft -> feature not confirmed (P5)",
       not s[FP][0] and any("P5" in w for w in s[FP][1]), s)
    tr.confirm(repo, DP, sh(repo, "rev-parse", "HEAD").strip(), B)
    commit(repo, B, "confirm domain")
    ok("T11b domain confirmed -> feature confirmed", state(repo)[FP][0], state(repo))
    mutual = DOMAIN.replace("- Source: Art. 9(1)[^crd]", f"- Source: Art. 9(1)[^crd]\n- Rationale: Paid out by [Refund due date](refund-payment.md#{Q}); see Art. 13[^crd].")
    repo = new_repo("t11c", {DP: mutual, FP: FEATURE})
    confirm_all(repo)
    ok("T11c documents referencing each other are both confirmed", all(v[0] for v in state(repo).values()), state(repo))
    edit(repo, DP, "14 days to withdraw", "fourteen days to withdraw")
    commit(repo, A, "edit domain")
    s = state(repo)
    ok("T11d one changes -> both not confirmed", not s[DP][0] and not s[FP][0], s)

    # T12 referenced context
    repo = new_repo("t12")
    confirm_all(repo)
    edit(repo, DP, "## Withdrawal period", "## Withdrawal deadline")
    edit(repo, FP, "[Withdrawal period]", "[Withdrawal deadline]")
    commit(repo, A, "retitle")
    s = state(repo)
    ok("T12a retitle: the domain's own content changed (P3); the feature's fingerprints hold, only P5 blocks it",
       s[DP][1] == ["P3 covered content or a referenced item changed"]
       and s[FP][1] == ["P5 a referenced document is not confirmed"], s)
    tr.confirm(repo, DP, sh(repo, "rev-parse", "HEAD").strip(), B)
    commit(repo, B, "reconfirm domain")
    ok("T12a2 reconfirming the domain alone restores the feature", state(repo)[FP][0], state(repo))
    edit(repo, DP, "dir/2011/83/oj\n", "dir/2011/83/oj/eng\n")
    commit(repo, A, "source")
    s = state(repo)
    ok("T12b the cited source of a referenced item changed -> feature not confirmed (P3)",
       not s[FP][0] and any("P3" in w for w in s[FP][1]), s)

    # T13 term change and term review
    repo = new_repo("t13")
    confirm_all(repo)
    edit(repo, DP, "Saturday, Sunday or a public holiday", "Sunday or a public holiday")
    commit(repo, A, "term")
    s = state(repo)
    ok("T13a a term change: every document fails P6 until reviewed", all(not v[0] for v in s.values()), s)
    ok("T13b the writer of the term change cannot review it",
       refused(lambda: tr.term_review(repo, "working day", A, [FP])))
    tr.confirm(repo, DP, sh(repo, "rev-parse", "HEAD").strip(), B)
    tr.term_review(repo, "working day", B, [FP])
    commit(repo, B, "review")
    s = state(repo)
    ok("T13c review names the feature: domain (reconfirmed) holds, feature does not", s[DP][0] and not s[FP][0], s)

    # T14 deprecation
    repo = new_repo("t14")
    confirm_all(repo)
    edit(repo, DP, "description: Refund rules.", "description: Refund rules.\nstatus: deprecated")
    commit(repo, A, "withdraw")
    s, stale = tr.confirmed(repo)
    ok("T14a withdrawn domain with `verified` left -> not confirmed, reported stale; feature fails P5",
       not s[DP][0] and DP in stale and not s[FP][0], (s, stale))
    head = sh(repo, "rev-parse", "HEAD").strip()
    ok("T14b a deprecated document is never confirmed", refused(lambda: tr.confirm(repo, DP, head, C)))
    edit(repo, FP, "within 14 days", "within 8 days")
    head = commit(repo, A, "edit feature")
    ok("T14c a document referencing a deprecated document cannot be confirmed",
       refused(lambda: tr.confirm(repo, FP, head, B)))

    # T15 decidable checks
    dup = FEATURE + f"\n## Copy\n\n- ID: {R}\n- Statement: The product MUST copy.\n- Rationale: x.\n"
    repo = new_repo("t15", {DP: DOMAIN, FP: dup})
    head = sh(repo, "rev-parse", "HEAD").strip()
    ok("T15 a bundle failing a decidable check (duplicate ID) cannot be confirmed",
       refused(lambda: tr.confirm(repo, FP, head, B)))

    failed = [n for n, good in RESULTS if not good]
    print(f"\n{len(RESULTS) - len(failed)}/{len(RESULTS)} passed")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
