# CI/CD plan v2, 2026-12-14

Supersedes plan.md where they differ. The owner, 2026-12-14: official, recommended, conventional practice only, no
guessing; simple and strict. Release is always manual: work is merged to main continuously and released only when the
owner chooses. Sources: sources-github.md, sources-dist.md, sources-release-plz.md, sources-mutants.md. Owner decisions
binding CI: ENGINEERING.md (D6, D14, D15), research/2026-11-27-release/record.md (decisions 1-13). Nothing applied yet.

## Release flow
1. Local: commit; pre-push refuses uncommitted tracked changes, then runs `just act-pr` when CI or build files
   changed, else `just fast`.
2. Pull request: required checks fast, emberdeck, changed (mutants in-diff), commitlint; Release/plan runs
   `dist plan` only. A new push cancels the superseded run.
3. Squash merge to main. release-plz release-pr opens or updates the one release PR only when a packaged file changed
   (step 10); release-plz release tags nothing while the version is tagged.
4. Release, when the owner chooses: merge the release PR. release-plz release tags vX.Y.Z with the app token; the tag
   starts Release (dist): plan, build on 4 targets, host (GitHub Release), announce.
   Manual release is release-plz's own model: nothing is released until the release PR is merged. Running release-pr
   from workflow_dispatch is not documented by release-plz and is not used.
5. Weekly and on dispatch: every mutant, in 10 shards. Not tied to a release.

## Steps (one pull request each; step 10 last)

1. Bundle check from source (plan.md P1). ci.yml gets job `emberdeck`: `cargo run --locked -- check --strict --bundle
   docs`; .github/workflows/emberdeck.yml removed; justfile act-pr stops copying it; ENGINEERING.md records that this
   repository does not use the workflow `emberdeck install` writes and that an agent answers no to adding it. Source:
   rust-clippy tests/dogfood.rs.
2. Cancel superseded runs (plan.md P3): ci.yml, commitlint.yml `concurrency: group: ${{ github.workflow }}-${{
   github.ref }}, cancel-in-progress: true`; mutants.yml the same group with `cancel-in-progress: ${{ github.event_name
   == 'pull_request' }}`. Source: GitHub "Control workflow concurrency".
3. ast-grep from its release: download the pinned release's linux x86_64 zip and check a SHA-256 pinned in ci.yml
   (decision 12's method for Bun), replacing `cargo install --locked ast-grep` (2 min 37 s per PR). ast-grep
   publishes no checksum file; the pinned hash is computed once from the release asset. Decision 10 amended.
4. Cache and colour: Swatinem/rust-cache (pinned by SHA) in ci fast, ci emberdeck and mutants changed; top-level env
   `CARGO_TERM_COLOR: always`. A pull request run restores the cache its own earlier runs saved and the default
   branch's. Sources: cargo-mutants examples/workflows/in-diff.yml; GitHub Rust guide.
5. Mutants (D6 unchanged: in-diff per PR and in `just check`, whole package weekly):
   - changed: `--in-place`, upload mutants.out with `if: always()`.
   - whole: schedule (weekly, as now) and workflow_dispatch; matrix shard 0-9, `fail-fast: false`, `--shard k/10
     --in-place`, baseline kept (no `--baseline=skip`, since no earlier job in that workflow runs the tests),
     upload mutants.out per shard; timeout per job below the 6 h limit.
   - `[profile.mutants]` inherits test, `debug = "none"`; `.cargo/mutants.toml` `profile = "mutants"`.
   - Not on push to main (cargo-mutants' own CI does that): main gets every merge, and in-diff per PR plus weekly
     whole is D6.
   Sources: sources-mutants.md.
6. Pin dist's actions (plan.md P4) with `[dist.github-action-commits]`, regenerate release.yml; then turn on the
   repository setting requiring full-length SHA pins. Source: GitHub "Secure use reference".
7. release-plz.yml (plan.md P5): release job checkout `persist-credentials: false`; both jobs
   `if: ${{ github.repository_owner == 'zipbul' }}`. Source: release-plz docs.
8. Hooks (D15 / decision 13 amended in ENGINEERING.md and the record):
   - pre-push: dirty check `git status --porcelain --untracked-files=no` (rust-lang/rust src/etc/pre-push.sh ignores
     untracked files); run `just act-pr` when CI or build files changed (its ci fast job runs `just fast`), else
     `just fast`; add dist-workspace.toml, release-plz.toml, .config/nextest.toml to the CI/build file list.
   - pre-commit removed: `just lint` runs in pre-push's `just fast` and in CI.
   - commit-msg removed: squash merges discard branch commit messages; the squash message (PR title and body) is
     checked by CI commitlint (decision 9.2).
9. Fix the missed mutant src/lib.rs:344:46 (`||` -> `&&` in open_reviews): a test of specified behaviour, or the
   behaviour specified first (ENGINEERING.md test rule 6).
10. Package only what determines the release (plan.md P2): Cargo.toml `include`. Source: release-plz FAQ "Release-plz
    opens a PR too often". Then the owner merges the release PR when they choose.

## Not done, with the reason
- Path filters on required checks: a skipped required check stays Pending (GitHub troubleshooting).
- merge_group: no merge queue.
- Dependabot for action pins: whether it can leave dist's generated release.yml alone is unverified; pins are updated
  by hand.

## Known limits
- release.yml runs dist's installer by `curl | sh` unchecked (against decision 12); dist offers no supported change.
- The ast-grep hash is trust on first download; no upstream checksum exists.
