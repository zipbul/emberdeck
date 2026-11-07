#!/usr/bin/env bash
# Usage simulation of trust-approval proposal-v1 on the sim7 bundle (format v7, content unchanged).
# W = scratch workspace (git repo). Human approvals run under `script`, which gives the command a terminal,
# standing in for the owner at a keyboard; agent steps run without one.
set -u
HERE=$(cd "$(dirname "$0")" && pwd)
SRC=$HERE/../../2026-11-07-doc-format/review/sim7/docs
W=${1:?workspace dir}
T="python3 -I $HERE/ember_trust_v1.py $W"
human() { printf 'y\ny\ny\ny\ny\ny\n' | script -qec "$T approve $*" /dev/null | tr -d '\r'; }
step() { echo; echo "=== $*"; }

rm -rf "$W" && mkdir -p "$W" && cp -r "$SRC" "$W/docs"
git -C "$W" init -q && git -C "$W" config user.name parkrevil && git -C "$W" config user.email p@local
git -C "$W" add -A && git -C "$W" commit -qm baseline

step "S1 fresh bundle: no doc carries status or verified"
$T check; $T check --fix >/dev/null; $T check

step "S2 owner approves every doc (terminal present)"
human project.md http/http.md http/conditional-request.md http/request-id.md http/security/security.md http/security/cors.md | grep -E '^(approved|status|skipped)'
$T check
grep -n -A1 '^verified:' "$W/docs/http/security/cors.md"

step "S3 agent runs approve without a terminal"
$T approve http/security/cors.md; echo "exit=$?"

step "S4 agent edits one requirement Statement in cors.md"
sed -i 's/`maxAge` MUST default to `null`/`maxAge` MUST default to `600`/' "$W/docs/http/security/cors.md"
$T check; $T check --fix >/dev/null; $T status http/security/cors.md

step "S5 PRD-first: agent adds a requirement the code does not meet yet, plus an open issue (format rule 10)"
U=$(python3 -I -c 'import uuid; print(uuid.uuid4())')
python3 -I - "$W/docs/http/security/cors.md" "$U" <<'EOF'
import sys, re
p, u = sys.argv[1], sys.argv[2]
t = open(p).read()
req = (f"## Log rejected origins\n\n- ID: <a name=\"{u}\"></a>{u}\n- Statement: When a request is rejected, the middleware MUST "
       f"report the rejection reason to the application logger.\n- Rationale: Operators need to see misconfigured clients.\n\n")
t = t.replace("# Decisions\n", req + "# Decisions\n", 1)
t = t.replace("# Open issues\n\n", f"# Open issues\n\n- Not implemented yet. Affects: [{u}](#{u})\n", 1)
open(p, "w").write(t)
EOF
$T check; $T status http/security/cors.md

step "S6 owner re-approves cors.md and sees only the changed and new items"
human http/security/cors.md | grep -E '^(  |approved|status)'
$T check; $T status http/security/cors.md

step "S7 move: http/request-id.md -> http/ids/request-id.md, links rewritten in other docs"
mkdir -p "$W/docs/http/ids" && git -C "$W" mv docs/http/request-id.md docs/http/ids/request-id.md
grep -rl 'request-id.md' "$W/docs" | xargs sed -i 's#](request-id.md#](ids/request-id.md#g; s#](\.\./request-id.md#](../ids/request-id.md#g'
sed -i 's#](security/#](../security/#g; s#](\.\./project.md#](../../project.md#g; s#](http.md#](../http.md#g; s#](conditional-request.md#](../conditional-request.md#g' "$W/docs/http/ids/request-id.md"
$T check

step "S8 owner deprecates request-id; another doc still references it"
$T deprecate http/ids/request-id.md
$T check | grep -E 'WARN|ERROR|check:' | sort | uniq -c

step "S9 agent hand-writes a human verified event into an approved doc"
python3 -I - "$W/docs/http/http.md" <<'EOF'
import sys
p = sys.argv[1]; t = open(p).read()
t = t.replace("status: draft\n", "") if "status: draft" in t else t
t = t.replace("verified:\n", "verified:\n  - { by: human:parkrevil, at: \"2026-11-08T00:00:00Z\" }\n", 1)
open(p, "w").write(t)
EOF
$T check | grep -E 'http/http.md|check:'

step "approval record"
python3 -I -c "import json,sys; r=json.load(open('$W/.emberdeck/approvals.json')); print(len(r),'docs;', sum(len(v['items']) for v in r.values()),'item fingerprints;', 'keys', sorted(next(iter(r.values())).keys()))"
