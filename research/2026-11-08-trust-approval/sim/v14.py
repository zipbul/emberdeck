"""Prototype of trust proposal v14, written from its text. Reads only the documents under <root>/docs and the record
<root>/.emberdeck/record.json; roles come from <root>/.emberdeck/config.json. No version control.

confirm(root, path, model, given=None, affected=None)  records a confirmation (sections 2, 4, 6)
evaluate(root) -> {path: {"confirmed": (bool, why), "buildable": (bool, why)}}  (section 5)
sync(root)  writes `status: draft` and removes `verified` on every document that is not confirmed (section 1, 5)
"""
import hashlib
import importlib.util
import json
import os
import re
from pathlib import Path

_p = Path(__file__).resolve().parents[2] / "2026-11-09-code-linkage/sim/edlink5.py"
_s = importlib.util.spec_from_file_location("edlink5", _p)
ed = importlib.util.module_from_spec(_s)
_s.loader.exec_module(ed)
_s = importlib.util.spec_from_file_location("t5", Path(__file__).with_name("ember_trust5.py"))
t5 = importlib.util.module_from_spec(_s)
_s.loader.exec_module(t5)

LINK = re.compile(r"\[([^\]]*)\]\(([^)#]*)#(" + ed.U4 + r")\)")
FOOTUSE = re.compile(r"\[\^([^\]]+)\](?!:)")
EVENT = re.compile(r"^\{\s*by:\s*([^,\s]+)\s*,\s*at:\s*'([^']+)'\s*\}$")


class Refused(Exception):
    pass


def sha(s):
    return hashlib.sha256(s.encode()).hexdigest()


def norm(s):
    return ed.REF.sub(lambda m: "#" + m.group(1), s)


# ---------- reading ----------

def docs_of(root):
    out = {}
    for p in sorted((Path(root) / "docs").rglob("*.md")):
        rel = str(p.relative_to(root))
        if not rel.endswith(("/index.md", "/log.md")):
            out[rel] = p.read_text()
    return out


def covered_raw(text):
    fm, body = t5.split(text)
    kept = "\n".join(l for k, ls in t5.fm_blocks(fm) if k not in ("status", "verified") for l in ls)
    parts = []
    for name, s in t5.sections(body):
        if name == "Open issues":
            s = "\n".join(l for l in s.split("\n") if re.match(r"^\[\^[^\]]+\]:", l))
        if s.strip():
            parts.append(s.strip("\n"))
    return kept + "\n---\n" + "\n\n".join(parts)


def bundle(root):
    docs = docs_of(root)
    items, foot, issues, terms = {}, {}, {}, {}
    for path, text in docs.items():
        its, ft, iss, trm = ed.parse_doc(text)
        foot[path] = ft
        issues[path] = [i["sha"] for i in iss]
        for it in its:
            items.setdefault(it["id"], []).append({**it, "doc": path})
        for label, line in trm.items():
            terms[label] = (line, path)
    return docs, items, foot, issues, terms


def item_context(u, items, foot):
    """Section 3: lines under the heading, without it, without footnote definitions; references as IDs; plus the
    definitions of the footnotes those lines cite."""
    it = items[u][0]
    cites = sorted(set(FOOTUSE.findall(it["body"])))
    return sha("\0".join([norm(it["body"])] + [f"[^{f}]: {foot[it['doc']].get(f, '')}" for f in cites]))


def term_fp(label, terms, items, foot):
    line, path = terms[label]
    cites = sorted(set(FOOTUSE.findall(line)))
    refs = sorted({u for _, _, u in LINK.findall(line) if u in items})
    return sha("\0".join([norm(line)] + [f"[^{f}]: {foot[path].get(f, '')}" for f in cites]
                         + [item_context(u, items, foot) for u in refs]))


def facts(path, docs, items, foot, issues, terms):
    raw = covered_raw(docs[path])
    refs = sorted({u for _, _, u in LINK.findall(raw)} - {u for u, v in items.items() if v[0]["doc"] == path})
    return {"content": sha(norm(raw)),
            "refs": {u: (item_context(u, items, foot) if u in items else None) for u in refs},
            "ref_docs": sorted({items[u][0]["doc"] for u in refs if u in items}),
            "bullets": issues.get(path, []),
            "terms": {k: term_fp(k, terms, items, foot) for k, (_, p) in terms.items() if p == path}}


def validate(docs, items):
    """B0: the decidable checks this prototype implements: IDs unique; references resolve, reach the owning document,
    and their text equals the title."""
    errs = [f"duplicate ID {u}" for u, v in items.items() if len(v) > 1]
    for path, text in docs.items():
        for title, target, u in LINK.findall(covered_raw(text)):
            if u not in items:
                errs.append(f"{path}: unknown {u}")
                continue
            it = items[u][0]
            where = path if not target else os.path.normpath(os.path.join(os.path.dirname(path), target))
            if where != it["doc"] or title != it["title"]:
                errs.append(f"{path}: reference to {u} has wrong path or text")
    return errs


