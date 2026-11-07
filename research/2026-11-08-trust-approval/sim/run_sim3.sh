#!/usr/bin/env bash
# Usage simulation of trust-approval proposal-v3 on the sim7 bundle, with asserted outcomes per document.
# Exits non-zero when an assertion fails, and stops with exit 2 when any scripted step fails: an edit, move, copy,
# approval, deprecation, config write, UUID generation, or any prototype run that writes to stderr or exits with a status
# its command does not define (a crash), even inside an assertion, a loop or a pipeline. `check --fix` exits 1 when it repaired something, which is not a failure.
set -u
HERE=$(cd "$(dirname "$0")" && pwd)
SRC=$HERE/../../2026-11-07-doc-format/review/sim7/docs
W=${1:?workspace dir}
T=t
t() { # every prototype run; stderr output or an exit status the command does not define (check: 0 clean, 1 problems;
      # approve: 0, 2 refused; others: 0) is a crash, recorded in a marker that ok(), fix() and the end of the script read
  python3 -I "$HERE/ember_trust.py" "$W" "$@" 2>"$W/.err"; local s=$?
  local allowed=" 0 "
  case $1 in check) allowed=" 0 1 " ;; approve) allowed=" 0 2 " ;; esac
  if [[ -s $W/.err || $allowed != *" $s "* ]]; then cat "$W/.err" >&2; echo "prototype exit $s: $*" >&2; touch "$W/.crashed"; fi
  return $s
}
crashed() { [[ -e $W/.crashed ]] && die "prototype crashed"; return 0; }
D=$W/docs
PASS=0; FAIL=0
die()  { echo "SETUP FAILED: $*"; exit 2; }
ok()   { if eval "$2"; then crashed; echo "  PASS $1"; PASS=$((PASS+1)); else crashed; echo "  FAIL $1"; FAIL=$((FAIL+1)); fi; }
state(){ $T list | awk -v d="$1" '$2==d {print $1}'; }
chk()  { local o; o=$($T check); grep -q "^check: [0-9]* error" <<<"$o" || { touch "$W/.crashed"; echo "check printed no summary" >&2; }; printf '%s\n' "$o"; }
flag() { chk | grep -q "^ERROR   $1: $2"; }
nflag(){ ! chk | grep -q "^ERROR   $1:"; }
all()  { $T list | awk '$1!="deprecated" {print $2}'; }
approve_all() { yes y | $T approve $(all) >/dev/null || die "approve all"; }
reset(){ fix; approve_all; [[ $($T list | grep -vc '^approved\|^deprecated') == 0 ]] || die "reset left unapproved docs"; }
step() { echo; echo "=== $*"; }
fix()  { $T check --fix >/dev/null; [[ $? -le 1 ]] || die "check --fix crashed"; crashed; }
edit() { python3 -I -c "import sys; p,a,b=sys.argv[1:4]; t=open(p).read(); assert t.count(a)>=1, a; open(p,'w').write(t.replace(a,b,1))" "$@" || die "edit $1"; }
item_edit() { # DOC UUID: append text to the item's Statement
  python3 -I - "$1" "$2" <<'EOF' || die "item_edit $2"
import re, sys
p, u = sys.argv[1:3]; t = open(p).read()
m = re.search(rf'(?ms)(- ID: <a name="{u}"></a>{u}\n- Statement: [^\n]*)', t)
assert m, u
open(p, "w").write(t.replace(m.group(1), m.group(1) + " (edited)", 1))
EOF
}
mvdoc() { # OLD NEW (bundle-relative): move a doc and rewrite every relative link in the bundle
  python3 -I - "$D" "$1" "$2" <<'EOF' || die "mvdoc $1"
import os, re, sys
from pathlib import Path
root, old, new = Path(sys.argv[1]), sys.argv[2], sys.argv[3]
LINK = re.compile(r"\]\(((?!https?:)[^)#\s]+\.md)(#[^)\s]*)?\)")
def fix(path_now, path_before, text):
    def sub(m):
        target = os.path.normpath(os.path.join(os.path.dirname(path_before), m.group(1)))
        target = new if target == old else target
        return "](" + os.path.relpath(target, os.path.dirname(path_now)) + (m.group(2) or "") + ")"
    return LINK.sub(sub, text)
(root / new).parent.mkdir(parents=True, exist_ok=True)
(root / old).rename(root / new)
for p in root.rglob("*.md"):
    r = p.relative_to(root).as_posix()
    before = old if r == new else r
    p.write_text(fix(r, before, p.read_text()))
EOF
}

