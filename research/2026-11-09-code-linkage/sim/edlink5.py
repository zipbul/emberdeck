"""Prototype of proposal-v5 code linkage. No language knowledge. Every operation reads one snapshot.

CLI (JSON lines on stdout; exit 0 ok, 1 findings, 2 usage, 3 internal error):
  edlink3.py <repo> check  [--snapshot worktree|index|<commit>]
  edlink3.py <repo> gate   [--snapshot <commit>] [--base <commit>]
  edlink3.py <repo> audit  [--snapshot <commit>]
  edlink3.py <repo> where <uuid> | what --path <p> [--line <n>]
"""
import fnmatch
import hashlib
import json
import os
import re
import subprocess
import sys
from pathlib import Path

SCHEMA = 1
U4 = r"[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}"
INTRO = re.compile(rb"@ed\(")
VALID = re.compile(rb"@ed\((" + U4.encode() + rb")\)")
REF = re.compile(r"\[[^\]]*\]\([^)#]*#(" + U4 + r")\)")
ID_LINE = re.compile(r"^- ID: (" + U4 + r")$", re.M)
FOOTDEF = re.compile(r"^\[\^([^\]]+)\]:\s*(.*)$")
FOOTUSE = re.compile(r"\[\^([^\]]+)\](?!:)")
TERM = re.compile(r"^- \*\*(.+?)\*\*: (.*)$")
DEFAULTS = {"bundle": "docs", "include": ["**"], "exclude": [], "tests": ["tests/**"]}
ALLOWED = {"S1": {"conforms", "gap", "unresolved"}, "S2": {"conforms", "gap", "unresolved"},
           "S3": {"conforms", "gap", "unresolved"}, "S5": {"conforms", "gap", "unresolved"},
           "S6": {"conforms", "gap", "unresolved"}, "S4": {"moved", "retired", "unresolved"},
           "S7": {"reviewed", "unresolved"}}
FIELDS = {"sid", "verdict", "evidence", "bullet", "affected"}


class Refused(Exception):
    pass


def sha(b):
    return hashlib.sha256(b if isinstance(b, bytes) else b.encode()).hexdigest()


def git(repo, *args, data=None, ok=(0,)):
    r = subprocess.run(["git", "-C", str(repo), *args], input=data, capture_output=True)
    if r.returncode not in ok:
        raise RuntimeError(f"git {args}: {r.stderr.decode(errors='replace')}")
    return r


def pstr(p):
    """Lossless text form of a path (bytes): undecodable bytes become surrogates."""
    return p.decode("utf-8", "surrogateescape")


# ---------- snapshots ----------

class Snap:
    """One immutable view: the working tree, the index, or a commit."""

    def __init__(self, repo, where="worktree"):
        self.repo = Path(repo)
        self.where = where
        if where not in ("worktree", "index"):
            self.commit = git(repo, "rev-parse", "--verify", where + "^{commit}").stdout.decode().strip()
        self._entries = None

    def entries(self):
        """{path bytes: (kind, blob sha or None)}; kind is file, symlink or submodule."""
        if self._entries is not None:
            return self._entries
        out = {}
        if self.where in ("worktree", "index"):
            for rec in git(self.repo, "ls-files", "-z", "-s").stdout.split(b"\0"):
                if rec:
                    meta, path = rec.split(b"\t", 1)
                    mode, blob, _ = meta.split(b" ")
                    out[path] = (self._kind(mode), blob.decode())
            if self.where == "worktree":
                for path in git(self.repo, "ls-files", "-z", "--others", "--exclude-standard").stdout.split(b"\0"):
                    if path:
                        out[path] = ("file", None)
                for path in list(out):
                    full = os.path.join(os.fsencode(str(self.repo)), path)
                    if out[path][0] == "submodule":
                        continue
                    if not os.path.lexists(full):
                        del out[path]
                    elif os.path.islink(full):
                        out[path] = ("symlink", None)
                    else:
                        out[path] = ("file", None)
        else:
            for rec in git(self.repo, "ls-tree", "-r", "-z", "--full-tree", self.commit).stdout.split(b"\0"):
                if rec:
                    meta, path = rec.split(b"\t", 1)
                    mode, _, blob = meta.split(b" ")
                    out[path] = (self._kind(mode), blob.decode())
        self._entries = out
        return out

    @staticmethod
    def _kind(mode):
        return {b"160000": "submodule", b"120000": "symlink"}.get(mode, "file")

    def read(self, path):
        kind, blob = self.entries()[path]
        if self.where == "worktree":
            with open(os.path.join(os.fsencode(str(self.repo)), path), "rb") as f:
                return f.read()
        return git(self.repo, "cat-file", "blob", blob).stdout

    def has(self, path):
        return path in self.entries() and self.entries()[path][0] == "file"


