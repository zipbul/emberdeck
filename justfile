set minimum-version := '1.59.0'
set shell := ["bash", "-euo", "pipefail", "-c"]

check:
    just fast
    cargo mutants

fast:
    just lint
    INSTA_UPDATE=no cargo llvm-cov nextest --all-features --locked --fail-under-lines 90 --fail-under-file-lines 90
    cargo deny --locked check --deny warnings

lint:
    ast-grep test --skip-snapshot-tests
    ast-grep scan --no-ignore hidden --no-ignore dot --no-ignore vcs --no-ignore global --no-ignore parent --globs '!.git/**' --globs '!target/**' --globs '!mutants.out*/**' --globs '!node_modules/**' --globs '!research/**' --globs '!tests/fixtures/**' .
    cargo fmt --check
    cargo clippy --all-targets --all-features --locked
    typos

test:
    INSTA_UPDATE=no cargo nextest run --all-features --locked

setup:
    cargo install --locked cargo-nextest@0.9.151 cargo-llvm-cov@0.9.1 cargo-deny@0.20.2 cargo-mutants@27.1.0 typos-cli@1.52.2 ast-grep@0.51.2 just@1.59.0 cargo-dist@0.34.0
    npm ci --ignore-scripts
    git config core.hooksPath .githooks
