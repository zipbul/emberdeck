set minimum-version := '1.59.0'
set shell := ["bash", "-euo", "pipefail", "-c"]

check:
    just fast
    just mutants HEAD

mutants base:
    #!/usr/bin/env bash
    set -euo pipefail
    diff="$(mktemp)"
    trap 'rm -f "$diff"' EXIT
    git diff "$(git merge-base '{{base}}' HEAD)" > "$diff"
    while IFS= read -r -d '' file; do
        git diff --no-index /dev/null "$file" >> "$diff" || [ "$?" -eq 1 ]
    done < <(git ls-files --others --exclude-standard -z)
    cargo mutants --in-diff "$diff"

fast:
    just lint
    cargo llvm-cov nextest --all-features --locked --fail-under-lines 90 --fail-under-file-lines 90
    cargo deny --locked check --deny warnings

lint:
    ast-grep test --skip-snapshot-tests
    ast-grep scan --no-ignore hidden --no-ignore dot --no-ignore vcs --no-ignore global --no-ignore parent --globs '!.git/**' --globs '!target/**' --globs '!mutants.out*/**' --globs '!node_modules/**' --globs '!research/**' --globs '!tests/fixtures/**' .
    cargo fmt --check
    cargo clippy --all-targets --all-features --locked
    typos

test:
    cargo nextest run --all-features --locked

setup:
    cargo install --locked cargo-nextest@0.9.151 cargo-llvm-cov@0.9.1 cargo-deny@0.20.2 cargo-mutants@27.1.0 typos-cli@1.52.2 ast-grep@0.51.2 just@1.59.0 cargo-dist@0.34.0
    bun install --frozen-lockfile --ignore-scripts
    git config core.hooksPath .githooks