def load_config(snap):
    raw = snap.read(b".emberdeck/config.json") if snap.has(b".emberdeck/config.json") else b"{}"
    c = {**DEFAULTS, **json.loads(raw)}
    scope = {k: c[k] for k in ("bundle", "include", "exclude", "tests")}
    return c, sha(json.dumps(scope, sort_keys=True, separators=(",", ":")))        # effective scope, canonical: whitespace changes nothing


def glob(path, patterns):
    return any(fnmatch.fnmatchcase(path, g) or (g.endswith("/**") and path.startswith(g[:-2])) for g in patterns)


# ---------- documents ----------

def parse_doc(text):
    items, foot, issues, terms = [], {}, [], {}
    section, block, issue = None, None, None

    def close():
        nonlocal block, issue
        if block is not None:
            body = "\n".join(block[1]).strip("\n")
            m = ID_LINE.search(body)
            if m:
                items.append({"id": m.group(1), "kind": section, "title": block[0], "body": body})
        if issue is not None:
            t = "\n".join(issue)
            aff = t.split("Affects:", 1)[1] if "Affects:" in t else ""
            issues.append({"sha": sha(t), "text": t, "affects": set(REF.findall(aff))})
        block, issue = None, None

    for line in text.splitlines():
        fd = FOOTDEF.match(line)
        if fd:
            close()
            foot[fd.group(1)] = fd.group(2)
            continue
        if line.startswith("# "):
            close()
            section = line[2:].strip()
        elif line.startswith("## "):
            close()
            block = (line[3:].strip(), [])
        elif section == "Open issues" and line.startswith("- "):
            close()
            issue = [line]
        elif issue is not None and (line.startswith("  ") or not line.strip()):
            issue.append(line) if line.strip() else None
        elif block is not None:
            block[1].append(line)
        elif section == "Terms":
            t = TERM.match(line)
            if t:
                terms[t.group(1).lower()] = line
    close()
    return items, foot, issues, terms


