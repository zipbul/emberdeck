"""Prototype of trust proposal v7. Everything that can be recomputed from git history is recomputed at evaluation.

evaluate(repo, rev) -> {path: {"own": (bool, reasons), "buildable": (bool, reasons), "stale_verified": bool}}
confirm(repo, path, commit, confirmer) and term_review(repo, label, reviewer, affected) append to the record.
"""
import importlib.util
import re
from functools import lru_cache
from pathlib import Path

_spec = importlib.util.spec_from_file_location("ember_trust6", Path(__file__).with_name("ember_trust6.py"))
t6 = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(t6)
t5, ed = t6.t5, t6.ed
git, sha, read_at, fm_value, fm_blocks, split, set_fm, Refused = (
    t6.git, t6.sha, t6.read_at, t6.fm_value, t6.fm_blocks, t6.split, t6.set_fm, t6.Refused)
model, load_record, save_record, RECORD = t6.model, t6.load_record, t6.save_record, t6.RECORD
covered, covered_raw, validate, facts, event, shallow, is_ancestor, commits, agents = (
    t6.covered, t6.covered_raw, t6.validate, t6.facts, t6.event, t6.shallow, t6.is_ancestor, t6.commits, t6.agents)


def rev_of(repo, r):
    return git(repo, "rev-parse", r).stdout.decode().strip()


_bundles = {}


def bundle_at(repo, c):
    key = (str(repo), c)
    if key not in _bundles:
        _bundles[key] = t5.bundle(repo, c)
    return _bundles[key]


def merge_result(repo, parents):
    """Commit holding git's own clean merge of two parents, or None when it conflicts."""
    r = git(repo, "merge-tree", "--write-tree", parents[0], parents[1], ok=(0, 1))
    if r.returncode != 0:
        return None
    tree = r.stdout.decode().split()[0]
    return git(repo, "commit-tree", tree, "-p", parents[0], "-p", parents[1], "-m", "probe").stdout.decode().strip()


def contributors(repo, end, view):
    """Agents of every commit up to `end` that contributed to `view`; None when provenance is unknown.
    A merge contributes unless its result equals git's clean merge of its two parents; choosing a side counts."""
    if shallow(repo):
        return None
    out = set()
    for c, parents in commits(repo, None, end):
        now = view(c)
        if not parents:
            if now is None:
                continue
        elif all(view(p) == now for p in parents):
            continue
        elif len(parents) == 1:
            pass
        elif len(parents) == 2:
            m = merge_result(repo, parents)
            if m is not None and view(m) == now:
                continue
        names = agents(repo, c)
        if not names or any(model(n) is None for n in names):
            return None
        out.update(names)
    return out


def doc_writers(repo, path, end):
    """Every agent that ever contributed to the document: its covered text at this path, and the text of each
    item it holds now, traced by UUID across moves."""
    b, docs = bundle_at(repo, end)
    if path not in docs:
        return None
    ws = contributors(repo, end, lambda c: (lambda t: None if t is None else covered(t))(read_at(repo, c, path)))
    if ws is None:
        return None
    for u, it in b["items"].items():
        if it["doc"] != path:
            continue
        w = contributors(repo, end, lambda c, u=u: (lambda x: x and x["norm"])(bundle_at(repo, c)[0]["items"].get(u)))
        if w is None:
            return None
        ws |= w
    return ws


def term_writers(repo, label, end):
    return contributors(repo, end, lambda c: (bundle_at(repo, c)[0]["terms"].get(label) or {}).get("digest"))


def independent(actor, ws):
    return ws is not None and model(actor) is not None and model(actor) not in {model(w) for w in ws}


def trust_keys_once(text):
    keys = [k for k, _ in fm_blocks(split(text)[0])]
    return keys.count("verified") <= 1 and keys.count("status") <= 1


# ---------- writing the record ----------

