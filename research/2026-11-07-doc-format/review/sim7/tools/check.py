#!/usr/bin/env python3
"""Stand-in validator for proposal v7 (mechanical rules only) plus bundle statistics.

usage: check.py DOCS_DIR [--stats] [--json]

Checks (rule numbers are v7's):
  S   sections: only the six names, in order, none empty
  R1  ID line `- ID: <a name="U"></a>U`, lowercase UUIDv4, unique, not reused after a logged removal
  R2  references: `[U](#U)` same doc, `[U](<relative path>#U)` other doc; target doc and anchor exist; no bare UUIDs
  R3  Parents only on requirements, targets are requirements, no cycles
  R8  cite <-> sources entry <-> footnote definition `title URL`; no repository sources
  R9  log.md Removal syntax; removed IDs not live and not referenced
  R11 no empty fields
  T   Terms format `- **term**: definition`; no redefinition of a term already in scope
  E   Examples start with `- Illustrates: <references>`
  O   Open issues bullets end with `Affects: <references>`
  I   index.md lists every concept doc once with its frontmatter description; doc links resolve
"""
import json
import os
import re
import sys
from collections import defaultdict
from pathlib import Path

import yaml

UUID = r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}"
UUID_RE = re.compile(UUID)
UUID4 = re.compile(r"^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$")
ID_LINE = re.compile(rf'^- ID: <a name="({UUID})"></a>({UUID})$')
REF = re.compile(rf"\[({UUID})\]\(([^)\s]*)\)")
LINK = re.compile(r"(?<!!)\[([^\]]+)\]\(([^)\s]+)\)")
CITE = re.compile(r"\[\^([^\]]+)\](?!:)")
FN_DEF = re.compile(r"^\[\^([^\]]+)\]: (.*)$")
TERM = re.compile(r"^- \*\*(.+?)\*\*: (.+)$")
SECTIONS = ["Purpose", "Terms", "Requirements", "Decisions", "Examples", "Open issues"]
REQ_FIELDS = ["ID", "Statement", "Rationale", "Parents"]
DEC_FIELDS = ["ID", "Statement", "Rationale", "Alternatives", "Consequences"]
REMOVAL = re.compile(rf"^\* \*\*Removal\*\*: `({UUID})` (.+)$")
REPO = "github.com/zipbul/"


def strip_code(s):
    return re.sub(r"`[^`]*`", "", s)


class Doc:
    def __init__(self, root, path):
        self.path = path
        self.rel = path.relative_to(root).as_posix()
        text = path.read_text()
        self.nlines = text.count("\n") + (0 if text.endswith("\n") else 1)
        m = re.match(r"^---\n(.*?)\n---\n", text, re.S)
        self.fm = (yaml.safe_load(m.group(1)) or {}) if m else {}
        off = m.group(0).count("\n") if m else 0
        body = text[m.end():] if m else text
        self.type = self.fm.get("type")
        self.sections = []   # [name, line, nonblank]
        self.items = []      # dict(kind,title,line,fields{name:value},order[])
        self.examples = []   # dict(title,line,first)
        self.issues = []     # (line,text)
        self.terms = []      # (names[], line, text)
        self.term_lines = [] # every bullet line under Terms
        self.prose = []      # (line, text, section) non-fence lines
        self.fn_defs = {}
        sec, fence, cur, ex = None, False, None, None
        for i, line in enumerate(body.split("\n"), start=off + 1):
            if line.startswith("```"):
                fence = not fence
                if ex is not None and ex["first"] is None:
                    ex["first"] = line
                continue
            if fence:
                continue
            if line.startswith("# "):
                sec = line[2:].strip()
                self.sections.append([sec, i, 0])
                cur = ex = None
                continue
            if sec and line.strip() and not FN_DEF.match(line):
                self.sections[-1][2] += 1
            fm = FN_DEF.match(line)
            if fm:
                self.fn_defs[fm.group(1)] = (i, fm.group(2))
                continue
            self.prose.append((i, line, sec))
            if line.startswith("## "):
                title = line[3:].strip()
                cur = ex = None
                if sec in ("Requirements", "Decisions"):
                    cur = dict(kind="requirement" if sec == "Requirements" else "decision",
                               title=title, line=i, fields={}, order=[], id=None)
                    self.items.append(cur)
                elif sec == "Examples":
                    ex = dict(title=title, line=i, first=None)
                    self.examples.append(ex)
                continue
            if cur is not None and line.startswith("- "):
                mm = re.match(r"^- ([A-Za-z]+):(.*)$", line)
                if mm:
                    cur["fields"][mm.group(1)] = mm.group(2).strip()
                    cur["order"].append(mm.group(1))
                    if mm.group(1) == "ID":
                        im = ID_LINE.match(line)
                        cur["id"] = im.group(1) if im else (UUID_RE.search(line) or [None])[0]
                        cur["id_ok"] = bool(im and im.group(1) == im.group(2))
            if ex is not None and line.strip() and ex["first"] is None:
                ex["first"] = line
            if sec == "Open issues" and line.startswith("- "):
                self.issues.append((i, line))
            if sec == "Terms" and line.startswith("- "):
                self.term_lines.append((i, line))
                tm = TERM.match(line)
                if tm:
                    names = [n.strip() for n in re.split(r";|\s/\s", tm.group(1))]
                    self.terms.append((names, i, line))


