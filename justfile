set minimum-version := '1.59.0'
set shell := ["bash", "-euo", "pipefail", "-c"]

mutants base *args:
    #!/usr/bin/env bash
    set -euo pipefail
    diff="$(mktemp)"
    trap 'rm -f "$diff"' EXIT
    git diff --no-ext-diff --no-color --src-prefix=a/ --dst-prefix=b/ "$(git merge-base '{{base}}' HEAD)" > "$diff"
    while IFS= read -r -d '' file; do
        git diff --no-ext-diff --no-color --src-prefix=a/ --dst-prefix=b/ --no-index /dev/null "$file" >> "$diff" || [ "$?" -eq 1 ]
    done < <(git ls-files --others --exclude-standard -z)
    cargo mutants --in-diff "$diff" {{args}}

fast:
    just lint
    just workflows
    just coverage
    cargo deny --locked check --deny warnings
    bun audit
    cargo run --locked -- check --strict --bundle docs

lint:
    ast-grep test --skip-snapshot-tests
    ast-grep scan --no-ignore hidden --no-ignore dot --no-ignore vcs --no-ignore global --no-ignore parent --globs '!.git/**' --globs '!target/**' --globs '!mutants.out*/**' --globs '!node_modules/**' --globs '!research/**' --globs '!tests/fixtures/**' .
    cargo fmt --check
    cargo clippy --all-targets --all-features --locked
    typos

test:
    cargo nextest run --all-features --locked

coverage:
    cargo llvm-cov nextest --all-features --locked --fail-under-lines 90 --fail-under-file-lines 90

workflows:
    docker run --rm -v "$PWD":/repo --workdir /repo rhysd/actionlint:1.7.12@sha256:b1934ee5f1c509618f2508e6eb47ee0d3520686341fec936f3b79331f9315667 -color
    just zizmor --offline
    just pins
    dist plan > /dev/null

zizmor *args:
    zizmor --min-severity informational {{args}} .

pins:
    #!/usr/bin/env bash
    set -euo pipefail
    status=0
    while IFS='"' read -r _ action _ sha _; do
        found="$( (grep -rhoE "uses: $action@[0-9a-f]{40}" .github/workflows --exclude=release.yml || true) | sed 's/.*@//' | sort -u)"
        if [ -n "$found" ] && [ "$found" != "$sha" ]; then
            echo "error: dist-workspace.toml pins $action at $sha, other workflows at $found" >&2
            status=1
        fi
    done < <(awk '/^\[dist\.github-action-commits\]/ { s = 1; next } /^\[/ { s = 0 } s && /^"/' dist-workspace.toml)
    installed="$(grep -oE 'actions/checkout@[0-9a-f]{40}' src/install.rs | sed 's/.*@//')"
    workflow="$( (grep -rhoE 'uses: actions/checkout@[0-9a-f]{40}' .github/workflows --exclude=release.yml || true) | sed 's/.*@//' | sort -u)"
    if [ "$installed" != "$workflow" ]; then
        echo "error: src/install.rs pins actions/checkout at $installed, the workflows at $workflow" >&2
        status=1
    fi
    exit "$status"

setup:
    cargo install --locked cargo-nextest@0.9.151 cargo-llvm-cov@0.9.1 cargo-deny@0.20.2 cargo-mutants@27.1.0 typos-cli@1.52.2 zizmor@1.33.1 ast-grep@0.51.2 just@1.59.0 cargo-dist@0.34.0
    bun install --frozen-lockfile --ignore-scripts
    just install-act
    just act-image
    git config core.hooksPath .githooks

act-image:
    tar -c rust-toolchain.toml .github/act/Dockerfile | docker build --quiet --file .github/act/Dockerfile --tag emberdeck-act:local -

act-pr *args: act-image
    #!/usr/bin/env bash
    set -euo pipefail
    just workflows
    work="$(mktemp -d)"
    trap 'rm -rf "$work"' EXIT
    mkdir "$work/workflows"
    cp .github/workflows/ci.yml .github/workflows/commitlint.yml "$work/workflows/"
    if ! gh pr view --json number,title,body > "$work/pr.json" 2> "$work/gh.err"; then
        if ! grep -q '^no pull requests found' "$work/gh.err"; then
            cat "$work/gh.err" >&2
            exit 1
        fi
        NUMBER="$(gh api 'repos/{owner}/{repo}/issues?state=all&per_page=1' --jq '.[0].number + 1')"
        TITLE="$(git log -1 --format=%s)"
        BODY="$(git log -1 --format=%b)"
        export NUMBER TITLE BODY
        bun -e 'const e = process.env; console.log(JSON.stringify({number: Number(e.NUMBER), title: e.TITLE, body: e.BODY}))' > "$work/pr.json"
    fi
    BASE="$(git merge-base origin/main HEAD)"
    HEAD_SHA="$(git rev-parse HEAD)"
    HEAD_REF="$(git branch --show-current)"
    PR="$work/pr.json"
    export BASE HEAD_SHA HEAD_REF PR
    bun -e 'const e = process.env; const pr = JSON.parse(require("fs").readFileSync(e.PR, "utf8")); console.log(JSON.stringify({pull_request: {number: pr.number, title: pr.title, body: pr.body, user: {login: "local"}, base: {ref: "main", sha: e.BASE}, head: {ref: e.HEAD_REF, sha: e.HEAD_SHA}}}))' > "$work/event.json"
    act pull_request --workflows "$work/workflows" --eventpath "$work/event.json" --artifact-server-path "$work/artifacts" \
        --matrix os:ubuntu-24.04 --secret GITHUB_TOKEN= --container-daemon-socket - {{args}} 2>&1 | tee "$work/act.log"
    if grep -q 'Skipping unsupported platform' "$work/act.log"; then
        echo "error: act skipped a job; map its runner in .actrc" >&2
        exit 1
    fi

install-act:
    #!/usr/bin/env bash
    set -euo pipefail
    version=0.2.99
    case "$(uname -s)-$(uname -m)" in
        Linux-x86_64) asset=act_Linux_x86_64.tar.gz ;;
        Linux-aarch64) asset=act_Linux_arm64.tar.gz ;;
        Darwin-x86_64) asset=act_Darwin_x86_64.tar.gz ;;
        Darwin-arm64) asset=act_Darwin_arm64.tar.gz ;;
        *) echo "error: act has no release for $(uname -s) $(uname -m)" >&2; exit 1 ;;
    esac
    dir="$(mktemp -d)"
    trap 'rm -rf "$dir"' EXIT
    url="https://github.com/nektos/act/releases/download/v$version"
    curl -fsSL --proto '=https' --tlsv1.2 -o "$dir/$asset" "$url/$asset"
    curl -fsSL --proto '=https' --tlsv1.2 -o "$dir/checksums.txt" "$url/checksums.txt"
    grep " $asset$" "$dir/checksums.txt" > "$dir/expected.txt"
    if command -v sha256sum > /dev/null; then
        (cd "$dir" && sha256sum --check --strict expected.txt)
    else
        (cd "$dir" && shasum -a 256 --check --strict expected.txt)
    fi
    tar -xzf "$dir/$asset" -C "$dir" act
    install -m 0755 "$dir/act" "${CARGO_HOME:-$HOME/.cargo}/bin/act"