def confirm(repo, path, commit, confirmer):
    commit = rev_of(repo, commit)
    b, docs = bundle_at(repo, commit)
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
    ws = doc_writers(repo, path, commit)
    if not independent(confirmer, ws):
        raise Refused(f"{confirmer} is not independent of the writers {sorted(ws) if ws else 'unknown'}")
    rec = load_record(repo)
    at = "2026-11-11T00:00:00Z"
    rec["docs"][path] = {"commit": commit, "by": confirmer, "at": at,
                         **{k: f[k] for k in ("content", "items", "refs", "bullets", "terms")}}
    save_record(repo, rec)
    p = Path(repo) / path
    p.write_text(set_fm(set_fm(p.read_text(), "status", None), "verified", f"{{ by: {confirmer}, at: '{at}' }}"))


def term_review(repo, label, reviewer, affected):
    head = rev_of(repo, "HEAD")
    b, _ = bundle_at(repo, head)
    cur = (b["terms"].get(label) or {}).get("digest")
    if not independent(reviewer, term_writers(repo, label, head)):
        raise Refused(f"{reviewer} wrote a change of '{label}', or its writers are unknown")
    rec = load_record(repo)
    groups = {}
    for p, e in rec["docs"].items():
        if e["terms"].get(label) != cur:
            groups.setdefault(e["terms"].get(label), {})[p] = e["commit"]
    if not groups:
        raise Refused("no pending change of this term")
    for frm, examined in groups.items():
        rec["term_reviews"].append({"term": label, "from": frm, "to": cur, "commit": head, "by": reviewer,
                                    "examined": examined, "affected": sorted(set(affected) & set(examined))})
    save_record(repo, rec)


# ---------- evaluation ----------

def evaluate(repo, rev="HEAD"):
    rev = rev_of(repo, rev)
    b, docs = bundle_at(repo, rev)
    rec = load_record(repo, rev)
    errors = validate(b, docs)
    term_docs = sorted({v["doc"] for v in b["terms"].values()})

    @lru_cache(maxsize=None)
    def review_valid(i):
        r = rec["term_reviews"][i]
        return is_ancestor(repo, r["commit"], rev) and independent(r["by"], term_writers(repo, r["term"], r["commit"]))

    out = {}
    for path, text in docs.items():
        f = facts(path, text, b)
        e = rec["docs"].get(path)
        own, build = [], []
        if fm_value(text, "status") not in (None, "stable") or not trust_keys_once(text):
            own.append("O1 status, or a trust key written twice")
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
                    if t is not None and ({i["sha"] for i in ed.parse_doc(t)[2]} - set(e["bullets"])
                                          or fm_value(t, "status") == "deprecated"):
                        own.append("O4 a bullet was added or the document withdrawn since the reviewed commit")
                        break
            if any(r["examined"].get(path) == e["commit"] and path in r["affected"] and review_valid(i)
                   for i, r in enumerate(rec["term_reviews"])):
                own.append("O5 a term review named this document")
            if not independent(e["by"], doc_writers(repo, path, e["commit"])):
                own.append("O6 the confirmer is not independent of the writers recomputed from history")
            for label in sorted(set(e["terms"]) | set(f["terms"])):
                pos, seen = e["terms"].get(label), set()
                while pos != f["terms"].get(label):
                    nxt = [i for i, r in enumerate(rec["term_reviews"]) if r["term"] == label and r["from"] == pos
                           and r["examined"].get(path) == e["commit"] and review_valid(i)]
                    if not nxt or pos in seen:
                        build.append(f"B3 term '{label}' changed and is not reviewed for this baseline")
                        break
                    seen.add(pos)
                    pos = rec["term_reviews"][nxt[-1]]["to"]
        if errors:
            build.append("B0 the snapshot fails decidable checks")
        deps = sorted(set(f["ref_docs"]) | (set(term_docs) - {path}))
        out[path] = {"own": own, "build": build, "deps": deps, "verified": bool(fm_value(text, "verified"))}
    ok = {p: not r["own"] and not r["build"] for p, r in out.items()}
    changed = True
    while changed:
        changed = False
        for p, r in out.items():
            if ok[p] and any(not ok.get(d, False) for d in r["deps"]):
                ok[p] = False
                r["build"].append("B2/B4 a referenced or term-defining document is not buildable")
                changed = True
    return {p: {"own": (not r["own"], r["own"]), "buildable": (ok[p], r["own"] + r["build"]),
                "stale_verified": r["verified"] and bool(r["own"])} for p, r in out.items()}
