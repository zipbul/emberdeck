"""Prototype of trust proposal v6: own confirmation (persisted) and buildable (computed), on format v15 bundles in git.

evaluate(repo, rev) -> {path: {"own": (bool, reasons), "buildable": (bool, reasons), "stale_verified": bool}}
confirm(repo, path, commit, confirmer, sources) records a confirmation of `path` as reviewed at `commit`.
term_review(repo, label, reviewer, affected) records reviews of every pending transition of a term.
Agents are named by commit trailers `Agent: <producer>/<version>` (all of them count).
"""
import os
import re
import importlib.util
from pathlib import Path

_spec = importlib.util.spec_from_file_location("ember_trust5", Path(__file__).with_name("ember_trust5.py"))
t5 = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(t5)
ed, git, sha, read_at, split, fm_blocks, fm_value, set_fm, sections, Refused = (
    t5.ed, t5.git, t5.sha, t5.read_at, t5.split, t5.fm_blocks, t5.fm_value, t5.set_fm, t5.sections, t5.Refused)
load_record, save_record, model, RECORD = t5.load_record, t5.save_record, t5.model, t5.RECORD
LINK = re.compile(r"\[([^\]]*)\]\(([^)#]*)#(" + ed.U4 + r")\)")
EVENT = re.compile(r"^\{\s*by:\s*([^,\s]+)\s*,\s*at:\s*'([^']+)'\s*\}$")


def covered_raw(text):
    fm, body = split(text)
    kept = "\n".join(l for k, ls in fm_blocks(fm) if k not in t5.TRUST_KEYS for l in ls)
    parts = []
    for name, s in sections(body):
        if name == "Open issues":
            s = "\n".join(l for l in s.split("\n") if re.match(r"^\[\^[^\]]+\]:", l))
        if s.strip():
            parts.append(s.strip("\n"))
    return kept + "\n---\n" + "\n\n".join(parts)


def covered(text):
    return ed.REF.sub(lambda m: m.group(1), covered_raw(text))


def event(text):
    v = fm_value(text, "verified")
    m = EVENT.match(v or "")
    return (m.group(1), m.group(2)) if m else None


# ---------- snapshot validation (B0) ----------

def validate(b, docs):
    errors = [e["code"] for e in b["errors"]]
    for path, text in docs.items():
        for title, target, u in LINK.findall(covered_raw(text)):
            it = b["items"].get(u)
            if it is None:
                errors.append(f"B0 {path}: reference to unknown {u}")
                continue
            where = path if not target else os.path.normpath(os.path.join(os.path.dirname(path), target))
            if where != it["doc"]:
                errors.append(f"B0 {path}: reference path {target!r} does not reach {it['doc']}")
            if title != it["title"]:
                errors.append(f"B0 {path}: reference text {title!r} is not the title {it['title']!r}")
    return errors


def facts(path, text, b):
    cov = covered(text)
    own = sorted(u for u, it in b["items"].items() if it["doc"] == path)
    refs = sorted({u for _, _, u in LINK.findall(covered_raw(text)) if u in b["items"]} - set(own))
    return {"content": sha(cov), "items": {u: b["items"][u]["digest"] for u in own},
            "refs": {u: b["items"][u]["digest"] for u in refs},
            "ref_docs": sorted({b["items"][u]["doc"] for u in refs}),
            "bullets": sorted(i["sha"] for i in b["issues"].get(path, [])),
            "terms": {k: v["digest"] for k, v in b["terms"].items()}}


# ---------- history ----------

def shallow(repo):
    return git(repo, "rev-parse", "--is-shallow-repository").stdout.decode().strip() == "true"


def is_ancestor(repo, a, b):
    return git(repo, "merge-base", "--is-ancestor", a, b, ok=(0, 1, 128)).returncode == 0


def commits(repo, start, end):
    """[(commit, [parents])] in (start, end], every commit, merges included."""
    rng = [f"{start}..{end}"] if start else [end]
    out = []
    for line in git(repo, "rev-list", "--parents", *rng).stdout.decode().splitlines():
        cs = line.split()
        out.append((cs[0], cs[1:]))
    return out


def agents(repo, c):
    out = git(repo, "log", "-1", "--format=%(trailers:key=Agent,valueonly,separator=%x1f)", c).stdout.decode()
    return [a.strip() for a in out.strip().split("\x1f") if a.strip()]


def contributors(repo, start, end, view):
    """Agents of commits whose `view` (a function of a commit) differs from every parent's. None = unknown."""
    if shallow(repo):
        return None
    if start and not is_ancestor(repo, start, end):
        start = None                                     # baseline rewritten away: the window starts at creation
    out = set()
    for c, parents in commits(repo, start, end):
        now = view(c)
        if parents and any(view(p) == now for p in parents):
            continue
        if len(parents) == 2 and clean_merge_matches(repo, c, parents, view):
            continue
        if not parents and now is None:
            continue
        names = agents(repo, c)
        if not names or any(model(n) is None for n in names):
            return None
        out.update(names)
    return out


def clean_merge_matches(repo, c, parents, view):
    """True when git's own merge of the parents is clean and gives the commit's view: nobody wrote anything."""
    r = git(repo, "merge-tree", "--write-tree", parents[0], parents[1], ok=(0, 1))
    if r.returncode != 0:
        return False
    tree = r.stdout.decode().split()[0]
    tmp = git(repo, "commit-tree", tree, "-p", parents[0], "-p", parents[1], "-m", "probe").stdout.decode().strip()
    return view(tmp) == view(c)


def doc_view(repo, path):
    def view(c):
        t = read_at(repo, c, path)
        return None if t is None else covered(t)
    return view


# ---------- confirmation ----------