rm -rf "$W" && mkdir -p "$W/.emberdeck" && cp -r "$SRC" "$D" || die copy
echo '{"approver": "parkrevil"}' > "$W/.emberdeck/config.json" || die config
CORS=http/security/cors.md; CR=http/conditional-request.md; RID=http/request-id.md; HTTP=http/http.md; PROJ=project.md

step "A1 fresh bundle: 4 docs without status"
ok "check reports exactly those 4" '[[ $($T check | grep -c ^ERROR) == 4 ]] && flag $CORS "no verified event" && flag $HTTP "no verified event" && flag $PROJ "no verified event" && flag http/security/security.md "no verified event"'
fix
ok "every doc draft" '[[ $($T list | grep -vc "^draft") == 0 ]]'
ok "a bundle of draft docs passes check (drafts do not block commits)" '$T check >/dev/null'

step "A2 owner approves all 6"
approve_all
ok "all 6 approved" '[[ $($T list | grep -c "^approved") == 6 ]]'
ok "each doc: one verified event, no status" '( for f in $(all); do [[ $(grep -c "by: human:parkrevil" $D/$f) == 1 && -z $(grep "^status:" $D/$f) ]] || exit 1; done )'

step "A3 agent edits one Statement in cors.md"
item_edit $D/$CORS c9e0c65a-5aca-4854-8541-3fef8f82cfd4
ok "only cors.md flagged, for content" 'flag $CORS "content changed" && [[ $($T check | grep -c ^ERROR) == 1 ]]'
fix
ok "cors.md draft, verified removed" '[[ $(state $CORS) == draft && -z $(grep "^verified:" $D/$CORS) ]]'
ok "status lists exactly 1 changed" '$T status $CORS | grep -q "unchanged 34, changed 1, new 0, removed 0"'
reset

step "A4 PRD-first: new requirement plus a gap bullet; owner approves; agent later deletes the bullet"
U=$(python3 -I -c 'import uuid; print(uuid.uuid4())') || die uuid
edit $D/$CORS '# Decisions
' "## Log rejected origins

- ID: <a name=\"$U\"></a>$U
- Statement: When a request is rejected, the middleware MUST report the rejection reason to the application logger.
- Rationale: Operators need to see misconfigured clients.

# Decisions
"
edit $D/$CORS '# Open issues

' "# Open issues

- Not built yet. Affects: [$U](#$U)
"
ok "status: 1 new" '$T status $CORS | grep -q "changed 0, new 1"'
yes y | $T approve $CORS >/dev/null || die "approve cors"
ok "approved" '[[ $(state $CORS) == approved ]]'
edit $D/$CORS "- Not built yet. Affects: [$U](#$U)
" ""
ok "deleting the gap bullet keeps approval" '[[ $(state $CORS) == approved ]]'

step "A5 every open issue resolved: the whole Open issues section, heading included, removed (review-codex v2 #3)"
python3 -I -c "import re,sys; p=sys.argv[1]; t=open(p).read(); t2=re.sub(r'(?ms)^# Open issues\n.*?(?=^\[\^|\Z)', '', t); assert t2!=t and '# Open issues' not in t2; open(p,'w').write(t2)" $D/$CORS || die "remove section"
ok "still approved" '[[ $(state $CORS) == approved ]]'

step "A6 a cors item referenced only from project.md Open issues changes (review-claude v2 F1)"
item_edit $D/$CORS dd4949db-eaf1-4324-b3e0-11a65709f453
ok "cors.md flagged" 'flag $CORS "content changed"'
ok "project.md not flagged" 'nflag $PROJ'
reset

step "A7 project decision 358c589f changes"
edit $D/$PROJ 'Factories throw on invalid options;' 'Factories return a Result on invalid options;'
ok "project.md flagged for content" 'flag $PROJ "content changed"'
ok "cors, conditional-request, request-id each flagged for 358c589f" '( for f in $CORS $CR $RID; do flag $f "referenced item changed since approval: 358c589f" || exit 1; done )'
ok "http.md and security.md not flagged" 'nflag $HTTP && nflag http/security/security.md'
reset

step "A8 term definition changes in http.md (accepted limit)"
edit $D/$HTTP 'a response on which `send()` was called' 'a response on which `send()` or `end()` was called'
ok "http.md flagged" 'flag $HTTP "content changed"'
ok "cors.md, which uses the term without a reference, not flagged" 'nflag $CORS'
reset

step "A9 prose link retargeted, label unchanged"
edit $D/$HTTP '](conditional-request.md)' '](request-id.md)'
ok "http.md flagged" 'flag $HTTP "content changed"'
edit $D/$HTTP '](request-id.md)' '](conditional-request.md)'
ok "reverting the link restores approval" '[[ $(state $HTTP) == approved ]]'

step "A10 example text edited inside four kinds of fenced block that contain a line '# Open issues' (review-codex v2 #4, v3 §2)"
for kind in backtick tilde indented four-backtick; do
  case $kind in
    backtick)      OPEN='```text';  CLOSE='```' ;;
    tilde)         OPEN='~~~text';  CLOSE='~~~' ;;
    indented)      OPEN='   ```text'; CLOSE='   ```' ;;
    four-backtick) OPEN='````text
