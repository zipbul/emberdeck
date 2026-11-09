"""Prototype of proposal-v2 code linkage. No language knowledge.

CLI: python3 -I edlink2.py <repo> check [--staged] | suspects [--base <commit>] | audit <verdicts.json> <auditor>
     | where <uuid> | what --path <p> [--line <n>]
Outputs JSON lines.
"""
import fnmatch
import hashlib
import json
import re
import subprocess
import sys
from pathlib import Path

SCHEMA = 1
UUID4 = rb"[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}"
INTRO = re.compile(rb"@ed\(")
VALID = re.compile(rb"@ed\((" + UUID4 + rb")\)")
UUID4S = UUID4.decode()
REF = re.compile(r"\[[^\]]*\]\([^)#]*#(" + UUID4S + r")\)")
ID_LINE = re.compile(r"^- ID: (" + UUID4S + r")$", re.M)


def git(repo, *args, check=True):
    r = subprocess.run(["git", "-C", str(repo), *args], capture_output=True)
    if check and r.returncode not in (0, 1):
        raise RuntimeError(f"git {args}: {r.stderr.decode()}")
    return r


def sha(b):
    return hashlib.sha256(b).hexdigest()


def config(repo):
    p = repo / ".emberdeck/config.json"
    c = json.loads(p.read_text()) if p.exists() else {}
    c.setdefault("bundle", "docs")
    c.setdefault("include", ["**"])
    c.setdefault("exclude", [])
    c.setdefault("tests", ["tests/**"])
    raw = p.read_bytes() if p.exists() else b"{}"
    return c, sha(raw)


def glob(path, patterns):
    return any(fnmatch.fnmatchcase(path, g) or (g.endswith("/**") and path.startswith(g[:-2])) for g in patterns)


def in_scope(path, c):
    if path.startswith(c["bundle"] + "/") or path.startswith(".emberdeck/"):
        return False
    return glob(path, c["include"]) and not glob(path, c["exclude"])


# ---------- documents ----------

def load_bundle(repo, c, staged=False):
    """Items {uuid: {kind, doc, text}}, removals {uuid: text}, open-issue refs {uuid}."""
    items, gone, open_refs = {}, {}, set()
    bundle = c["bundle"]
    if staged:
        paths = [p for p in git(repo, "ls-files", "-z", "--", bundle).stdout.decode().split("\0") if p]
        read = lambda p: git(repo, "cat-file", "-p", ":" + p).stdout.decode()
    else:
        paths = [str(p.relative_to(repo)) for p in (repo / bundle).rglob("*.md")]
        read = lambda p: (repo / p).read_text()
    for p in sorted(paths):
        text = read(p)
        if p.endswith("/log.md"):
            for line in text.splitlines():
                m = re.match(r"\* \*\*Removal\*\*: `(" + UUID4S + r")` (.*)", line)
                if m:
                    gone[m.group(1)] = m.group(2)
            continue
        if p.endswith("/index.md"):
            continue
        section, block = None, None
        for line in text.splitlines() + ["# END"]:
            if line.startswith("# ") or line.startswith("## "):
                if block is not None:
                    m = ID_LINE.search("\n".join(block))
                    if m:
                        items[m.group(1)] = {"kind": section, "doc": p, "body": "\n".join(block).strip("\n")}
                block = None
                if line.startswith("# "):
                    section = line[2:].strip()
                else:
                    block = []          # title line excluded from the item text on purpose
            elif block is not None:
                block.append(line)
            elif section == "Open issues" and line.startswith("- "):
                open_refs.update(REF.findall(line))
    for it in items.values():
        it["refs"] = sorted(set(REF.findall(it["body"])))
        it["norm"] = REF.sub(lambda r: r.group(1), it["body"])
    for u, it in items.items():
        parts = [it["kind"], it["norm"]] + [items[r]["norm"] for r in it["refs"] if r in items and r != u]
        it["digest"] = sha("\0".join(parts).encode())
    return items, gone, open_refs


# ---------- declarations ----------

def files_with_intro(repo, staged):
    args = ["grep", "-z", "-l", "-I", "-F", "-e", "@ed("]
    args += ["--cached"] if staged else ["--untracked"]
    out = git(repo, *args).stdout.decode()
    return [p for p in out.split("\0") if p]


def read_bytes(repo, path, staged):
    if staged:
        return git(repo, "cat-file", "-p", ":" + path).stdout
    return (repo / path).read_bytes()


def scan(repo, staged=False):
    c, cfg_digest = config(repo)
    items, gone, open_refs = load_bundle(repo, c, staged)
    decls, errors, files = [], [], {}
    for path in files_with_intro(repo, staged):
        if not in_scope(path, c):
            continue
        data = read_bytes(repo, path, staged)
        files[path] = sha(data)
        for m in INTRO.finditer(data):
            off = m.start()
            line = data.count(b"\n", 0, off) + 1
            col = off - (data.rfind(b"\n", 0, off) + 1) + 1
            v = VALID.match(data, off)
            pos = {"path": path, "line": line, "column": col, "offset": off}
            if not v:
                errors.append({"code": "C1", **pos, "text": data[off:off + 44].decode("utf-8", "replace")})
                continue
            u = v.group(1).decode()
            if u not in items:
                errors.append({"code": "C2", **pos, "id": u, "removed": gone.get(u)})
            elif items[u]["kind"] == "Rules":
                errors.append({"code": "C3", **pos, "id": u})
            elif items[u]["kind"] not in ("Requirements", "Decisions"):
                errors.append({"code": "C3", **pos, "id": u, "kind": items[u]["kind"]})
            else:
                role = "test" if glob(path, c["tests"]) else "impl"
                decls.append({**pos, "id": u, "role": role})
    return {"config": c, "config_digest": cfg_digest, "items": items, "open_refs": open_refs,
            "decls": decls, "errors": errors, "files": files}