# ---------- record ----------

def rec_path(root):
    return Path(root) / ".emberdeck/record.json"


def load(root):
    p = rec_path(root)
    return json.loads(p.read_text()) if p.exists() else {"entries": {}, "clock": 0}


def save(root, rec):
    rec_path(root).parent.mkdir(exist_ok=True)
    rec_path(root).write_text(json.dumps(rec, indent=1, sort_keys=True))


def roles(root):
    p = Path(root) / ".emberdeck/config.json"
    return json.loads(p.read_text()) if p.exists() else {"writers": [], "confirmers": []}


def set_trust(root, path, verified):
    p = Path(root) / path
    t = t5.set_fm(p.read_text(), "verified", verified)
    t = t5.set_fm(t, "status", None if verified else "draft")
    p.write_text(t)


def confirm(root, path, model, given=None, affected=None, sources=None):
    docs, items, foot, issues, terms = bundle(root)
    if path not in docs:
        raise Refused("not a concept document")
    r = roles(root)
    if model not in r["confirmers"] or model in r["writers"]:
        raise Refused(f"{model} is not a confirmer (section 6)")
    f = facts(path, docs, items, foot, issues, terms)
    if given is not None and given != f["content"]:
        raise Refused("the content changed after it was given to the confirming agent (section 4)")
    rec = load(root)
    prev = rec["entries"].get(path, {}).get("terms", {})
    if prev != f["terms"] and affected is None:
        raise Refused("term definitions differ from the previous entry: name the affected documents (section 2)")
    rec["clock"] += 1
    at = f"2026-11-13T00:00:{rec['clock']:02d}Z"
    rec["entries"][path] = {"model": model, "at": at, "confirmer": True, "content": f["content"], "refs": f["refs"],
                            "bullets": f["bullets"], "terms": f["terms"], "affected": sorted(affected or []),
                            "sources": sources or {}, "seq": rec["clock"]}
    save(root, rec)
    set_trust(root, path, f"{{ by: {model}, at: '{at}' }}")
    for d in affected or []:                        # section 4: named documents lose `verified` at once
        if d in docs:
            set_trust(root, d, None)


# ---------- evaluation ----------

def evaluate(root):
    docs, items, foot, issues, terms = bundle(root)
    rec = load(root)
    errs = validate(docs, items)
    term_ref_docs = sorted({items[u][0]["doc"] for line, _ in terms.values()
                            for _, _, u in LINK.findall(line) if u in items})
    out = {}
    for path, text in docs.items():
        f = facts(path, docs, items, foot, issues, terms)
        e = rec["entries"].get(path)
        k = []
        st = t5.fm_value(text, "status")
        keys = [x for x, _ in t5.fm_blocks(t5.split(text)[0])]
        m = EVENT.match(t5.fm_value(text, "verified") or "")
        if st not in (None, "stable") or keys.count("verified") != 1 or not m:
            k.append("K1")
        if not e or not e["confirmer"]:
            k.append("K2")
        else:
            if m and (m.group(1), m.group(2)) != (e["model"], e["at"]):
                k.append("K1")
            if e["content"] != f["content"] or e["refs"] != f["refs"] or None in f["refs"].values():
                k.append("K3")
            if set(f["bullets"]) - set(e["bullets"]):
                k.append("K4")
            if any(o["seq"] > e["seq"] and path in o["affected"] for o in rec["entries"].values()):
                k.append("K5")
        b = []
        if errs:
            b.append("B0")
        defining = {p for _, p in terms.values()} | {p for p, e2 in rec["entries"].items() if e2["terms"]}
        for d in sorted(defining):                   # B3: each defining document holds exactly its recorded set
            cur = {lb: term_fp(lb, terms, items, foot) for lb, (_, p) in terms.items() if p == d}
            if d not in rec["entries"] or cur != rec["entries"][d]["terms"]:
                b.append("B3")
                break
        out[path] = {"k": sorted(set(k)), "b": b, "deps": sorted(set(f["ref_docs"]) | (set(term_ref_docs) - {path}))}
    ok = {p: not r["k"] and not r["b"] for p, r in out.items()}
    changed = True
    while changed:                                   # B2, greatest fixed point
        changed = False
        for p, r in out.items():
            if ok[p] and any(not ok.get(d, False) for d in r["deps"]):
                ok[p], changed = False, True
                r["b"].append("B2")
    return {p: {"confirmed": (not r["k"], r["k"]), "buildable": (ok[p], r["k"] + r["b"])} for p, r in out.items()}


def sync(root):
    for p, r in evaluate(root).items():
        if not r["confirmed"][0]:
            set_trust(root, p, None)