def load_bundle(snap, c):
    items, gone, issues, terms, foot_by_doc, errors = {}, {}, {}, {}, {}, []
    prefix = (c["bundle"].rstrip("/") + "/").encode()
    for path in sorted(snap.entries()):
        if not path.startswith(prefix) or not path.endswith(b".md") or not snap.has(path):
            continue
        doc = pstr(path)
        text = snap.read(path).decode("utf-8", "replace")
        if path.endswith(b"/log.md"):
            for line in text.splitlines():
                m = re.match(r"\* \*\*Removal\*\*: `(" + U4 + r")` (.*)", line)
                if m:
                    gone[m.group(1)] = m.group(2)
            continue
        if path.endswith(b"/index.md"):
            continue
        its, foot, iss, trm = parse_doc(text)
        foot_by_doc[doc] = foot
        issues[doc] = iss
        for label, line in trm.items():
            terms[label] = (line, doc)
        for it in its:
            if it["id"] in items:
                errors.append({"type": "error", "code": "D1", "id": it["id"], "docs": [items[it["id"]]["doc"], doc]})
            items[it["id"]] = {**it, "doc": doc}
    for it in items.values():
        it["refs"] = sorted(set(REF.findall(it["body"])) - {it["id"]})
        it["norm"] = REF.sub(lambda r: r.group(1), it["body"])
    for u, it in items.items():
        ctx = [it] + [items[r] for r in it["refs"] if r in items]
        parts = [it["kind"]] + [x["norm"] for x in ctx]
        for x in ctx:
            for fid in sorted(set(FOOTUSE.findall(x["body"]))):
                parts.append(f"[^{fid}]: {foot_by_doc[x['doc']].get(fid, '')}")
        it["digest"] = sha("\0".join(parts))
        it["footnotes"] = {f"{x['doc']}#{f}": foot_by_doc[x["doc"]].get(f, "")
                           for x in ctx for f in sorted(set(FOOTUSE.findall(x["body"])))}
    tctx = {}
    for label, (line, doc) in sorted(terms.items()):   # a term's context: definition, its citations, its references
        parts = [line] + [f"[^{f}]: {foot_by_doc[doc].get(f, '')}" for f in sorted(set(FOOTUSE.findall(line)))]
        refd = [items[r] for r in sorted(set(REF.findall(line))) if r in items]
        parts += [x["norm"] for x in refd]
        for x in refd:
            parts += [f"[^{f}]: {foot_by_doc[x['doc']].get(f, '')}" for f in sorted(set(FOOTUSE.findall(x["body"])))]
        tctx[label] = {"digest": sha("\0".join(parts)), "text": line, "doc": doc,
                       "footnotes": {**{f"{doc}#{f}": foot_by_doc[doc].get(f, "")
                                        for f in sorted(set(FOOTUSE.findall(line)))},
                                     **{f"{x['doc']}#{f}": foot_by_doc[x["doc"]].get(f, "")
                                        for x in refd for f in sorted(set(FOOTUSE.findall(x["body"])))}},
                       "references": {x["id"]: x["body"] for x in refd}}
    return {"items": items, "gone": gone, "issues": issues, "errors": errors, "terms": tctx}


# ---------- scan ----------

def scan(snap):
    c, cfg_digest = load_config(snap)
    b = load_bundle(snap, c)
    decls, errors = [], list(b["errors"])
    aud, wri = (c.get("auditor") or {}).get("id"), c.get("writer")
    if aud and wri and aud.split("/")[-1] == wri.split("/")[-1]:
        errors.append({"type": "error", "code": "K1", "why": "auditor and writer declare the same model"})
    counts = {"scanned": 0, "excluded": 0, "binary": 0, "symlink": 0, "submodule": 0}
    digests = {}
    bundle = c["bundle"].rstrip("/") + "/"
    for path, (kind, _) in sorted(snap.entries().items()):
        p = pstr(path)
        if p.startswith(bundle) or p.startswith(".emberdeck/"):
            continue
        if kind != "file":
            counts[kind] += 1
            continue
        if not glob(p, c["include"]) or glob(p, c["exclude"]):
            counts["excluded"] += 1
            continue
        data = snap.read(path)
        if b"\0" in data[:8000]:                        # git's binary heuristic
            counts["binary"] += 1
            continue
        counts["scanned"] += 1
        digests[p] = sha(data)
        for m in INTRO.finditer(data):
            off = m.start()
            pos = {"path": p, "line": data.count(b"\n", 0, off) + 1,
                   "column": off - (data.rfind(b"\n", 0, off) + 1) + 1, "offset": off}
            v = VALID.match(data, off)
            if not v:
                errors.append({"type": "error", "code": "C1", **pos})
                continue
            u = v.group(1).decode()
            it = b["items"].get(u)
            if it is None:
                errors.append({"type": "error", "code": "C2", **pos, "id": u, "removed": b["gone"].get(u)})
            elif it["kind"] not in ("Requirements", "Decisions"):
                errors.append({"type": "error", "code": "C3", **pos, "id": u, "kind": it["kind"]})
            else:
                decls.append({**pos, "id": u, "role": "test" if glob(p, c["tests"]) else "impl"})
    return {**b, "config": c, "config_digest": cfg_digest, "decls": decls, "errors": errors, "counts": counts,
            "files": digests}


# ---------- review state ----------

def link_key(u, path, role):
    return json.dumps([u, path, role], ensure_ascii=True)


def empty_reviews():
    return {"schema": SCHEMA, "links": {}, "terms": None, "events": [], "runs": {}}


