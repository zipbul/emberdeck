#!/usr/bin/env bash
set -u
W="$1"; rm -rf "$W"; mkdir -p "$W"; cd "$W"
run() { # $1 layout name, $2..: docs confirmed on branch a, then '--', docs on branch b
  local name="$1"; shift; rm -rf "$name"; mkdir "$name"; cd "$name"; git init -q -b main .; git config user.email a@b; git config user.name s
  mkdir -p .emberdeck/record; echo '{"entries": {}}' > .emberdeck/record.json; python3 -I "$HELP" seed "$name"; git add -A; git commit -qm base
  git checkout -q -b a; while [ "$1" != "--" ]; do python3 -I "$HELP" confirm "$name" "$1" A; shift; done; shift; git add -A; git commit -qm a
  git checkout -q main; git checkout -q -b b; for d in "$@"; do python3 -I "$HELP" confirm "$name" "$d" B; done; git add -A; git commit -qm b
  git merge a >/dev/null 2>&1; echo "$name: a=[${A_DOCS}] b=[$*] merge exit=$? conflicted: $(git diff --name-only --diff-filter=U | tr '\n' ' ')"; cd ..
}
export HELP="$2"
A_DOCS="refund-payment"; run one-file-adjacent docs/refund/refund-payment.md -- docs/refund/refund.md
A_DOCS="a/x";            run one-file-apart docs/a/x.md -- docs/z/y.md
A_DOCS="refund-payment"; run one-file-same docs/refund/refund-payment.md -- docs/refund/refund-payment.md
A_DOCS="refund-payment"; run per-doc-different docs/refund/refund-payment.md -- docs/refund/refund.md
A_DOCS="refund-payment"; run per-doc-same docs/refund/refund-payment.md -- docs/refund/refund-payment.md
