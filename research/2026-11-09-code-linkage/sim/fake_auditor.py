"""Stand-in for the auditor model in tests. Reads a batch on stdin; answers by a policy file (argv[1]).

Policy: {"rules": [{"match": {...}, "answer": {...}}], "default": {...}, "extra": [...], "skip": [codes]}
A rule matches when every key in "match" equals the suspect's field ("code", "item", "path").
"""
import json
import sys

policy = json.load(open(sys.argv[1]))
batch = json.load(sys.stdin)
out = []
for o in batch["suspects"]:
    fields = {"code": o["code"], "item": (o.get("link") or [None])[0], "term": o.get("term"),
              "path": (o.get("link") or [None, None])[1], "role": (o.get("link") or [None, None, None])[2]}
    if o["code"] in policy.get("skip", []):
        continue
    ans = next((r["answer"] for r in policy.get("rules", []) if all(fields.get(k) == v for k, v in r["match"].items())),
               policy.get("default", {"verdict": "conforms", "evidence": "checked"}))
    out.append({"sid": o["sid"], **ans})
out += policy.get("extra", [])
if policy.get("dump"):
    json.dump(batch, open(policy["dump"], "w"))
print(json.dumps({"verdicts": out}))
