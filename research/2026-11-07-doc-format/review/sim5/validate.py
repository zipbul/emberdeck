#!/usr/bin/env python3
"""Validate a proposal-v5 bundle.

usage: validate.py [DOCS_DIR] [--base GITREV]

R1 IDs: present, lowercase UUIDv4, unique in the bundle, not reused after a logged removal.
R2 Identity (needs --base): an ID that disappeared since GITREV must be logged in log.md as
   `**Removal**` with the old ID; a kept ID whose Statement text changed is a WARNING (meaning kept?).
R3 References: every UUID outside `- ID:` lines is a link labelled with the full UUID whose target is the
   owning doc (bundle-relative); no dangling labels; doc links resolve.
R4 Parents: only on requirements; entries are UUID links to requirements; no self-reference, no cycles.
R5 Sources: cite <-> footnote definition <-> sources entry; one entry per resource per doc; no repo sources.
X  Section rules from the v5 text (allowed sections, no empty sections, examples link a requirement,
   open questions link an item, BCP 14 in project.md Purpose).
"""
import re
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

import yaml

UUID = r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}"
UUID_ANY = r"[0-9A-Fa-f]{8}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{12}"
UUID4 = re.compile(r"^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$")
LINK = re.compile(r"\[([^\]]*)\]\(([^)\s]+)\)")
UUID_LINK = re.compile(rf"\[({UUID_ANY})\]\(([^)\s]+)\)")
CITE = re.compile(r"\[\^([^\]]+)\](?!:)")
REPO = "https://github.com/zipbul/zipbul/"
ALLOWED = {
    "Project": ["Purpose", "Requirements", "Decisions", "Open questions"],
    "Domain": ["Purpose", "Terms", "Requirements", "Decisions", "Open questions"],
    "Feature": ["Purpose", "Requirements", "Decisions", "Examples", "Open questions"],
}
KIND = {"Requirements": "requirement", "Decisions": "decision"}


class Doc:
    def __init__(self, root, path):
        self.rel = "/" + path.relative_to(root).as_posix()
        text = path.read_text()
        m = re.match(r"^---\n(.*?)\n---\n", text, re.S)
        self.fm = yaml.safe_load(m.group(1)) if m else {}
        self.fm_lines = m.group(0).count("\n") if m else 0
        self.body = text[m.end():] if m else text
        self.lines = []          # (lineno, text, section, in_fence)
        self.items = []          # dicts: id(s), kind, title, line, fields
        self.examples = []       # (title, line, [text lines])
        self.oqs = []            # (line, text)
        self.sections = []       # (name, line, nonblank_count)
        section, fence, cur, ex = None, False, None, None
        for i, line in enumerate(self.body.split("\n"), start=self.fm_lines + 1):
            if line.startswith("```"):
                fence = not fence
                self.lines.append((i, line, section, True))
                if ex is not None:
                    ex[2].append(line)
                continue
            self.lines.append((i, line, section, fence))
            if fence:
                if ex is not None:
                    ex[2].append(line)
                continue
            if line.startswith("# "):
                section = line[2:].strip()
                self.sections.append([section, i, 0])
                cur = ex = None
                continue
            if line.strip() and self.sections and not re.match(r"^\[\^[^\]]+\]:", line):
                self.sections[-1][2] += 1
            if line.startswith("## "):
                cur = ex = None
                if section in KIND:
                    cur = {"kind": KIND[section], "title": line[3:].strip(), "line": i, "ids": [], "fields": {}}
                    self.items.append(cur)
                elif section == "Examples":
                    ex = (line[3:].strip(), i, [])
                    self.examples.append(ex)
                continue
            if cur is not None:
                fm = re.match(r"^- ([A-Za-z ]+): (.*)$", line)
                if fm:
                    if fm.group(1) == "ID":
                        cur["ids"].append((fm.group(2).strip(), i))
                    else:
                        cur["fields"][fm.group(1)] = (fm.group(2), i)
            if ex is not None:
                ex[2].append(line)
            if section == "Open questions" and line.startswith("- "):
                self.oqs.append((i, line))


def load(root):
    docs = {}
    for p in sorted(root.rglob("*.md")):
        if p.name in ("index.md", "log.md"):
            continue
        d = Doc(root, p)
        docs[d.rel] = d
    return docs


def logged_removals(root):
    log = root / "log.md"
    if not log.exists():
        return set()
    # convention (v5 gives none): the removed ID is the code span `<uuid>` on a `**Removal**` line;
    # UUIDs in links on the same line (e.g. the replacement) are not removals.
    return {u for line in log.read_text().splitlines() if "**Removal**" in line for u in re.findall(rf"`({UUID})`", line)}


