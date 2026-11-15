"""Prototype of trust proposal v11: v10 plus Codex round 8 (strict declaration syntax, event selection by `verified`,
one declaration scope, git replacements ignored). v10 notes follow.

1. Agent identities are read from every `Agent: <id>` line anywhere in a commit message (a GitHub squash message lists
   the squashed commits' messages in its body), plus later declarations `Agent-Of: <commit> <id>`, so a commit whose
   message lost them can be attributed afterwards instead of locking the document for good.
2. A shallow repository is an explicit error ("full history required"), never "unknown provenance".
3. The record is a directory of event files, one per confirmation or term review, so parallel branches never conflict.
"""
import hashlib
import os
import importlib.util
import json
import re
import time
from pathlib import Path

_spec = importlib.util.spec_from_file_location("ember_trust9", Path(__file__).with_name("ember_trust9.py"))
t9 = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(t9)
t7, t6, t5, ed = t9.t7, t9.t6, t9.t5, t9.ed
git, Refused = t9.git, t9.Refused
EVENTS = ".emberdeck/confirmations"
RECORD = EVENTS                                        # tests refer to tr.RECORD
AGENT = re.compile(r"^Agent: ([^/\s]+/[^/\s]+)[ \t]*$", re.M)          # anything else is not a declaration
AGENT_OF = re.compile(r"^Agent-Of: ([0-9a-f]{40}) ([^/\s]+/[^/\s]+)[ \t]*$", re.M)
os.environ["GIT_NO_REPLACE_OBJECTS"] = "1"                              # read the original history, not replacements
_end = {"rev": "HEAD"}


class HistoryRequired(Refused):
    pass


def require_full_history(repo):
    if git(repo, "rev-parse", "--is-shallow-repository").stdout.decode().strip() == "true":
        raise HistoryRequired("full history required (for example actions/checkout with fetch-depth: 0)")


def declarations(repo, end):
    out = {}
    for block in git(repo, "log", "--format=%H%x00%B%x1e", end).stdout.decode().split("\x1e"):
        if "\x00" in block:
            _, body = block.split("\x00", 1)
            for c, a in AGENT_OF.findall(body):
                out.setdefault(c, set()).add(a)
    return out


_decl_cache = {}


def agents(repo, c):
    body = git(repo, "log", "-1", "--format=%B", c).stdout.decode()
    key = (str(repo), _end["rev"])
    if key not in _decl_cache:
        _decl_cache[key] = declarations(repo, _end["rev"])
    full = git(repo, "rev-parse", c).stdout.decode().strip()
    return sorted(set(AGENT.findall(body)) | _decl_cache[key].get(full, set()))


for m in (t6, t7):                                     # contributors() looks these up at call time
    m.agents = agents
    m.shallow = lambda repo: False                    # shallow is caught earlier, as an explicit error
t9.shallow = lambda repo: False


# ---------- record as a directory of events ----------

def _events_at(repo, rev):
    out = []
    r = git(repo, "ls-tree", "-r", "--format=%(objectname) %(path)", rev, "--", EVENTS, ok=(0, 128))
    for line in r.stdout.decode().splitlines():
        blob, _ = line.split(" ", 1)
        out.append((blob, json.loads(git(repo, "cat-file", "blob", blob).stdout)))
    return out


def _events_worktree(repo):
    d = Path(repo) / EVENTS
    return [(None, json.loads(p.read_text())) for p in sorted(d.glob("*.json"))] if d.is_dir() else []


def load_record(repo, rev=None):
    """A document's current confirmation is the one event whose confirmer and time equal its `verified`; none or
    several means no entry."""
    evs = [e for _, e in (_events_at(repo, rev) if rev else _events_worktree(repo))]
    docs = {}
    for path in sorted({e["path"] for e in evs if e["type"] == "confirmation"}):
        text = t9.read_at(repo, rev, path) if rev else ((Path(repo) / path).read_text()
                                                        if (Path(repo) / path).exists() else None)
        named = t9.event(text) if text else None
        match = [e for e in evs if e["type"] == "confirmation" and e["path"] == path
                 and (e["by"], e["at"]) == named]
        if len(match) == 1:
            docs[path] = {k: v for k, v in match[0].items() if k not in ("type", "path", "seq")}
    reviews = [{k: v for k, v in e.items() if k not in ("type", "seq")} for e in evs if e["type"] == "review"]
    return {"docs": docs, "term_reviews": reviews}


