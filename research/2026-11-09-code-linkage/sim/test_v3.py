"""Scenario assertions for proposal v3 (edlink3.py). Usage: python3 -I test_v3.py <empty scratch dir>"""
import importlib.util
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("edlink3", HERE / "edlink3.py")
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
sources:
  - id: crd
    resource: https://eur-lex.europa.eu/eli/dir/2011/83/oj
    title: Directive 2011/83/EU
---

# Terms

- **working day**: a day other than Saturday, Sunday or a public holiday.

# Rules

## Withdrawal period

- ID: {RULE}
- Statement: The consumer has 14 days to withdraw.
- Source: Art. 9(1)[^crd]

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
- Statement: The product MUST email an acknowledgement within 2 working days.
- Rationale: Shop policy.
"""
FOOT = "\n[^crd]: Directive 2011/83/EU https://eur-lex.europa.eu/eli/dir/2011/83/oj\n"
LOG = f"# Bundle log\n\n## 2026-11-09\n* **Removal**: `{GONE}` said refunds go by cheque; cheques dropped.\n"
ISSUE_A = f"- Acknowledgement goes out after 3 days today. Affects: [Acknowledgement email](#{Q2})"
ISSUE_B = f"- The acknowledgement has no item list yet. Affects: [Acknowledgement email](#{Q2})"
RESULTS = []


def ok(name, cond, detail=""):
    RESULTS.append((name, bool(cond)))
    print(("PASS " if cond else "FAIL ") + name + ("" if cond else f"  -- {detail}"))


def sh(repo, *args, check=True):
    r = subprocess.run(["git", "-C", str(repo), "-c", "user.name=t", "-c", "user.email=t@t", *args],
                       capture_output=True)
    if check and r.returncode:
        raise RuntimeError(f"git {args}: {r.stderr.decode()}")
    return r.stdout.decode(errors="replace")


def write(repo, files):
    for rel, text in files.items():
        p = os.path.join(os.fsencode(str(repo)), rel if isinstance(rel, bytes) else rel.encode())
        os.makedirs(os.path.dirname(p), exist_ok=True)
        if text is None:
            os.unlink(p)
        else:
            with open(p, "wb") as f:
                f.write(text if isinstance(text, bytes) else text.encode())


def commit(repo, msg="c"):
    sh(repo, "add", "-A")
    sh(repo, "commit", "-qm", msg, "--allow-empty")


ROOT = None


def policy(name, body):
    p = ROOT / f"policy-{name}.json"
    p.write_text(json.dumps(body))
    return p


def cfg(pol, **over):
    c = {"bundle": "docs", "exclude": ["fixtures/**"], "tests": ["tests/**"], "writer": "anthropic/claude-opus-5.5",
         "auditor": {"id": "openai/gpt-5.5", "command": ["python3", "-I", str(HERE / "fake_auditor.py"), str(pol)]}}
    c.update(over)
    return json.dumps(c)


def new_repo(name, files, doc=DOC + FOOT, pol=None):
    repo = ROOT / name
    repo.mkdir()
    sh(repo, "init", "-q")
    pol = pol or policy(name, {})
    write(repo, {"docs/refund.md": doc, "docs/log.md": LOG, "docs/index.md": "# Index\n",
                 ".emberdeck/config.json": cfg(pol), **files})
    commit(repo, "init")
    return repo, pol


def scan(repo, where="HEAD"):
    return ed.scan(ed.Snap(repo, where))


def sus(repo, where="HEAD"):
    snap = ed.Snap(repo, where)
    return ed.suspects(repo, snap, ed.scan(snap))


def codes(xs):
    return sorted(o["code"] for o in xs)


def audit(repo):
    r = ed.audit(repo)
    commit(repo, "audit")
    return r


def refused(fn):
    try:
        fn()
        return False
    except ed.Refused:
        return True


def bsha(text):
    return next(i["sha"] for i in ed.parse_doc(text)[2])


def main():
    global ROOT
    ROOT = Path(sys.argv[1])
    shutil.rmtree(ROOT, ignore_errors=True)
    ROOT.mkdir(parents=True)

    # A. forms, paths, completeness
    repo, _ = new_repo("a", {
        "src/refund.py": f"REFUND_DAYS = 14  # @ed({Q1})\n# 환불 기한 @ed({DEC})\ndef due(): pass\n",
        "src/app.min.js": f"/* @ed({Q2}) */function a(){{return 1}};/* @ed({Q1}) */function b(){{}}\n",
        "run.bat": f"REM @ed({Q1})\necho run\n",
        "src/a:b c.py": f"# @ed({Q2})\nx = 1\n",
        b"src/\xff\xfe.py": f"# @ed({Q2})\nx = 1\n",
        "data/list.json": f'["@ed({Q2})", "other"]\n',
        "fixtures/example.md": "Example: @ed(123)\n",
        "tests/test_refund.py": f"# @ed({Q1})\ndef test_due(): pass\n",
        "assets/blob.bin": b"\x00@ed(" + Q1.encode() + b")\x00",
    })
    os.symlink("src/refund.py", repo / "link.py")
    commit(repo)
    sh(repo, "update-index", "--add", "--cacheinfo", "160000," + "a" * 40 + ",vendor/sub")
    sh(repo, "commit", "-qm", "gitlink")
    s = scan(repo)
    ok("A1 no errors across forms incl. inline, REM, minified, Unicode, colon and non-UTF-8 paths",
       s["errors"] == [], s["errors"])
    ok("A2 9 declarations", len(s["decls"]) == 9, len(s["decls"]))
    ok("A3 completeness counts: binary 1, excluded 1, symlink 1, submodule 1",
       {k: s["counts"][k] for k in ("binary", "excluded", "symlink", "submodule")} ==
       {"binary": 1, "excluded": 1, "symlink": 1, "submodule": 1}, s["counts"])
    weird = [d for d in s["decls"] if d["path"].startswith("src/\udcff")]
    ok("A4 non-UTF-8 path kept losslessly", weird and weird[0]["path"].encode("utf-8", "surrogateescape")
       == b"src/\xff\xfe.py", weird)
    ok("A5 every link starts as S1", set(codes(sus(repo))) == {"S1"} and len(sus(repo)) == 9)
    out = subprocess.run(["python3", "-I", str(HERE / "edlink3.py"), str(repo), "where", Q2], capture_output=True)
    lines = [json.loads(x) for x in out.stdout.decode().splitlines()]
    ok("A6 `where` emits JSON lines with schema, title, doc and review state",
       len(lines) == 4 and all(x["schema"] == 1 and x["title"] and x["doc"] and x["review"] == ["S1"] for x in lines),
       lines)

    # B. errors and document validation
    repo, _ = new_repo("b", {
        "src/x.py": f"# @ed(123)\n# @ed({Q1.upper()})\n# @ed({Q1}\n# @ed({GONE})\n# @ed({RULE})\n# @ed({Q1})\n"})
    s = scan(repo)
    ok("B1 C1 x3, C2 x1 quoting log.md, C3 x1, each on its own line",
       codes(s["errors"]) == ["C1", "C1", "C1", "C2", "C3"] and [e["line"] for e in s["errors"]] == [1, 2, 3, 4, 5]
       and "cheque" in s["errors"][3]["removed"], s["errors"])
    write(repo, {"docs/other.md": f"---\ntype: Feature\ntitle: Other\n---\n\n# Requirements\n\n## Copy\n\n- ID: {Q1}\n"})
    commit(repo)
    ok("B2 duplicate ID across documents -> D1", "D1" in codes(scan(repo)["errors"]))

    # C. audit validation
    repo, pol = new_repo("c", {"src/ack.py": f"# @ed({Q2})\ndef ack(): pass\n"})
    policy("c", {"default": {"verdict": "banana", "evidence": "x"}})
    ok("C1 unknown verdict refused", refused(lambda: ed.audit(repo)))
    policy("c", {"extra": [{"sid": "ffffffffffff", "verdict": "conforms", "evidence": "x"}]})
    ok("C2 verdict for a suspect not issued refused", refused(lambda: ed.audit(repo)))
    policy("c", {"default": {"verdict": "conforms", "evidence": " "}})
    ok("C3 empty evidence refused", refused(lambda: ed.audit(repo)))
    write(repo, {".emberdeck/config.json": cfg(pol, writer="openai/gpt-5.5")})
    commit(repo)
    ok("C4 auditor model equal to writer model refused", refused(lambda: ed.audit(repo)))
    write(repo, {".emberdeck/config.json": cfg(pol), "src/bad.py": "# @ed(bad)\n"})
    commit(repo)
    ok("C5 snapshot with scanner errors refused", refused(lambda: ed.audit(repo)))
    write(repo, {"src/bad.py": None})
    commit(repo)
    policy("c", {"skip": ["S1"]})
    audit(repo)
    ok("C6 suspect left unanswered stays open", codes(sus(repo)) == ["S1"])
    policy("c", {})
    audit(repo)
    write(repo, {"src/ack.py": f"# @ed({Q2})\ndef ack(): return 1\n",
                 "docs/refund.md": (DOC + FOOT).replace("within 2 working days", "within 1 working day")})
    commit(repo)
    policy("c", {"rules": [{"match": {"code": "S3"}, "answer": {"verdict": "unresolved"}}]})
    audit(repo)
    ok("C7 link with S2 answered and S3 unresolved keeps both open", codes(sus(repo)) == ["S2", "S3"], sus(repo))
    rv = json.loads((repo / ".emberdeck/reviews.json").read_text())
    run = list(rv["runs"].values())[-1]
    ok("C8 run record holds auditor, command, snapshot, batch and response digests",
       all(run.get(k) for k in ("auditor", "command", "snapshot", "batch", "response")), run)

    # D. removal evidence and lost implementations
    repo, pol = new_repo("d", {"src/ack.py": f"# @ed({Q2})\ndef ack(): pass\n"})
    audit(repo)
    write(repo, {"src/ack.py": "def ack(): pass\n"})
    commit(repo)
    policy("d", {"rules": [{"match": {"code": "S4"}, "answer": {"verdict": "retired", "evidence": "dropped feature"}},
                           {"match": {"code": "S2"}, "answer": {"verdict": "conforms", "evidence": "n/a"}}]})
    audit(repo)
    rv = json.loads((repo / ".emberdeck/reviews.json").read_text())
    ev = [e for e in rv["events"] if e["suspect"]["code"] == "S4"]
    ok("D1 removal keeps its link and evidence in events", ev and ev[0]["suspect"]["link"][0] == Q2
       and ev[0]["evidence"] == "dropped feature", ev)
    repo, pol = new_repo("d2", {"src/ack.py": f"# @ed({Q2})\ndef ack(): pass\n"})
    audit(repo)
    doc_a = DOC + "\n# Open issues\n\n" + ISSUE_A + "\n" + FOOT
    write(repo, {"src/ack.py": None, "docs/refund.md": doc_a})
    commit(repo)
    policy("d2", {"rules": [{"match": {"code": "S4"}, "answer": {"verdict": "lost", "evidence": "deleted by mistake",
                                                                 "bullet": bsha(doc_a)}}]})
    audit(repo)
    ok("D2 lost implementation becomes a gap record; no suspects", sus(repo) == [], sus(repo))
    write(repo, {"docs/refund.md": DOC + FOOT})
    commit(repo)
    ok("D3 its bullet removed while no link exists -> S6", codes(sus(repo)) == ["S6"], sus(repo))

    # E. gap bound to its own bullet
    doc_ab = DOC + "\n# Open issues\n\n" + ISSUE_A + "\n" + ISSUE_B + "\n" + FOOT
    repo, pol = new_repo("e", {"src/ack.py": f"# @ed({Q2})\ndef ack(): pass\n"}, doc=doc_ab)
    policy("e", {"default": {"verdict": "gap", "evidence": "sends after 3 days", "bullet": bsha(doc_ab)}})
    audit(repo)
    ok("E1 gap with its bullet -> no suspect", sus(repo) == [], sus(repo))
    write(repo, {"docs/refund.md": DOC + "\n# Open issues\n\n" + ISSUE_B + "\n" + FOOT})
    commit(repo)
    ok("E2 its bullet removed, another bullet on the same item kept -> S6", "S6" in codes(sus(repo)), sus(repo))
    other = f"---\ntype: Feature\ntitle: Other\n---\n\n# Open issues\n\n{ISSUE_A}\n"
    repo, pol = new_repo("e2", {"src/ack.py": f"# @ed({Q2})\ndef ack(): pass\n", "docs/other.md": other})
    policy("e2", {"default": {"verdict": "gap", "evidence": "x", "bullet": bsha(other)}})
    ok("E3 bullet in another document refused", refused(lambda: ed.audit(repo)))

    # F. item context
    repo, pol = new_repo("f", {"src/r.py": f"# @ed({Q1})\ndef due(): pass\n", "src/a.py": f"# @ed({Q2})\ndef a(): pass\n"})
    audit(repo)
    write(repo, {"docs/refund.md": (DOC + FOOT).replace("## Refund due date", "## Refund deadline")
                 + "\n[^unused]: Some other source https://example.org\n"})
    commit(repo)
    ok("F1 retitle and an unused footnote definition -> no suspect", sus(repo) == [], sus(repo))
    write(repo, {"docs/refund.md": DOC + FOOT.replace("oj\n", "oj/eng\n")})
    commit(repo)
    ok("F2 source of a referenced rule changed (footnote after the last item) -> S3 on Q1 only",
       [(o["code"], o["link"][0]) for o in sus(repo)] == [("S3", Q1)], sus(repo))
    audit(repo)
    write(repo, {"docs/refund.md": DOC.replace("Saturday, Sunday or a public holiday", "Sunday or a public holiday")
                 + FOOT.replace("oj\n", "oj/eng\n")})
    commit(repo)
    ok("F3 term definition changed -> one S7 for the term, no per-link suspect",
       [(o["code"], o.get("term")) for o in sus(repo)] == [("S7", "working day")], sus(repo))
    policy("f", {"rules": [{"match": {"code": "S7"}, "answer": {"verdict": "reviewed", "evidence": "Q2 counts days",
                                                                "affected": [[Q2, "src/a.py", "impl"]]}}]})
    audit(repo)
    ok("F3b links the auditor named as affected reopen as S3", [(o["code"], o["link"][0]) for o in sus(repo)]
       == [("S3", Q2)], sus(repo))
    policy("f", {})
    audit(repo)
    write(repo, {"docs/refund.md": DOC.replace("Saturday, Sunday or a public holiday", "Sunday or a public holiday")
                 .replace("Deadlines skip the public", "Deadlines skip Sundays and the public")
                 + FOOT.replace("oj\n", "oj/eng\n")})
    commit(repo)
    ok("F4 referenced decision changed -> S3 on Q1", [(o["code"], o["link"][0]) for o in sus(repo)] == [("S3", Q1)],
       sus(repo))

    # G. one snapshot per operation
    repo, pol = new_repo("g", {"src/ack.py": f"# @ed({Q2})\ndef ack(): pass\n"})
    write(repo, {"src/ack.py": "# @ed(bad)\n"})
    sh(repo, "add", "src/ack.py")
    write(repo, {".emberdeck/config.json": cfg(pol, exclude=["src/**"])})
    ok("G1 staged check uses the staged config: finds C1 hidden by a working-tree exclude",
       codes(ed.scan(ed.Snap(repo, "index"))["errors"]) == ["C1"] and scan(repo, "worktree")["errors"] == [])
    write(repo, {".emberdeck/config.json": cfg(pol), "src/ack.py": f"# @ed({Q2})\ndef ack(): pass\n",
                 "docs/diagram.png": b"\x89PNG\r\n\x1a\n\x00\x00"})
    sh(repo, "add", "-A")
    ok("G2 staged bundle with a PNG does not crash", ed.scan(ed.Snap(repo, "index"))["errors"] == [])
    commit(repo)
    write(repo, {"src/ack.py": f"# @ed({Q2})\ndef ack(): return 'dirty'\n"})
    audit(repo)                                   # audits HEAD, not the dirty working tree
    rv = json.loads((repo / ".emberdeck/reviews.json").read_text())
    head = sh(repo, "rev-parse", "HEAD~1").strip()
    e = list(rv["links"].values())[0]
    ok("G3 audit records the commit it reviewed and that commit's bytes", e["commit"] == head and e["file"] ==
       ed.sha(sh(repo, "show", f"{head}:src/ack.py").encode()), e)
    commit(repo)
    ok("G4 committing the dirty bytes later -> S2 with a diff baseline",
       [(o["code"], o.get("baseline")) for o in sus(repo)] == [("S2", head)], sus(repo))

    # H. lost baseline
    repo, pol = new_repo("h", {"src/r.py": f"# @ed({Q1})\ndef due(): return 14\n"})
    audit(repo)
    write(repo, {"src/r.py": f"# @ed({Q1})\ndef due(): return 15\n"})
    commit(repo)
    rv = json.loads((repo / ".emberdeck/reviews.json").read_text())
    for e in rv["links"].values():
        e["commit"] = "0" * 40
    (repo / ".emberdeck/reviews.json").write_text(json.dumps(rv))
    ok("H1 baseline commit gone -> S2 with full review", [o.get("baseline", "")[:11] for o in sus(repo, "worktree")]
       == ["unavailable"], sus(repo, "worktree"))

    # I. merge yields a third version
    repo, pol = new_repo("i", {"src/r.py": f"# @ed({Q1})\ndef due():\n    return 14\n\n\n\ndef o():\n    return 1\n"})
    audit(repo)
    sh(repo, "checkout", "-qb", "left")
    write(repo, {"src/r.py": (repo / "src/r.py").read_text().replace("return 14", "return 13")})
    commit(repo)
    audit(repo)
    sh(repo, "checkout", "-q", "-")
    write(repo, {"src/r.py": (repo / "src/r.py").read_text().replace("return 1\n", "return 2\n")})
    commit(repo)
    audit(repo)
    r = subprocess.run(["git", "-C", str(repo), "-c", "user.name=t", "-c", "user.email=t@t", "merge", "-q",
                        "--no-edit", "left"], capture_output=True)
    if r.returncode:
        sh(repo, "checkout", "--ours", ".emberdeck/reviews.json")
        commit(repo, "merge")
    t = (repo / "src/r.py").read_text()
    ok("I1 merged third version -> S2", "return 13" in t and "return 2" in t and codes(sus(repo)) == ["S2"], sus(repo))

    # J. configuration
    repo, pol = new_repo("j", {"src/r.py": f"# @ed({Q1})\ndef due(): pass\n"})
    audit(repo)
    write(repo, {".emberdeck/config.json": json.dumps(json.loads(cfg(pol)), indent=4)})
    commit(repo)
    ok("J1 whitespace-only config change -> no S5", sus(repo) == [], sus(repo))
    write(repo, {".emberdeck/config.json": cfg(pol, exclude=["fixtures/**", "build/**"])})
    commit(repo)
    ok("J2 scope change -> S5", codes(sus(repo)) == ["S5"], sus(repo))

    # K. rename, moved verdict, split item
    repo, pol = new_repo("k", {"src/ack.py": f"# @ed({Q2})\ndef ack(): pass\n"})
    audit(repo)
    sh(repo, "mv", "src/ack.py", "src/acknowledge.py")
    commit(repo)
    ok("K1 rename -> S4 + S1", codes(sus(repo)) == ["S1", "S4"], sus(repo))
    policy("k", {"rules": [{"match": {"code": "S4"}, "answer": {"verdict": "moved", "evidence": "renamed",
                                                                "to": [Q2, "src/nowhere.py", "impl"]}}]})
    ok("K2 moved with a `to` that is not a current link refused", refused(lambda: ed.audit(repo)))
    policy("k", {"rules": [{"match": {"code": "S4"}, "answer": {"verdict": "moved", "evidence": "renamed",
                                                                "to": [Q2, "src/acknowledge.py", "impl"]}}]})
    audit(repo)
    ok("K3 moved with a valid `to` -> no suspects", sus(repo) == [], sus(repo))
    split = (DOC + FOOT).replace(f"- ID: {Q2}", f"- ID: {NEW1}")
    write(repo, {"docs/refund.md": split, "docs/log.md": LOG + f"* **Removal**: `{Q2}` split into `{NEW1}`, `{NEW2}`.\n"})
    commit(repo)
    s = scan(repo)
    ok("K4 declaration of a split item -> C2 quoting the split", codes(s["errors"]) == ["C2"]
       and "split into" in s["errors"][0]["removed"], s["errors"])

    # L. gate and R3
    repo, pol = new_repo("l", {"src/r.py": f"# @ed({Q1})\ndef due(): pass\n", "src/util.py": "def h(): pass\n"})
    base = sh(repo, "rev-parse", "HEAD").strip()
    write(repo, {"src/util.py": "def h(): return 1\n"})
    commit(repo)
    out, code = ed.gate(repo, "HEAD", base)
    ok("L1 gate fails on open suspects and lists R3", code == 1 and {"type": "report", "code": "R3",
       "path": "src/util.py"} in out, out)
    audit(repo)
    out, code = ed.gate(repo, "HEAD", None)
    ok("L2 gate passes after audit; R3 says not evaluated without a base", code == 0 and any(
        o.get("code") == "R3" and "not evaluated" in o.get("status", "") for o in out), out)
    out, code = ed.gate(repo, "HEAD", "f" * 40)
    ok("L3 R3 with an unavailable base says so", any(o.get("code") == "R3" and "unavailable" in o.get("status", "")
                                                    for o in out), out)

    failed = [n for n, good in RESULTS if not good]
    print(f"\n{len(RESULTS) - len(failed)}/{len(RESULTS)} passed")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