def load(root):
    docs = {}
    for p in sorted(root.rglob("*.md")):
        if p.name in ("index.md", "log.md"):
            continue
        d = Doc(root, p)
        docs[d.rel] = d
    return docs


def scope_of(d, docs):
    if d.type == "Project":
        return set(docs)
    if d.type == "Domain":
        base = os.path.dirname(d.rel)
        return {r for r in docs if r == d.rel or r.startswith(base + "/")}
    return {d.rel}


def resolve(from_rel, target):
    return os.path.normpath(os.path.join(os.path.dirname(from_rel), target)).replace(os.sep, "/")


def main():
    root = Path(sys.argv[1]).resolve()
    want_stats = "--stats" in sys.argv
    as_json = "--json" in sys.argv
    docs = load(root)
    errs, warns = [], []
    E = lambda d, line, msg: errs.append(f"{d}:{line}: {msg}")
    W = lambda d, line, msg: warns.append(f"{d}:{line}: {msg}")

    # removed IDs from log.md
    log = root / "log.md"
    removed = {}
    log_lines = log.read_text().split("\n") if log.exists() else []
    for i, line in enumerate(log_lines, 1):
        if line.startswith("* **Removal**"):
            m = REMOVAL.match(line)
            if not m:
                E("log.md", i, "R9 Removal entry does not start with `* **Removal**: `<uuid>` `")
                continue
            removed[m.group(1)] = i
            rest = m.group(2)
            # `<title>. <reason>. Replaced by <references>.`
            if not re.match(r"^[^()]+?\. .+\.$", rest):
                E("log.md", i, "R9 Removal entry is not `<title>. <reason>. [Replaced by <refs>.]`")

    # R1 IDs
    owner = {}
    for d in docs.values():
        for it in d.items:
            u = it["id"]
            if u is None:
                E(d.rel, it["line"], f"R1 item '{it['title']}' has no ID"); continue
            if not it.get("id_ok"):
                E(d.rel, it["line"], "R1 ID line is not `- ID: <a name=\"U\"></a>U`")
            if not UUID4.match(u):
                E(d.rel, it["line"], f"R1 {u} is not a lowercase UUIDv4")
            if u in owner:
                E(d.rel, it["line"], f"R1 duplicate ID {u} (also {owner[u][0].rel})")
            if u in removed:
                E(d.rel, it["line"], f"R1 ID {u} reused after removal (log.md:{removed[u]})")
            owner[u] = (d, it)

    # sections, fields
    for d in docs.values():
        names = [s[0] for s in d.sections]
        for s in d.sections:
            if s[0] not in SECTIONS:
                E(d.rel, s[1], f"S unknown section '# {s[0]}'")
            if s[2] == 0:
                E(d.rel, s[1], f"R11 empty section '# {s[0]}'")
        known = [n for n in names if n in SECTIONS]
        if known != sorted(known, key=SECTIONS.index) or len(set(known)) != len(known):
            E(d.rel, 1, f"S section order {known}")
        for it in d.items:
            exp = REQ_FIELDS if it["kind"] == "requirement" else DEC_FIELDS
            req = exp[:3] if it["kind"] == "requirement" else exp
            for f in it["order"]:
                if f not in exp:
                    E(d.rel, it["line"], f"field '{f}' not allowed on a {it['kind']}")
            if [f for f in it["order"] if f in exp] != [f for f in exp if f in it["order"]]:
                E(d.rel, it["line"], f"field order {it['order']}")
            for f in req:
                if f not in it["fields"]:
                    W(d.rel, it["line"], f"{it['kind']} '{it['title']}' lacks {f}")
            for f, v in it["fields"].items():
                if not v:
                    E(d.rel, it["line"], f"R11 empty field {f}")
        for ex in d.examples:
            first = ex["first"] or ""
            if not first.startswith("- Illustrates: ") or not REF.search(first):
                E(d.rel, ex["line"], f"E example '{ex['title']}' does not start with `- Illustrates: <refs>`")
        for line, text in d.issues:
            m = re.search(r"Affects: ((?:\[[^\]]+\]\([^)]+\)(?:, )?)+)$", text)
            if not m:
                E(d.rel, line, "O open issue does not end with `Affects: <references>`")
        for line, text in d.term_lines:
            if not TERM.match(text):
                E(d.rel, line, "T term bullet is not `- **term**: definition`")
            elif text.count("**") > 2:
                W(d.rel, line, "T bullet defines more than one bold term")

    # R2 references and doc links
    refs = []  # (from_doc, line, uuid, target_doc, section, item_title)
    def check_refs(rel, lines, is_log=False):
        for i, text, sec in lines:
            if text.startswith("- ID: "):
                continue
            for m in REF.finditer(text):
                u, tgt = m.group(1), m.group(2)
                path, _, frag = tgt.partition("#")
                if frag != u:
                    E(rel, i, f"R2 reference [{u}] fragment '#{frag}' != label")
                tdoc = resolve(rel, path) if path else rel
                if path and tdoc == rel:
                    E(rel, i, f"R2 same-doc reference {u} must be `[uuid](#uuid)`")
                if u not in owner:
                    E(rel, i, f"R2 dangling reference {u}" + (" (removed)" if u in removed else ""))
                elif owner[u][0].rel != tdoc:
                    E(rel, i, f"R2 reference {u} points to {tdoc}, owner is {owner[u][0].rel}")
                refs.append((rel, i, u, tdoc, sec))
            for m in LINK.finditer(text):
                lab, tgt = m.group(1), m.group(2)
                if UUID_RE.fullmatch(lab) or tgt.startswith(("http://", "https://", "#")):
                    continue
                path = tgt.partition("#")[0]
                if path.startswith("/"):
                    E(rel, i, f"R2 root-relative link {tgt}")
                    continue
                full = (root / resolve(rel, path)) if path else None
                if full is not None and not (full.exists() or (full / "index.md").exists()):
                    E(rel, i, f"broken doc link {tgt}")
            bare = UUID_RE.findall(strip_code(REF.sub("", text)))
            if bare:
                E(rel, i, f"R2 bare UUID(s) not written as references: {bare}")

    for d in docs.values():
        lines = [(i, t, s) for i, t, s in d.prose]
        check_refs(d.rel, lines)
    check_refs("log.md", [(i, t, None) for i, t in enumerate(log_lines, 1)], True)
    idx = root / "index.md"
    if idx.exists():
        listed = defaultdict(int)
        for i, text in enumerate(idx.read_text().split("\n"), 1):
            m = re.match(r"^\* \[([^\]]+)\]\(([^)]+)\) - (.*)$", text)
            if text.startswith("* ") and not m:
                E("index.md", i, "I entry is not `* [Title](path) - description`")
            if m:
                tgt = resolve("index.md", m.group(2))
                listed[tgt] += 1
                if tgt not in docs:
                    E("index.md", i, f"I broken link {m.group(2)}")
                elif docs[tgt].fm.get("description") != m.group(3):
                    W("index.md", i, f"I description differs from {tgt} frontmatter")
                elif docs[tgt].fm.get("title") != m.group(1):
                    W("index.md", i, f"I title differs from {tgt} frontmatter")
        for r in docs:
            if listed[r] != 1:
                E("index.md", 0, f"I {r} listed {listed[r]} times")
    for u in removed:
        if u in owner:
            E("log.md", removed[u], f"R9 removed ID {u} is live in {owner[u][0].rel}")

    # R3 parents
    parents = defaultdict(list)
    for d in docs.values():
        for it in d.items:
            p = it["fields"].get("Parents")
            if p is None:
                continue
            if it["kind"] != "requirement":
                E(d.rel, it["line"], "R3 Parents on a decision")
            for u in REF.findall(p):
                if u[0] in owner and owner[u[0]][1]["kind"] != "requirement":
                    E(d.rel, it["line"], f"R3 parent {u[0]} is not a requirement")
                parents[it["id"]].append(u[0])
    state = {}
    def dfs(n, stack):
        state[n] = 1
        for p in parents.get(n, []):
            if state.get(p) == 1:
                E("bundle", 0, f"R3 cycle through {n} -> {p}")
            elif p not in state:
                dfs(p, stack + [p])
        state[n] = 2
    for n in list(parents):
        if n not in state:
            dfs(n, [n])

    # R8 sources and footnotes
    for d in docs.values():
        srcs = {s.get("id"): s for s in (d.fm.get("sources") or [])}
        for s in srcs.values():
            if REPO in str(s.get("resource", "")):
                E(d.rel, 1, f"R8 repository source {s.get('id')}")
        cited = set()
        for i, text, sec in d.prose:
            for c in CITE.findall(text):
                cited.add(c)
                if c not in srcs:
                    E(d.rel, i, f"R8 cite [^{c}] has no sources entry")
                if c not in d.fn_defs:
                    E(d.rel, i, f"R8 cite [^{c}] has no footnote definition")
        for fid, (i, text) in d.fn_defs.items():
            s = srcs.get(fid)
            if s is None:
                E(d.rel, i, f"R8 footnote [^{fid}] has no sources entry"); continue
            want = f"{s.get('title')} {s.get('resource')}"
            if text != want:
                E(d.rel, i, f"R8 footnote [^{fid}] is not 'title URL'")
            if fid not in cited:
                W(d.rel, i, f"R8 footnote [^{fid}] defined but never cited")
        for sid in srcs:
            if sid not in cited:
                W(d.rel, 1, f"R8 source {sid} never cited")

    # T scope
    for d in docs.values():
        for names, line, _ in d.terms:
            for n in names:
                for e in docs.values():
                    if e is d:
                        continue
                    if d.rel in scope_of(e, docs):
                        for names2, line2, _ in e.terms:
                            if n.lower() in [x.lower() for x in names2]:
                                E(d.rel, line, f"T '{n}' redefines a term in scope from {e.rel}:{line2}")

    for m in errs:
        print("ERROR", m)
    for m in warns:
        print("WARN ", m)
    print(f"{len(errs)} errors, {len(warns)} warnings")

    if want_stats:
        st = {"docs": len(docs), "lines": sum(d.nlines for d in docs.values()),
              "lines_index_log": sum((root / f).read_text().count("\n") + 1 for f in ("index.md", "log.md") if (root / f).exists())}
        st["requirements"] = sum(1 for d in docs.values() for it in d.items if it["kind"] == "requirement")
        st["decisions"] = sum(1 for d in docs.values() for it in d.items if it["kind"] == "decision")
        st["examples"] = sum(len(d.examples) for d in docs.values())
        st["open_issues"] = sum(len(d.issues) for d in docs.values())
        st["term_bullets"] = sum(len(d.term_lines) for d in docs.values())
        st["term_names"] = sum(len(n) for d in docs.values() for n, _, _ in d.terms)
        body_refs = [r for r in refs if r[0] != "log.md"]
        st["references"] = len(body_refs)
        st["references_same_doc"] = sum(1 for r in body_refs if r[0] == r[3])
        st["references_cross_doc"] = sum(1 for r in body_refs if r[0] != r[3])
        st["references_in_log"] = len(refs) - len(body_refs)
        st["parents_links"] = sum(len(v) for v in parents.values())
        st["sources"] = sum(len(d.fm.get("sources") or []) for d in docs.values())
        st["footnote_defs"] = sum(len(d.fn_defs) for d in docs.values())
        st["cites"] = sum(len(CITE.findall(t)) for d in docs.values() for _, t, _ in d.prose)
        st["per_doc"] = {d.rel: {"lines": d.nlines,
                                 "req": sum(1 for it in d.items if it["kind"] == "requirement"),
                                 "dec": sum(1 for it in d.items if it["kind"] == "decision"),
                                 "ex": len(d.examples), "oi": len(d.issues), "terms": len(d.term_lines),
                                 "sections": [s[0] for s in d.sections]} for d in docs.values()}
        if as_json:
            print(json.dumps(st, indent=1))
        else:
            for k, v in st.items():
                if k != "per_doc":
                    print(f"{k}: {v}")
            for r, v in st["per_doc"].items():
                print(f"  {r}: {v}")
    sys.exit(1 if errs else 0)


if __name__ == "__main__":
    main()
