#!/usr/bin/env python3
"""Prototype of the trust and approval commands in proposal-v1 (item 7). Not the real tool.

usage: ember_trust.py ROOT new DOC --type T --title T
       ember_trust.py ROOT check [--fix]
       ember_trust.py ROOT status DOC
       ember_trust.py ROOT approve DOC...
       ember_trust.py ROOT deprecate DOC

ROOT is the repository root; the bundle is ROOT/docs and the approval record ROOT/.emberdeck/approvals.json.
Fingerprints: a reference `[u](path#u)` counts as `u` and any other relative link as its text, so link rewrites
after a move do not change content.
"""
import datetime
import hashlib
import json
import os
import re
import subprocess
import sys
from pathlib import Path

UUID = r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}"
REF = re.compile(rf"\[({UUID})\]\([^)\s]*#\1\)")
ID_LINE = re.compile(rf'^- ID: <a name="({UUID})"></a>\1$', re.M)
TRUST_KEYS = ("status", "verified")


def split(text):
    m = re.match(r"^---\n(.*?)\n---\n", text, re.S)
    return (m.group(1), text[m.end():]) if m else ("", text)


def fm_blocks(fm):
    """Top-level frontmatter keys -> their full text block (key line plus indented lines)."""
    blocks, cur = [], None
    for line in fm.split("\n"):
        if re.match(r"^[A-Za-z_][\w-]*:", line):
            cur = [line.split(":", 1)[0], [line]]
            blocks.append(cur)
        elif cur is not None:
            cur[1].append(line)
    return blocks


def set_fm(text, key, lines):
    """Replace or remove one top-level key; lines=None removes it."""
    fm, body = split(text)
    blocks = [b for b in fm_blocks(fm) if b[0] != key]
    if lines is not None:
        blocks.append([key, lines])
    return "---\n" + "\n".join(l for _, ls in blocks for l in ls) + "\n---\n" + body


def get_fm(text, key):
    for k, ls in fm_blocks(split(text)[0]):
        if k == key:
            return "\n".join(ls)
    return None


LINK = re.compile(r"\[([^\]]*)\]\((?!https?:)[^)\s]*\)")


def norm(s):
    """Fingerprint input: a UUID reference counts as its UUID, any other relative link as its text."""
    return LINK.sub(r"[\1]", REF.sub(r"\1", s)).strip()


def doc_fp(text):
    fm, body = split(text)
    kept = "\n".join(l for k, ls in fm_blocks(fm) if k not in TRUST_KEYS for l in ls)
    return hashlib.sha256(norm(kept + "\n---\n" + body).encode()).hexdigest()[:16]


def item_fps(text):
    body = split(text)[1]
    out, parts = {}, re.split(r"(?m)^(?=#{1,2} )", body)
    for p in parts:
        m = ID_LINE.search(p)
        if m and p.startswith("## "):
            out[m.group(1)] = hashlib.sha256(norm(p).encode()).hexdigest()[:16]
    return out


def human_events(text):
    v = get_fm(text, "verified") or ""
    return re.findall(r"by: (human:[^,}\n]+)[,}]?\s*at: ['\"]?([0-9TZ:\-]+)", v)


def docs(root):
    return sorted(p for p in (root / "docs").rglob("*.md") if p.name not in ("index.md", "log.md"))


def rel(root, p):
    return p.relative_to(root / "docs").as_posix()


def load(root):
    f = root / ".emberdeck" / "approvals.json"
    return json.loads(f.read_text()) if f.exists() else {}


def save(root, rec):
    f = root / ".emberdeck" / "approvals.json"
    f.parent.mkdir(exist_ok=True)
    f.write_text(json.dumps(rec, indent=2, sort_keys=True) + "\n")


def deprecated_items(root):
    out = {}
    for q in docs(root):
        qt = q.read_text()
        if "deprecated" in (get_fm(qt, "status") or ""):
            out.update({u: rel(root, q) for u in item_fps(qt)})
    return out


def record_for(rec, path, fp):
    """The approval record of a doc: by path, or, after a move, by unchanged fingerprint."""
    if path in rec:
        return path, rec[path]
    for k, r in rec.items():
        if r["fp"] == fp:
            return k, r
    return None, None


def cmd_new(root, doc, typ, title):
    p = root / "docs" / doc
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(f"---\ntype: {typ}\ntitle: {title}\nstatus: draft\n---\n\n# Purpose\n\n")
    print(f"created {doc} (status: draft)")


