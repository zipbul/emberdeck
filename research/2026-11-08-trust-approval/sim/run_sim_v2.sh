#!/usr/bin/env bash
# Usage simulation of trust-approval proposal-v2 on the sim7 bundle, with asserted outcomes.
# Covers v1's steps plus the cases the two v1 reviews said were untested (review-claude X1-X7, review-codex §3).
set -u
HERE=$(cd "$(dirname "$0")" && pwd)
SRC=$HERE/../../2026-11-07-doc-format/review/sim7/docs
W=${1:?workspace dir}
T="python3 -I $HERE/ember_trust_v2.py $W"
D=$W/docs
PASS=0; FAIL=0
ok()   { if eval "$2"; then echo "  PASS $1"; PASS=$((PASS+1)); else echo "  FAIL $1"; FAIL=$((FAIL+1)); fi; }
state(){ $T list | awk -v d="$1" '$2==d {print $1}'; }
all()  { $T list | awk '$1!="deprecated" {print $2}'; }
approve_all() { yes y | $T approve $(all) >/dev/null; }
step() { echo; echo "=== $*"; }
edit() { python3 -I -c "import sys; p,a,b=sys.argv[1:4]; t=open(p).read(); assert t.count(a)>=1, a; open(p,'w').write(t.replace(a,b,1))" "$@"; }

rm -rf "$W" && mkdir -p "$W/.emberdeck" && cp -r "$SRC" "$D"
echo '{"approver": "parkrevil"}' > "$W/.emberdeck/config.json"

step "A1 fresh bundle: 4 of 6 docs have neither status nor verified"
O=$($T check); ok "check reports the 4" '[[ "$O" == *"check: 4 error"* ]]'
$T check --fix >/dev/null
ok "after --fix every doc is draft" '[[ $($T list | grep -vc "^draft") == 0 ]]'

step "A2 owner approves all 6"
approve_all
ok "all 6 approved" '[[ $($T list | grep -c "^approved") == 6 ]]'
ok "one verified event, no status in cors.md" '[[ $(grep -c "by: human:parkrevil" $D/http/security/cors.md) == 1 && -z $(grep "^status:" $D/http/security/cors.md) ]]'
ok "check clean" '$T check >/dev/null'

step "A3 agent changes one Statement in cors.md"
edit $D/http/security/cors.md '`maxAge` MUST default to `null`' '`maxAge` MUST default to `600`'
ok "check fails" '! $T check >/dev/null'
$T check --fix >/dev/null
ok "cors.md draft, verified removed" '[[ $(state http/security/cors.md) == draft && -z $(grep "^verified:" $D/http/security/cors.md) ]]'
ok "status lists exactly 1 changed" '$T status http/security/cors.md | grep -q "unchanged 34, changed 1, new 0"'
ok "other docs still approved" '[[ $($T list | grep -c "^approved") == 5 ]]'

step "A4 PRD-first: new requirement the code lacks, plus an Open issues bullet; owner approves"
U=$(python3 -I -c 'import uuid; print(uuid.uuid4())')
edit $D/http/security/cors.md '# Decisions
' "## Log rejected origins

- ID: <a name=\"$U\"></a>$U
- Statement: When a request is rejected, the middleware MUST report the rejection reason to the application logger.
- Rationale: Operators need to see misconfigured clients.

# Decisions
"
edit $D/http/security/cors.md '# Open issues

' "# Open issues

