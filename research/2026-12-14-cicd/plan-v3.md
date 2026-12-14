# CI/CD plan v3, 2026-12-14

Supersedes plan.md and plan-v2.md where they differ; takes the reviews review-v2-sol.md and review-v2-opus.md.
Sources: sources-github.md, sources-dist.md, sources-release-plz.md, sources-mutants.md. Nothing applied yet.

## Owner decisions, 2026-12-14
1. Release is always manual: work is merged to main continuously; a release happens only when the owner merges the
   release PR (release-plz `release_always = false`).
2. This repository checks its bundle with the code under review and does not use the workflow `emberdeck install`
   writes; an agent answers no when install offers it (amends decisions 6 and 11 where they assume it).
3. ast-grep is installed in CI from its release archive, checked against the SHA-256 digest GitHub records for the
   asset, pinned per architecture (amends decision 10).
4. pre-push runs `just act-pr` when CI or build files changed, else `just fast`; the pre-commit hook is removed
   (amends D15 and decision 13). The dirty-tree refusal, untracked files included, and the commit-msg hook stay.
5. The check `plan` (Release) is required beside fast, emberdeck, changed and commitlint.
Each is written into ENGINEERING.md or research/2026-11-27-release/record.md by the pull request that applies it.

## Flow
1. Local: commit (commit-msg: commitlint, typos). pre-push: refuses uncommitted or untracked files (local-only files
   go to `.git/info/exclude`, gitignore docs), then `just act-pr` if CI or build files changed, else `just fast`.
2. Pull request: required fast, emberdeck, changed, commitlint, plan. A new push cancels the superseded run.
3. Squash merge to main. release-plz release-pr opens or updates the release PR when a packaged file changed;
   release-plz release does nothing (release_always = false: it releases only on the merge of a release PR).
4. Release, when the owner chooses: after the release-pr run of the last merge has finished (release-plz config docs,
   squash race), merge the release PR; release tags vX.Y.Z with the app token; the tag starts Release (dist).
5. Weekly and on dispatch: every mutant in 10 shards; findings fixed in the next pull request.

## Steps, applied in one pull request (the owner, 2026-12-14: not split)
1. release-plz.toml `release_always = false`. Source: release-plz config docs, "The release_always field".
2. Bundle check from source: ci.yml job `emberdeck` runs `cargo run --locked -- check --strict --bundle docs`;
   emberdeck.yml removed; act-pr stops copying it; decision 2 recorded.
3. Concurrency: ci.yml, commitlint.yml `group: ${{ github.workflow }}-${{ github.ref }}`, `cancel-in-progress: true`;
   mutants.yml the same group, `cancel-in-progress: ${{ github.event_name == 'pull_request' }}` (a pending scheduled
   run can still be replaced by a newer one in the group; GitHub concurrency docs). Release (dist) and release-plz
   unchanged.
4. ast-grep 0.51.2 from `app-<arch>-unknown-linux-gnu.zip`, arch from `uname -m` (act runs the host arch):
   x86_64 sha256:40604c21c38d4c7581c56bdddeef277c56bf3c0113620aa96e78ae87e82366df,
   aarch64 sha256:c3ab2bd43959db28621dc1551c13ea5fe5db4c1fc7b18086dade6b65042c78d0 (GitHub release asset digest).
   Decision 3 recorded.
5. Mutants (D6 unchanged):
   - changed: `--in-place` passed from mutants.yml only (the local `just check` keeps the copy; cargo-mutants:
     in-place only in a disposable checkout); upload mutants.out `if: always()`.
   - whole: schedule (weekly) and workflow_dispatch; matrix shard 0-9, `fail-fast: false`, `--shard k/10 --in-place`,
     baseline kept; upload mutants.out per shard.
   - `[profile.mutants]` inherits test, `debug = "none"`; `.cargo/mutants.toml` `profile = "mutants"`.
   - act-pr passes `--artifact-server-path` under its temporary directory (act docs: the artifact server is not
     started otherwise).
   - upload-artifact pinned by SHA.
6. dist: `[dist.github-action-commits]` pins, regenerate release.yml; ruleset requires `plan` (decision 5); then the
   repository setting requiring full-length SHA pins.
7. release-plz.yml: release job `persist-credentials: false`; both jobs `if: ${{ github.repository_owner ==
   'zipbul' }}`.
8. Hooks: pre-push runs act-pr or fast, not both; .githooks/pre-commit removed; decision 4 recorded.
9. Dropped while applying: Dependabot's pull requests carry its own title and release-note body as the squash
   message, which commitlint.config.mjs rejects (a Conventional Commits title, printable ASCII only); action pins are
   updated by hand, dist's in dist-workspace.toml.
10. Missed mutants: all that the first sharded whole run reports (one known: src/lib.rs:344:46 `||` -> `&&` in
    open_reviews), each caught by a test of specified behaviour or specified first (ENGINEERING.md test rule 6).
11. Cargo.toml `include` (plan.md P2; the release-plz FAQ). .github/build-setup.yml is listed because dist reads it
    for the build, not src/install.rs (that reads the EMBERDECK_RELEASED variable it sets).

## Dropped
- rust-cache: no job saves a cache on main, so only reruns within one PR would gain; not worth a step.
- Ignoring untracked files in pre-push: commit 1663453 fixed checks running over uncommitted files.
- Removing commit-msg: commitlint's local-setup guide; act-pr checks commit messages only when CI files change.
- Adding dist-workspace.toml and release-plz.toml to act-pr's trigger list: no workflow act-pr runs reads them.
- Path filters on required checks, merge_group.

## Known limits
- release.yml runs dist's installer by `curl | sh` unchecked (decision 12); dist offers no way that keeps its
  generated, checked workflow (`allow-dirty = ["ci"]` gives up the check).
- release-plz/action downloads tools with cargo-binstall without a pinned hash (decision 12).
