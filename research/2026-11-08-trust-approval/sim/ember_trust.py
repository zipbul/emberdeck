#!/usr/bin/env python3
"""Prototype of the trust and approval commands in proposal-v3 (item 7). Not the real tool.

usage: ember_trust.py ROOT new DOC --type T --title T
       ember_trust.py ROOT check [--fix]
       ember_trust.py ROOT status DOC
       ember_trust.py ROOT approve DOC...        (asks y/N per doc on stdin)
       ember_trust.py ROOT deprecate DOC
       ember_trust.py ROOT list                  (approved | draft | deprecated | unapproved per doc)

ROOT is the repository root: bundle in ROOT/docs, record in ROOT/.emberdeck/approvals.json, approver id in
ROOT/.emberdeck/config.json ({"approver": "<id>"}).
"""
import datetime
import hashlib
import json
import re
import sys
from pathlib import Path

UUID = r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}"
REF = re.compile(rf"\[({UUID})\]\([^)\s]*#\1\)")
ID_LINE = re.compile(rf'^- ID: <a name="({UUID})"></a>\1$', re.M)
TRUST_KEYS = ("status", "verified")


def h(s):
    return hashlib.sha256(s.encode()).hexdigest()[:16]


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


def get_fm(text, key):
    for k, ls in fm_blocks(split(text)[0]):
        if k == key:
            return "\n".join(ls)
    return None


def set_fm(text, key, lines):
    fm, body = split(text)
    blocks = [b for b in fm_blocks(fm) if b[0] != key]
    if lines is not None:
        blocks.append([key, lines])
    return "---\n" + "\n".join(l for _, ls in blocks for l in ls) + "\n---\n" + body


def status_of(text):
    v = get_fm(text, "status")
    return v.split(":", 1)[1].strip() if v else ""


def events(text):
    v = get_fm(text, "verified") or ""
    return re.findall(r"by: (human:[^,}\n]+),\s*at: ['\"]?([0-9TZ:\-]+)", v)


FENCE = re.compile(r"^ {0,3}(`{3,}|~{3,})(.*)$")


def sections(body):
    """[(section name or None, text)] split at top-level headings outside fenced code blocks (CommonMark §4.5:
    a fence opens with 3+ backticks or tildes indented at most 3 spaces, and closes only with the same character,
    at least as many of it, and nothing after it but spaces)."""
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
        elif fence is not None and m and m.group(1)[0] == fence[0] and len(m.group(1)) >= len(fence) and not m.group(2).strip():
            fence = None
    out.append((name, "\n".join(buf)))
    return out


def approval_body(text):
    """The body without the `# Open issues` section (heading and bullets); footnote definitions are kept."""
    parts = []
    for name, s in sections(split(text)[1]):
        if name == "Open issues":
            s = "\n".join(l for l in s.split("\n") if re.match(r"^\[\^[^\]]+\]:", l))
        if s.strip():
            parts.append(s.strip("\n"))
    return "\n\n".join(parts)


def content(text):
    """Approval content: frontmatter minus trust keys, approval body; UUID references as UUIDs."""
    fm = split(text)[0]
    kept_fm = "\n".join(l for k, ls in fm_blocks(fm) if k not in TRUST_KEYS for l in ls)
    return REF.sub(r"\1", kept_fm + "\n---\n" + approval_body(text))


def items(text):
    """{uuid: fingerprint of section name + item text}."""
    out = {}
    for name, s in sections(split(text)[1]):
        for part in re.split(r"(?m)^(?=## )", s):
            m = ID_LINE.search(part)
            if m and part.startswith("## "):
                out[m.group(1)] = h(f"{name}\n" + REF.sub(r"\1", part.strip()))
    return out


def refs(text, own):
    """Items in other documents referenced from the approval content (Open issues excluded)."""
    return sorted({m.group(1) for m in REF.finditer(approval_body(text))} - set(own))


def docs(root):
    return sorted(p for p in (root / "docs").rglob("*.md") if p.name not in ("index.md", "log.md"))


def rel(root, p):
    return p.relative_to(root / "docs").as_posix()


def all_items(root):
    """{uuid: fingerprint}; items in deprecated documents get the fingerprint "deprecated"."""
    out = {}
    for p in docs(root):
        t = p.read_text()
        out.update({u: ("deprecated" if status_of(t) == "deprecated" else fp) for u, fp in items(t).items()})
    return out


def load(root):
    f = root / ".emberdeck" / "approvals.json"
    return json.loads(f.read_text()) if f.exists() else {}


def save(root, rec):
    f = root / ".emberdeck" / "approvals.json"
    f.parent.mkdir(exist_ok=True)
    f.write_text(json.dumps(rec, indent=2, sort_keys=True) + "\n")


