"""Prototype of proposal-v1 code linkage: marker checks (C1-C5), navigation, and suspects (S1-S3, R1-R2).

Usage: python3 -I edlink.py <repo> check|where <uuid>|what <path>|suspects|confirm <uuid> <path> <actor>
No language knowledge: markers are found with git grep and judged by letters/digits on their lines.
"""
import hashlib
import json
import re
import subprocess
import sys
from pathlib import Path

BUNDLE = "docs"
TEST_PREFIXES = ("tests/",)
UUID4 = r"[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}"
CANDIDATE = re.compile(r"(?<![A-Za-z0-9_])ed:[0-9A-Fa-f-]{8,}")
VALID = re.compile(r"ed:(" + UUID4 + r")(?![0-9A-Za-z-])")
ALNUM = re.compile(r"[A-Za-z0-9]")
REF = re.compile(r"\[[^\]]*\]\(([^)#]*)#(" + UUID4 + r")\)")


def git(repo, *args, data=None):
    r = subprocess.run(["git", "-C", str(repo), *args], input=data, capture_output=True)
    if r.returncode not in (0, 1):
        raise SystemExit(f"git {' '.join(args)} failed: {r.stderr.decode()}")
    return r.stdout


def load_items(repo):
    """Items of the bundle: {uuid: {kind, title, doc, text}}; kind from the enclosing H1 section."""
    items = {}
    for doc in sorted((repo / BUNDLE).rglob("*.md")):
        if doc.name in ("index.md", "log.md"):
            continue
        section, title, block = None, None, []
        lines = doc.read_text().splitlines() + ["# END"]
        for line in lines:
            if line.startswith("# ") or line.startswith("## "):
                if title and block:
                    m = re.search(r"^- ID: (" + UUID4 + r")$", "\n".join(block), re.M)
                    if m:
                        text = REF.sub(lambda r: r.group(2), "\n".join(block))
                        items[m.group(1)] = {"kind": section, "title": title, "doc": str(doc.relative_to(repo)),
                                             "fp": hashlib.sha256(text.encode()).hexdigest()[:16]}
                title, block = None, []
                if line.startswith("# "):
                    section = line[2:].strip()
                else:
                    title = line[3:].strip()
            elif title is not None:
                block.append(line)
    return items


def removals(repo):
    log = repo / BUNDLE / "log.md"
    out = {}
    if log.exists():
        for line in log.read_text().splitlines():
            m = re.match(r"\* \*\*Removal\*\*: `(" + UUID4 + r")` (.*)", line)
            if m:
                out[m.group(1)] = m.group(2)
    return out


def scan(repo):
    """Return (markers, errors). A marker: {uuid, path, line, test, target}."""
    raw = git(repo, "grep", "-n", "-I", "--untracked", "-E", r"ed:[0-9A-Fa-f-]{8,}", "--", ".",
              f":!{BUNDLE}", ":!.emberdeck").decode()
    files = sorted({l.split(":", 2)[0] for l in raw.splitlines() if l})
    items, gone = load_items(repo), removals(repo)
    markers, errors = [], []
    for path in files:
        lines = (repo / path).read_text(errors="replace").splitlines()
        i = 0
        while i < len(lines):
            line = lines[i]
            cands = CANDIDATE.findall(line)
            if not cands:
                i += 1
                continue
            group = []
            for c in cands:
                m = VALID.fullmatch(c) or VALID.match(c)
                if not m or m.group(0) != c:
                    errors.append(("C1", path, i + 1, f"malformed marker {c!r}"))
                else:
                    group.append(m.group(1))
            rest = CANDIDATE.sub("", line)
            if ALNUM.search(rest):
                errors.append(("C2", path, i + 1, "marker shares its line with other text"))
                i += 1
                continue
            # extend the group over following marker lines
            j = i + 1
            while j < len(lines) and CANDIDATE.search(lines[j]) and not ALNUM.search(CANDIDATE.sub("", lines[j])):
                group += [m.group(1) for m in VALID.finditer(lines[j])]
                for c in CANDIDATE.findall(lines[j]):
                    if not VALID.fullmatch(c):
                        errors.append(("C1", path, j + 1, f"malformed marker {c!r}"))
                j += 1
            # skip punctuation-only lines (comment closers such as */ or -->); stop at blank line or EOF
            k = j
            while k < len(lines) and lines[k].strip() and not ALNUM.search(lines[k]):
                k += 1
            if k >= len(lines) or not lines[k].strip():
                errors.append(("C5", path, i + 1, "marker group has no target (blank line or end of file)"))
                target = None
            else:
                target = k + 1
            for u in group:
                if u not in items:
                    msg = f"unknown ID {u}" + (f"; removed: {gone[u]}" if u in gone else "")
                    errors.append(("C3", path, i + 1, msg))
                elif items[u]["kind"] == "Rules":
                    errors.append(("C4", path, i + 1, f"{u} is a rule"))
                elif target:
                    markers.append({"uuid": u, "path": path, "line": i + 1, "target": target,
                                    "test": path.startswith(TEST_PREFIXES)})
            i = j
    return markers, errors, items


