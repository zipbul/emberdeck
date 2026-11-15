"""Prototype of trust proposal v9. The record holds only who confirmed which commit when, and what term reviews
examined and named; every fingerprint, endpoint and writer set is recomputed from git history at evaluation.
Term reviews are collected from every ancestral version of the record, so deleting one does not erase it.
"""
import importlib.util
import json
import re
from functools import lru_cache
from pathlib import Path

_spec = importlib.util.spec_from_file_location("ember_trust7", Path(__file__).with_name("ember_trust7.py"))
t7 = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(t7)
t6, t5, ed = t7.t6, t7.t5, t7.ed
git, sha, read_at, fm_value, set_fm, Refused = t7.git, t7.sha, t7.read_at, t7.fm_value, t7.set_fm, t7.Refused
model, load_record, save_record, RECORD = t7.model, t7.load_record, t7.save_record, t7.RECORD
validate, facts, event, shallow, is_ancestor, commits = (t7.validate, t7.facts, t7.event, t7.shallow,
                                                         t7.is_ancestor, t7.commits)
bundle_at, contributors, covered, independent, trust_keys_once, rev_of = (
    t7.bundle_at, t7.contributors, t7.covered, t7.independent, t7.trust_keys_once, t7.rev_of)
SPAN = re.compile(r"`(" + ed.U4 + r")`")


# ---------- baselines recomputed from the reviewed commit ----------

def baseline(repo, path, commit):
    """Facts of `path` at `commit`, or None when the commit or the document is unavailable."""
    if git(repo, "cat-file", "-e", commit + "^{commit}", ok=(0, 1, 128)).returncode != 0:
        return None
    b, docs = bundle_at(repo, commit)
    if path not in docs:
        return None
    return facts(path, docs[path], b), docs[path]


def term_digest(repo, label, commit):
    return (bundle_at(repo, commit)[0]["terms"].get(label) or {}).get("digest")


# ---------- writers with lineage ----------

def lineage(repo, uuids, end):
    """Close a set of item IDs over log.md Removal entries at `end`: an entry naming an ID in a code span links every
    ID named in that entry (the removed item and what replaces it)."""
    log = read_at(repo, end, "docs/log.md") or ""
    entries = [set(SPAN.findall(l)) for l in log.splitlines() if l.startswith("* **Removal**")]
    out, changed = set(uuids), True
    while changed:
        changed = False
        for e in entries:
            if e & out and not e <= out:
                out |= e
                changed = True
    return out


def created_by_move(repo, path, end):
    """Concept documents deleted in a commit that created `path` (a move or a split done in one commit)."""
    out = []
    for c in git(repo, "log", "--no-renames", "--format=%H", "--diff-filter=A", end, "--", path).stdout.decode().split():
        if not git(repo, "rev-list", "--parents", "-n", "1", c).stdout.decode().split()[1:]:
            continue
        gone = git(repo, "diff", "--no-renames", "--name-only", "--diff-filter=D", c + "^", c, "--",
                   "docs").stdout.decode().split()
        out += [(g, c + "^") for g in gone if g.endswith(".md") and not g.endswith(("/index.md", "/log.md"))]
    return out


def doc_writers(repo, path, end, seen=None):
    seen = seen or set()
    if (path, end) in seen:
        return set()
    seen.add((path, end))
    b, docs = bundle_at(repo, end)
    if path not in docs:
        return None
    ws = contributors(repo, end, lambda c: (lambda t: None if t is None else covered(t))(read_at(repo, c, path)))
    if ws is None:
        return None
    held = {u for u, it in b["items"].items() if it["doc"] == path}
    for u in sorted(lineage(repo, held, end)):
        w = contributors(repo, end, lambda c, u=u: (lambda x: x and x["norm"])(bundle_at(repo, c)[0]["items"].get(u)))
        if w is None:
            return None
        ws |= w
    for old, at in created_by_move(repo, path, end):
        w = doc_writers(repo, old, at, seen)
        if w is None:
            return None
        ws |= w
    return ws


