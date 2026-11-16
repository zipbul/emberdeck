set minimum-version := '1.59.0'
set shell := ["bash", "-euo", "pipefail", "-c"]

check:
    #!/usr/bin/env bash
    set -euo pipefail
    tree="$(just tree)"
    just fast
    cargo mutants
    printf '%s\n' "$tree" > target/check-passed

fast:
    ast-grep test --skip-snapshot-tests
    ast-grep scan --no-ignore hidden --no-ignore dot --no-ignore vcs --no-ignore global --no-ignore parent --globs '!.git/**' --globs '!target/**' --globs '!mutants.out*/**' --globs '!research/**' --globs '!tests/fixtures/**' .
    cargo fmt --check
    cargo clippy --all-targets --all-features --locked
    INSTA_UPDATE=no cargo llvm-cov nextest --all-features --locked --fail-under-lines 90 --fail-under-file-lines 90
    cargo deny --locked check --deny warnings
    typos

check-changed:
    #!/usr/bin/env bash
    set -euo pipefail
    tree="$(just tree)"
    last="$(cat target/check-passed 2>/dev/null || true)"
    if [ "$tree" = "$last" ]; then
        exit 0
    fi
    if [ -z "$last" ] || ! git cat-file -e "$last^{tree}" 2>/dev/null; then
        just check
        exit 0
    fi
    changed="$(git diff --name-only "$last" "$tree" -- . ':(exclude)research')"
    if [ -z "$changed" ]; then
        :
    elif grep -qvE '^[^/]+\.md$' <<< "$changed"; then
        just fast
        git diff "$last" "$tree" -- src > target/check.diff
        if [ -s target/check.diff ]; then
            cargo mutants --in-diff target/check.diff
        fi
    else
        typos
    fi
    printf '%s\n' "$tree" > target/check-passed

[private]
tree:
    #!/usr/bin/env bash
    set -euo pipefail
    index="$(mktemp)"
    trap 'rm -f "$index"' EXIT
    cp "$(git rev-parse --git-path index)" "$index"
    GIT_INDEX_FILE="$index" git add --all
    GIT_INDEX_FILE="$index" git write-tree

setup:
    cargo install --locked cargo-nextest@0.9.151 cargo-llvm-cov@0.9.1 cargo-deny@0.20.2 cargo-mutants@27.1.0 typos-cli@1.52.2 ast-grep@0.51.2 just@1.59.0
    git config core.hooksPath .githooks