def blob(repo, path):
    return git(repo, "hash-object", "-w", "--", path).decode().strip()


def suspects(repo, markers, items):
    links = json.loads((repo / ".emberdeck/links.json").read_text()) if (repo / ".emberdeck/links.json").exists() else {}
    out = []
    for key in sorted({(m["uuid"], m["path"]) for m in markers}):
        e = links.get(f"{key[0]} {key[1]}")
        if not e:
            out.append(("S1", key, "new link"))
            continue
        b = blob(repo, key[1])
        if b != e["blob"]:
            diff = git(repo, "diff", "--stat", e["blob"], b).decode().strip()
            out.append(("S2", key, f"code changed ({diff or 'diff unavailable'})"))
        if items[key[0]]["fp"] != e["item_fp"]:
            out.append(("S3", key, "item changed"))
    for u, it in sorted(items.items()):
        if it["kind"] == "Requirements":
            ms = [m for m in markers if m["uuid"] == u]
            if not any(not m["test"] for m in ms):
                out.append(("R1", (u, it["doc"]), "requirement without implementation"))
            if not any(m["test"] for m in ms):
                out.append(("R2", (u, it["doc"]), "requirement without test"))
    return out


def main():
    repo, cmd, args = Path(sys.argv[1]), sys.argv[2], sys.argv[3:]
    markers, errors, items = scan(repo)
    if cmd == "check":
        for e in errors:
            print("%s %s:%d %s" % e)
        print(f"errors={len(errors)} markers={len(markers)}")
        sys.exit(1 if errors else 0)
    if cmd == "where":
        for m in markers:
            if m["uuid"] == args[0]:
                print(f"{m['path']}:{m['line']} -> target line {m['target']} ({'test' if m['test'] else 'impl'})")
    if cmd == "what":
        for m in markers:
            if m["path"] == args[0]:
                it = items[m["uuid"]]
                print(f"line {m['target']}: {m['uuid']} {it['kind'][:-1]} \"{it['title']}\" in {it['doc']}")
    if cmd == "suspects":
        for s in suspects(repo, markers, items):
            print(s[0], *s[1], s[2])
    if cmd == "confirm":
        u, path, actor = args
        f = repo / ".emberdeck/links.json"
        links = json.loads(f.read_text()) if f.exists() else {}
        links[f"{u} {path}"] = {"blob": blob(repo, path), "item_fp": items[u]["fp"], "by": actor}
        f.parent.mkdir(exist_ok=True)
        f.write_text(json.dumps(links, indent=1, sort_keys=True))
        print("confirmed", u, path, "by", actor)


if __name__ == "__main__":
    main()
