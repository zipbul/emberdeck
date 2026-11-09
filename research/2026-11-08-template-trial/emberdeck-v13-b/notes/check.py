"""Decidable checks of emberdeck v13 (proposal-v13.md, Checks) over docs/, plus a few review aids."""
import pathlib, re, sys, yaml
docs = pathlib.Path(__file__).resolve().parent.parent / "docs"
UUID = re.compile(r"^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$")
ANCH = re.compile(r'^## <a name="([^"]+)"></a>(.+)$')
LINK = re.compile(r"\[([^\]]+)\]\(([^)\s]*)\)")
KW = re.compile(r"\b(MUST NOT|MUST|REQUIRED|SHALL NOT|SHALL|SHOULD NOT|SHOULD|NOT RECOMMENDED|RECOMMENDED|MAY|OPTIONAL)\b")
SECTIONS = ["Purpose", "Terms", "Rules", "Decisions", "Use cases", "Requirements", "Open issues"]
err = []
items, terms, parents = {}, {}, {}
files = {p: p.read_text() for p in docs.rglob("*.md")}
concepts = {p: t for p, t in files.items() if p.name not in ("index.md", "log.md")}

def fields(block):
    out, cur = {}, None
    for line in block.splitlines():
        m = re.match(r"^- (Statement|Source|Rationale|Alternatives|Consequences|Parents): ?(.*)$", line)
        if m: cur = m.group(1); out[cur] = m.group(2); continue
        if cur and line.startswith("  "): out[cur] += " " + line.strip()
        elif line.strip() == "": pass
        else: cur = None
    return out

for p, t in concepts.items():
    fm_m = re.match(r"^---\n(.*?)\n---\n", t, re.S)
    if not fm_m: err.append(f"{p.name}: no frontmatter"); continue
    fm = yaml.safe_load(fm_m.group(1))
    if not fm.get("type"): err.append(f"{p.name}: no type")
    extra = set(fm) - {"type", "title", "description", "sources"}
    if extra: err.append(f"{p.name}: extra keys {extra}")
    body = t[fm_m.end():]
    heads = re.findall(r"^# (.+)$", body, re.M)
    order = [SECTIONS.index(h) if h in SECTIONS else -1 for h in heads]
    if -1 in order or order != sorted(order): err.append(f"{p.name}: sections {heads}")
    # footnotes vs sources
    src_ids = {s["id"]: s for s in fm.get("sources", [])}
    refs = set(re.findall(r"\[\^([^\]]+)\](?!:)", body))
    defs = dict(re.findall(r"^\[\^([^\]]+)\]: (.+)$", body, re.M))
    for r in refs - set(src_ids): err.append(f"{p.name}: footnote {r} not in sources")
    for s in set(src_ids) - refs: err.append(f"{p.name}: source {s} never cited")
    for r in refs - set(defs): err.append(f"{p.name}: footnote {r} has no definition")
    for k, v in defs.items():
        s = src_ids.get(k)
        if s and v != f'{s["title"]} {s["resource"]}': err.append(f"{p.name}: footnote {k} text != title+URL")
    # sections -> items
    sec = None
    for chunk in re.split(r"(?m)^(?=# |## )", body):
        h1 = re.match(r"^# (.+)$", chunk.splitlines()[0]) if chunk.strip() else None
        if h1:
            sec = h1.group(1)
            if sec == "Terms":
                for tm in re.findall(r"^- \*\*([^*]+)\*\*:", chunk, re.M):
                    k = tm.lower()
                    if k in terms: err.append(f"term '{tm}' defined twice ({terms[k]}, {p.name})")
                    terms[k] = p.name
            continue
        m = ANCH.match(chunk.splitlines()[0]) if chunk.startswith("## ") else None
        if sec in ("Rules", "Decisions", "Requirements"):
            if not m: err.append(f"{p.name}: item without anchor: {chunk.splitlines()[0]}"); continue
            uid, title = m.groups()
            if not UUID.match(uid): err.append(f"{p.name}: bad uuid {uid}")
            if uid in items: err.append(f"duplicate uuid {uid}")
            if chunk.count('<a name="') != 1: err.append(f"{p.name}: anchors in {title}")
            f = fields(chunk)
            need = {"Rules": ["Statement", "Source"], "Decisions": ["Statement", "Rationale", "Alternatives"],
                    "Requirements": ["Statement", "Rationale"]}[sec]
            for n in need:
                if not f.get(n): err.append(f"{p.name}: {title} lacks {n}")
            if sec == "Rules" and "Rationale" in f and not re.search(r"\[\^", f["Rationale"]):
                err.append(f"{p.name}: rule {title} Rationale has no citation")
            if sec == "Rules" and not re.search(r"\[\^", f.get("Source", "")): err.append(f"{p.name}: rule {title} Source has no footnote")
            items[uid] = (p, title, sec, f)
            if "Parents" in f: parents[uid] = [l[1].split("#")[1] for l in LINK.findall(f["Parents"])]
        elif m: err.append(f"{p.name}: anchor outside item sections: {m.group(2)}")

