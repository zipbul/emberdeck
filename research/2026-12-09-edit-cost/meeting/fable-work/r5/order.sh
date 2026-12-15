#!/usr/bin/env bash
# Black-box overlap measurement of emberdeck exit statuses (two failure conditions in one confirm).
set -u
S=/home/revil/.claude/jobs/7fbd229b/tmp/r5/order
SRC=/home/revil/.claude/jobs/7fbd229b/tmp/r4-fable
B=$S/base
ACTOR=claude-code/claude-opus-5-5
F=src/hash.rs
D=docs/project.md
D2=docs/trust/confirmation.md
RES=$S/results
OUT=$S/results.tsv

if [ ! -d "$B" ]; then
  mkdir -p "$S"
  rsync -a --exclude .git --exclude target "$SRC/" "$B/"
  (cd "$B" && git init -q)
fi
rm -rf "$RES"; mkdir -p "$RES"; : > "$OUT"

fresh() { [ -e "$S/$1" ] && chmod -R u+rwX "$S/$1"; rm -rf "${S:?}/$1"; cp -a "$B" "$S/$1"; }
tok() { (cd "$S/$1" && emberdeck status "$2" --bundle docs 2>/dev/null | head -1 | sed -n 's/.*"token":"\([0-9a-f]*\)".*/\1/p'); }
wrong() { local t=$1; if [ "${t:0:1}" = "0" ]; then echo "1${t:1}"; else echo "0${t:1}"; fi; }

run() {
  local name=$1 dir=$2; shift 2
  (cd "$S/$dir" && "$@" >"$RES/$name.out" 2>"$RES/$name.err"; echo $? >"$RES/$name.exit")
  printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$name" "$S/$dir" "$(cat "$RES/$name.exit")" "$(head -1 "$RES/$name.err")" "$(head -1 "$RES/$name.out")" "$*" >> "$OUT"
}

bad_config()      { printf '{' > "$S/$1/docs/.emberdeck/config.json"; }
unreadable_root() { echo x > "$S/$1/scratch-unreadable.txt"; chmod 000 "$S/$1/scratch-unreadable.txt"; if cat "$S/$1/scratch-unreadable.txt" >/dev/null 2>&1; then echo "$1: readable despite chmod 000" >> "$S/notes.txt"; fi; }
unreadable_dir()  { mkdir "$S/$1/scratch-unreadable-dir"; echo x > "$S/$1/scratch-unreadable-dir/a.rs"; chmod 000 "$S/$1/scratch-unreadable-dir"; if ls "$S/$1/scratch-unreadable-dir" >/dev/null 2>&1; then echo "$1: dir listable despite chmod 000" >> "$S/notes.txt"; fi; }
unreadable_src()  { echo 'fn x() {}' > "$S/$1/src/scratch_unreadable.rs"; chmod 000 "$S/$1/src/scratch_unreadable.rs"; if cat "$S/$1/src/scratch_unreadable.rs" >/dev/null 2>&1; then echo "$1: src file readable despite chmod 000" >> "$S/notes.txt"; fi; }
link_record()     { mv "$S/$1/docs/.emberdeck/record" "$S/$1/docs/.emberdeck/record-real"; ln -s record-real "$S/$1/docs/.emberdeck/record"; }
link_emberdeck()  { mv "$S/$1/docs/.emberdeck" "$S/$1/docs/.emberdeck-real"; ln -s .emberdeck-real "$S/$1/docs/.emberdeck"; }
link_record_sub() { mv "$S/$1/docs/.emberdeck/record/trust" "$S/$1/docs/.emberdeck/record/trust-real"; ln -s trust-real "$S/$1/docs/.emberdeck/record/trust"; }
link_code_sub()   { mv "$S/$1/docs/.emberdeck/code/src" "$S/$1/docs/.emberdeck/code/src-real"; ln -s src-real "$S/$1/docs/.emberdeck/code/src"; }
link_lock()       { touch "$S/$1/lock-target"; ln -s ../../lock-target "$S/$1/docs/.emberdeck/lock"; }

triple() {
  local p=$1 path=$2 cond=$3 t w
  t=$(tok base "$path"); w=$(wrong "$t")
  echo "$p token=$t wrong=$w" >> "$S/notes.txt"
  fresh "$p-a"; run "$p-a" "$p-a" emberdeck confirm "$path" --if-match "$w" --by "$ACTOR" --bundle docs
  fresh "$p-b"; $cond "$p-b"; run "$p-b" "$p-b" emberdeck confirm "$path" --if-match "$t" --by "$ACTOR" --bundle docs
  fresh "$p-c"; $cond "$p-c"; run "$p-c" "$p-c" emberdeck confirm "$path" --if-match "$w" --by "$ACTOR" --bundle docs
}

: > "$S/notes.txt"
run base-status base emberdeck status --bundle docs
run base-check base emberdeck check --bundle docs
run base-status-F base emberdeck status "$F" --bundle docs
run base-status-D base emberdeck status "$D" --bundle docs

triple P1 "$F" bad_config
triple P2file "$F" unreadable_root
triple P2dir "$F" unreadable_dir
triple P2src "$F" unreadable_src
fresh P2scan; unreadable_root P2scan; run P2scan-status P2scan emberdeck status --bundle docs
triple P3record "$D" link_record
triple P3emberdeck "$D" link_emberdeck
triple P3recsub "$D2" link_record_sub

T=$(tok base "$D")
fresh P4i;   run P4i P4i emberdeck confirm docs/index.md --if-match "$T" --by "$ACTOR" --bundle docs
fresh P4ii;  run P4ii P4ii emberdeck confirm docs/no-such-document.md --if-match "$T" --by "$ACTOR" --bundle docs
fresh P4iib; run P4iib P4iib emberdeck confirm src/no_such_file.rs --if-match "$T" --by "$ACTOR" --bundle docs
fresh P4iii; run P4iii P4iii emberdeck confirm README.md --if-match "$T" --by "$ACTOR" --bundle docs
fresh P4iv;  run P4iv P4iv emberdeck confirm Cargo.toml --if-match "$T" --by "$ACTOR" --bundle docs

triple X1 "$D" bad_config
triple X2 "$F" link_lock
triple X3codesub "$F" link_code_sub

# X3 follow-up: a symlinked docs/.emberdeck/code/src changes the file's current token, so take the token in the conditioned copy
fresh X3t; link_code_sub X3t; run X3t-status X3t emberdeck status "$F" --bundle docs
T3=$(tok X3t "$F"); echo "X3t token=$T3" >> "$S/notes.txt"
fresh X3codesub-b2; link_code_sub X3codesub-b2; run X3codesub-b2 X3codesub-b2 emberdeck confirm "$F" --if-match "$T3" --by "$ACTOR" --bundle docs
command -v emberdeck >> "$S/notes.txt"; emberdeck --version >> "$S/notes.txt"

chmod -R u+rwX "$S"