def reviews_from(snap):
    """The review state committed in the snapshot (what the gate trusts)."""
    p = b".emberdeck/reviews.json"
    return json.loads(snap.read(p)) if snap.has(p) else empty_reviews()


def reviews_worktree(repo):
    """The review state being accumulated by audit runs."""
    p = Path(repo) / ".emberdeck/reviews.json"
    return json.loads(p.read_text()) if p.exists() else empty_reviews()


def qualifying_bullet(s, u, bsha):
    it = s["items"].get(u)
    if not it or not isinstance(bsha, str):
        return None
    return next((i for i in s["issues"].get(it["doc"], []) if i["sha"] == bsha and u in i["affects"]), None)


def suspects(repo, snap, s, rv):
    cur = {}
    for d in s["decls"]:
        cur.setdefault(link_key(d["id"], d["path"], d["role"]), d)
    out = []

    def add(code, **kw):
        ident = kw.get("link") or kw.get("term")
        out.append({"type": "suspect", "code": code, "sid": sha(code + json.dumps(ident))[:12], **kw})

    for k in sorted(cur):
        u, path, role = json.loads(k)
        e = rv["links"].get(k)
        if e is None:
            add("S1", link=[u, path, role])
            continue
        if e["file"] != s["files"][path]:
            r = git(repo, "cat-file", "-p", f"{e['commit']}:{path}".encode("utf-8", "surrogateescape"), ok=(0, 128))
            base = e["commit"] if r.returncode == 0 and sha(r.stdout) == e["file"] else None
            add("S2", link=[u, path, role], baseline=base)
        if e["item"] != s["items"][u]["digest"]:
            add("S3", link=[u, path, role])
        elif e.get("full"):
            add("S3", link=[u, path, role], why=f"full review after term change: {e['full']}")
        if e["scope"] != s["config_digest"]:
            add("S5", link=[u, path, role])
        if e["verdict"] == "gap" and qualifying_bullet(s, u, e.get("bullet")) is None:
            add("S6", link=[u, path, role])
    for k in sorted(rv["links"]):
        if k not in cur:
            add("S4", link=json.loads(k))
    if rv.get("terms") is not None:
        for label in sorted(set(rv["terms"]) | set(s["terms"])):
            old, new = rv["terms"].get(label), s["terms"].get(label)
            if (old or {}).get("digest") != (new or {}).get("digest"):
                add("S7", term=label)
    return out


def reports(repo, snap, s, base):
    out = []
    for u, it in sorted(s["items"].items()):
        if it["kind"] == "Requirements":
            roles = {d["role"] for d in s["decls"] if d["id"] == u}
            for code, role in (("R1", "impl"), ("R2", "test")):
                if role not in roles:
                    out.append({"type": "report", "code": code, "id": u})
    if base is None or not hasattr(snap, "commit"):
        out.append({"type": "report", "code": "R3", "status": "not evaluated: no base commit"})
        return out
    r = git(repo, "diff", "-z", "--name-only", base, snap.commit, ok=(0, 128))
    if r.returncode:
        out.append({"type": "report", "code": "R3", "status": f"not evaluated: base {base} unavailable"})
        return out
    declared = {d["path"] for d in s["decls"]}
    for p in (pstr(x) for x in r.stdout.split(b"\0") if x):
        if p in s["files"] and p not in declared:
            out.append({"type": "report", "code": "R3", "path": p})
    return out


# ---------- audit ----------

def blob_payload(data, limit):
    """Lossless delivery: text when UTF-8, else base64; above the limit only the content address."""
    out = {"size": len(data), "blob": git_blob_id(data)}
    if len(data) > limit:
        out["inline"] = False
        return out
    try:
        out["text"] = data.decode("utf-8")
    except UnicodeDecodeError:
        import base64
        out["base64"] = base64.b64encode(data).decode()
    return out


def git_blob_id(data):
    return hashlib.sha1(b"blob %d\0" % len(data) + data).hexdigest()


