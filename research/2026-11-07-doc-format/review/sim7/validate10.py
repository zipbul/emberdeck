#!/usr/bin/env python3
"""Validate a proposal-v9 bundle (validate7.py adapted to v8, v9, then v10).

usage: validate10.py DOCS_DIR [--base GITREV]

R1 IDs: `- ID: <a name="<uuid>"></a><uuid>`, name equals the visible ID, lowercase UUIDv4, unique, not reused
   after a logged removal.
R2 Identity (needs --base): an ID that disappeared since GITREV must have a `**Removal**` line in log.md.
R3 References: every UUID outside ID lines and fences is a link `[u](<path>#u)`; label equals fragment; same doc uses
   `#u` alone; other docs use a relative path that resolves to the doc owning u; no `/`-rooted links anywhere.
R4 Parents: only on requirements; entries are reference links to requirements; no self-reference, no cycles.
R5 Sources: cite <-> footnote definition <-> sources entry; footnote definition ends with the entry's resource URL;
   no repository sources.
X  Sections: one list for all types, in order, none empty; an `- Illustrates:` line holds references; an open issue's
   `Affects:` (optional) ends the bullet and holds only references; project Purpose has BCP 14.
D  Decisions: at least two items say `Follows decision <reference>` in their Rationale (format C, v10 Items).
F  Fields: every item has a Statement and a Rationale (v9 Items).
T  Terms: one term per bullet (`- **term**: definition`, no `;` or ` / ` in the label, no second bold term); each term
   defined once in the bundle.
L  log.md: ISO date headings; Removal lines start `* **Removal**: `<uuid>` `; items named by code span, not links.
"""
import re
import subprocess
import sys
from collections import defaultdict
from pathlib import Path, PurePosixPath

import yaml

UUID = r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}"
UUID_ANY = r"[0-9A-Fa-f]{8}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{12}"
UUID4 = re.compile(r"^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$")
ID_LINE = re.compile(rf'^- ID: <a name="({UUID_ANY})"></a>({UUID_ANY})$')
REF = re.compile(rf"\[({UUID_ANY})\]\(([^)\s#]*)#({UUID_ANY})\)")
LINK = re.compile(r"\[([^\]]*)\]\(([^)\s]+)\)")
CITE = re.compile(r"\[\^([^\]]+)\](?!:)")
REPO = "https://github.com/zipbul/zipbul/"
SECTIONS = ["Purpose", "Terms", "Requirements", "Decisions", "Examples", "Open issues"]
KIND = {"Requirements": "requirement", "Decisions": "decision"}
TYPES = {"Project", "Domain", "Feature"}


def norm(rel_from, target):
    """Resolve a relative link target against a bundle-relative doc path; returns '/a/b.md' or None."""
    parts = []
    for seg in (PurePosixPath(rel_from).parent / target).parts:
        if seg in ("/", "."):
            continue
        if seg == "..":
            if not parts:
                return None
            parts.pop()
        else:
            parts.append(seg)
    return "/" + "/".join(parts)


class Doc:
    def __init__(self, root, path):
        self.rel = "/" + path.relative_to(root).as_posix()
        text = path.read_text()
        m = re.match(r"^---\n(.*?)\n---\n", text, re.S)
        self.fm = (yaml.safe_load(m.group(1)) or {}) if m else {}
        off = m.group(0).count("\n") if m else 0
        self.body = text[m.end():] if m else text
        self.lines, self.items, self.examples, self.issues, self.sections, self.terms = [], [], [], [], [], []
        section, fence, cur, ex = None, False, None, None
        for i, line in enumerate(self.body.split("\n"), start=off + 1):
            if line.startswith("```"):
                fence = not fence
                self.lines.append((i, line, section, True))
                continue
            self.lines.append((i, line, section, fence))
            if fence:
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
                    ex = {"title": line[3:].strip(), "line": i, "illustrates": None}
                    self.examples.append(ex)
                continue
            if cur is not None and line.startswith("- ID:"):
                im = ID_LINE.match(line)
                cur["ids"].append((im.group(1), im.group(2), i) if im else (None, None, i))
            elif cur is not None and (fm := re.match(r"^- ([A-Za-z ]+): (.*)$", line)):
                cur["fields"][fm.group(1)] = (fm.group(2), i)
            if ex is not None and line.startswith("- Illustrates:"):
                ex["illustrates"] = (line, i)
            if section == "Open issues" and line.startswith("- "):
                self.issues.append((i, line))
            if section == "Terms" and line.startswith("- "):
                tm = re.match(r"^- \*\*([^*]+)\*\*:", line)
                self.terms.append((tm.group(1).strip() if tm else None, i, line))