def confirm(repo, path, commit, confirmer, sources=None):
    commit = git(repo, "rev-parse", commit).stdout.decode().strip()
    b, docs = t5.bundle(repo, commit)
    if path not in docs:
        raise Refused(f"{path} is not a concept document at {commit}")
    errs = validate(b, docs)
    if errs:
        raise Refused("decidable checks fail: " + "; ".join(errs))
    if fm_value(docs[path], "status") == "deprecated":
        raise Refused("a deprecated document is not confirmed")
    f = facts(path, docs[path], b)
    for d in f["ref_docs"]:
        if fm_value(docs[d], "status") == "deprecated":
            raise Refused(f"references an item in deprecated {d}")
    rec = load_record(repo)
    prev = rec["docs"].get(path, {}).get("commit")
    ws = contributors(repo, prev, commit, doc_view(repo, path))
    if ws is None:
        raise Refused("writers unknown (missing trailer, unknown id, or shallow history)")
    if model(confirmer) is None or model(confirmer) in {model(w) for w in ws}:
        raise Refused(f"{confirmer} is not independent of the writers {sorted(ws)}")
    at = "2026-11-11T00:00:00Z"
    rec["docs"][path] = {"commit": commit, "by": confirmer, "at": at, "writers": sorted(ws),
                         **{k: f[k] for k in ("content", "items", "refs", "bullets", "terms")},
                         "sources": sources or {}}
    save_record(repo, rec)
    p = Path(repo) / path
    p.write_text(set_fm(set_fm(p.read_text(), "status", None), "verified", f"{{ by: {confirmer}, at: '{at}' }}"))


def term_digest_view(repo, label):
    cache = {}

    def view(c):
        if c not in cache:
            b, _ = t5.bundle(repo, c)
            cache[c] = (b["terms"].get(label) or {}).get("digest")
        return cache[c]
    return view


def term_review(repo, label, reviewer, affected):
    head = git(repo, "rev-parse", "HEAD").stdout.decode().strip()
    b, _ = t5.bundle(repo, head)
    cur = (b["terms"].get(label) or {}).get("digest")
    rec = load_record(repo)
    pending = {(e["terms"].get(label), e["commit"]) for e in rec["docs"].values() if e["terms"].get(label) != cur}
    if not pending:
        raise Refused("no pending change of this term")
    view = term_digest_view(repo, label)
    for frm, base in sorted(pending, key=lambda x: str(x)):
        ws = contributors(repo, base, head, view)
        if ws is None:
            raise Refused("writers of the term change unknown")
        if model(reviewer) is None or model(reviewer) in {model(w) for w in ws}:
            raise Refused(f"{reviewer} wrote the term change or is unknown")
        rec["term_reviews"].append({"term": label, "from": frm, "to": cur, "commit": head, "by": reviewer,
                                    "affected": sorted(affected)})
    save_record(repo, rec)


def term_chain(rec, label, frm, to, path):
    """(covered, names_path) for the reviews leading from `frm` to `to`."""
    pos, seen, named = frm, set(), False
    while pos != to:
        cands = [r for r in rec["term_reviews"] if r["term"] == label and r["from"] == pos and r["to"] != pos]
        if not cands or pos in seen:
            return False, named
        seen.add(pos)
        r = cands[-1]
        named = named or path in r["affected"]
        pos = r["to"]
    return True, named


def evaluate(repo, rev="HEAD"):
    rev = git(repo, "rev-parse", rev).stdout.decode().strip()
    b, docs = t5.bundle(repo, rev)
    rec = load_record(repo, rev)
    errors = validate(b, docs)
    out = {}
    for path, text in docs.items():
        f = facts(path, text, b)
        e = rec["docs"].get(path)
        own, build = [], []
        if fm_value(text, "status") not in (None, "stable"):
            own.append("O1 status")
        if not e:
            own.append("O2 no record entry")
        else:
            if event(text) != (e["by"], e["at"]):
                own.append("O1 verified event does not match the record")
            if (e["content"], e["items"], e["refs"]) != (f["content"], f["items"], f["refs"]):
                own.append("O3 covered content or a referenced item changed")
            if shallow(repo) or not is_ancestor(repo, e["commit"], rev):
                own.append("O4 history since the reviewed commit unavailable")
            else:
                for c, _ in commits(repo, e["commit"], rev):
                    t = read_at(repo, c, path)
                    if t is not None and {i["sha"] for i in ed.parse_doc(t)[2]} - set(e["bullets"]):
                        own.append("O4 an Open issues bullet was added since the reviewed commit")
                        break
                    if t is not None and fm_value(t, "status") == "deprecated":
                        own.append("O4 the document was withdrawn since the reviewed commit")
                        break
            for label in sorted(set(e["terms"]) | set(f["terms"])):
                if e["terms"].get(label) == f["terms"].get(label):
                    continue
                covered_, named = term_chain(rec, label, e["terms"].get(label), f["terms"].get(label), path)
                if named:
                    own.append(f"O5 a term review of '{label}' names this document")
                elif not covered_:
                    build.append(f"B3 term '{label}' changed and is not reviewed")
        if errors:
            build.append("B0 the snapshot fails decidable checks")
        out[path] = {"own": own, "build": build, "deps": f["ref_docs"], "verified": bool(fm_value(text, "verified"))}
    ok = {p: not r["own"] and not r["build"] for p, r in out.items()}
    changed = True
    while changed:                                       # greatest fixed point over references
        changed = False
        for p, r in out.items():
            if ok[p] and any(not ok.get(d, False) for d in r["deps"]):
                ok[p] = False
                r["build"].append("B2 a referenced document is not buildable")
                changed = True
    return {p: {"own": (not r["own"], r["own"]), "buildable": (ok[p], r["own"] + r["build"]),
                "stale_verified": r["verified"] and bool(r["own"])} for p, r in out.items()}