# ---------- review state ----------

def key(u, path, role):
    return json.dumps([u, path, role])


def reviews(repo):
    p = repo / ".emberdeck/reviews.json"
    return json.loads(p.read_text()) if p.exists() else {"schema": SCHEMA, "links": {}, "runs": {}}


def suspects(repo, s, base=None):
    rv = reviews(repo)["links"]
    cur = {}
    for d in s["decls"]:
        cur.setdefault(key(d["id"], d["path"], d["role"]), d)
    out = []
    for k, d in cur.items():
        u, path, role = json.loads(k)
        e = rv.get(k)
        if e is None:
            out.append({"code": "S1", "link": [u, path, role]})
            continue
        if e["file"] != s["files"][path]:
            avail = git(repo, "cat-file", "-e", f"{e['commit']}:{path}", check=False).returncode == 0 and \
                sha(git(repo, "cat-file", "-p", f"{e['commit']}:{path}").stdout) == e["file"]
            out.append({"code": "S2", "link": [u, path, role], "baseline": "diff" if avail else "full"})
        if e["item"] != s["items"][u]["digest"]:
            out.append({"code": "S3", "link": [u, path, role]})
        if e["config"] != s["config_digest"]:
            out.append({"code": "S5", "link": [u, path, role]})
        if e["verdict"] == "gap" and u not in s["open_refs"]:
            out.append({"code": "S6", "link": [u, path, role], "why": "gap verdict without its Open issues bullet"})
    for k in rv:
        if k not in cur:
            out.append({"code": "S4", "link": json.loads(k)})
    reports = []
    for u, it in sorted(s["items"].items()):
        if it["kind"] == "Requirements":
            roles = {d["role"] for d in s["decls"] if d["id"] == u}
            if "impl" not in roles:
                reports.append({"code": "R1", "id": u})
            if "test" not in roles:
                reports.append({"code": "R2", "id": u})
    if base:
        changed = [p for p in git(repo, "diff", "-z", "--name-only", base).stdout.decode().split("\0") if p]
        declared = {d["path"] for d in s["decls"]}
        for p in changed:
            if in_scope(p, s["config"]) and p not in declared:
                reports.append({"code": "R3", "path": p})
    return out, reports


def audit(repo, s, verdicts, auditor):
    """verdicts: [{link:[u,path,role], verdict, evidence}] from the auditor run."""
    c = s["config"]
    if c.get("writer") and c.get("writer") == auditor:
        raise SystemExit("refused: auditor equals writer")
    rv = reviews(repo)
    head = git(repo, "rev-parse", "HEAD").stdout.decode().strip()
    run_id = sha(json.dumps([auditor, head, verdicts], sort_keys=True).encode())[:16]
    rv["runs"][run_id] = {"by": auditor, "commit": head, "count": len(verdicts)}
    for v in verdicts:
        u, path, role = v["link"]
        k = key(u, path, role)
        if v["verdict"] == "removed":
            rv["links"].pop(k, None)
            continue
        if v["verdict"] == "gap" and u not in s["open_refs"]:
            raise SystemExit(f"refused: gap for {u} without an Open issues bullet")
        rv["links"][k] = {"file": s["files"][path], "commit": head, "item": s["items"][u]["digest"],
                          "config": s["config_digest"], "verdict": v["verdict"], "run": run_id,
                          "evidence": v.get("evidence", "")}
    (repo / ".emberdeck").mkdir(exist_ok=True)
    (repo / ".emberdeck/reviews.json").write_text(json.dumps(rv, indent=1, sort_keys=True))
    return run_id


def main():
    repo, cmd, args = Path(sys.argv[1]), sys.argv[2], sys.argv[3:]
    staged = "--staged" in args
    s = scan(repo, staged)
    emit = lambda o: print(json.dumps({"schema": SCHEMA, **o}, ensure_ascii=False))
    if cmd == "check":
        for e in s["errors"]:
            emit(e)
        emit({"summary": {"errors": len(s["errors"]), "declarations": len(s["decls"]), "files": len(s["files"])}})
        sys.exit(1 if s["errors"] else 0)
    if cmd == "suspects":
        base = args[args.index("--base") + 1] if "--base" in args else None
        sus, reps = suspects(repo, s, base)
        for o in sus + reps:
            emit(o)
    if cmd == "audit":
        print(audit(repo, s, json.loads(Path(args[0]).read_text()), args[1]))
    if cmd == "where":
        hits = [d for d in s["decls"] if d["id"] == args[0]]
        for d in hits:
            emit(d)
        if not hits:
            emit({"absent": args[0], "known": args[0] in s["items"]})
    if cmd == "what":
        p = args[args.index("--path") + 1]
        hits = [d for d in s["decls"] if d["path"] == p]
        if "--line" in args:
            n = int(args[args.index("--line") + 1])
            hits.sort(key=lambda d: abs(d["line"] - n))
        for d in hits:
            it = s["items"][d["id"]]
            emit({**d, "kind": it["kind"], "doc": it["doc"], "scope": "file"})
        if not hits:
            emit({"absent": p})


if __name__ == "__main__":
    main()
