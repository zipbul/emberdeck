"""Scenario assertions for proposal v2 (edlink2.py). Usage: python3 -I test_v2.py <empty scratch dir>"""
import importlib.util
import json
import shutil
import subprocess
import sys
from pathlib import Path

spec = importlib.util.spec_from_file_location("edlink2", Path(__file__).with_name("edlink2.py"))
ed = importlib.util.module_from_spec(spec)
spec.loader.exec_module(ed)

RULE = "1b2c3d4e-0000-4000-8000-000000000001"
DEC = "1b2c3d4e-0000-4000-8000-000000000002"
Q1 = "1b2c3d4e-0000-4000-8000-000000000003"
Q2 = "1b2c3d4e-0000-4000-8000-000000000004"
GONE = "1b2c3d4e-0000-4000-8000-000000000006"
NEW1 = "1b2c3d4e-0000-4000-8000-000000000007"
NEW2 = "1b2c3d4e-0000-4000-8000-000000000008"

DOC = f"""---
type: Feature
title: Refund payment
description: Paying the customer back.
---

# Rules

## Withdrawal period

- ID: {RULE}
- Statement: The consumer has 14 days to withdraw.
- Source: Art. 9(1)

# Decisions

## Day counting by delivery country

- ID: {DEC}
- Statement: Deadlines skip the public holidays of the delivery country.
- Rationale: The customer lives there.
- Alternatives: the shop's country.

# Requirements

## Refund due date

- ID: {Q1}
- Statement: The product MUST send the refund within 14 days of the withdrawal.
- Rationale: Carries out [Withdrawal period](#{RULE}) and [Day counting by delivery country](#{DEC}).

## Acknowledgement email

- ID: {Q2}
- Statement: The product MUST email an acknowledgement within 10 minutes.
- Rationale: Shop policy.
"""
LOG = f"# Bundle log\n\n## 2026-11-09\n* **Removal**: `{GONE}` said refunds go by cheque; cheques dropped.\n"

RESULTS = []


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
            p.write_text(text) if isinstance(text, str) else p.write_bytes(text)


def commit(repo, msg="c"):
    sh(repo, "add", "-A")
    sh(repo, "commit", "-qm", msg)


def new_repo(root, name, files):
    repo = root / name
    repo.mkdir()
    sh(repo, "init", "-q")
    write(repo, {"docs/refund.md": DOC, "docs/log.md": LOG, "docs/index.md": "# Index\n",
                 ".emberdeck/config.json": json.dumps({"bundle": "docs", "exclude": ["fixtures/**"],
                                                       "tests": ["tests/**"], "writer": "claude/opus-5.5"}),
                 **files})
    commit(repo, "init")
    return repo


def codes(items):
    return sorted(o["code"] for o in items)


def audit_all(repo, verdict="conforms", auditor="codex/gpt-5.5"):
    s = ed.scan(repo)
    sus, _ = ed.suspects(repo, s)
    vs = []
    for o in sus:
        v = "removed" if o["code"] == "S4" else verdict
        if {"link": o["link"], "verdict": v} not in vs:
            vs.append({"link": o["link"], "verdict": v})
    ed.audit(repo, s, vs, auditor)
    commit(repo, "audit")
    return vs