# references
for p, t in concepts.items():
    for text, target in LINK.findall(t):
        if "#" not in target or target.startswith("http"): 
            if target and not target.startswith("http") and not (p.parent / target).resolve().exists():
                err.append(f"{p.name}: broken doc link {target}")
            continue
        path, frag = target.split("#", 1)
        tp = (p.parent / path).resolve() if path else p
        if frag not in items: err.append(f"{p.name}: unresolved ref {target}"); continue
        ip, title, _, _ = items[frag]
        if ip.resolve() != tp.resolve(): err.append(f"{p.name}: ref {frag} points at wrong file {path}")
        if text != title: err.append(f"{p.name}: ref text '{text}' != title '{title}'")

# parents cycles
def cyc(u, seen):
    for v in parents.get(u, []):
        if v in seen or cyc(v, seen | {v}): return True
    return False
for u in parents:
    if cyc(u, {u}): err.append(f"parents cycle at {items[u][1]}")

# BCP 14 keywords only in requirement Statements and the declaration
for p, t in concepts.items():
    body = re.sub(r"^---\n.*?\n---\n", "", t, flags=re.S)
    allowed = set()
    for uid, (ip, title, sec, f) in items.items():
        if ip == p and sec == "Requirements": allowed.add(f["Statement"])
    for line_no, line in enumerate(body.splitlines()):
        pass
    stripped = body
    for s in allowed:
        stripped = stripped.replace(s, "")
    # collapse wrapped statement lines too
    flat = re.sub(r"\n  ", " ", body)
    for s in allowed: flat = flat.replace(s, "")
    if p.name == "project.md":
        flat = re.sub(r"The key words .*?as shown here\.", "", flat, flags=re.S)
    for k in KW.findall(flat): err.append(f"{p.name}: BCP 14 keyword '{k}' outside requirement Statements")

# review aids
notes = []
for uid, (p, title, sec, f) in items.items():
    if sec == "Requirements":
        n = len(KW.findall(f["Statement"]))
        if n != 1: notes.append(f"{p.name}: '{title}' has {n} BCP 14 keywords")
for p, t in concepts.items():
    for line in re.findall(r"(?m)^(?:\d+\.|- \d+[a-z]\.) .*(?:\n   .*|\n  [^-].*)*", t):
        flat = " ".join(line.split())
        actor_product = re.search(r"^(?:\d+\.|- \d+[a-z]\.) (?:[^:]*: )?(The product|Warehouse staff|A customer service agent|a customer service agent|the product)", flat)
        if actor_product and "](#" not in flat and "](refund" not in flat and "(no requirement yet)" not in flat:
            notes.append(f"{p.name}: product step without reference: {flat[:80]}")

counts = {str(p.relative_to(docs)): len(t.splitlines()) for p, t in sorted(files.items())}
print("items:", {s: sum(1 for i in items.values() if i[2] == s) for s in ("Rules", "Decisions", "Requirements")})
print("lines:", counts, "total", sum(counts.values()))
print("ERRORS:" if err else "no errors", *err, sep="\n  ")
print("review notes:" if notes else "no review notes", *notes, sep="\n  ")
