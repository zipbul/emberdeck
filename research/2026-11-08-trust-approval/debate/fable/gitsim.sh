#!/usr/bin/env bash
# Real git: what a merge does to the record (one JSON file) and to tool-written frontmatter.
set -u
W="$1"; rm -rf "$W"; mkdir -p "$W"; cd "$W"
git init -q -b main . && git config user.email a@b && git config user.name sim
cp -r "$2"/* . ; cp -r "$2"/.emberdeck . ; git add -A; git commit -qm base
echo "== A: record conflict when two branches each confirm a different document"
git checkout -q -b a; python3 -I "$3" confirm docs/refund/refund-payment.md; git add -A; git commit -qm "confirm payment"
git checkout -q main; git checkout -q -b b; python3 -I "$3" confirm docs/refund/notices.md; git add -A; git commit -qm "confirm notices"
git merge a >/dev/null 2>&1; echo "merge exit=$?"; git status --short | head -5; git diff --name-only --diff-filter=U; git merge --abort
echo "== B: branch c edits a body line; branch a (already confirmed) merges in"
git checkout -q main; git checkout -q -b c; sed -i 's/within 14 working days/within 10 working days/' docs/refund/refund-payment.md; git commit -qam "edit"
git merge a >/dev/null 2>&1; echo "merge exit=$?"; sed -n 1,8p docs/refund/refund-payment.md; grep -n "working days" docs/refund/refund-payment.md
python3 -I "$3" status docs/refund/refund-payment.md
