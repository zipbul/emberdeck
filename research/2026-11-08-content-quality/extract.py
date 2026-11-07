#!/usr/bin/env python3
"""Build the blinded statement set for M1.

Pools, sampled with a fixed seed (40 statements from emberdeck docs, 40 from RFC 9110):
  ours-cr    20 requirement Statements of review/sim7/docs/http/conditional-request.md (24 candidates)
  ours-cors  20 requirement Statements of review/sim7/docs/http/security/cors.md (29 candidates)
  rfc9110    40 sentences containing a BCP 14 keyword from RFC 9110 §13 (Conditional Requests), §8.8 (validators),
             §12.5.5 (Vary), §15.4.5 (304) and §15.5.13 (412): the sections the two emberdeck docs build on
WHATWG Fetch is not a pool: its CORS protocol section (§3.3) is descriptive and the extracted text held only 9 sentences
with must/should/may, all from Fetch's guidance for other standards rather than CORS obligations.
Writes blind/statements.md (shuffled, no origin) and key/key.json (origin of each statement; not for judges).
"""
import json
import random
import re
from pathlib import Path

HERE = Path(__file__).parent
DOCS = HERE / "../2026-11-07-doc-format/review/sim7/docs"
SRC = HERE / "../2026-11-07-doc-format/sources"
SEED, N = 20261108, 20
UUID = r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}"


def ours(path):
    out, section = [], None
    for line in (DOCS / path).read_text().split("\n"):
        if line.startswith("# "):
            section = line[2:].strip()
        m = re.match(r"^- Statement: (.*)$", line)
        if m and section == "Requirements":
            out.append(m.group(1))
    return out


def neutral(s):
    s = re.sub(rf"\[({UUID})\]\([^)]*\)", "[ref]", s)
    s = re.sub(r"\[\^[^\]]+\]", "", s)
    s = re.sub(r"@zipbul/[a-z-]+", "the package", s)
    return s.replace("zipbul", "the framework").strip()


def rfc(ranges):
    lines = (SRC / "rfc/rfc9110.txt").read_text().split("\n")
    body = []
    for first, stop in ranges:
        start = next(i for i, l in enumerate(lines) if l.startswith(first))
        end = next(i for i, l in enumerate(lines) if i > start and l.startswith(stop))
        body += lines[start:end] + [""]
    body = [l for l in body
            if not re.match(r"^(Fielding, et al\.|RFC 9110 )", l) and "\f" not in l]
    paras, cur = [], []
    for l in body:
        if not l.strip():
            if cur:
                paras.append(" ".join(x.strip() for x in cur))
            cur = []
        elif re.match(r"^\d+(\.\d+)*\.\s", l) or re.match(r"^\s{5,}\S.*=", l):
            continue  # headings, ABNF
        else:
            cur.append(l)
    if cur:
        paras.append(" ".join(x.strip() for x in cur))
    merged = []
    for p in paras:  # a paragraph ending in ":" introduces a list; keep the list with its sentence
        if merged and (merged[-1].endswith(":") or (p.startswith("* ") and merged[-1].rstrip().endswith(tuple("abcdefghijklmnopqrstuvwxyz,;)")))):
            merged[-1] += " " + p
        else:
            merged.append(p)
    sents = []
    for p in merged:
        sents += re.split(r"(?<=[.])\s{2}(?=[A-Z\"])", p)
    kw = re.compile(r"\b(MUST|SHOULD|MAY|REQUIRED|SHALL|RECOMMENDED|OPTIONAL)\b")
    return [s.strip() for s in sents if kw.search(s) and len(s) > 40]


def fetch():
    text = (SRC / "src-fetch/cors-text.txt").read_text()
    text = re.sub(r'^id="[^"]*">.*$', "\n", text, flags=re.M)
    paras = [re.sub(r"\s+", " ", p).strip() for p in re.split(r"\n\s*\n", text)]
    sents = []
    for p in paras:
        sents += re.split(r"(?<=[.])\s+(?=[A-Z`])", p)
    kw = re.compile(r"\b(must|should|may)\b")
    return [s.strip() for s in sents if kw.search(s) and len(s) > 40]


def main():
    rng = random.Random(SEED)
    pools = {
        "ours-cr": [neutral(s) for s in ours("http/conditional-request.md")],
        "ours-cors": [neutral(s) for s in ours("http/security/cors.md")],
        "rfc9110": rfc([("13.  Conditional Requests", "14.  Range Requests"), ("8.8.  Validator Fields", "9.  Methods"),
                        ("12.5.5.  Vary", "13.  "), ("15.4.5.  304 Not Modified", "15.4.6."), ("15.5.13.  412", "15.5.14.")]),
    }
    size = {"ours-cr": N, "ours-cors": N, "rfc9110": 2 * N}
    sample = []
    for name, items in pools.items():
        print(f"{name}: {len(items)} candidates")
        for s in rng.sample(items, size[name]):
            sample.append((name, s))
    rng.shuffle(sample)
    (HERE / "blind").mkdir(exist_ok=True)
    (HERE / "key").mkdir(exist_ok=True)
    with open(HERE / "blind/statements.md", "w") as f:
        f.write("# Statements for blind rating\n\n80 normative statements from several documents, shuffled. Rate each with "
                "rubric.md.\n\n")
        for i, (_, s) in enumerate(sample, 1):
            f.write(f"S{i:02d}. {s}\n\n")
    json.dump({f"S{i:02d}": {"pool": p, "text": s} for i, (p, s) in enumerate(sample, 1)},
              open(HERE / "key/key.json", "w"), indent=2)


if __name__ == "__main__":
    main()
