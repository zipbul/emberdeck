"""Prototype of trust proposal v5 on format v15 bundles in git repositories.

confirm(repo, path, commit, confirmer, sources) records a confirmation of the document at `commit`;
confirmed(repo, rev) returns {path: (bool, reasons)} by conditions P1-P6;
term_review(repo, label, reviewer, affected) records a term review.
Agents are identified by commit trailers `Agent: <producer>/<version>`.
"""
import hashlib
import importlib.util
import json
import re
import subprocess
from pathlib import Path

_spec = importlib.util.spec_from_file_location(
    "edlink5", Path(__file__).resolve().parents[2] / "2026-11-09-code-linkage/sim/edlink5.py")
ed = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(ed)

RECORD = ".emberdeck/confirmations.json"
TRUST_KEYS = {"status", "verified"}
FENCE = re.compile(r"^ {0,3}(`{3,}|~{3,})(.*)$")


class Refused(Exception):
    pass


def sha(s):
    return hashlib.sha256(s.encode() if isinstance(s, str) else s).hexdigest()


def git(repo, *args, ok=(0,)):
    r = subprocess.run(["git", "-C", str(repo), *args], capture_output=True)
    if r.returncode not in ok:
        raise RuntimeError(f"git {args}: {r.stderr.decode()}")
    return r


# ---------- document text ----------

def split(text):
    m = re.match(r"^---\n(.*?)\n---\n", text, re.S)
    return (m.group(1), text[m.end():]) if m else ("", text)


def fm_blocks(fm):
    blocks, cur = [], None
    for line in fm.split("\n"):
        if re.match(r"^[A-Za-z_][\w-]*:", line):
            cur = [line.split(":", 1)[0], [line]]
            blocks.append(cur)
        elif cur is not None:
            cur[1].append(line)
    return blocks


def fm_value(text, key):
    for k, ls in fm_blocks(split(text)[0]):
        if k == key:
            return "\n".join(ls).split(":", 1)[1].strip()
    return None


def set_fm(text, key, value):
    fm, body = split(text)
    blocks = [b for b in fm_blocks(fm) if b[0] != key]
    if value is not None:
        blocks.append([key, [f"{key}: {value}"]])
    return "---\n" + "\n".join(l for _, ls in blocks for l in ls) + "\n---\n" + body


def sections(body):
    out, name, buf, fence = [], None, [], None
    for line in body.split("\n"):
        if fence is None and line.startswith("# "):
            out.append((name, "\n".join(buf)))
            name, buf = line[2:].strip(), [line]
            continue
        buf.append(line)
        m = FENCE.match(line)
        if fence is None and m and not (m.group(1)[0] == "`" and "`" in m.group(2)):
            fence = m.group(1)
        elif fence is not None and m and m.group(1)[0] == fence[0] and len(m.group(1)) >= len(fence) \
                and not m.group(2).strip():
            fence = None
    out.append((name, "\n".join(buf)))
    return out


def covered(text):
    """Frontmatter without status and verified; body without the Open issues section, footnote definitions kept;
    references replaced by their target ID."""
    fm, body = split(text)
    kept = "\n".join(l for k, ls in fm_blocks(fm) if k not in TRUST_KEYS for l in ls)
    parts = []
    for name, s in sections(body):
        if name == "Open issues":
            s = "\n".join(l for l in s.split("\n") if re.match(r"^\[\^[^\]]+\]:", l))
        if s.strip():
            parts.append(s.strip("\n"))
    return ed.REF.sub(lambda m: m.group(1), kept + "\n---\n" + "\n\n".join(parts))


# ---------- snapshot ----------

def read_at(repo, rev, path):
    r = git(repo, "show", f"{rev}:{path}", ok=(0, 128))
    return r.stdout.decode() if r.returncode == 0 else None


def bundle(repo, rev):
    snap = ed.Snap(repo, rev)
    c, _ = ed.load_config(snap)
    b = ed.load_bundle(snap, c)
    docs = {}
    for p, (kind, _) in snap.entries().items():
        ps = ed.pstr(p)
        if ps.startswith(c["bundle"] + "/") and ps.endswith(".md") and not ps.endswith(("/index.md", "/log.md")):
            docs[ps] = snap.read(p).decode()
    return b, docs


def doc_facts(path, text, b):
    cov = covered(text)
    own = sorted(u for u, it in b["items"].items() if it["doc"] == path)
    refs = sorted({u for u in ed.REF.findall(cov) if u in b["items"] and b["items"][u]["doc"] != path} |
                  {r for u in own for r in b["items"][u]["refs"] if b["items"].get(r, {}).get("doc") != path})
    return {"content": sha(cov), "items": {u: b["items"][u]["digest"] for u in own},
            "refs": {u: b["items"][u]["digest"] for u in refs if u in b["items"]},
            "ref_docs": sorted({b["items"][u]["doc"] for u in refs if u in b["items"]}),
            "bullets": sorted(i["sha"] for i in b["issues"].get(path, [])),
            "terms": {k: v["digest"] for k, v in b["terms"].items()},
            "status": fm_value(text, "status"), "verified": fm_value(text, "verified")}


# ---------- identities and writers ----------

def model(actor):
    if not actor or "/" not in actor:
        return None
    return actor.rsplit("/", 1)[1].strip().lower() or None


def commit_agent(repo, commit):
    out = git(repo, "log", "-1", "--format=%(trailers:key=Agent,valueonly)", commit).stdout.decode().strip()
    return out.splitlines()[0].strip() if out else None


