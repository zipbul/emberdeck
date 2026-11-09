"""Scenario assertions for proposal v5 (edlink5.py). Usage: python3 -I test_v3.py <empty scratch dir>"""
import importlib.util
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("edlink5", HERE / "edlink5.py")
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
    rv = ed.reviews_from(snap) if where != "worktree" else ed.reviews_worktree(repo)
    return ed.suspects(repo, snap, ed.scan(snap), rv)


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


def bsha(text, n=0):
    return ed.parse_doc(text)[2][n]["sha"]


GONE_OK = {"match": {"code": "S4"}, "answer": {"verdict": "retired", "evidence": "removed on purpose"}}


def main():
    global ROOT
    ROOT = Path(sys.argv[1])
    shutil.rmtree(ROOT, ignore_errors=True)
    ROOT.mkdir(parents=True)

    # A. forms, paths, completeness, navigation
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
    ok("A1 no errors across inline, REM, minified, Unicode, colon and non-UTF-8 paths", s["errors"] == [], s["errors"])
    ok("A2 9 declarations", len(s["decls"]) == 9, len(s["decls"]))
    ok("A3 counts: binary, excluded, symlink, submodule = 1 each",
       {k: s["counts"][k] for k in ("binary", "excluded", "symlink", "submodule")} ==
       {"binary": 1, "excluded": 1, "symlink": 1, "submodule": 1}, s["counts"])
    weird = [d for d in s["decls"] if d["path"].startswith("src/\udcff")]
    ok("A4 non-UTF-8 path kept losslessly", weird and weird[0]["path"].encode("utf-8", "surrogateescape")
       == b"src/\xff\xfe.py", weird)
    out = subprocess.run(["python3", "-I", str(HERE / "edlink5.py"), str(repo), "where", Q2], capture_output=True)
    lines = [json.loads(x) for x in out.stdout.decode().splitlines()]
    ok("A5 `where` JSON lines carry schema, snapshot, title, doc and review state", len(lines) == 4 and all(
        x["schema"] == 1 and x["snapshot"] == "worktree" and x["title"] and x["review"] == {"open": ["S1"],
                                                                                         "verdict": None}
        for x in lines), lines)

    # B. errors and validation
    repo, pol = new_repo("b", {
        "src/x.py": f"# @ed(123)\n# @ed({Q1.upper()})\n# @ed({Q1}\n# @ed({GONE})\n# @ed({RULE})\n# @ed({Q1})\n"})
    s = scan(repo)
    ok("B1 C1 x3, C2 quoting log.md, C3, each on its own line",
       codes(s["errors"]) == ["C1", "C1", "C1", "C2", "C3"] and [e["line"] for e in s["errors"]] == [1, 2, 3, 4, 5]
       and "cheque" in s["errors"][3]["removed"], s["errors"])
    write(repo, {"docs/other.md": f"---\ntype: Feature\ntitle: Other\n---\n\n# Requirements\n\n## Copy\n\n- ID: {Q1}\n"})
    commit(repo)
    ok("B2 duplicate ID -> D1", "D1" in codes(scan(repo)["errors"]))
    write(repo, {".emberdeck/config.json": cfg(pol, writer="openai/gpt-5.5")})
    commit(repo)
    out, code = ed.gate(repo)
    ok("B3 writer and auditor declaring the same model -> K1 in check and gate", "K1" in codes(scan(repo)["errors"])
       and code == 1, out)

    # C. response validation: nothing changes unless the whole response is valid
    repo, pol = new_repo("c", {"src/ack.py": f"# @ed({Q2})\ndef ack(): pass\n"})
    for name, body in [
        ("C1 unknown verdict", {"default": {"verdict": "banana", "evidence": "x"}}),
        ("C2 suspect not issued", {"extra": [{"sid": "ffffffffffff", "verdict": "conforms", "evidence": "x"}]}),
        ("C3 blank evidence", {"default": {"verdict": "conforms", "evidence": " "}}),
        ("C4 evidence not a string", {"default": {"verdict": "conforms", "evidence": 123}}),
        ("C5 unknown field", {"default": {"verdict": "conforms", "evidence": "x", "note": "y"}}),
        ("C6 bullet on a conforms verdict", {"default": {"verdict": "conforms", "evidence": "x", "bullet": "z"}}),
    ]:
        policy("c", body)
        ok(name + " refused, state unchanged", refused(lambda: ed.audit(repo))
           and not (repo / ".emberdeck/reviews.json").exists())
    write(repo, {"src/bad.py": "# @ed(bad)\n"})
    commit(repo)
    policy("c", {})
    ok("C7 snapshot with errors refused", refused(lambda: ed.audit(repo)))
    write(repo, {"src/bad.py": None})
    commit(repo)
    policy("c", {"skip": ["S1"]})
    audit(repo)
    ok("C8 unanswered suspect stays open", codes(sus(repo)) == ["S1"])
    policy("c", {})
    audit(repo)
    write(repo, {"src/ack.py": f"# @ed({Q2})\ndef ack(): return 1\n",
                 "docs/refund.md": (DOC + FOOT).replace("within 2 working days", "within 1 working day")})
    commit(repo)
    policy("c", {"rules": [{"match": {"code": "S3"}, "answer": {"verdict": "unresolved"}}]})
    audit(repo)
    ok("C9 S2 answered, S3 unresolved on one link -> both stay open", codes(sus(repo)) == ["S2", "S3"], sus(repo))

    # D. removal
    repo, pol = new_repo("d", {"src/ack.py": f"# @ed({Q2})\ndef ack(): pass\n"})
    audit(repo)
    write(repo, {"src/ack.py": "def ack(): pass\n"})
    commit(repo)
    ok("D1 removed declaration -> S4", codes(sus(repo)) == ["S4"], sus(repo))
    policy("d", {"rules": [{"match": {"code": "S4"}, "answer": {"verdict": "retired", "evidence": "dropped"}}]})
    audit(repo)
    rv = ed.reviews_from(ed.Snap(repo, "HEAD"))
    ev = [e for e in rv["events"] if e["suspect"]["code"] == "S4"]
    ok("D2 removal kept in events with its link and evidence; R1 now reported",
       ev and ev[0]["suspect"]["link"][0] == Q2 and ev[0]["evidence"] == "dropped" and sus(repo) == []
       and {"type": "report", "code": "R1", "id": Q2} in ed.reports(repo, ed.Snap(repo, "HEAD"), scan(repo), None),
       ev)
    repo, pol = new_repo("d3", {"src/ack.py": f"# @ed({Q2})\ndef ack(): pass\n"})
    audit(repo)
    gone_doc = (DOC + FOOT).replace(f"- ID: {Q2}", f"- ID: {NEW1}")
    write(repo, {"docs/refund.md": gone_doc, "src/ack.py": f"# @ed({NEW1})\ndef ack(): pass\n",
                 "docs/log.md": LOG + f"* **Removal**: `{Q2}` replaced by `{NEW1}`.\n"})
    commit(repo)
    body = {"rules": [GONE_OK], "dump": str(ROOT / "batch-d3.json")}
    policy("d3", body)
    audit(repo)
    b = json.loads((ROOT / "batch-d3.json").read_text())
    ok("D3 S4 of a deleted item audits without error; batch carries its log.md entry",
       sus(repo) == [] and "replaced by" in b["removed_items"].get(Q2, ""), b.get("removed_items"))

    # E. gaps bound to their own bullet, per link
    doc_ab = DOC + "\n# Open issues\n\n" + ISSUE_A + "\n" + ISSUE_B + "\n" + FOOT
    a_sha, b_sha = bsha(doc_ab, 0), bsha(doc_ab, 1)
    repo, pol = new_repo("e", {"src/ack.py": f"# @ed({Q2})\ndef ack(): pass\n",
                               "src/mail.py": f"# @ed({Q2})\ndef mail(): pass\n"}, doc=doc_ab)
    policy("e", {"rules": [{"match": {"path": "src/ack.py"}, "answer": {"verdict": "gap", "evidence": "slow",
                                                                        "bullet": a_sha}},
                           {"match": {"path": "src/mail.py"}, "answer": {"verdict": "gap", "evidence": "no list",
                                                                         "bullet": b_sha}}]})
    audit(repo)
    ok("E1 two links, two gaps -> no suspect", sus(repo) == [], sus(repo))
    write(repo, {"docs/refund.md": DOC + "\n# Open issues\n\n" + ISSUE_B + "\n" + FOOT})
    commit(repo)
    ok("E2 bullet A removed -> S6 only on the link bound to A",
       [(o["code"], o["link"][1]) for o in sus(repo)] == [("S6", "src/ack.py")], sus(repo))
    repo, pol = new_repo("e2", {"src/ack.py": f"# @ed({Q2})\ndef ack(): pass\n",
                                "src/mail.py": f"# @ed({Q2})\ndef mail(): pass\n"}, doc=doc_ab)
    policy("e2", {"default": {"verdict": "gap", "evidence": "slow", "bullet": a_sha}})
    audit(repo)
    write(repo, {"docs/refund.md": DOC + "\n# Open issues\n\n" + ISSUE_B + "\n" + FOOT})
    commit(repo)
    ok("E3 Codex F1 case: both links on A, unrelated B kept -> S6 on both",
       codes(sus(repo)) == ["S6", "S6"], sus(repo))
    policy("e2", {})
    audit(repo)
    ok("E4 auditor answers conforms -> closed", sus(repo) == [], sus(repo))
    other = f"---\ntype: Feature\ntitle: Other\n---\n\n# Open issues\n\n{ISSUE_A}\n"
    repo, pol = new_repo("e5", {"src/ack.py": f"# @ed({Q2})\ndef ack(): pass\n", "docs/other.md": other})
    policy("e5", {"default": {"verdict": "gap", "evidence": "x", "bullet": bsha(other)}})
    ok("E5 bullet in another document refused", refused(lambda: ed.audit(repo)))
    repo, pol = new_repo("e6", {"src/ack.py": f"# @ed({Q2})\ndef ack(): pass\n"}, doc=doc_ab)
    write(repo, {"docs/refund.md": doc_ab.replace("within 2 working days", "within 3 working days")})
    commit(repo)
    policy("e6", {"default": {"verdict": "gap", "evidence": "x", "bullet": a_sha}})
    audit(repo)
    write(repo, {"src/ack.py": f"# @ed({Q2})\ndef ack(): return 2\n",
                 "docs/refund.md": doc_ab.replace("within 2 working days", "within 4 working days")})
    commit(repo)
    policy("e6", {"rules": [{"match": {"code": "S2"}, "answer": {"verdict": "gap", "evidence": "x", "bullet": a_sha}},
                            {"match": {"code": "S3"}, "answer": {"verdict": "gap", "evidence": "x", "bullet": b_sha}}]})
    ok("E6 two gap verdicts on one link naming different bullets refused", refused(lambda: ed.audit(repo)))

    # F. item and term context
    repo, pol = new_repo("f", {"src/r.py": f"# @ed({Q1})\ndef due(): pass\n", "src/a.py": f"# @ed({Q2})\ndef a(): pass\n"})
    audit(repo)
    write(repo, {"docs/refund.md": (DOC + FOOT).replace("## Refund due date", "## Refund deadline")
                 + "\n[^unused]: Some other source https://example.org\n"})
    commit(repo)
    ok("F1 retitle and an unused footnote -> no suspect", sus(repo) == [], sus(repo))
    write(repo, {"docs/refund.md": DOC + FOOT.replace("oj\n", "oj/eng\n")})
    commit(repo)
    ok("F2 cited source of a referenced rule changed -> S3 on Q1 only",
       [(o["code"], o["link"][0]) for o in sus(repo)] == [("S3", Q1)], sus(repo))
    audit(repo)
    tdoc = (DOC.replace("- **working day**: a day other than Saturday, Sunday or a public holiday.",
                        "- **working day**: a day that is a working day under the shop policy[^pol].")
            + FOOT.replace("oj\n", "oj/eng\n") + "[^pol]: Shop policy https://example.org/v1\n")
    write(repo, {"docs/refund.md": tdoc})
    commit(repo)
    policy("f", {"rules": [{"match": {"code": "S7"}, "answer": {"verdict": "reviewed", "evidence": "no change",
                                                                "affected": []}}]})
    audit(repo)
    write(repo, {"docs/refund.md": tdoc.replace("example.org/v1", "example.org/v2")})
    commit(repo)
    ok("F3 only the source cited by a term definition changed -> S7 (Codex F2)",
       [(o["code"], o.get("term")) for o in sus(repo)] == [("S7", "working day")], sus(repo))
    policy("f", {"rules": [{"match": {"code": "S7"}, "answer": {"verdict": "reviewed", "evidence": "x"}}]})
    ok("F4 S7 reviewed without `affected` refused (Codex F6)", refused(lambda: ed.audit(repo)))
    body = {"rules": [{"match": {"code": "S7"}, "answer": {"verdict": "reviewed", "evidence": "Q2 counts days",
                                                           "affected": [[Q2, "src/a.py", "impl"]]}}],
            "dump": str(ROOT / "batch-f.json")}
    policy("f", body)
    audit(repo)
    b = json.loads((ROOT / "batch-f.json").read_text())
    ok("F5 S7 batch carries old and new definitions (Codex F4)",
       b["changed_terms"]["working day"]["old"] and b["changed_terms"]["working day"]["new"], b["changed_terms"])
    ok("F6 affected link keeps its entry and opens S3 for a full review (Codex G1)",
       [(o["code"], o["link"][1], "full review" in o.get("why", "")) for o in sus(repo)] == [("S3", "src/a.py", True)],
       sus(repo))
    write(repo, {"src/new.py": f"# @ed({Q2})\ndef n(): pass\n",
                 "docs/refund.md": tdoc.replace("example.org/v1", "example.org/v3")})
    commit(repo)
    policy("f", {"rules": [{"match": {"code": "S7"}, "answer": {"verdict": "reviewed", "evidence": "x",
                                                                "affected": [[Q2, "src/new.py", "impl"]]}},
                           {"match": {"code": "S1"}, "answer": {"verdict": "unresolved"}}]})
    audit(repo)
    ok("F7 S7 naming a new link with no entry: no crash, link stays S1 (Codex F3)",
       ("S1", "src/new.py") in [(o["code"], o["link"][1]) for o in sus(repo) if "link" in o], sus(repo))
    policy("f", {})
    audit(repo)
    write(repo, {"docs/refund.md": tdoc.replace("example.org/v1", "example.org/v3")
                 .replace("Deadlines skip the public", "Deadlines skip Sundays and the public")})
    commit(repo)
    ok("F8 referenced decision changed -> S3 on Q1", [(o["code"], o["link"][0]) for o in sus(repo)] == [("S3", Q1)],
       sus(repo))

    # G. snapshots
    repo, pol = new_repo("g", {"src/ack.py": f"# @ed({Q2})\ndef ack(): pass\n"})
    write(repo, {"src/ack.py": "# @ed(bad)\n"})
    sh(repo, "add", "src/ack.py")
    write(repo, {".emberdeck/config.json": cfg(pol, exclude=["src/**"])})
    ok("G1 staged check uses staged config", codes(ed.scan(ed.Snap(repo, "index"))["errors"]) == ["C1"]
       and scan(repo, "worktree")["errors"] == [])
    write(repo, {".emberdeck/config.json": cfg(pol), "src/ack.py": f"# @ed({Q2})\ndef ack(): pass\n",
                 "docs/diagram.png": b"\x89PNG\r\n\x1a\n\x00\x00"})
    sh(repo, "add", "-A")
    ok("G2 staged bundle with a PNG", ed.scan(ed.Snap(repo, "index"))["errors"] == [])
    commit(repo)
    write(repo, {"src/ack.py": f"# @ed({Q2})\ndef ack(): return 'dirty'\n"})
    head = sh(repo, "rev-parse", "HEAD").strip()
    ed.audit(repo)
    out, code = ed.gate(repo)
    ok("G3 gate reads review state from the commit: uncommitted audit result does not count (Codex F5)", code == 1,
       out)
    sh(repo, "add", ".emberdeck/reviews.json")
    sh(repo, "commit", "-qm", "audit")
    out, code = ed.gate(repo)
    summ = out[-1]
    ok("G4 committing reviews.json alone passes the gate; summary names the snapshot (Codex F8)",
       code == 0 and summ["snapshot"] == sh(repo, "rev-parse", "HEAD").strip(), out)
    commit(repo)
    ok("G5 committing the dirty bytes -> S2 with the audited commit as baseline",
       [(o["code"], o.get("baseline")) for o in sus(repo)] == [("S2", head)], sus(repo))
    policy("g", {"dump": str(ROOT / "batch-g.json")})
    audit(repo)
    b = json.loads((ROOT / "batch-g.json").read_text())
    ok("G6 S2 batch carries the file text and the diff from the snapshot",
       "dirty" in b["files"]["src/ack.py"]["text"] and "dirty" in list(b["diffs"].values())[0], b.get("diffs"))

    # H. lost baseline
    repo, pol = new_repo("h", {"src/r.py": f"# @ed({Q1})\ndef due(): return 14\n"})
    audit(repo)
    write(repo, {"src/r.py": f"# @ed({Q1})\ndef due(): return 15\n"})
    rv = json.loads((repo / ".emberdeck/reviews.json").read_text())
    for e in rv["links"].values():
        e["commit"] = "0" * 40
    (repo / ".emberdeck/reviews.json").write_text(json.dumps(rv))
    commit(repo)
    ok("H1 baseline gone -> S2 with baseline null (whole file)",
       [(o["code"], o["baseline"]) for o in sus(repo)] == [("S2", None)], sus(repo))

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

    # K. rename and split
    repo, pol = new_repo("k", {"src/ack.py": f"# @ed({Q2})\ndef ack(): pass\n"})
    audit(repo)
    sh(repo, "mv", "src/ack.py", "src/acknowledge.py")
    commit(repo)
    ok("K1 rename -> S4 + S1", codes(sus(repo)) == ["S1", "S4"], sus(repo))
    policy("k", {"rules": [{"match": {"code": "S4"}, "answer": {"verdict": "moved", "evidence": "renamed"}},
                           {"match": {"code": "S1"}, "answer": {"verdict": "unresolved"}}]})
    audit(repo)
    ok("K2 `moved` closes S4 only; the destination's S1 stays until reviewed (Codex F3)",
       codes(sus(repo)) == ["S1"], sus(repo))
    policy("k", {})
    audit(repo)
    ok("K3 destination reviewed -> no suspects", sus(repo) == [], sus(repo))
    write(repo, {"docs/refund.md": (DOC + FOOT).replace(f"- ID: {Q2}", f"- ID: {NEW1}"),
                 "docs/log.md": LOG + f"* **Removal**: `{Q2}` split into `{NEW1}`, `{NEW2}`.\n"})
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
    ok("L2 gate passes after audit; R3 not evaluated without a base", code == 0 and any(
        o.get("code") == "R3" and "not evaluated" in o.get("status", "") for o in out), out)
    out, code = ed.gate(repo, "HEAD", "f" * 40)
    ok("L3 R3 with an unavailable base says so", any(o.get("code") == "R3" and "unavailable" in o.get("status", "")
                                                    for o in out), out)


    # V. round-4 findings
    repo, pol = new_repo("v1", {"src/a.py": f"# @ed({Q2})\ndef a(): pass\n"})
    audit(repo)
    write(repo, {"docs/refund.md": (DOC + FOOT).replace("or a public holiday", "or a shop holiday")})
    commit(repo)
    policy("v1", {"rules": [{"match": {"code": "S7"}, "answer": {"verdict": "reviewed", "evidence": "Q2 counts days",
                                                                 "affected": [[Q2, "src/a.py", "impl"]]}}]})
    audit(repo)
    write(repo, {"src/a.py": "def a(): pass\n"})
    commit(repo)
    ok("V1 term-affected link whose declaration is then removed -> S4 (Codex G1)", codes(sus(repo)) == ["S4"],
       sus(repo))

    rdoc = (DOC + FOOT).replace("- **working day**: a day other than Saturday, Sunday or a public holiday.",
                                f"- **working day**: a day counted as in [Withdrawal period](#{RULE}).")
    repo, pol = new_repo("v2", {"src/a.py": f"# @ed({Q2})\ndef a(): pass\n", "src/r.py": f"# @ed({Q1})\ndef r(): pass\n"},
                         doc=rdoc)
    audit(repo)
    write(repo, {"docs/refund.md": rdoc.replace("oj\n", "oj/eng\n")})
    commit(repo)
    ok("V2 source cited by an item the term references changed -> S7 (Codex G4)",
       ("S7", "working day") in [(o["code"], o.get("term")) for o in sus(repo)], sus(repo))
    policy("v2", {"rules": [{"match": {"code": "S7"}, "answer": {"verdict": "unresolved"}},
                            {"match": {"code": "S3"}, "answer": {"verdict": "unresolved"}}],
                  "dump": str(ROOT / "batch-v2.json")})
    audit(repo)
    b = json.loads((ROOT / "batch-v2.json").read_text())
    ok("V3 S7 batch: every linked item as a candidate, with resolved footnotes; glossary with references (Codex G2)",
       set(b["items"]) >= {Q1, Q2} and any("oj/eng" in v for v in b["items"][Q1]["footnotes"].values())
       and RULE in b["terms"]["working day"]["references"] and b["changed_terms"]["working day"]["new"], b["items"])

    repo, pol = new_repo("v3b", {"src/a.py": f"# @ed({Q2})\ndef a(): pass\n"}, doc=rdoc)
    audit(repo)
    write(repo, {"docs/refund.md": rdoc.replace("oj\n", "oj/fra\n")})
    commit(repo)
    policy("v3b", {"rules": [{"match": {"code": "S7"}, "answer": {"verdict": "unresolved"}}],
                   "dump": str(ROOT / "batch-v3b.json")})
    audit(repo)
    b = json.loads((ROOT / "batch-v3b.json").read_text())
    ok("V3b Codex r5 case: no linked item references the rule; the glossary still carries the rule's new citation",
       Q1 not in b["items"] and any("oj/fra" in v for v in b["terms"]["working day"]["footnotes"].values()),
       b["terms"]["working day"])

    repo, pol = new_repo("v4", {"src/a.py": f"# @ed({Q2})\ndef a(): return 'old'\n"})
    policy("v4", {"dump": str(ROOT / "batch-v4a.json")})
    audit(repo)
    b = json.loads((ROOT / "batch-v4a.json").read_text())
    ok("V4 an S1 batch carries the glossary", "working day" in b["terms"], b.get("terms"))
    write(repo, {"src/a.py": None})
    commit(repo)
    policy("v4", {"rules": [GONE_OK], "dump": str(ROOT / "batch-v4b.json")})
    audit(repo)
    b = json.loads((ROOT / "batch-v4b.json").read_text())
    ok("V5 S4 of a deleted file: batch carries the file as reviewed", "return 'old'" in
       list(b["history"].values())[0]["file"]["text"], b.get("history"))

    doc_a = DOC + "\n# Open issues\n\n" + ISSUE_A + "\n" + FOOT
    repo, pol = new_repo("v6", {"src/a.py": f"# @ed({Q2})\ndef a(): pass\n"}, doc=doc_a)
    policy("v6", {"default": {"verdict": "gap", "evidence": "slow", "bullet": bsha(doc_a)}})
    audit(repo)
    write(repo, {"docs/refund.md": DOC + FOOT})
    commit(repo)
    policy("v6", {"default": {"verdict": "unresolved"}, "dump": str(ROOT / "batch-v6.json")})
    audit(repo)
    b = json.loads((ROOT / "batch-v6.json").read_text())
    ok("V6 S6 batch carries the vanished bullet's text", "after 3 days" in list(b["history"].values())[0]["bullet"],
       b.get("history"))

    raw = b"# @ed(" + Q2.encode() + b")\nx = '\xff\xfe'\n"
    repo, pol = new_repo("v7", {"src/latin.py": raw, "src/big.py": f"# @ed({Q1})\n" + "x = 1\n" * 50})
    write(repo, {".emberdeck/config.json": cfg(pol, inline_limit=200)})
    commit(repo)
    policy("v7", {"dump": str(ROOT / "batch-v7.json")})
    audit(repo)
    b = json.loads((ROOT / "batch-v7.json").read_text())
    import base64
    blob = sh(repo, "rev-parse", "HEAD~1:src/big.py").strip()
    ok("V7 non-UTF-8 file delivered losslessly (base64); oversize file by content address only",
       base64.b64decode(b["files"]["src/latin.py"]["base64"]) == raw and b["files"]["src/big.py"]["inline"] is False
       and b["files"]["src/big.py"]["blob"] == blob, b["files"])

    repo, pol = new_repo("v8", {"src/a.py": f"# @ed({Q2})\ndef a(): pass\n"})
    audit(repo)
    write(repo, {"src/a.py": "def a(): pass\n"})
    commit(repo)
    (repo / ".emberdeck/reviews.json").write_text(json.dumps({**ed.empty_reviews(), "audited": "0" * 40}))
    policy("v8", {"skip": ["S4"], "dump": str(ROOT / "batch-v8.json")})
    ed.audit(repo)
    b = json.loads((ROOT / "batch-v8.json").read_text())
    ok("V8 audit ignores an unrelated working-tree state and starts from the snapshot's (Codex G3)",
       [o["code"] for o in b["suspects"]] == ["S4"], b["suspects"])

    repo, pol = new_repo("v9", {"src/a.py": f"# @ed({Q2})\ndef a(): pass\n"})
    policy("v9", {"extra": [{"sid": ["x"], "verdict": "conforms", "evidence": "x"}]})
    ok("V9 unhashable sid refused, not a crash", refused(lambda: ed.audit(repo)))
    write(repo, {".emberdeck/config.json": json.dumps({"bundle": "docs"})})
    commit(repo)
    out, code = ed.gate(repo)
    ok("V10 gate without writer and auditor -> K2", code == 1 and "K2" in codes([o for o in out
                                                                                 if o["type"] == "error"]), out)

    failed = [n for n, good in RESULTS if not good]
    print(f"\n{len(RESULTS) - len(failed)}/{len(RESULTS)} passed")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