def ids_at(rev, root):
    """{id: (doc, statement)} at a git revision (root must be inside a git work tree)."""
    top = subprocess.run(["git", "-C", str(root), "rev-parse", "--show-toplevel"], capture_output=True, text=True, check=True).stdout.strip()
    prefix = Path(root).resolve().relative_to(Path(top).resolve()).as_posix()
    files = subprocess.run(["git", "-C", top, "ls-tree", "-r", "--name-only", rev, prefix], capture_output=True, text=True, check=True).stdout.split()
    out = {}
    for f in files:
        if not f.endswith(".md") or f.endswith(("index.md", "log.md")):
            continue
        text = subprocess.run(["git", "-C", top, "show", f"{rev}:{f}"], capture_output=True, text=True, check=True).stdout
        cur = None
        for line in text.splitlines():
            m = re.match(rf"^- ID: ({UUID})$", line)
            if m:
                cur = m.group(1)
                out[cur] = (f, None)
            m = re.match(r"^- Statement: (.*)$", line)
            if m and cur:
                out[cur] = (out[cur][0], m.group(1))
    return out


def main():
    args = sys.argv[1:]
    base = None
    if "--base" in args:
        base = args[args.index("--base") + 1]
        del args[args.index("--base"):args.index("--base") + 2]
    root = Path(args[0] if args else Path(__file__).parent / "docs").resolve()
    docs = load(root)
    errs, warns = [], []

    def E(rule, doc, line, msg):
        errs.append((rule, f"{doc}:{line}", msg))

    # ---- R1 IDs
    owner = {}  # id -> (doc, item)
    for d in docs.values():
        for it in d.items:
            if len(it["ids"]) != 1:
                E("R1", d.rel, it["line"], f"item '{it['title']}' has {len(it['ids'])} ID lines")
            for v, ln in it["ids"]:
                if not UUID4.match(v):
                    E("R1", d.rel, ln, f"ID '{v}' is not a lowercase UUIDv4")
                if v in owner:
                    E("R1", d.rel, ln, f"duplicate ID {v} (also in {owner[v][0]})")
                else:
                    owner[v] = (d.rel, it)
    removed = logged_removals(root)
    for v in removed & set(owner):
        E("R1", owner[v][0], owner[v][1]["line"], f"ID {v} was logged as removed and is reused")

    # ---- R2 identity vs base
    if base:
        old = ids_at(base, root)
        for v, (f, stmt) in old.items():
            if v not in owner:
                if v not in removed:
                    E("R2", "/log.md", 0, f"ID {v} (was in {f}) disappeared since {base} without a **Removal** entry")
            else:
                now = owner[v][1]["fields"].get("Statement", (None,))[0]
                if stmt is not None and now != stmt:
                    warns.append(("R2", f"{owner[v][0]}:{owner[v][1]['line']}", f"Statement of {v} changed in place since {base}: confirm meaning is unchanged"))

    # ---- R3 references
    all_docs = set(docs) | {"/index.md", "/log.md"} | {"/" + p.relative_to(root).as_posix() for p in root.rglob("*.md")}
    for d in docs.values():
        for ln, text, sec, fence in d.lines:
            if fence or re.match(rf"^- ID: {UUID_ANY}$", text):
                continue
            linked_spans = []
            for m in UUID_LINK.finditer(text):
                linked_spans.append(m.span(1))
                label, target = m.group(1), m.group(2)
                if label != label.lower():
                    E("R3", d.rel, ln, f"link label {label} is not lowercase")
                if label.lower() not in owner:
                    E("R3", d.rel, ln, f"dangling reference {label} (no item with this ID)")
                elif target != owner[label.lower()][0]:
                    E("R3", d.rel, ln, f"reference {label} targets {target}, owner is {owner[label.lower()][0]}")
            for m in re.finditer(UUID_ANY, text):
                if not any(a <= m.start() < b for a, b in linked_spans):
                    E("R3", d.rel, ln, f"bare UUID {m.group(0)} (must be a UUID-labelled link)")
            for m in LINK.finditer(text):
                target = m.group(2).split("#")[0]
                if target.startswith("http") or not target.endswith(".md"):
                    continue
                resolved = target if target.startswith("/") else "/" + (Path(d.rel).parent / target).as_posix().lstrip("/")
                if resolved not in all_docs:
                    E("R3", d.rel, ln, f"link target {target} does not exist")
    for special in ("index.md", "log.md"):
        p = root / special
        if p.exists():
            for ln, text in enumerate(p.read_text().splitlines(), 1):
                for m in LINK.finditer(text):
                    t = m.group(2)
                    if t.startswith("http") or not t.split("#")[0].endswith(".md"):
                        continue
                    resolved = t if t.startswith("/") else "/" + t
                    if resolved.split("#")[0] not in all_docs:
                        E("R3", "/" + special, ln, f"link target {t} does not exist")

    # ---- R4 parents
    parents = defaultdict(list)
    for d in docs.values():
        for it in d.items:
            if "Parents" not in it["fields"]:
                continue
            val, ln = it["fields"]["Parents"]
            me = it["ids"][0][0] if it["ids"] else None
            if it["kind"] != "requirement":
                E("R4", d.rel, ln, f"Parents on a {it['kind']} ('{it['title']}')")
            entries = [e.strip() for e in val.split(",")]
            for e in entries:
                m = re.fullmatch(rf"\[({UUID})\]\(([^)]+)\)", e)
                if not m:
                    E("R4", d.rel, ln, f"Parents entry '{e}' is not a UUID link")
                    continue
                p = m.group(1)
                if p == me:
                    E("R4", d.rel, ln, "item lists itself as parent")
                elif p in owner and owner[p][1]["kind"] != "requirement":
                    E("R4", d.rel, ln, f"parent {p} is a {owner[p][1]['kind']}, not a requirement")
                elif p in owner:
                    parents[me].append(p)
    state = {}

    def dfs(n, stack):
        state[n] = 1
        for p in parents.get(n, []):
            if state.get(p) == 1:
                cyc = stack[stack.index(p):] + [p] if p in stack else [n, p]
                E("R4", owner[n][0], owner[n][1]["line"], "Parents cycle: " + " -> ".join(c[:8] for c in cyc))
            elif p not in state:
                dfs(p, stack + [p])
        state[n] = 2
    for n in list(parents):
        if n not in state:
            dfs(n, [n])

    # ---- R5 sources
    for d in docs.values():
        srcs = d.fm.get("sources", []) or []
        ids = {}
        res_seen = {}
        for s in srcs:
            sid, res = s.get("id"), s.get("resource")
            if sid is None:
                E("R5", d.rel, 1, f"sources entry without id ({res})")
                continue
            if sid in ids:
                E("R5", d.rel, 1, f"duplicate sources id {sid}")
            ids[sid] = res
            if res in res_seen:
                E("R5", d.rel, 1, f"resource {res} listed twice ({res_seen[res]}, {sid})")
            res_seen[res] = sid
            if str(res).startswith(REPO):
                E("R5", d.rel, 1, f"source {sid} cites repository content ({res})")
        cited, defs = set(), {}
        for ln, text, sec, fence in d.lines:
            if fence:
                continue
            m = re.match(r"^\[\^([^\]]+)\]:", text)
            if m:
                defs[m.group(1)] = ln
                continue
            for c in CITE.findall(text):
                cited.add(c)
                if c not in ids:
                    E("R5", d.rel, ln, f"cite [^{c}] has no sources entry")
                if c not in [x for x in defs] and not re.search(rf"^\[\^{re.escape(c)}\]:", d.body, re.M):
                    E("R5", d.rel, ln, f"cite [^{c}] has no footnote definition")
        for sid in ids:
            if sid not in cited:
                E("R5", d.rel, 1, f"sources entry {sid} is never cited")
        for f, ln in defs.items():
            if f not in cited:
                E("R5", d.rel, ln, f"footnote definition [^{f}] is never cited")
            if f not in ids:
                E("R5", d.rel, ln, f"footnote definition [^{f}] has no sources entry")

    # ---- X section rules
    for d in docs.values():
        t = d.fm.get("type")
        allowed = ALLOWED.get(t)
        if allowed is None:
            E("X", d.rel, 1, f"unknown type {t!r}")
            continue
        order = [s[0] for s in d.sections]
        for name, ln, n in d.sections:
            if name not in allowed:
                E("X", d.rel, ln, f"section '# {name}' not allowed for {t}")
            if n == 0:
                E("X", d.rel, ln, f"empty section '# {name}' (omit it)")
        known = [s for s in order if s in allowed]
        if known != sorted(known, key=allowed.index):
            E("X", d.rel, 1, f"section order {known} differs from {allowed}")
        for title, ln, body in d.examples:
            linked = [u.lower() for line in body for u, _ in UUID_LINK.findall(line)]
            if not any(u in owner and owner[u][1]["kind"] == "requirement" for u in linked):
                E("X", d.rel, ln, f"example '{title}' links no requirement")
        for ln, text in d.oqs:
            if not UUID_LINK.search(text):
                E("X", d.rel, ln, "open question links no item")
        if t == "Project":
            purpose = "\n".join(x[1] for x in d.lines if x[2] == "Purpose")
            if "BCP 14" not in purpose:
                E("X", d.rel, 1, "project Purpose lacks the BCP 14 declaration")

    for rule, loc, msg in sorted(errs):
        print(f"ERROR {rule} {loc} {msg}")
    for rule, loc, msg in warns:
        print(f"WARN  {rule} {loc} {msg}")
    counts = defaultdict(int)
    for r, _, _ in errs:
        counts[r] += 1
    n_items = sum(len(d.items) for d in docs.values())
    n_refs = sum(len(UUID_LINK.findall(x[1])) for d in docs.values() for x in d.lines if not x[3])
    print(f"docs={len(docs)} items={n_items} uuid_links={n_refs} open_questions={sum(len(d.oqs) for d in docs.values())} "
          f"errors={len(errs)} " + " ".join(f"{r}={counts[r]}" for r in ('R1', 'R2', 'R3', 'R4', 'R5', 'X')) + f" warnings={len(warns)}")
    sys.exit(1 if errs else 0)


if __name__ == "__main__":
    main()
