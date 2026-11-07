#!/usr/bin/env bash
# Inject a crash into one prototype function, run the harness, restore. Args: SIMDIR WORKDIR LABEL OLD NEW
set -u
cd "$1"; cp ember_trust.py "$2/et_backup.py"
python3 -I - "$4" "$5" <<'PY'
import sys
a, b = sys.argv[1], sys.argv[2]
t = open("ember_trust.py").read(); assert a in t; open("ember_trust.py", "w").write(t.replace(a, b, 1))
PY
bash run_sim3.sh "$2/trust-sim3x" > "$2/inj.txt" 2>&1; rc=$?
cp "$2/et_backup.py" ember_trust.py
echo "$3 -> exit=$rc; $(grep -m1 'SETUP FAILED' "$2/inj.txt")"
