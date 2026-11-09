"""Render work/src/ into docs/: assign UUIDs to {{id:slug}} anchors and fill {{ref:slug}} links with current titles."""
import json
import os
import re
import sys
import uuid

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SRC = os.path.join(ROOT, "work", "src")
OUT = os.path.join(ROOT, "docs")
IDS = os.path.join(ROOT, "work", "ids.json")

ID_RE = re.compile(r"^(#+ )\{\{id:([a-z0-9-]+)\}\}(.+)$", re.M)
REF_RE = re.compile(r"\{\{ref:([a-z0-9-]+)\}\}")
UUID_RE = re.compile(r"\{\{uuid:([a-z0-9-]+)\}\}")

registry = {"ids": {}, "retired": {}}
if os.path.exists(IDS):
    registry = json.load(open(IDS, encoding="utf-8"))

docs = {}
for dirpath, _, files in os.walk(SRC):
    for f in files:
        if f.endswith(".md"):
            rel = os.path.relpath(os.path.join(dirpath, f), SRC)
            docs[rel] = open(os.path.join(dirpath, f), encoding="utf-8").read()

items = {}  # slug -> (doc, title)
for rel, text in docs.items():
    for m in ID_RE.finditer(text):
        slug, title = m.group(2), m.group(3).strip()
        if slug in items:
            sys.exit(f"duplicate slug {slug}")
        if slug in registry["retired"]:
            sys.exit(f"slug {slug} is retired; use a new slug")
        items[slug] = (rel, title)
        if slug not in registry["ids"]:
            registry["ids"][slug] = str(uuid.uuid4())

stale = [s for s in registry["ids"] if s not in items]
if stale:
    sys.exit(f"slugs in ids.json but not in sources (retire them first): {stale}")

def render(rel, text):
    text = ID_RE.sub(lambda m: f'{m.group(1)}<a name="{registry["ids"][m.group(2)]}"></a>{m.group(3).strip()}', text)
    def ref(m):
        slug = m.group(1)
        if slug not in items:
            sys.exit(f"{rel}: unknown ref {slug}")
        tdoc, title = items[slug]
        path = "" if tdoc == rel else os.path.relpath(tdoc, os.path.dirname(rel) or ".")
        return f"[{title}]({path}#{registry['ids'][slug]})"
    text = REF_RE.sub(ref, text)
    # {{uuid:slug}} -> bare UUID, for log entries; retired slugs still resolve
    def bare(m):
        slug = m.group(1)
        uid = registry["ids"].get(slug) or registry["retired"].get(slug)
        if not uid:
            sys.exit(f"{rel}: unknown uuid slug {slug}")
        return uid
    return UUID_RE.sub(bare, text)

for rel, text in docs.items():
    out = os.path.join(OUT, rel)
    os.makedirs(os.path.dirname(out), exist_ok=True)
    open(out, "w", encoding="utf-8").write(render(rel, text))
    print("wrote", os.path.relpath(out, ROOT))

json.dump(registry, open(IDS, "w", encoding="utf-8"), indent=2, sort_keys=True)