def build_batch(repo, snap, s, rv, sus):
    """Evidence closure, pinned to the snapshot; content addresses let the auditor read anything not inlined."""
    limit = int(s["config"].get("inline_limit", 200000))
    enc = lambda p: p.encode("utf-8", "surrogateescape")
    current = sorted({link_key(d["id"], d["path"], d["role"]) for d in s["decls"]})
    named = sorted({o["link"][1] for o in sus if "link" in o and o["link"][1] in s["files"]})
    files = {p: blob_payload(snap.read(enc(p)), limit) for p in named}
    linked = {p: git_blob_id(snap.read(enc(p))) for p in sorted({json.loads(k)[1] for k in current})}
    diffs, history = {}, {}
    for o in sus:
        if o["code"] == "S2" and o["baseline"]:
            diffs[o["sid"]] = git(repo, "diff", o["baseline"], snap.commit, "--",
                                  enc(o["link"][1])).stdout.decode("utf-8", "replace")
        if o["code"] == "S4":
            e = rv["links"][link_key(*o["link"])]
            r = git(repo, "cat-file", "-p", f"{e['commit']}:{o['link'][1]}".encode("utf-8", "surrogateescape"),
                    ok=(0, 128))
            history[o["sid"]] = {"file": blob_payload(r.stdout, limit) if r.returncode == 0
                                 and sha(r.stdout) == e["file"] else "unavailable", "reviewed_at": e["commit"]}
        if o["code"] == "S6":
            e = rv["links"][link_key(*o["link"])]
            history[o["sid"]] = {"bullet": e.get("bullet_text", "unavailable")}
    ids = {o["link"][0] for o in sus if "link" in o}
    if any(o["code"] == "S7" for o in sus):            # candidates for `affected`: every linked item
        ids |= {json.loads(k)[0] for k in current}
    items, removed = {}, {}
    for u in sorted(ids):
        it = s["items"].get(u)
        if it is None:
            removed[u] = s["gone"].get(u, "not in the bundle and not in log.md")
            continue
        items[u] = {"doc": it["doc"], "kind": it["kind"], "title": it["title"], "text": it["body"],
                    "references": {r: s["items"][r]["body"] for r in it["refs"] if r in s["items"]},
                    "footnotes": it["footnotes"],
                    "open_issues": [{"bullet": i["sha"], "text": i["text"]} for i in s["issues"].get(it["doc"], [])
                                    if u in i["affects"]]}
    terms = {k: {f: v[f] for f in ("text", "doc", "footnotes", "references")} for k, v in s["terms"].items()}
    changed = {o["term"]: {"old": ((rv.get("terms") or {}).get(o["term"]) or {}).get("text"),
                           "new": (s["terms"].get(o["term"]) or {}).get("text")} for o in sus if o["code"] == "S7"}
    return {"schema": SCHEMA, "snapshot": snap.commit, "suspects": sus, "files": files, "linked_files": linked,
            "diffs": diffs, "history": history, "items": items, "removed_items": removed, "terms": terms,
            "changed_terms": changed, "links": current,
            "read": "git cat-file -p <blob> returns any file by its content address"}


def validate(resp, issued, s, current):
    if not isinstance(resp, dict) or not isinstance(resp.get("verdicts"), list):
        raise Refused("response must be an object with a list `verdicts`")
    seen, link_gap = set(), {}
    for v in resp["verdicts"]:
        if not isinstance(v, dict) or set(v) - FIELDS:
            raise Refused(f"verdict has unknown fields: {v}")
        sid = v.get("sid")
        if not isinstance(sid, str) or not isinstance(v.get("verdict"), str):
            raise Refused("sid and verdict must be strings")
        o = issued.get(sid)
        if o is None or sid in seen:
            raise Refused(f"verdict for a suspect not issued, or answered twice: {sid}")
        seen.add(sid)
        if v.get("verdict") not in ALLOWED[o["code"]]:
            raise Refused(f"verdict {v.get('verdict')!r} not allowed for {o['code']}")
        if v["verdict"] != "unresolved" and not (isinstance(v.get("evidence"), str) and v["evidence"].strip()):
            raise Refused(f"{sid}: evidence must be a non-empty string")
        if v["verdict"] == "gap":
            if qualifying_bullet(s, o["link"][0], v.get("bullet")) is None:
                raise Refused(f"{sid}: gap needs `bullet`, an Open issues bullet in the item's document naming it")
            k = link_key(*o["link"])
            if link_gap.setdefault(k, v["bullet"]) != v["bullet"]:
                raise Refused(f"{sid}: two gap verdicts on one link name different bullets")
        elif "bullet" in v:
            raise Refused(f"{sid}: `bullet` only goes with gap")
        if o["code"] == "S7" and v["verdict"] == "reviewed":
            a = v.get("affected")
            if not isinstance(a, list) or any(not (isinstance(x, list) and len(x) == 3 and all(isinstance(y, str)
                                                   for y in x) and link_key(*x) in current) for x in a):
                raise Refused(f"{sid}: reviewed needs `affected`, a list (possibly empty) of current links")
        elif "affected" in v:
            raise Refused(f"{sid}: `affected` only goes with an S7 review")