def writers(repo, path, start, end):
    """Agents of commits that changed the document's covered content in (start, end]. None means unknown."""
    rng = f"{start}..{end}" if start else end
    commits = git(repo, "log", "--format=%H", "--reverse", rng, "--", path).stdout.decode().split()
    out = set()
    for cm in commits:
        before, after = read_at(repo, cm + "^", path), read_at(repo, cm, path)
        if after is None or (before is not None and covered(before) == covered(after)):
            continue
        agent = commit_agent(repo, cm)
        if model(agent) is None:
            return None
        out.add(agent)
    return out


# ---------- record ----------

def load_record(repo, rev=None):
    text = read_at(repo, rev, RECORD) if rev else (Path(repo) / RECORD).read_text() \
        if (Path(repo) / RECORD).exists() else None
    return json.loads(text) if text else {"docs": {}, "term_reviews": []}


def save_record(repo, rec):
    (Path(repo) / ".emberdeck").mkdir(exist_ok=True)
    (Path(repo) / RECORD).write_text(json.dumps(rec, indent=1, sort_keys=True))


def confirm(repo, path, commit, confirmer, sources=None):
    commit = git(repo, "rev-parse", commit).stdout.decode().strip()
    b, docs = bundle(repo, commit)
    if path not in docs:
        raise Refused(f"{path} is not a concept document at {commit}")
    if b["errors"]:
        raise Refused("decidable checks fail: " + ", ".join(e["code"] for e in b["errors"]))
    text = docs[path]
    if fm_value(text, "status") == "deprecated":
        raise Refused("deprecated documents are never confirmed")
    f = doc_facts(path, text, b)
    for d in f["ref_docs"]:
        if fm_value(docs[d], "status") == "deprecated":
            raise Refused(f"references an item in deprecated {d}")
    rec = load_record(repo)
    prev = rec["docs"].get(path, {}).get("commit")
    ws = writers(repo, path, prev, commit)
    if ws is None:
        raise Refused("unknown writer in the window")
    if model(confirmer) is None or model(confirmer) in {model(w) for w in ws}:
        raise Refused(f"{confirmer} is not independent of the writers {sorted(ws)}")
    rec["docs"][path] = {"commit": commit, "confirmer": confirmer, "writers": sorted(ws),
                         **{k: f[k] for k in ("content", "items", "refs", "bullets", "terms")},
                         "sources": sources or {}}
    save_record(repo, rec)
    p = Path(repo) / path
    t = set_fm(set_fm(p.read_text(), "status", None), "verified", f"{{ by: {confirmer}, at: '2026-11-11T00:00:00Z' }}")
    p.write_text(t)


def term_review(repo, label, reviewer, affected):
    head = git(repo, "rev-parse", "HEAD").stdout.decode().strip()
    b, _ = bundle(repo, head)
    cur = (b["terms"].get(label) or {}).get("digest")
    term_doc = (b["terms"].get(label) or {}).get("doc")
    if term_doc:
        changers = set()
        for cm in git(repo, "log", "--format=%H", head, "--", term_doc).stdout.decode().split():
            before, after = read_at(repo, cm + "^", term_doc), read_at(repo, cm, term_doc)
            t_before = re.search(r"^- \*\*" + re.escape(label) + r"\*\*:.*$", before or "", re.M | re.I)
            t_after = re.search(r"^- \*\*" + re.escape(label) + r"\*\*:.*$", after or "", re.M | re.I)
            if (t_before and t_before.group(0)) != (t_after and t_after.group(0)):
                changers.add(model(commit_agent(repo, cm)))
                break                                    # the latest change of the definition
        if None in changers or model(reviewer) in changers:
            raise Refused("the term reviewer wrote the change, or its writer is unknown")
    rec = load_record(repo)
    rec["term_reviews"].append({"term": label, "digest": cur, "by": reviewer, "affected": sorted(affected)})
    save_record(repo, rec)


# ---------- the predicate ----------

def confirmed(repo, rev="HEAD"):
    rev = git(repo, "rev-parse", rev).stdout.decode().strip()
    b, docs = bundle(repo, rev)
    rec = load_record(repo, rev)
    result = {}
    for path, text in docs.items():
        f = doc_facts(path, text, b)
        e = rec["docs"].get(path)
        why = []
        if f["status"] not in (None, "stable") or not f["verified"]:
            why.append("P1 status/verified")
        if not e or e["confirmer"] not in (f["verified"] or ""):
            why.append("P2 no matching record entry")
        else:
            if (e["content"], e["items"], e["refs"]) != (f["content"], f["items"], f["refs"]):
                why.append("P3 covered content or a referenced item changed")
            if set(f["bullets"]) - set(e["bullets"]):
                why.append("P4 Open issues bullet added")
            for label in sorted(set(e["terms"]) | set(f["terms"])):
                if e["terms"].get(label) == f["terms"].get(label):
                    continue
                rv = [r for r in rec["term_reviews"] if r["term"] == label and r["digest"] == f["terms"].get(label)]
                if not rv or path in rv[-1]["affected"]:
                    why.append(f"P6 term '{label}' changed" + ("" if rv else " and not reviewed"))
        for d in f["ref_docs"]:
            if fm_value(docs[d], "status") == "deprecated":
                why.append(f"P5 references deprecated {d}")
        result[path] = [not why, why, f["ref_docs"]]
    changed = True
    while changed:                                       # P5: referenced documents must be confirmed too
        changed = False
        for path, r in result.items():
            if r[0] and any(not result[d][0] for d in r[2]):
                r[0] = False
                r[1].append("P5 a referenced document is not confirmed")
                changed = True
    stale = [p for p, r in result.items() if not r[0] and fm_value(docs[p], "verified")]
    return {p: (r[0], r[1]) for p, r in result.items()}, stale