- Not built yet. Affects: [$U](#$U)
"
ok "status: 1 changed, 1 new" '$T status http/security/cors.md | grep -q "changed 1, new 1"'
yes y | $T approve http/security/cors.md >/dev/null
ok "cors.md approved" '[[ $(state http/security/cors.md) == approved ]]'

step "A5 agent builds it and deletes the gap bullet (review-claude X1)"
edit $D/http/security/cors.md "- Not built yet. Affects: [$U](#$U)
" ""
ok "cors.md stays approved" '[[ $(state http/security/cors.md) == approved ]] && $T check >/dev/null'

step "A6 project decision 358c589f changes; 3 feature docs follow it (review-claude X4)"
edit $D/project.md 'Factories throw on invalid options;' 'Factories return a Result on invalid options;'
O=$($T check)
ok "project.md changed" '[[ "$O" == *"project.md: content changed"* ]]'
ok "cors, conditional-request, request-id flagged by the referenced item" '[[ $(grep -c "referenced item changed since approval: 358c589f" <<<"$O") == 3 ]]'
$T check --fix >/dev/null; approve_all

step "A7 term definition changes in http.md; cors.md uses the term without a reference (review-claude X4b, accepted cost)"
edit $D/http/http.md 'a response on which `send()` was called' 'a response on which `send()` or `end()` was called'
ok "http.md flagged" '$T check | grep -q "http/http.md: content changed"'
ok "cors.md not flagged (known limit)" '! $T check | grep -q "http/security/cors.md"'
$T check --fix >/dev/null; approve_all

step "A8 prose link retargeted, label unchanged (review-codex §1.5)"
edit $D/http/http.md '](conditional-request.md)' '](request-id.md)'
ok "http.md flagged" '$T check | grep -q "http/http.md: content changed"'
edit $D/http/http.md '](request-id.md)' '](conditional-request.md)'
ok "reverting the link restores approval" '[[ $(state http/http.md) == approved ]]'

step "A9 approved doc copied (review-codex §1.5)"
cp $D/http/http.md $D/http/http-copy.md
ok "copy is unapproved: no record for its path" '$T check | grep -q "http/http-copy.md: verified event has no matching approval record"'
rm $D/http/http-copy.md

step "A10 request-id.md moved to http/ids/, UUID links rewritten"
mkdir -p $D/http/ids && mv $D/http/request-id.md $D/http/ids/request-id.md
grep -rl 'request-id.md#' $D | xargs sed -i 's#](request-id.md#](ids/request-id.md#g; s#](\.\./request-id.md#](../ids/request-id.md#g'
sed -i 's#](security/#](../security/#g; s#](\.\./project.md#](../../project.md#g; s#](http.md#](../http.md#g; s#](conditional-request.md#](../conditional-request.md#g' $D/http/ids/request-id.md
O=$($T check)
ok "moved doc must be approved again" '[[ "$O" == *"http/ids/request-id.md: verified event has no matching approval record"* ]]'
ok "docs that only UUID-reference it stay approved" '[[ $(grep -c ERROR <<<"$O") == 1 ]]'
$T check --fix >/dev/null; yes y | $T approve http/ids/request-id.md >/dev/null

step "A11 hand-set status: stable on a never-approved doc (review-codex §1.4)"
$T new http/ext.md --type Feature --title Ext >/dev/null
edit $D/http/ext.md 'status: draft' 'status: stable'
ok "flagged: no verified event" '$T check | grep -q "http/ext.md: no verified event"'
rm $D/http/ext.md

step "A12 owner deprecates request-id.md (review-claude X6)"
$T deprecate http/ids/request-id.md >/dev/null
ok "deprecated, verified removed" '[[ $(state http/ids/request-id.md) == deprecated && -z $(grep "^verified:" $D/http/ids/request-id.md) ]]'
ok "approve refuses it" '! (yes y | $T approve http/ids/request-id.md >/dev/null)'
O=$($T check)
ok "docs referencing its items are flagged" '[[ "$O" == *"referenced item changed since approval"* ]]'
echo "$O" | grep ERROR | sed 's/^/    /'
$T check --fix >/dev/null; approve_all

step "A13 a second approver re-approves cors.md (review-claude X2)"
echo '{"approver": "alice"}' > "$W/.emberdeck/config.json"
edit $D/http/security/cors.md '`maxAge` MUST default to `600`' '`maxAge` MUST default to `null`'
$T check --fix >/dev/null; yes y | $T approve http/security/cors.md >/dev/null
ok "exactly one event, by alice" '[[ $(grep -c "by: human:" $D/http/security/cors.md) == 1 ]] && grep -q "human:alice" $D/http/security/cors.md'
ok "check clean" '$T check >/dev/null'
echo '{"approver": "parkrevil"}' > "$W/.emberdeck/config.json"

step "A14 an agent hand-writes a verified event into a draft doc"
edit $D/http/security/cors.md '`maxAge` MUST default to `null`' '`maxAge` MUST default to `0`'
$T check --fix >/dev/null
python3 -I -c "import sys; p=sys.argv[1]; t=open(p).read().replace('status: draft\n','verified:\n  - { by: human:parkrevil, at: \"2026-11-08T00:00:00Z\" }\n',1); open(p,'w').write(t)" $D/http/security/cors.md
ok "flagged" '$T check | grep -q "http/security/cors.md: verified event has no matching approval record"'
$T check --fix >/dev/null; approve_all

step "A15 item moved from Requirements to Decisions, text unchanged (review-codex §1.5)"
python3 -I - $D/http/security/cors.md <<'EOF'
import re, sys
p = sys.argv[1]; t = open(p).read()
m = re.search(r"(?ms)^## Write headers without clobbering Vary\n.*?(?=^## |^# )", t)
blk = m.group(0); t = t.replace(blk, "", 1).replace("# Decisions\n\n", "# Decisions\n\n" + blk, 1)
open(p, "w").write(t)
EOF
ok "status shows the item as changed" '$T status http/security/cors.md | grep -q "changed   b060b33e"'
$T check --fix >/dev/null; approve_all

step "A16 approval record lost"
mv $W/.emberdeck/approvals.json $W/.emberdeck/approvals.bak
ok "every approved doc flagged" '[[ $($T check | grep -c "no matching approval record") == 5 ]]'
mv $W/.emberdeck/approvals.bak $W/.emberdeck/approvals.json

echo; echo "RESULT: $PASS passed, $FAIL failed"
