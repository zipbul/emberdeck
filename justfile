set minimum-version := '1.59.0'
set shell := ["bash", "-euo", "pipefail", "-c"]

check:
    ast-grep test --skip-snapshot-tests
    ast-grep scan --no-ignore hidden --no-ignore dot --no-ignore vcs --no-ignore global --no-ignore parent --globs '!.git/**' --globs '!target/**' --globs '!mutants.out*/**' --globs '!research/**' --globs '!tests/fixtures/**' .
    cargo fmt --check
    cargo clippy --all-targets --all-features --locked
    INSTA_UPDATE=no cargo llvm-cov nextest --all-features --locked --fail-under-lines 90 --fail-under-file-lines 90
    cargo deny --locked check --deny warnings
    typos
    cargo mutants

check-changed:
    #!/usr/bin/env bash
    set -euo pipefail
    index="$(mktemp)"
    trap 'rm -f "$index"' EXIT
    cp "$(git rev-parse --git-path index)" "$index"
    GIT_INDEX_FILE="$index" git add --all
    tree="$(GIT_INDEX_FILE="$index" git write-tree)"
    stamp=target/check-passed
    if [ -f "$stamp" ] && [ "$(cat "$stamp")" = "$tree" ]; then
        exit 0
    fi
    just check
    mkdir -p target
    printf '%s\n' "$tree" > "$stamp"

setup:
    cargo install --locked cargo-nextest@0.9.151 cargo-llvm-cov@0.9.1 cargo-deny@0.20.2 cargo-mutants@27.1.0 typos-cli@1.52.2 ast-grep@0.51.2 just@1.59.0
    git config core.hooksPath .githooks
