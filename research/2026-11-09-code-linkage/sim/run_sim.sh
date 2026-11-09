#!/usr/bin/env bash
# Rebuild the fixture and run every step of the proposal-v1 prototype. Usage: bash run_sim.sh <scratch dir>
set -u
HERE="$(cd "$(dirname "$0")" && pwd)"
FX="$1/edfx"
rm -rf "$FX"
python3 -I "$HERE/make_fixture.py" "$FX" >/dev/null || exit 3
ed() { python3 -I "$HERE/edlink.py" "$FX" "$@"; }

echo '== 1. check (C1-C5)'
ed check; echo "exit=$?"
echo '== 2. navigation: where <Refund due date>'
ed where 1b2c3d4e-0000-4000-8000-000000000003
echo '== 3. navigation: what src/ack.ts'
ed what src/ack.ts
echo '== 4. suspects before any confirmation (count by kind)'
ed suspects | cut -d' ' -f1 | sort | uniq -c
ed suspects | awk '$1=="S1"{print $2, $3}' | while read -r u p; do ed confirm "$u" "$p" codex/gpt-5.5 >/dev/null; done
echo '== 5. suspects after an auditor confirmed every link'
ed suspects
echo '== 6. change code in src/ack.ts, change the Refund due date statement, add a marker for Return label'
sed -i 's/"received"/"received: thanks"/' "$FX/src/ack.ts"
sed -i 's/within 14 days of the withdrawal/within 14 days of receiving the withdrawal/' "$FX/docs/refund.md"
printf '\n# ed:1b2c3d4e-0000-4000-8000-000000000005\ndef send_label(order):\n    pass\n' >> "$FX/src/refund.py"
ed suspects | grep -v '^R'
echo '== 7. the diff an auditor is shown for S2 (src/ack.ts)'
old=$(python3 -I -c 'import json,sys; print(json.load(open(sys.argv[1]))["1b2c3d4e-0000-4000-8000-000000000004 src/ack.ts"]["blob"])' "$FX/.emberdeck/links.json")
git -C "$FX" diff "$old" "$(git -C "$FX" hash-object -- src/ack.ts)"
