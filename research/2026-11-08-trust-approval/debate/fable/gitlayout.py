import json, sys, hashlib
from pathlib import Path
cmd, layout = sys.argv[1], sys.argv[2]
if cmd == "seed":
    docs = ["docs/a/x.md", "docs/m/1.md", "docs/m/2.md", "docs/m/3.md", "docs/m/4.md", "docs/m/5.md", "docs/refund/notices.md", "docs/z/y.md"]
    rec = {"entries": {d: {"content": hashlib.sha256(d.encode()).hexdigest()} for d in docs if "/m/" in d or "notices" in d}}
    if layout.startswith("one-file"):
        Path(".emberdeck/record.json").write_text(json.dumps(rec, indent=1, sort_keys=True) + "\n")
    else:
        for d, e in rec["entries"].items():
            p = Path(".emberdeck/record") / (d + ".json"); p.parent.mkdir(parents=True, exist_ok=True); p.write_text(json.dumps(e, indent=1, sort_keys=True) + "\n")
else:
    doc, who = sys.argv[3], sys.argv[4]
    entry = {"content": hashlib.sha256((doc + who).encode()).hexdigest(), "terms": hashlib.sha256(who.encode()).hexdigest()}
    if layout.startswith("one-file"):
        p = Path(".emberdeck/record.json"); rec = json.loads(p.read_text()); rec["entries"][doc] = entry
        p.write_text(json.dumps(rec, indent=1, sort_keys=True) + "\n")
    else:
        p = Path(".emberdeck/record") / (doc + ".json"); p.parent.mkdir(parents=True, exist_ok=True); p.write_text(json.dumps(entry, indent=1, sort_keys=True) + "\n")
