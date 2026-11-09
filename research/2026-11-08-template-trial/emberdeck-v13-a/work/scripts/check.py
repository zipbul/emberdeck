"""Decidable checks of proposal v13 over docs/, plus line counts."""
import os
import re
import sys

import yaml

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
DOCS = os.path.join(ROOT, "docs")
UUID4 = re.compile(r"^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$")
ANCHOR = re.compile(r'^## <a name="([^"]+)"></a>(.+)$')
LINK = re.compile(r"\[([^\]]+)\]\(([^)\s]*)\)")
KEYWORDS = re.compile(r"\b(MUST NOT|MUST|REQUIRED|SHALL NOT|SHALL|SHOULD NOT|SHOULD|NOT RECOMMENDED|RECOMMENDED|MAY|OPTIONAL)\b")
errors = []

files = {}
for dp, _, fs in os.walk(DOCS):
    for f in fs:
        rel = os.path.relpath(os.path.join(dp, f), DOCS)
        files[rel] = open(os.path.join(dp, f), encoding="utf-8").read()

items = {}  # uuid -> dict
terms = {}
for rel, text in sorted(files.items()):
    if rel in ("index.md", "log.md"):
        if text.startswith("---"):
            errors.append(f"{rel}: frontmatter in reserved file")
        continue
    m = re.match(r"^---\n(.*?)\n---\n", text, re.S)
    if not m:
        errors.append(f"{rel}: no frontmatter")
        continue
    fm = yaml.safe_load(m.group(1))
    extra = set(fm) - {"type", "title", "description", "sources"}
    if extra or not fm.get("type"):
        errors.append(f"{rel}: frontmatter keys {sorted(fm)}")
    src_ids = {s["id"] for s in fm.get("sources", []) or []}
    body = text[m.end():]
    used = set(re.findall(r"\[\^([^\]]+)\](?!:)", body))
    defined = dict(re.findall(r"^\[\^([^\]]+)\]: (.+)$", body, re.M))
    if used != src_ids or set(defined) != src_ids:
        errors.append(f"{rel}: footnotes used {sorted(used)} defined {sorted(defined)} sources {sorted(src_ids)}")
    titles = {s["id"]: s["title"] for s in fm.get("sources", []) or []}
    urls = {s["id"]: s["resource"] for s in fm.get("sources", []) or []}
    for k, v in defined.items():
        if k in titles and v != f"{titles[k]} {urls[k]}":
            errors.append(f"{rel}: footnote {k} is not 'title URL'")
    section, cur = None, None
    ORDER = ["Purpose", "Terms", "Rules", "Decisions", "Use cases", "Requirements", "Open issues"]
    secs = [l[2:].strip() for l in body.split("\n") if l.startswith("# ")]
    if any(s not in ORDER for s in secs) or secs != sorted(secs, key=ORDER.index):
        errors.append(f"{rel}: section order {secs}")
    for ln in body.split("\n"):
        if ln.startswith("# "):
            section, cur = ln[2:].strip(), None
            continue
        a = ANCHOR.match(ln)
        if a:
            uid, title = a.groups()
            if not UUID4.match(uid):
                errors.append(f"{rel}: bad id {uid}")
            if uid in items:
                errors.append(f"{rel}: duplicate id {uid}")
            cur = items[uid] = {"doc": rel, "title": title.strip(), "section": section, "fields": {}, "parents": []}
            continue
        if ln.startswith("## "):
            cur = None
            if section in ("Rules", "Decisions", "Requirements"):
                errors.append(f"{rel}: item without anchor: {ln}")
            continue
        f = re.match(r"^- (Statement|Source|Rationale|Alternatives|Consequences|Parents): (.*)$", ln)
        if cur and f:
            cur["fields"][f.group(1)] = f.group(2)
        if section == "Terms":
            t = re.match(r"^- \*\*(.+?)\*\*: ", ln)
            if t:
                key = t.group(1).lower()
                if key in terms:
                    errors.append(f"{rel}: term '{t.group(1)}' also defined in {terms[key]}")
                terms[key] = rel
        for kw in KEYWORDS.findall(ln):
            ok = (cur and section == "Requirements" and ln.startswith("- Statement:")) or (
                rel == "project.md" and "BCP 14" in ln)
            if not ok:
                errors.append(f"{rel}: keyword {kw} outside a requirement Statement: {ln[:80]}")

need = {"Rules": ["Statement", "Source"], "Decisions": ["Statement", "Rationale", "Alternatives"],
        "Requirements": ["Statement", "Rationale"]}
for uid, it in items.items():
    for fld in need.get(it["section"], []):
        if fld not in it["fields"]:
            errors.append(f"{it['doc']}: '{it['title']}' lacks {fld}")
    if it["section"] == "Rules":
        if "[^" not in it["fields"].get("Source", ""):
            errors.append(f"{it['doc']}: rule '{it['title']}' Source lacks a footnote")
        if "Rationale" in it["fields"] and "[^" not in it["fields"]["Rationale"]:
            errors.append(f"{it['doc']}: rule '{it['title']}' Rationale without citation")
        if KEYWORDS.search(it["fields"].get("Statement", "")):
            errors.append(f"{it['doc']}: keyword in rule")
    if it["section"] == "Requirements" and not KEYWORDS.search(it["fields"].get("Statement", "")):
        errors.append(f"{it['doc']}: requirement '{it['title']}' has no BCP 14 keyword")

for rel, text in files.items():
    if rel == "log.md":
        continue
    for txt, target in LINK.findall(text):
        if target.startswith("http") or target.startswith("^"):
            continue
        path, _, frag = target.partition("#")
        tdoc = os.path.normpath(os.path.join(os.path.dirname(rel), path)) if path else rel
        if tdoc not in files:
            errors.append(f"{rel}: link to missing doc {target}")
            continue
        if frag:
            it = items.get(frag)
            if not it or it["doc"] != tdoc:
                errors.append(f"{rel}: unresolved {target}")
            elif it["title"] != txt:
                errors.append(f"{rel}: text '{txt}' != title '{it['title']}'")

for uid, it in items.items():
    it["parents"] = [l[1].partition("#")[2] for l in LINK.findall(it["fields"].get("Parents", ""))]
def cyc(u, seen):
    if u in seen:
        return True
    return any(cyc(p, seen | {u}) for p in items.get(u, {}).get("parents", []))
for uid in items:
    if cyc(uid, set()):
        errors.append(f"Parents cycle at {items[uid]['title']}")

for rel, text in sorted(files.items()):
    print(f"{len(text.splitlines()):4d} {rel}")
counts = {}
for it in items.values():
    counts[it["section"]] = counts.get(it["section"], 0) + 1
print("items:", counts, "terms:", len(terms))
print("\n".join(errors) or "OK: no errors")
sys.exit(1 if errors else 0)