```'; CLOSE='```
````' ;;
  esac
  edit $D/$CR '# Examples
' "# Examples

## Fence $kind

$OPEN
# Open issues
Original $kind text.
$CLOSE
"
  reset
  edit $D/$CR "Original $kind text." "Edited $kind text."
  ok "$kind fence: conditional-request.md flagged" 'flag $CR "content changed"'
  reset
done

step "A11 approved doc copied"
cp $D/$HTTP $D/http/http-copy.md || die copy
ok "copy flagged: no record for its path" 'flag http/http-copy.md "verified event has no matching approval record"'
rm $D/http/http-copy.md || die rm

step "A12 request-id.md moved to http/ids/ with every link rewritten"
mvdoc $RID http/ids/request-id.md; RID=http/ids/request-id.md
ok "moved doc must be approved again" 'flag $RID "verified event has no matching approval record"'
ok "http.md flagged through its prose link to request-id (accepted cost)" 'flag $HTTP "content changed"'
ok "no other doc flagged (UUID links normalized)" '[[ $($T check | grep -c ^ERROR) == 2 ]]'
reset

step "A13 conditional-request.md moved; http.md has a prose link to it (accepted cost)"
mvdoc $CR http/cr/conditional-request.md; CR=http/cr/conditional-request.md
ok "moved doc must be approved again" 'flag $CR "verified event has no matching approval record"'
ok "http.md flagged through its prose link" 'flag $HTTP "content changed"'
ok "no other doc flagged" '[[ $($T check | grep -c ^ERROR) == 2 ]]'
reset

step "A14 move plus edit in one step"
mvdoc http/security/security.md http/sec/security.md
edit $D/http/sec/security.md '# Purpose
' '# Purpose

Edited while moving.
'
ok "moved doc must be approved again" 'flag http/sec/security.md "verified event has no matching approval record"'
mvdoc http/sec/security.md http/security/security.md
edit $D/http/security/security.md '
Edited while moving.
' ''
reset

step "A15 item moved from cors.md to http.md"
python3 -I - $D/$CORS $D/$HTTP <<'EOF' || die "move item"
import re, sys
a, b = sys.argv[1:3]; ta, tb = open(a).read(), open(b).read()
m = re.search(r"(?ms)^## Write headers without clobbering Vary\n.*?(?=^## |^# )", ta)
blk = m.group(0); ta = ta.replace(blk, "", 1); tb = tb.replace("# Decisions\n\n", "# Requirements\n\n" + blk + "# Decisions\n\n", 1) if "# Requirements" not in tb else tb.replace("# Requirements\n\n", "# Requirements\n\n" + blk, 1)
open(a, "w").write(ta); open(b, "w").write(tb)
EOF
ok "both docs flagged" 'flag $CORS "content changed" && flag $HTTP "content changed"'
ok "cors status: removed 1; http status: new 1" '$T status $CORS | grep -q "removed 1" && $T status $HTTP | grep -q "new 1"'
reset