def main():
    root = Path(sys.argv[1])
    shutil.rmtree(root, ignore_errors=True)
    root.mkdir(parents=True)

    # A. any language, inline, REM, minified, Unicode, awkward paths
    repo = new_repo(root, "a", {
        "src/refund.py": f"REFUND_DAYS = 14  # @ed({Q1})\n# 환불 기한 @ed({DEC})\ndef due(): pass\n",
        "src/app.min.js": f"/* @ed({Q2}) */function a(){{return 1}};/* @ed({Q1}) */function b(){{}}\n",
        "run.bat": f"REM @ed({Q1})\necho run\n",
        "src/a:b c.py": f"# @ed({Q2})\nx = 1\n",
        "data/list.json": f'["@ed({Q2})", "other"]\n',
        "fixtures/example.md": f"Example: @ed(123)\n",
        "tests/test_refund.py": f"# @ed({Q1})\ndef test_due(): pass\n",
        "assets/blob.bin": b"\x00@ed(" + Q1.encode() + b")\x00",
    })
    s = ed.scan(repo)
    ok("A1 no errors in 7 languages/forms incl. inline, REM, minified, Unicode", s["errors"] == [], s["errors"])
    ok("A2 declarations found = 8 (binary skipped, excluded fixture skipped)", len(s["decls"]) == 8, len(s["decls"]))
    mins = [d for d in s["decls"] if d["path"] == "src/app.min.js"]
    ok("A3 two declarations on one minified line keep separate columns",
       len(mins) == 2 and mins[0]["column"] != mins[1]["column"], mins)
    ok("A4 path with colon and space handled", any(d["path"] == "src/a:b c.py" for d in s["decls"]))
    ok("A5 JSON string is a declaration (auditor judges placement)",
       any(d["path"] == "data/list.json" for d in s["decls"]))
    sus, reps = ed.suspects(repo, s)
    ok("A6 every link starts as S1", set(codes(sus)) == {"S1"} and len(sus) == 8, codes(sus))
    ok("A7 R2 for the requirement with no test", {"code": "R2", "id": Q2} in reps, reps)

    # B. errors
    repo = new_repo(root, "b", {
        "src/x.py": f"# @ed(123)\n# @ed({Q1.upper()})\n# @ed({Q1}\n# @ed({GONE})\n# @ed({RULE})\n# @ed({Q1})\n",
    })
    s = ed.scan(repo)
    ok("B1 C1 x3 (short, uppercase, unclosed), C2 x1 with log entry, C3 x1",
       codes(s["errors"]) == ["C1", "C1", "C1", "C2", "C3"], codes(s["errors"]))
    c2 = [e for e in s["errors"] if e["code"] == "C2"][0]
    ok("B2 C2 quotes the removal entry", c2["removed"] and "cheque" in c2["removed"], c2)
    ok("B3 errors carry their own line numbers", [e["line"] for e in s["errors"]] == [1, 2, 3, 4, 5],
       [e["line"] for e in s["errors"]])

    # C. audit, then removal, deletion, rename, role change
    repo = new_repo(root, "c", {
        "src/refund.py": f"# @ed({Q1})\ndef due():\n    return 14\n\n# @ed({DEC})\ndef skip(): pass\n",
        "src/ack.py": f"# @ed({Q2})\ndef ack(): pass\n",
        "src/old.py": f"# @ed({Q2})\ndef legacy(): pass\n",
    })
    audit_all(repo)
    sus, _ = ed.suspects(repo, ed.scan(repo))
    ok("C1 no suspects after audit", sus == [], sus)
    write(repo, {"src/refund.py": "def due():\n    return 14\n\n# @ed(%s)\ndef skip(): pass\n" % DEC,
                 "src/old.py": None})
    sh(repo, "mv", "src/ack.py", "src/acknowledge.py")
    commit(repo)
    sus, _ = ed.suspects(repo, ed.scan(repo))
    got = sorted((o["code"], o["link"][1]) for o in sus)
    ok("C2 removed marker -> S4; deleted file -> S4; rename -> S4 + S1; same-file sibling -> S2",
       got == [("S1", "src/acknowledge.py"), ("S2", "src/refund.py"), ("S4", "src/ack.py"),
               ("S4", "src/old.py"), ("S4", "src/refund.py")], got)
    audit_all(repo)
    write(repo, {".emberdeck/config.json": json.dumps({"bundle": "docs", "tests": ["tests/**", "src/acknowledge.py"],
                                                       "writer": "claude/opus-5.5"})})
    commit(repo)
    sus, _ = ed.suspects(repo, ed.scan(repo))
    got = sorted((o["code"], o["link"][1], o["link"][2]) for o in sus)
    ok("C3 role change -> S4(impl) + S1(test); config change -> S5 on the rest",
       ("S4", "src/acknowledge.py", "impl") in got and ("S1", "src/acknowledge.py", "test") in got
       and ("S5", "src/refund.py", "impl") in got, got)

    # D. item and referenced-item changes; title-only change
    repo = new_repo(root, "d", {"src/refund.py": f"# @ed({Q1})\ndef due(): pass\n# @ed({DEC})\ndef skip(): pass\n"})
    audit_all(repo)
    write(repo, {"docs/refund.md": DOC.replace("## Refund due date", "## Refund deadline")})
    commit(repo)
    sus, _ = ed.suspects(repo, ed.scan(repo))
    ok("D1 title-only change -> no suspect", sus == [], sus)
    write(repo, {"docs/refund.md": DOC.replace("Deadlines skip the public holidays",
                                               "Deadlines skip Sundays and the public holidays")})
    commit(repo)
    sus, _ = ed.suspects(repo, ed.scan(repo))
    ok("D2 referenced decision changed -> S3 on the decision's link and on Q1's link",
       sorted((o["code"], o["link"][0]) for o in sus) == sorted([("S3", DEC), ("S3", Q1)]), sus)

    # E. baseline availability
    repo = new_repo(root, "e", {"src/refund.py": f"# @ed({Q1})\ndef due(): return 14\n"})
    audit_all(repo)
    write(repo, {"src/refund.py": f"# @ed({Q1})\ndef due(): return 15\n"})
    commit(repo)
    sus, _ = ed.suspects(repo, ed.scan(repo))
    ok("E1 S2 with diff available", [(o["code"], o.get("baseline")) for o in sus] == [("S2", "diff")], sus)
    rv = json.loads((repo / ".emberdeck/reviews.json").read_text())
    for e in rv["links"].values():
        e["commit"] = "0" * 40                       # a commit that no clone has (rebased away, shallow)
    (repo / ".emberdeck/reviews.json").write_text(json.dumps(rv))
    sus, _ = ed.suspects(repo, ed.scan(repo))
    ok("E2 baseline gone -> S2 with full review", [(o["code"], o.get("baseline")) for o in sus] == [("S2", "full")],
       sus)

    # F. gap verdict tied to Open issues
    repo = new_repo(root, "f", {"src/ack.py": f"# @ed({Q2})\ndef ack(): pass\n"})
    s = ed.scan(repo)
    try:
        ed.audit(repo, s, [{"link": [Q2, "src/ack.py", "impl"], "verdict": "gap"}], "codex/gpt-5.5")
        ok("F1 gap without Open issues bullet refused", False)
    except SystemExit:
        ok("F1 gap without Open issues bullet refused", True)
    write(repo, {"docs/refund.md": DOC + f"\n# Open issues\n\n- Acknowledgement is sent after 30 minutes today. "
                                         f"Affects: [Acknowledgement email](#{Q2})\n"})
    commit(repo)
    s = ed.scan(repo)
    ed.audit(repo, s, [{"link": [Q2, "src/ack.py", "impl"], "verdict": "gap"}], "codex/gpt-5.5")
    commit(repo)
    sus, _ = ed.suspects(repo, ed.scan(repo))
    ok("F2 gap with bullet -> no suspect", sus == [], sus)
    write(repo, {"docs/refund.md": DOC})
    commit(repo)
    sus, _ = ed.suspects(repo, ed.scan(repo))
    ok("F3 bullet removed -> S6 (re-review: fixed or not?)", codes(sus) == ["S6"], sus)

    # G. auditor independence by configuration
    repo = new_repo(root, "g", {"src/ack.py": f"# @ed({Q2})\ndef ack(): pass\n"})
    try:
        audit_all(repo, auditor="claude/opus-5.5")
        ok("G1 auditor equal to writer refused", False)
    except SystemExit:
        ok("G1 auditor equal to writer refused", True)

    # H. staged snapshot vs working tree
    repo = new_repo(root, "h", {"src/ack.py": f"# @ed({Q2})\ndef ack(): pass\n"})
    write(repo, {"src/ack.py": "# @ed(bad)\ndef ack(): pass\n"})
    ok("H1 unstaged malformed marker: staged check passes", ed.scan(repo, staged=True)["errors"] == [])
    ok("H2 working-tree check sees it", codes(ed.scan(repo)["errors"]) == ["C1"])
    sh(repo, "add", "src/ack.py")
    ok("H3 staged malformed marker: staged check fails", codes(ed.scan(repo, staged=True)["errors"]) == ["C1"])

    # I. merge yields a third version
    repo = new_repo(root, "i", {"src/refund.py": f"# @ed({Q1})\ndef due():\n    return 14\n\n\n\ndef other():\n"
                                                 f"    return 1\n"})
    audit_all(repo)
    sh(repo, "checkout", "-qb", "left")
    write(repo, {"src/refund.py": (repo / "src/refund.py").read_text().replace("return 14", "return 13")})
    commit(repo)
    audit_all(repo)
    sh(repo, "checkout", "-q", "-")
    sh(repo, "checkout", "-qb", "right")
    write(repo, {"src/refund.py": (repo / "src/refund.py").read_text().replace("return 1\n", "return 2\n")})
    commit(repo)
    audit_all(repo)
    r = subprocess.run(["git", "-C", str(repo), "-c", "user.name=t", "-c", "user.email=t@t", "merge", "-q",
                        "--no-edit", "left"], capture_output=True, text=True)
    if r.returncode:                                   # reviews.json conflicts: take ours, digests decide
        sh(repo, "checkout", "--ours", ".emberdeck/reviews.json")
        commit(repo, "merge")
    text = (repo / "src/refund.py").read_text()
    sus, _ = ed.suspects(repo, ed.scan(repo))
    ok("I1 merged file holds both edits and is S2 against either side's review",
       "return 13" in text and "return 2" in text and codes(sus) == ["S2"], (text, sus))

    # J. split item: old ID removed and logged, new IDs created
    repo = new_repo(root, "j", {"src/ack.py": f"# @ed({Q2})\ndef ack(): pass\n"})
    split = DOC.replace(f"""## Acknowledgement email

- ID: {Q2}
- Statement: The product MUST email an acknowledgement within 10 minutes.
- Rationale: Shop policy.
""", f"""## Acknowledgement email sent

- ID: {NEW1}
- Statement: The product MUST email an acknowledgement within 10 minutes.
- Rationale: Shop policy.

## Acknowledgement email content

- ID: {NEW2}
- Statement: The acknowledgement MUST list the withdrawn items.
- Rationale: Shop policy.
""")
    write(repo, {"docs/refund.md": split,
                 "docs/log.md": LOG + f"* **Removal**: `{Q2}` split into `{NEW1}` and `{NEW2}`.\n"})
    commit(repo)
    s = ed.scan(repo)
    ok("J1 marker of a split item -> C2 quoting the split entry",
       codes(s["errors"]) == ["C2"] and "split into" in (s["errors"][0]["removed"] or ""), s["errors"])

    # K. R3: changed file without declarations; navigation absence
    repo = new_repo(root, "k", {"src/ack.py": f"# @ed({Q2})\ndef ack(): pass\n", "src/util.py": "def h(): pass\n"})
    base = sh(repo, "rev-parse", "HEAD").strip()
    write(repo, {"src/util.py": "def h(): return 1\n"})
    commit(repo)
    _, reps = ed.suspects(repo, ed.scan(repo), base)
    ok("K1 R3 lists the changed undeclared file", {"code": "R3", "path": "src/util.py"} in reps, reps)

    failed = [n for n, good in RESULTS if not good]
    print(f"\n{len(RESULTS) - len(failed)}/{len(RESULTS)} passed")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