def _write_event(repo, ev):
    d = Path(repo) / EVENTS
    d.mkdir(parents=True, exist_ok=True)
    body = json.dumps(ev, indent=1, sort_keys=True)
    (d / (ev["type"] + "-" + hashlib.sha256(body.encode()).hexdigest()[:16] + ".json")).write_text(body)


def save_record(repo, rec):
    """Append events for confirmations and reviews that are not on disk yet; never rewrite an existing file."""
    have = load_record(repo)
    existing = [{k: v for k, v in ev.items() if k not in ("type", "seq")}
                for _, ev in _events_worktree(repo) if ev["type"] == "confirmation"]
    for path, e in rec["docs"].items():
        if dict(e, path=path) not in existing:
            _write_event(repo, {"type": "confirmation", "path": path, "seq": time.time_ns(), **e})
    for r in rec["term_reviews"]:
        if r not in have["term_reviews"]:
            _write_event(repo, {"type": "review", "seq": time.time_ns(), **r})


def all_reviews(repo, rev):
    """Reviews from the event files of every commit reachable from `rev` (no history simplification)."""
    seen, out = set(), []
    for c in git(repo, "rev-list", rev).stdout.decode().split():
        for blob, e in _events_at(repo, c):
            if e["type"] != "review" or blob in seen:
                continue
            seen.add(blob)
            r = {k: v for k, v in e.items() if k not in ("type", "seq")}
            if r not in out:
                out.append(r)
    return out


for m in (t5, t6, t7, t9):
    m.load_record, m.save_record = load_record, save_record
t9.all_reviews = all_reviews
t9.RECORD = EVENTS


# ---------- raw access for tests that edit or delete the record ----------

def read_raw(repo):
    return load_record(repo)


def write_raw(repo, rec):
    d = Path(repo) / EVENTS
    for p in d.glob("*.json") if d.is_dir() else []:
        p.unlink()
    for path, e in rec["docs"].items():
        _write_event(repo, {"type": "confirmation", "path": path, "seq": time.time_ns(), **e})
    for r in rec["term_reviews"]:
        _write_event(repo, {"type": "review", "seq": time.time_ns(), **r})


def drop_raw(repo):
    write_raw(repo, {"docs": {}, "term_reviews": []})


# ---------- entry points ----------

def _at(repo, rev):
    _end["rev"] = git(repo, "rev-parse", rev).stdout.decode().strip()
    _decl_cache.clear()


def confirm(repo, path, commit, confirmer, sources=None):
    require_full_history(repo)
    _at(repo, "HEAD")
    t9.confirm(repo, path, commit, confirmer, sources)
    p = Path(repo) / path                              # a unique time per confirmation, as `verified` names it
    at = time.strftime("%Y-%m-%dT%H:%M:%S", time.gmtime()) + f".{time.time_ns() % 10**9:09d}Z"
    e = {"commit": git(repo, "rev-parse", commit).stdout.decode().strip(), "by": confirmer, "at": at,
         "sources": sources or {}}                    # the event just submitted, never one picked from the directory
    _write_event(repo, {"type": "confirmation", "path": path, "seq": time.time_ns(), **e})
    p.write_text(t9.set_fm(p.read_text(), "verified", f"{{ by: {confirmer}, at: '{at}' }}"))


def term_review(repo, label, reviewer, affected):
    require_full_history(repo)
    _at(repo, "HEAD")
    return t9.term_review(repo, label, reviewer, affected)


def evaluate(repo, rev="HEAD"):
    require_full_history(repo)
    _at(repo, rev)
    return t9.evaluate(repo, rev)