def term_writers(repo, label, end):
    """Writers of a term's fingerprint up to `end`: the definition line, and the historical union of its constituents
    (every item it referenced and every footnote it or those items cited, at any commit up to `end`), each traced over
    its whole history, so a reference or citation removed later, or the term removed, keeps its writers."""
    ws = contributors(repo, end, lambda c: (bundle_at(repo, c)[0]["terms"].get(label) or {}).get("text"))
    if ws is None:
        return None
    refs, cites = set(), set()
    for c, _ in commits(repo, None, end):
        b, _ = bundle_at(repo, c)
        tm = b["terms"].get(label)
        if not tm:
            continue
        cites |= {(tm["doc"], f) for f in re.findall(r"\[\^([^\]]+)\](?!:)", tm["text"])}
        for u in set(re.findall(ed.U4, tm["text"])) & set(b["items"]):
            refs.add(u)
            it = b["items"][u]
            cites |= {(it["doc"], f) for f in re.findall(r"\[\^([^\]]+)\](?!:)", it["body"])}
    for u in sorted(lineage(repo, refs, end)):
        w = contributors(repo, end, lambda c, u=u: (lambda x: x and x["norm"])(bundle_at(repo, c)[0]["items"].get(u)))
        if w is None:
            return None
        ws |= w
    for doc, f in sorted(cites):
        w = contributors(repo, end, lambda c, doc=doc, f=f: (lambda t: t and ed.parse_doc(t)[1].get(f))(
            read_at(repo, c, doc)))
        if w is None:
            return None
        ws |= w
    return ws


# ---------- record ----------

def all_reviews(repo, rev):
    """Term reviews from every version of the record that is an ancestor of `rev` (append-only by history)."""
    seen, out, blobs = set(), [], set()
    for c in git(repo, "rev-list", rev).stdout.decode().split():   # every reachable commit; no simplification
        r = git(repo, "rev-parse", "--verify", "-q", f"{c}:{RECORD}", ok=(0, 1, 128))
        blob = r.stdout.decode().strip()
        if r.returncode != 0 or not blob or blob in blobs:
            continue
        blobs.add(blob)
        text = git(repo, "cat-file", "blob", blob).stdout.decode()
        for r in (json.loads(text).get("term_reviews", []) if text else []):
            k = json.dumps(r, sort_keys=True)
            if k not in seen:
                seen.add(k)
                out.append(r)
    return out


def confirm(repo, path, commit, confirmer, sources=None):
    commit = rev_of(repo, commit)
    b, docs = bundle_at(repo, commit)
    if path not in docs:
        raise Refused(f"{path} is not a concept document at {commit}")
    errs = validate(b, docs)
    if errs:
        raise Refused("decidable checks fail: " + "; ".join(errs))
    if fm_value(docs[path], "status") == "deprecated":
        raise Refused("a deprecated document is not confirmed")
    for d in facts(path, docs[path], b)["ref_docs"]:
        if fm_value(docs[d], "status") == "deprecated":
            raise Refused(f"references an item in deprecated {d}")
    ws = doc_writers(repo, path, commit)
    if not independent(confirmer, ws):
        raise Refused(f"{confirmer} is not independent of the writers {sorted(ws) if ws else 'unknown'}")
    rec = load_record(repo)
    at = "2026-11-11T00:00:00Z"
    rec["docs"][path] = {"commit": commit, "by": confirmer, "at": at, "sources": sources or {}}
    save_record(repo, rec)
    p = Path(repo) / path
    p.write_text(set_fm(set_fm(p.read_text(), "status", None), "verified", f"{{ by: {confirmer}, at: '{at}' }}"))


def term_review(repo, label, reviewer, affected):
    head = rev_of(repo, "HEAD")
    cur = term_digest(repo, label, head)
    rec = load_record(repo)
    examined = {p: e["commit"] for p, e in rec["docs"].items() if term_digest(repo, label, e["commit"]) != cur}
    if not examined:
        raise Refused("no pending change of this term")
    if not independent(reviewer, term_writers(repo, label, head)):
        raise Refused(f"{reviewer} wrote a change of '{label}', or its writers are unknown")
    rec["term_reviews"].append({"term": label, "commit": head, "by": reviewer, "examined": examined,
                                "affected": sorted(set(affected) & set(examined))})
    save_record(repo, rec)