def audit(repo, rev="HEAD"):
    snap = Snap(repo, rev)
    s = scan(snap)
    if s["errors"]:
        raise Refused(f"{len(s['errors'])} errors in the snapshot; fix them before auditing")
    aud = s["config"].get("auditor") or {}
    if not aud.get("id") or not aud.get("command") or not s["config"].get("writer"):
        raise Refused("config needs writer and auditor {id, command}")
    rv = reviews_worktree(repo)
    if rv.get("audited") != snap.commit:              # lineage: never start from another snapshot's state
        rv = reviews_from(snap)
    rv["audited"] = snap.commit
    sus = suspects(repo, snap, s, rv)
    batch = build_batch(repo, snap, s, rv, sus)
    r = subprocess.run(aud["command"], input=json.dumps(batch).encode(), capture_output=True, cwd=repo)
    if r.returncode:
        raise Refused("auditor failed: " + r.stderr.decode(errors="replace"))
    try:
        resp = json.loads(r.stdout)
    except ValueError:
        raise Refused("auditor output is not JSON")
    issued = {o["sid"]: o for o in sus}
    current = {link_key(d["id"], d["path"], d["role"]) for d in s["decls"]}
    validate(resp, issued, s, current)                 # nothing changes unless the whole response is valid
    answers = {v["sid"]: v for v in resp["verdicts"]}
    run_id = sha(json.dumps([aud["id"], snap.commit, r.stdout.decode()]))[:16]
    rv["runs"][run_id] = {"auditor": aud["id"], "command": aud["command"], "snapshot": snap.commit,
                          "batch": sha(json.dumps(batch, sort_keys=True)), "response": sha(r.stdout),
                          "issued": len(issued), "answered": len(answers)}
    for sid, v in answers.items():
        rv["events"].append({"run": run_id, "suspect": issued[sid], **{k: v[k] for k in v if k != "sid"}})
    # 1. gone links
    for sid, v in answers.items():
        if issued[sid]["code"] == "S4" and v["verdict"] != "unresolved":
            rv["links"].pop(link_key(*issued[sid]["link"]), None)
    # 2. present links: written only when every suspect they have in this batch got a final verdict
    by_link = {}
    for o in sus:
        if "link" in o and o["code"] != "S4":
            by_link.setdefault(link_key(*o["link"]), []).append(answers.get(o["sid"]))
    for k, vs in by_link.items():
        if any(v is None or v["verdict"] == "unresolved" for v in vs):
            continue
        u, path, _ = json.loads(k)
        gap = next((v["bullet"] for v in vs if v["verdict"] == "gap"), None)
        gap_text = qualifying_bullet(s, u, gap)["text"] if gap else None
        rv["links"][k] = {"file": s["files"][path], "commit": snap.commit, "item": s["items"][u]["digest"],
                          "scope": s["config_digest"], "verdict": "gap" if gap else "conforms", "run": run_id,
                          **({"bullet": gap, "bullet_text": gap_text} if gap else {})}
    # 3. term reviews last: links they name lose their entry and come back as S1
    if rv.get("terms") is None:
        rv["terms"] = {}
        baseline = True
    else:
        baseline = False
    for sid, v in answers.items():
        o = issued[sid]
        if o["code"] == "S7" and v["verdict"] == "reviewed":
            if o["term"] in s["terms"]:
                rv["terms"][o["term"]] = s["terms"][o["term"]]
            else:
                rv["terms"].pop(o["term"], None)
            for x in v["affected"]:
                if link_key(*x) in rv["links"]:          # entries stay, so a later removal still opens S4
                    rv["links"][link_key(*x)]["full"] = o["term"]
    if baseline:
        rv["terms"] = {k: dict(v) for k, v in s["terms"].items()}
    (Path(repo) / ".emberdeck").mkdir(exist_ok=True)
    (Path(repo) / ".emberdeck/reviews.json").write_text(json.dumps(rv, indent=1, sort_keys=True))
    return {"type": "run", "run": run_id, "snapshot": snap.commit, "issued": len(issued), "answered": len(answers)}


