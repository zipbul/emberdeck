#!/usr/bin/env python3
"""Stand-in for the tool's ID generator (v7 rule 1). usage: uuidgen.py [N]
Appends every generated ID with a timestamp to tools/uuid-ledger.txt so each new ID is traceable to this script."""
import datetime
import sys
import uuid
from pathlib import Path

n = int(sys.argv[1]) if len(sys.argv) > 1 else 1
label = sys.argv[2] if len(sys.argv) > 2 else ""
ledger = Path(__file__).with_name("uuid-ledger.txt")
with ledger.open("a") as f:
    for _ in range(n):
        u = str(uuid.uuid4())
        print(u)
        f.write(f"{datetime.datetime.now().isoformat(timespec='seconds')}\t{label}\t{u}\n")
