#!/usr/bin/env python3
"""List uses of each defined term in docs outside the term's v7 scope (candidate hits; a human judges each).
usage: termuse.py DOCS_DIR
Patterns per term name are hand-written below (manual input); matching skips frontmatter, code fences,
footnote definitions and the defining bullet itself."""
import re, sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from check import load, scope_of

PAT = {
 "pipeline phase": r"\bphases?\b", "pre-handler phase": r"pre-handler", "post-handler phase": r"post-handler",
 "err": r"`Err`", "httperror": r"httpError", "committed response": r"\bcommit(?:ted|s)?\b",
 "body kind": r"body kind|bodyKind", "raw request": r"raw (?:`)?Request|rawRequest|raw request",
 "representation": r"\brepresentations?\b", "selected representation": r"selected representation",
 "validator": r"\bvalidators?\b", "strong validator": r"strong validator", "weak validator": r"weak validator",
 "entity tag": r"entity[- ]tags?", "strong": r"strong comparison", "weak comparison": r"weak comparison",
 "http-date": r"HTTP-date", "precondition": r"precondition", "conditional request": r"conditional request",
 "selecting header fields": r"selecting header", "empty list element": r"empty (?:list )?elements?",
 "origin (request header)": r"`Origin`|Origin header", "cors request": r"CORS request",
 "cors-preflight request": r"preflight", "credentialed request": r"credential",
 "request side": r"request side|request-side", "response side": r"response side|response-side",
 "write path": r"write path", "read path": r"read path",
 "request id": r"request ID", "incoming id": r"incoming ID",
}

def main():
    root = Path(sys.argv[1]).resolve()
    docs = load(root)
    for d in docs.values():
        for names, line, _ in d.terms:
            sc = scope_of(d, docs)
            for n in names:
                pat = PAT.get(n.lower())
                if pat is None:
                    print(f"?? no pattern for term '{n}' ({d.rel})"); continue
                for e in docs.values():
                    if e.rel in sc:
                        continue
                    hits = [i for i, t, s in e.prose if re.search(pat, t, re.I)]
                    if hits:
                        print(f"{n!r} defined {d.rel}:{line} used out of scope in {e.rel} lines {hits}")

main()