# ---------- evaluation ----------

def evaluate(repo, rev="HEAD"):
    rev = rev_of(repo, rev)
    b, docs = bundle_at(repo, rev)
    rec = load_record(repo, rev)
    reviews = all_reviews(repo, rev)
    errors = validate(b, docs)
    term_docs = sorted({v["doc"] for v in b["terms"].values()})
    term_ref_docs = sorted({b["items"][u]["doc"] for v in b["terms"].values()
                            for u in re.findall(ed.U4, v["text"]) if u in b["items"]})

    @lru_cache(maxsize=None)
    def review_valid(i):
        r = reviews[i]
        return (is_ancestor(repo, r["commit"], rev)
                and all(is_ancestor(repo, c, r["commit"]) for c in r["examined"].values())
                and independent(r["by"], term_writers(repo, r["term"], r["commit"])))

    out = {}
    for path, text in docs.items():
        f = facts(path, text, b)
        e = rec["docs"].get(path)
        own, build = [], []
        if fm_value(text, "status") not in (None, "stable") or not trust_keys_once(text):
            own.append("O1 status, or a trust key written twice")
        base = baseline(repo, path, e["commit"]) if e else None
        if not e:
            own.append("O2 no record entry")
        elif base is None:
            own.append("O2 the reviewed commit or the document in it is unavailable")
        else:
            bf, btext = base
            if event(text) != (e["by"], e["at"]):
                own.append("O1 verified event does not match the record")
            if (bf["content"], bf["items"], bf["refs"]) != (f["content"], f["items"], f["refs"]):
                own.append("O3 covered content or a referenced item differs from the reviewed commit")
            if shallow(repo) or not is_ancestor(repo, e["commit"], rev):
                own.append("O4 history since the reviewed commit unavailable")
            else:
                for c, _ in commits(repo, e["commit"], rev):
                    t = read_at(repo, c, path)
                    if t is not None and ({i["sha"] for i in ed.parse_doc(t)[2]} - set(bf["bullets"])
                                          or fm_value(t, "status") == "deprecated"):
                        own.append("O4 a bullet was added or the document withdrawn since the reviewed commit")
                        break
            mine = [i for i, r in enumerate(reviews) if r["examined"].get(path) == e["commit"] and review_valid(i)]
            if any(path in reviews[i]["affected"] for i in mine):
                own.append("O5 a term review named this document")
            if not independent(e["by"], doc_writers(repo, path, e["commit"])):
                own.append("O6 the confirmer is not independent of the writers as of the reviewed commit")
            for label in sorted(set(bf["terms"]) | set(f["terms"])):
                if bf["terms"].get(label) == f["terms"].get(label):
                    continue
                if not any(reviews[i]["term"] == label and term_digest(repo, label, reviews[i]["commit"])
                           == f["terms"].get(label) for i in mine):
                    build.append(f"B3 term '{label}' changed since the reviewed commit and is not reviewed")
        if errors:
            build.append("B0 the snapshot fails decidable checks")
        out[path] = {"own": own, "build": build, "deps": sorted(set(f["ref_docs"]) | (set(term_ref_docs) - {path})),
                     "verified": bool(fm_value(text, "verified"))}
    for path, r in out.items():                          # B4: term definitions must be own-confirmed
        if any(out[d]["own"] for d in term_docs if d != path):
            r["build"].append("B4 a term-defining document is not own-confirmed")
    ok = {p: not r["own"] and not r["build"] for p, r in out.items()}
    changed = True
    while changed:
        changed = False
        for p, r in out.items():
            if ok[p] and any(not ok.get(d, False) for d in r["deps"]):
                ok[p] = False
                r["build"].append("B2 a referenced document, or one a term definition references, is not buildable")
                changed = True
    return {p: {"own": (not r["own"], r["own"]), "buildable": (ok[p], r["own"] + r["build"]),
                "stale_verified": r["verified"] and bool(r["own"])} for p, r in out.items()}