step "A16 item moved between sections of one doc, text unchanged"
python3 -I - $D/$CORS <<'EOF' || die "move section"
import re, sys
p = sys.argv[1]; t = open(p).read()
m = re.search(r"(?ms)^## Rejected requests are not blocked\n.*?(?=^## |^# )", t)
blk = m.group(0); t = t.replace(blk, "", 1).replace("# Requirements\n\n", "# Requirements\n\n" + blk, 1)
open(p, "w").write(t)
EOF
ok "status shows that item changed" '$T status $CORS | grep -q "changed   c95f085d"'
reset

step "A17 cors.md references a request-id item from its content; request-id is deprecated (review-codex v2 #1)"
RU=$(grep -o 'name="[0-9a-f-]*"' $D/$RID | head -1 | cut -d'"' -f2); [[ -n $RU ]] || die "no request-id item"
edit $D/$CORS '- Rationale: A preflight must be answered' "- Rationale: See also [$RU](../ids/request-id.md#$RU). A preflight must be answered"
reset
$T deprecate $RID >/dev/null || die deprecate
ok "request-id deprecated, verified removed" '[[ $(state $RID) == deprecated && -z $(grep "^verified:" $D/$RID) ]]'
ok "cors.md flagged for the deprecated reference" 'flag $CORS "references an item in a deprecated document"'
ok "project.md, which mentions request-id only in Open issues, not flagged" 'nflag $PROJ'
fix
ok "approve refuses cors.md while the reference stays" '! (yes y | $T approve $CORS >/dev/null)'
ok "approve refuses the deprecated doc" '! (yes y | $T approve $RID >/dev/null)'
edit $D/$CORS "See also [$RU](../ids/request-id.md#$RU). " ""
yes y | $T approve $CORS >/dev/null || die "approve cors"
ok "approved once the reference is gone" '[[ $(state $CORS) == approved ]]'

step "A18 verified event hand-written into a deprecated doc"
edit $D/$RID 'status: deprecated' 'status: deprecated
verified:
  - { by: human:parkrevil, at: "2026-11-08T00:00:00Z" }'
ok "flagged" 'flag $RID "status deprecated with a verified event"'
fix
ok "--fix keeps it deprecated and removes verified" '[[ $(state $RID) == deprecated && -z $(grep "^verified:" $D/$RID) ]]'

step "A19 second approver"
echo '{"approver": "alice"}' > "$W/.emberdeck/config.json" || die config
item_edit $D/$CORS c9e0c65a-5aca-4854-8541-3fef8f82cfd4
fix; yes y | $T approve $CORS >/dev/null || die "approve cors"
ok "exactly one event, by alice; check clean" '[[ $(grep -c "by: human:" $D/$CORS) == 1 ]] && grep -q "human:alice" $D/$CORS && $T check >/dev/null'
echo '{"approver": "parkrevil"}' > "$W/.emberdeck/config.json" || die config

step "A20 agent hand-writes a verified event into a draft doc"
item_edit $D/$CORS c9e0c65a-5aca-4854-8541-3fef8f82cfd4
fix
python3 -I -c "import sys; p=sys.argv[1]; t=open(p).read().replace('status: draft\n','verified:\n  - { by: human:parkrevil, at: \"2026-11-08T00:00:00Z\" }\n',1); open(p,'w').write(t)" $D/$CORS || die "forge verified"
ok "flagged" 'flag $CORS "verified event has no matching approval record"'
reset

step "A21 approval record lost"
mv $W/.emberdeck/approvals.json $W/.emberdeck/approvals.bak || die mv
ok "each of the 5 approved docs flagged" '( for f in $(all); do flag $f "verified event has no matching approval record" || exit 1; done && [[ $(all | wc -l) == 5 ]] )'
mv $W/.emberdeck/approvals.bak $W/.emberdeck/approvals.json || die mv

crashed
echo; echo "RESULT: $PASS passed, $FAIL failed"
exit $(( FAIL > 0 ))