def cmd_check(root, fix):
    rec, errs, moved = load(root), 0, False
    for p in docs(root):
        text, path = p.read_text(), rel(root, p)
        fp, status, ev = doc_fp(text), (get_fm(text, "status") or "").replace("status:", "").strip(), human_events(text)
        key, r = record_for(rec, path, fp)
        if key and key != path:
            print(f"MOVED   {key} -> {path}: approval kept (content unchanged)")
            rec[path] = rec.pop(key)
            r, moved = rec[path], True
        for by, at in ev:
            if not r or (r["by"], r["at"]) != (by, at):
                print(f"ERROR   {path}: verified event {by} {at} has no matching approval record")
                errs += 1
        if not ev and status not in ("draft", "deprecated"):
            print(f"ERROR   {path}: no human approval, so status must be draft (absent status means stable)")
            errs += 1
            if fix:
                p.write_text(text := set_fm(text, "status", ["status: draft"]))
        elif r and fp != r["fp"] and status == "":
            print(f"ERROR   {path}: content changed since approval by {r['by']} at {r['at']}; status must be draft")
            errs += 1
            if fix:
                p.write_text(set_fm(text, "status", ["status: draft"]))
        if status != "deprecated":
            for m in REF.finditer(text):
                if m.group(1) in deprecated_items(root):
                    print(f"WARN    {path}: references {m.group(1)[:8]} in deprecated {deprecated_items(root)[m.group(1)]}")
    if moved:
        save(root, rec)
    print(f"check: {errs} error(s){' (fixed)' if fix and errs else ''}")
    return errs


def cmd_status(root, doc):
    text = (root / "docs" / doc).read_text()
    _, r = record_for(load(root), doc, doc_fp(text))
    now, old = item_fps(text), (r or {}).get("items", {})
    counts = {"approved": 0, "changed": 0, "new": 0, "removed": 0}
    for u, fp in now.items():
        state = "new" if u not in old else ("approved" if old[u] == fp else "changed")
        counts[state] += 1
        if state != "approved":
            print(f"  {state:8} {u}")
    for u in old:
        if u not in now:
            counts["removed"] += 1
            print(f"  removed  {u}")
    print(f"status {doc}: " + ", ".join(f"{k} {v}" for k, v in counts.items()))
    return counts


def cmd_approve(root, targets):
    if not (sys.stdin.isatty() and sys.stdout.isatty()):
        print("approve: refused; run it in an interactive terminal (approval is a human act)")
        return 2
    who = "human:" + subprocess.run(["git", "-C", str(root), "config", "user.name"], capture_output=True, text=True).stdout.strip()
    rec = load(root)
    for doc in targets:
        p = root / "docs" / doc
        cmd_status(root, doc)
        if input(f"Approve {doc} as {who}? [y/N] ").strip().lower() != "y":
            print(f"skipped {doc}")
            continue
        at = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
        text = p.read_text()
        others = [e for e in human_events(text) if e[0] != who]
        events = others + [(who, at)]
        text = set_fm(text, "status", None)
        text = set_fm(text, "verified", ["verified:"] + [f'  - {{ by: {b}, at: "{a}" }}' for b, a in events])
        p.write_text(text)
        rec.pop(record_for(rec, doc, doc_fp(text))[0] or doc, None)
        rec[doc] = {"by": who, "at": at, "fp": doc_fp(text), "items": item_fps(text)}
        print(f"approved {doc}")
    save(root, rec)
    return 0


def cmd_deprecate(root, doc):
    p = root / "docs" / doc
    p.write_text(set_fm(p.read_text(), "status", ["status: deprecated"]))
    print(f"deprecated {doc}")


def main():
    a = sys.argv[1:]
    root, cmd = Path(a[0]).resolve(), a[1]
    if cmd == "new":
        cmd_new(root, a[2], a[a.index("--type") + 1], a[a.index("--title") + 1])
    elif cmd == "check":
        sys.exit(1 if cmd_check(root, "--fix" in a) else 0)
    elif cmd == "status":
        cmd_status(root, a[2])
    elif cmd == "approve":
        sys.exit(cmd_approve(root, a[2:]))
    elif cmd == "deprecate":
        cmd_deprecate(root, a[2])


if __name__ == "__main__":
    main()