def gate(repo, rev="HEAD", base=None):
    snap = Snap(repo, rev)
    s = scan(snap)
    if not (s["config"].get("writer") and (s["config"].get("auditor") or {}).get("id")):
        s["errors"].append({"type": "error", "code": "K2", "why": "config needs writer and auditor ids"})
    sus = suspects(repo, snap, s, reviews_from(snap)) if not s["errors"] else []
    out = s["errors"] + sus + reports(repo, snap, s, base)
    out.append({"type": "summary", "snapshot": snap.commit, "errors": len(s["errors"]), "open_suspects": len(sus),
                "declarations": len(s["decls"]), **s["counts"]})
    return out, 1 if (s["errors"] or sus) else 0


def main():
    try:
        repo, cmd, args = Path(sys.argv[1]), sys.argv[2], sys.argv[3:]
    except IndexError:
        sys.exit(2)
    opt = lambda name, d=None: args[args.index(name) + 1] if name in args else d
    emit = lambda o: print(json.dumps({"schema": SCHEMA, **o}, ensure_ascii=True))
    try:
        if cmd == "check":
            where = opt("--snapshot", "index")
            s = scan(Snap(repo, where))
            for e in s["errors"]:
                emit(e)
            emit({"type": "summary", "snapshot": where, "errors": len(s["errors"]), "declarations": len(s["decls"]),
                  **s["counts"]})
            sys.exit(1 if s["errors"] else 0)
        if cmd == "gate":
            out, code = gate(repo, opt("--snapshot", "HEAD"), opt("--base"))
            for o in out:
                emit(o)
            sys.exit(code)
        if cmd == "audit":
            emit(audit(repo, opt("--snapshot", "HEAD")))
            sys.exit(0)
        if cmd in ("where", "what"):
            snap = Snap(repo, "worktree")
            s = scan(snap)
            rv = reviews_worktree(repo)
            st = {}
            for o in suspects(repo, snap, s, rv):
                if "link" in o:
                    st.setdefault(link_key(*o["link"]), []).append(o["code"])
            if cmd == "where":
                hits = [d for d in s["decls"] if d["id"] == args[0]]
            else:
                hits = [d for d in s["decls"] if d["path"] == opt("--path")]
                if opt("--line"):
                    hits.sort(key=lambda d: abs(d["line"] - int(opt("--line"))))
            for d in hits:
                k = link_key(d["id"], d["path"], d["role"])
                it = s["items"][d["id"]]
                emit({"type": "declaration", "snapshot": "worktree", **d, "kind": it["kind"], "title": it["title"],
                      "doc": it["doc"], "scope": "file",
                      "review": {"open": st.get(k, []), "verdict": rv["links"].get(k, {}).get("verdict")}})
            if not hits:
                emit({"type": "absent", "snapshot": "worktree",
                      "query": args[0] if cmd == "where" else opt("--path"),
                      "known_item": cmd == "where" and args[0] in s["items"]})
            sys.exit(0)
        sys.exit(2)
    except Refused as e:
        emit({"type": "refused", "reason": str(e)})
        sys.exit(1)
    except (RuntimeError, OSError, ValueError) as e:
        emit({"type": "internal", "reason": str(e)})
        sys.exit(3)


if __name__ == "__main__":
    main()