def why_unapproved(root, path, text, rec, current):
    """None when the document is approved, else the reason."""
    st, ev, r = status_of(text), events(text), rec.get(path)
    if st not in ("", "stable"):
        return None if st in ("draft", "deprecated") and not ev else f"status {st} with a verified event"
    if not ev:
        return "no verified event"
    if len(ev) != 1:
        return f"{len(ev)} verified events"
    if not r or (r["by"], r["at"]) != ev[0]:
        return "verified event has no matching approval record"
    if h(content(text)) != r["fp"]:
        return f"content changed since approval by {r['by']} at {r['at']}"
    dep = [u for u in refs(text, items(text)) if current.get(u) == "deprecated"]
    if dep:
        return "references an item in a deprecated document: " + ", ".join(u[:8] for u in dep)
    changed = [u for u, fp in r["refs"].items() if current.get(u) != fp]
    if changed:
        return "referenced item changed since approval: " + ", ".join(u[:8] for u in changed)
    return None


def cmd_check(root, fix):
    rec, current, errs = load(root), all_items(root), 0
    for p in docs(root):
        text, path = p.read_text(), rel(root, p)
        reason = why_unapproved(root, path, text, rec, current)
        st = status_of(text)
        if reason and st not in ("draft", "deprecated") or (reason and events(text)):
            print(f"ERROR   {path}: {reason}")
            errs += 1
            if fix:
                text = set_fm(set_fm(text, "verified", None), "status",
                              [f"status: {st if st == 'deprecated' else 'draft'}"])
                p.write_text(text)
    print(f"check: {errs} error(s){' (fixed)' if fix and errs else ''}")
    return errs


def cmd_list(root):
    rec, current = load(root), all_items(root)
    for p in docs(root):
        text, path = p.read_text(), rel(root, p)
        st = status_of(text)
        state = st if st in ("draft", "deprecated") else ("approved" if not why_unapproved(root, path, text, rec, current) else "unapproved")
        print(f"{state:10} {path}")


def cmd_status(root, doc):
    text = (root / "docs" / doc).read_text()
    now, old = items(text), load(root).get(doc, {}).get("items", {})
    counts = {"unchanged": 0, "changed": 0, "new": 0, "removed": 0}
    for u, fp in now.items():
        state = "new" if u not in old else ("unchanged" if old[u] == fp else "changed")
        counts[state] += 1
        if state != "unchanged":
            print(f"  {state:9} {u}")
    for u in old:
        if u not in now:
            counts["removed"] += 1
            print(f"  removed   {u}")
    print(f"status {doc}: " + ", ".join(f"{k} {v}" for k, v in counts.items()) + " (since last approval)")
    return counts


def cmd_approve(root, targets):
    who = "human:" + json.loads((root / ".emberdeck" / "config.json").read_text())["approver"]
    rec, rc = load(root), 0
    for doc in targets:
        p = root / "docs" / doc
        text = p.read_text()
        if status_of(text) == "deprecated":
            print(f"approve: refused; {doc} is deprecated")
            rc = 2
            continue
        current = all_items(root)
        dep = [u for u in refs(text, items(text)) if current.get(u) == "deprecated"]
        if dep:
            print(f"approve: refused; {doc} references items in a deprecated document: " + ", ".join(u[:8] for u in dep))
            rc = 2
            continue
        cmd_status(root, doc)
        if input(f"Approve {doc} as {who}? [y/N] ").strip().lower() != "y":
            print(f"skipped {doc}")
            continue
        at = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
        text = set_fm(set_fm(text, "status", None), "verified", ["verified:", f'  - {{ by: {who}, at: "{at}" }}'])
        p.write_text(text)
        own, current = items(text), all_items(root)
        rec[doc] = {"by": who, "at": at, "fp": h(content(text)), "items": own,
                    "refs": {u: current.get(u) for u in refs(text, own)}}
        print(f"approved {doc}")
    save(root, rec)
    return rc


def cmd_deprecate(root, doc):
    p = root / "docs" / doc
    p.write_text(set_fm(set_fm(p.read_text(), "verified", None), "status", ["status: deprecated"]))
    rec = load(root)
    rec.pop(doc, None)
    save(root, rec)
    print(f"deprecated {doc}")


def cmd_new(root, doc, typ, title):
    p = root / "docs" / doc
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(f"---\ntype: {typ}\ntitle: {title}\nstatus: draft\n---\n\n# Purpose\n\n")
    print(f"created {doc} (status: draft)")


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
    elif cmd == "list":
        cmd_list(root)


if __name__ == "__main__":
    try:
        main()
    except SystemExit:
        raise
    except Exception as e:  # a crash must not look like "check found and fixed something" (exit 1)
        print(f"ember_trust: crashed: {e!r}", file=sys.stderr)
        sys.exit(3)
