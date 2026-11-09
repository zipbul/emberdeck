"""Prototype of proposal-v3 code linkage. No language knowledge. Every operation reads one snapshot.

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
LINK_VERDICTS = {"conforms", "gap", "unresolved"}
GONE_VERDICTS = {"moved", "retired", "lost", "unresolved"}
GAP_VERDICTS = {"closed", "renewed", "unresolved"}
TERM_VERDICTS = {"reviewed", "unresolved"}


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
    return c, sha(json.dumps(scope, sort_keys=True))        # effective scope, canonical: whitespace changes nothing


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
        terms.update(trm)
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
    return {"items": items, "gone": gone, "issues": issues, "errors": errors,
            "terms": {k: sha(v) for k, v in terms.items()}}


# ---------- scan ----------

def scan(snap):
    c, cfg_digest = load_config(snap)
    b = load_bundle(snap, c)
    decls, errors = [], list(b["errors"])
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


def load_reviews(repo):
    p = Path(repo) / ".emberdeck/reviews.json"
    if p.exists():
        return json.loads(p.read_text())
    return {"schema": SCHEMA, "links": {}, "gaps": {}, "events": [], "runs": {}, "terms": None}


def bullet(s, doc, bsha):
    return next((i for i in s["issues"].get(doc, []) if i["sha"] == bsha), None)


def suspects(repo, snap, s, rv=None):
    rv = rv or load_reviews(repo)
    cur = {}
    for d in s["decls"]:
        cur.setdefault(link_key(d["id"], d["path"], d["role"]), d)
    out = []

    def add(code, **kw):
        ident = kw.get("link") or kw.get("gap") or kw.get("term")
        out.append({"type": "suspect", "code": code, "sid": sha(code + json.dumps(ident))[:12], **kw})

    for k in sorted(cur):
        u, path, role = json.loads(k)
        e = rv["links"].get(k)
        if e is None:
            add("S1", link=[u, path, role])
            continue
        if e["file"] != s["files"][path]:
            base = None
            r = git(repo, "cat-file", "-p", f"{e['commit']}:{path}".encode("utf-8", "surrogateescape"), ok=(0, 128))
            if r.returncode == 0 and sha(r.stdout) == e["file"]:
                base = e["commit"]
            add("S2", link=[u, path, role], baseline=base or "unavailable: review the whole file")
        if e["item"] != s["items"][u]["digest"]:
            add("S3", link=[u, path, role])
        if e["config"] != s["config_digest"]:
            add("S5", link=[u, path, role])
        if e["verdict"] == "gap" and not any(g["item"] == u for g in rv["gaps"].values()):
            add("S6", link=[u, path, role], why="gap verdict whose gap record was closed")
    for k in sorted(rv["links"]):
        if k not in cur:
            add("S4", link=json.loads(k))
    for gid, g in sorted(rv["gaps"].items()):
        it = s["items"].get(g["item"])
        b = bullet(s, it["doc"], g["bullet"]) if it else None
        if b is None or g["item"] not in b["affects"]:
            add("S6", gap=gid, item=g["item"], why="the gap's Open issues bullet is gone or changed")
    if rv.get("terms") is not None:                  # baseline recorded by the first audit
        for label in sorted(set(rv["terms"]) | set(s["terms"])):
            if rv["terms"].get(label) != s["terms"].get(label):
                add("S7", term=label, change="added" if label not in rv["terms"] else
                    "removed" if label not in s["terms"] else "changed")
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
    else:
        r = git(repo, "diff", "-z", "--name-only", base, snap.commit, ok=(0, 128))
        if r.returncode:
            out.append({"type": "report", "code": "R3", "status": f"not evaluated: base {base} unavailable"})
        else:
            declared = {d["path"] for d in s["decls"]}
            for p in (pstr(x) for x in r.stdout.split(b"\0") if x):
                if p in s["files"] and p not in declared:
                    out.append({"type": "report", "code": "R3", "path": p})
    return out


# ---------- audit ----------

def audit(repo, rev="HEAD"):
    snap = Snap(repo, rev)
    s = scan(snap)
    if s["errors"]:
        raise Refused(f"{len(s['errors'])} errors in the snapshot; fix them before auditing")
    c = s["config"]
    aud, wri = c.get("auditor") or {}, c.get("writer")
    if not aud.get("id") or not aud.get("command") or not wri:
        raise Refused("config needs writer and auditor {id, command}")
    if aud["id"].split("/")[-1] == wri.split("/")[-1]:
        raise Refused("auditor model equals writer model")
    rv = load_reviews(repo)
    sus = suspects(repo, snap, s, rv)
    batch = {"schema": SCHEMA, "snapshot": snap.commit, "suspects": sus,
             "items": {x: {k: s["items"][x][k] for k in ("doc", "kind", "title", "body")}
                       for x in {o.get("item") or o["link"][0] for o in sus if (o.get("item") or o.get("link"))}},
             "links": sorted({link_key(d["id"], d["path"], d["role"]) for d in s["decls"]})}
    r = subprocess.run(aud["command"], input=json.dumps(batch).encode(), capture_output=True, cwd=repo)
    if r.returncode:
        raise Refused("auditor failed: " + r.stderr.decode(errors="replace"))
    resp = json.loads(r.stdout)
    issued = {o["sid"]: o for o in sus}
    seen = set()
    for v in resp.get("verdicts", []):
        o = issued.get(v.get("sid"))
        if o is None or v["sid"] in seen:
            raise Refused(f"verdict for a suspect not issued in this batch: {v.get('sid')}")
        seen.add(v["sid"])
        allowed = (TERM_VERDICTS if o["code"] == "S7" else GAP_VERDICTS if "gap" in o
                   else GONE_VERDICTS if o["code"] == "S4" else LINK_VERDICTS)
        if v.get("verdict") not in allowed:
            raise Refused(f"verdict {v.get('verdict')!r} not allowed for {o['code']}")
        if v["verdict"] != "unresolved" and not str(v.get("evidence", "")).strip():
            raise Refused(f"verdict for {v['sid']} has no evidence")
        if o["code"] == "S7":
            cur = {link_key(d["id"], d["path"], d["role"]) for d in s["decls"]}
            if any(link_key(*x) not in cur for x in v.get("affected", [])):
                raise Refused("S7 `affected` names a link that does not exist")
            continue
        u = o.get("item") or o["link"][0]
        if v["verdict"] in ("gap", "lost", "renewed"):
            it = s["items"].get(u)
            b = bullet(s, it["doc"], v.get("bullet", "")) if it else None
            if b is None or u not in b["affects"]:
                raise Refused(f"{v['verdict']} for {u} needs a bullet in {it and it['doc']} whose Affects names it")
        if v["verdict"] == "moved" and link_key(*v.get("to", ["", "", ""])) not in \
                {link_key(d["id"], d["path"], d["role"]) for d in s["decls"]}:
            raise Refused("moved needs `to`, a current link")
    run_id = sha(json.dumps([aud["id"], snap.commit, r.stdout.decode()]))[:16]
    rv["runs"][run_id] = {"auditor": aud["id"], "command": aud["command"], "snapshot": snap.commit,
                          "batch": sha(json.dumps(batch, sort_keys=True)), "response": sha(r.stdout),
                          "issued": len(issued), "answered": len(seen)}
    answers = {v["sid"]: v for v in resp["verdicts"]}
    for sid, v in answers.items():
        o = issued[sid]
        rv["events"].append({"run": run_id, "suspect": o, "verdict": v["verdict"],
                             "evidence": v.get("evidence", ""),
                             **{k: v[k] for k in ("bullet", "to", "affected") if k in v}})
        if v["verdict"] == "unresolved":
            continue
        if o["code"] == "S7":
            if o["term"] in s["terms"]:
                rv["terms"][o["term"]] = s["terms"][o["term"]]
            else:
                rv["terms"].pop(o["term"], None)
            continue
        u = o.get("item") or o["link"][0]
        if v["verdict"] in ("gap", "lost", "renewed"):
            gid = o.get("gap") or sha(u + v["bullet"])[:12]
            rv["gaps"][gid] = {"item": u, "bullet": v["bullet"], "run": run_id}
        if v["verdict"] == "closed":
            rv["gaps"].pop(o["gap"], None)
        if o.get("code") == "S4":
            rv["links"].pop(link_key(*o["link"]), None)
    # a present link is updated only when every suspect it has in this batch got a final verdict
    by_link = {}
    for o in sus:
        if "link" in o and o["code"] != "S4":
            by_link.setdefault(link_key(*o["link"]), []).append(o)
    for k, os_ in by_link.items():
        vs = [answers.get(o["sid"], {}).get("verdict") for o in os_]
        if any(x in (None, "unresolved") for x in vs):
            continue
        u, path, _ = json.loads(k)
        rv["links"][k] = {"file": s["files"][path], "commit": snap.commit, "item": s["items"][u]["digest"],
                          "config": s["config_digest"], "verdict": "gap" if "gap" in vs else "conforms",
                          "run": run_id}
    for sid, v in answers.items():                   # links the auditor judged affected by a term change
        if issued[sid]["code"] == "S7" and v["verdict"] == "reviewed":
            for x in v.get("affected", []):
                rv["links"][link_key(*x)]["item"] = "stale: term " + issued[sid]["term"]
    if rv.get("terms") is None:
        rv["terms"] = dict(s["terms"])
    (Path(repo) / ".emberdeck").mkdir(exist_ok=True)
    (Path(repo) / ".emberdeck/reviews.json").write_text(json.dumps(rv, indent=1, sort_keys=True))
    return {"type": "run", "run": run_id, "snapshot": snap.commit, "issued": len(issued), "answered": len(seen)}


def gate(repo, rev="HEAD", base=None):
    snap = Snap(repo, rev)
    s = scan(snap)
    sus = suspects(repo, snap, s) if not s["errors"] else []
    out = s["errors"] + sus + reports(repo, snap, s, base)
    out.append({"type": "summary", "errors": len(s["errors"]), "open_suspects": len(sus), **s["counts"]})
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
            s = scan(Snap(repo, opt("--snapshot", "worktree")))
            for e in s["errors"]:
                emit(e)
            emit({"type": "summary", "errors": len(s["errors"]), "declarations": len(s["decls"]), **s["counts"]})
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
            st = {}
            for o in suspects(repo, snap, s):
                if "link" in o:
                    st.setdefault(link_key(*o["link"]), []).append(o["code"])
            rv = load_reviews(repo)["links"]
            if cmd == "where":
                hits = [d for d in s["decls"] if d["id"] == args[0]]
            else:
                hits = [d for d in s["decls"] if d["path"] == opt("--path")]
                if opt("--line"):
                    hits.sort(key=lambda d: abs(d["line"] - int(opt("--line"))))
            for d in hits:
                k = link_key(d["id"], d["path"], d["role"])
                it = s["items"][d["id"]]
                emit({"type": "declaration", **d, "kind": it["kind"], "title": it["title"], "doc": it["doc"],
                      "scope": "file", "review": st.get(k) or (rv.get(k, {}).get("verdict"))})
            if not hits:
                emit({"type": "absent", "query": args[0] if cmd == "where" else opt("--path"),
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