def load(root):
    return {d.rel: d for d in (Doc(root, p) for p in sorted(root.rglob("*.md")) if p.name not in ("index.md", "log.md"))}


def logged_removals(root):
    log = root / "log.md"
    if not log.exists():
        return set()
    return {u for line in log.read_text().splitlines() if "**Removal**" in line for u in re.findall(rf"`({UUID})`", line)[:1]}


def ids_at(rev, root):
    top = subprocess.run(["git", "-C", str(root), "rev-parse", "--show-toplevel"], capture_output=True, text=True, check=True).stdout.strip()
    prefix = Path(root).resolve().relative_to(Path(top).resolve()).as_posix()
    files = subprocess.run(["git", "-C", top, "ls-tree", "-r", "--name-only", rev, prefix], capture_output=True, text=True, check=True).stdout.split()
    out = {}
    for f in files:
        if f.endswith(".md") and not f.endswith(("index.md", "log.md")):
            text = subprocess.run(["git", "-C", top, "show", f"{rev}:{f}"], capture_output=True, text=True, check=True).stdout
            for u in re.findall(rf'^- ID: (?:<a name="{UUID}"></a>)?({UUID})$', text, re.M):
                out[u] = f
    return out


def main():
    args = sys.argv[1:]
    base = None
    if "--base" in args:
        k = args.index("--base")
        base = args[k + 1]
        del args[k:k + 2]
    root = Path(args[0]).resolve()
    docs = load(root)
    errs, warns = [], []

    def E(rule, doc, line, msg):
        errs.append((rule, f"{doc}:{line}", msg))

    # R1
    owner = {}
    for d in docs.values():
        for it in d.items:
            if len(it["ids"]) != 1:
                E("R1", d.rel, it["line"], f"item '{it['title']}' has {len(it['ids'])} ID lines")
            for name, vis, ln in it["ids"]:
                if name is None:
                    E("R1", d.rel, ln, "ID line is not `- ID: <a name=\"<uuid>\"></a><uuid>`")
                    continue
                if name != vis:
                    E("R1", d.rel, ln, f"anchor name {name} differs from visible ID {vis}")
                if not UUID4.match(vis):
                    E("R1", d.rel, ln, f"ID '{vis}' is not a lowercase UUIDv4")
                if vis in owner:
                    E("R1", d.rel, ln, f"duplicate ID {vis} (also in {owner[vis][0]})")
                else:
                    owner[vis] = (d.rel, it)
    removed = logged_removals(root)
    for v in removed & set(owner):
        E("R1", owner[v][0], owner[v][1]["line"], f"ID {v} was logged as removed and is reused")

    # R2
    if base:
        for v, f in ids_at(base, root).items():
            if v not in owner and v not in removed:
                E("R2", "/log.md", 0, f"ID {v} (was in {f}) disappeared since {base} without a **Removal** line")

    # R3
    all_md = {"/" + p.relative_to(root).as_posix() for p in root.rglob("*.md")}
    for d in docs.values():
        for ln, text, sec, fence in d.lines:
            if fence or ID_LINE.match(text):
                continue
            spans = []
            for m in REF.finditer(text):
                spans.append(m.span())
                label, path, frag = m.groups()
                if label != frag:
                    E("R3", d.rel, ln, f"label {label} differs from fragment {frag}")
                if frag not in owner:
                    E("R3", d.rel, ln, f"dangling reference {frag}")
                    continue
                own = owner[frag][0]
                if path == "":
                    if own != d.rel:
                        E("R3", d.rel, ln, f"#{frag[:8]} is in {own}, not this doc")
                elif own == d.rel:
                    E("R3", d.rel, ln, f"same-doc reference {frag[:8]} uses a path ({path}); rule 2 says #uuid")
                elif path.startswith("/"):
                    E("R3", d.rel, ln, f"reference {frag[:8]} uses a /-rooted path")
                elif norm(d.rel, path) != own:
                    E("R3", d.rel, ln, f"reference {frag[:8]} targets {norm(d.rel, path)}, owner is {own}")
            for m in re.finditer(UUID_ANY, text):
                if not any(a <= m.start() < b for a, b in spans):
                    E("R3", d.rel, ln, f"UUID {m.group(0)[:8]} is not a reference link")
            for m in LINK.finditer(text):
                t = m.group(2)
                if t.startswith("/"):
                    E("R3", d.rel, ln, f"/-rooted link {t}")
                elif not t.startswith("http") and t.split("#")[0].endswith(".md") and norm(d.rel, t.split("#")[0]) not in all_md:
                    E("R3", d.rel, ln, f"link target {t} does not exist")
    for special in ("index.md",):
        p = root / special
        if p.exists():
            for ln, text in enumerate(p.read_text().splitlines(), 1):
                for m in LINK.finditer(text):
                    t = m.group(2)
                    if t.startswith("/"):
                        E("R3", "/" + special, ln, f"/-rooted link {t}")
                    elif not t.startswith("http") and t.split("#")[0].endswith(".md"):
                        tgt = norm("/" + special, t.split("#")[0])
                        if tgt not in all_md:
                            E("R3", "/" + special, ln, f"link target {t} does not exist")
                        frag = t.split("#")[1] if "#" in t else None
                        if frag and re.fullmatch(UUID, frag) and (frag not in owner or owner[frag][0] != tgt):
                            E("R3", "/" + special, ln, f"anchor {frag[:8]} not in {tgt}")

    # R4
    parents = defaultdict(list)
    for d in docs.values():
        for it in d.items:
            if "Parents" not in it["fields"]:
                continue
            val, ln = it["fields"]["Parents"]
            me = it["ids"][0][1] if it["ids"] else None
            if it["kind"] != "requirement":
                E("R4", d.rel, ln, f"Parents on a {it['kind']} ('{it['title']}')")
            for e in [x.strip() for x in val.split(",")]:
                m = REF.fullmatch(e)
                if not m:
                    E("R4", d.rel, ln, f"Parents entry '{e}' is not a reference link")
                    continue
                p = m.group(3)
                if p == me:
                    E("R4", d.rel, ln, "item lists itself as parent")
                elif p in owner and owner[p][1]["kind"] != "requirement":
                    E("R4", d.rel, ln, f"parent {p[:8]} is a {owner[p][1]['kind']}")
                elif p in owner:
                    parents[me].append(p)
    state = {}

    def dfs(n, stack):
        state[n] = 1
        for p in parents.get(n, []):
            if state.get(p) == 1:
                E("R4", owner[n][0], owner[n][1]["line"], "Parents cycle through " + p[:8])
            elif p not in state:
                dfs(p, stack + [p])
        state[n] = 2
    for n in list(parents):
        if n not in state:
            dfs(n, [n])

    # R5
    for d in docs.values():
        ids = {}
        for s in d.fm.get("sources", []) or []:
            sid, res = s.get("id"), s.get("resource")
            if sid is None:
                E("R5", d.rel, 1, f"sources entry without id ({res})")
                continue
            if sid in ids:
                E("R5", d.rel, 1, f"duplicate sources id {sid}")
            ids[sid] = str(res)
            if str(res).startswith(REPO):
                E("R5", d.rel, 1, f"source {sid} cites repository content")
        cited, defs = set(), {}
        for ln, text, sec, fence in d.lines:
            if fence:
                continue
            m = re.match(r"^\[\^([^\]]+)\]:\s*(.*)$", text)
            if m:
                defs[m.group(1)] = (ln, m.group(2))
                continue
            cited.update(CITE.findall(text))
        for c in cited:
            if c not in ids:
                E("R5", d.rel, 1, f"cite [^{c}] has no sources entry")
            if c not in defs:
                E("R5", d.rel, 1, f"cite [^{c}] has no footnote definition")
        for sid in ids:
            if sid not in cited:
                E("R5", d.rel, 1, f"sources entry {sid} is never cited")
        for f, (ln, txt) in defs.items():
            if f not in cited:
                E("R5", d.rel, ln, f"footnote [^{f}] is never cited")
            if f in ids and not txt.rstrip().endswith(ids[f]):
                E("R5", d.rel, ln, f"footnote [^{f}] does not end with its resource URL")

    # X
    for d in docs.values():
        t = d.fm.get("type")
        if t not in TYPES:
            E("X", d.rel, 1, f"unknown type {t!r}")
        names = [s[0] for s in d.sections]
        for name, ln, n in d.sections:
            if name not in SECTIONS:
                E("X", d.rel, ln, f"section '# {name}' is not in the v7 list")
            elif n == 0:
                E("X", d.rel, ln, f"empty section '# {name}'")
        known = [s for s in names if s in SECTIONS]
        if known != sorted(known, key=SECTIONS.index) or len(set(known)) != len(known):
            E("X", d.rel, 1, f"section order {known}")
        for ex in d.examples:
            if ex["illustrates"] is not None and not REF.search(ex["illustrates"][0]):
                E("X", d.rel, ex["line"], f"example '{ex['title']}' has an Illustrates line without references")
        for ln, text in d.issues:
            m = re.search(r"Affects: (.*)$", text)
            if m and (not REF.search(m.group(1)) or REF.sub("", m.group(1)).replace(",", "").strip(" .")):
                E("X", d.rel, ln, "open issue does not end with `Affects: <references>`")
        if t == "Project" and "BCP 14" not in "\n".join(x[1] for x in d.lines if x[2] == "Purpose"):
            E("X", d.rel, 1, "project Purpose lacks the BCP 14 declaration")

    # T
    seen = {}
    for d in docs.values():
        for term, ln, line in d.terms:
            if term is None:
                E("T", d.rel, ln, "term bullet is not `- **term**: definition`")
                continue
            if ";" in term or " / " in term or "**" in line.split("**:", 1)[1]:
                E("T", d.rel, ln, f"bullet defines more than one term ('{term}')")
            k = term.lower()
            if k in seen:
                E("T", d.rel, ln, f"term '{term}' defined twice (also {seen[k]})")
            else:
                seen[k] = f"{d.rel}:{ln}"

    # D
    followers = defaultdict(set)
    for d in docs.values():
        for it in d.items:
            me = it["ids"][0][1] if it["ids"] else None
            for m in re.finditer(r"Follows decision " + REF.pattern, it["fields"].get("Rationale", ("", 0))[0]):
                if True:
                    if m.group(3) != me:
                        followers[m.group(3)].add(me)
    for d in docs.values():
        for it in d.items:
            for f in ("Statement", "Rationale"):
                if f not in it["fields"]:
                    E("F", d.rel, it["line"], f"item '{it['title']}' has no {f}")
    for v, (rel, it) in owner.items():
        if it["kind"] == "decision" and len(followers[v]) < 2:
            E("D", rel, it["line"], f"decision '{it['title']}' has {len(followers[v])} following item(s); format C needs 2+")

    # L
    log = root / "log.md"
    if log.exists():
        for ln, text in enumerate(log.read_text().splitlines(), 1):
            if text.startswith("## ") and not re.fullmatch(r"## \d{4}-\d{2}-\d{2}", text):
                E("L", "/log.md", ln, f"date heading {text!r} is not YYYY-MM-DD")
            if "**Removal**" in text and not re.match(rf"^\* \*\*Removal\*\*: `{UUID}` \S", text):
                E("L", "/log.md", ln, "Removal line does not start with `* **Removal**: `<uuid>` <prose>`")
            for m in REF.finditer(text):
                E("L", "/log.md", ln, f"log names item {m.group(3)[:8]} by link; rule 9 says code span")

    for rule, loc, msg in sorted(errs):
        print(f"ERROR {rule} {loc} {msg}")
    for rule, loc, msg in warns:
        print(f"WARN  {rule} {loc} {msg}")
    counts = defaultdict(int)
    for r, _, _ in errs:
        counts[r] += 1
    n_refs = sum(len(REF.findall(x[1])) for d in docs.values() for x in d.lines if not x[3])
    print(f"docs={len(docs)} items={sum(len(d.items) for d in docs.values())} refs={n_refs} "
          f"terms={sum(len(d.terms) for d in docs.values())} issues={sum(len(d.issues) for d in docs.values())} "
          f"errors={len(errs)} " + " ".join(f"{r}={counts[r]}" for r in ("R1", "R2", "R3", "R4", "R5", "X", "D", "F", "T", "L"))
          + f" warnings={len(warns)}")
    sys.exit(1 if errs else 0)


if __name__ == "__main__":
    main()
