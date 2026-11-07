#!/usr/bin/env python3
"""v7 rule 9: rewrite v5-style removal entries
`* **Removal**: `U` (<Doc> <kind> "<title>"): <reason>` as `* **Removal**: `U` <title>. <Reason>`.
The doc/kind prefix has no slot in v7's syntax and is dropped (printed for the record)."""
import re, sys
from pathlib import Path
p = Path(sys.argv[1]); out = []
for line in p.read_text().split("\n"):
    m = re.match(r'^(\* \*\*Removal\*\*: `[0-9a-f-]{36}`) \(([^"]*)"([^"]+)"\): (.*)$', line)
    if m:
        print("dropped:", m.group(2).strip())
        line = f"{m.group(1)} {m.group(3)}. {m.group(4)[0].upper()}{m.group(4)[1:]}"
    out.append(line)
p.write_text("\n".join(out))
