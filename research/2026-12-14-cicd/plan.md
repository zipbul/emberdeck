# CI/CD optimisation plan, 2026-12-14

The owner, 2026-12-14: optimise CI/CD by standard, recommended, official practice and convention, no guessing, then
have the plan reviewed. Sources are in this directory: sources-github.md, sources-dist.md, sources-release-plz.md
(verbatim quotes with URLs). Owner decisions that bind CI are in ENGINEERING.md (D6, D15) and
research/2026-11-27-release/record.md (decisions 1-13). Nothing here is applied yet. Reviewed by Sol (review-sol.md) and Opus (review-opus.md); this version takes their
findings after checking them.

## Current state (verified 2026-12-14)

| Trigger | Workflow / job | Required |
|---|---|---|
| pull_request | ci/fast (`just fast`), mutants/changed (`just mutants <base>`), commitlint/commitlint (skipped for zipbul-ci[bot]), emberdeck/emberdeck (downloads the pinned release, runs `emberdeck check --strict --bundle docs`), Release/plan (`dist plan`; build-local-artifacts, build-global-artifacts, host, announce skipped), mutants/whole skipped | fast, changed, commitlint, emberdeck (ruleset 28343893) |
| merge_group | emberdeck only | merge queue is not enabled (ruleset rules: deletion, non_fast_forward, required_linear_history, pull_request, required_status_checks) |
| push to main | release-plz/release-pr (opens or force-pushes the release PR; on `prs_created`, runs `cargo run -- install --bundle docs` on it and pushes), release-plz/release (tags when the version has no tag) | - |
| push of a tag | Release (dist 0.34.0): plan, build on 4 targets, host (GitHub Release), announce | - |
| weekly / dispatch | mutants/whole | - |
| local hooks | pre-commit `just lint`; commit-msg commitlint + typos; pre-push: refuses a dirty tree, `just fast`, and `just act-pr` when CI or build files changed (D15) | - |

Repository: squash only, `delete_branch_on_merge: true` (the only remote branches are main, v2 and the open release
branch).

## Defects, each with its source

D1. The bundle check of this repository runs the previous release, not the code under review.
- `.github/workflows/emberdeck.yml:15-24` downloads the release pinned in the file. #34 changed the record format and
  was checked by 0.5.1; a fix is checked by the release that has the bug.
- After every release a second PR bumps the pin (#26 "switch the bundle to emberdeck 0.5.0", #28, #35, #39). `emberdeck install` from the source build that
  release-plz runs on the release PR leaves the workflow as it is, because a source build is not marked released
  (requirement 485c291a; `.github/build-setup.yml` sets EMBERDECK_RELEASED only in dist's build), so the pin can only
  move after the tag exists.
- Convention for a tool that checks its own repository: run the code under review on it. rust-lang/rust-clippy
  tests/dogfood.rs: "This test is a part of quality control and makes clippy eat what it produces."

D2. Every merged commit opens or updates a release PR, whatever it changes.
- Cargo.toml has no `include`, so the package holds every tracked file (826, 241 of them under research/;
  `git ls-files`), and a commit to docs/, research/, tests/ or .github/ counts as a package change. #39 (the workflow
  pin only) opened #40 "release v0.6.2", open now, with no change to the binary.
- release-plz FAQ, "Release-plz opens a PR too often": "Release-plz opens a PR when any of the files packaged in the
  crate changes. [...] To exclude a file from the list (and therefore from the release PR and release-plz update
  changes), edit the exclude and include fields of the Cargo.toml."

D3. Superseded pull request runs are not cancelled.
- No PR workflow has `concurrency`. A push to a PR branch leaves the previous runs of fast, changed and commitlint
  running.
- GitHub, "Control workflow concurrency": `group: ${{ github.workflow }}-${{ github.ref }}`, `cancel-in-progress:
  true`, and the `github.head_ref || github.run_id` fallback "cancels in-progress jobs or runs on pull_request events
  only".

D4. release.yml references actions by tag while every other workflow pins full commit SHAs.
- `release.yml`: actions/checkout@v6, actions/upload-artifact@v7, actions/download-artifact@v8.
- GitHub, "Secure use reference": "Pin actions to a full-length commit SHA" where no lockfile is used; "Pin actions
  to a tag only if you trust the creator".
- dist: hand edits are an error (`dist plan` runs `dist generate --check`); `[dist.github-action-commits]` (since
  0.29.0) replaces the tag of a listed action with a commit. It covers checkout, upload-artifact, download-artifact
  (and others dist uses), not the `curl | sh` install of dist itself.

D5. A trigger no merge path uses.
- `emberdeck.yml` triggers on `merge_group`; merge queue is off. GitHub: with a merge queue, every required check's
  workflow "must" trigger on merge_group, else "the merge will fail as the required status check will not be
  reported". Only one of the four required workflows has it, so turning a queue on would block every merge.

## Corrections to the report of 2026-12-14

- "Remote branches pile up (17)" was wrong: those were stale local remote-tracking refs; GitHub deletes merged
  branches (`delete_branch_on_merge: true`, verified with `git ls-remote --heads origin`).
- "The reinstall step runs only when a release PR is created" was wrong: the action sets `prs_created=true` whenever
  `prs` is non-empty (verified in the pinned action 66b324f, which installs release-plz 0.4.3 by default), and
  release-plz returns a PR when it "opened or updated" one (release_pr/mod.rs; sources-release-plz.md quotes main, not
  0.4.3, so its other source-based findings are to be checked against 0.4.3 before use).
- "The release commit changes bundle data unreviewed": the part lists the reinstall removed are the ones install
  removes by its own requirement; it is product behaviour, and with P1 the release PR's bundle is checked by the code
  being released.

## Plan

Each step is one pull request. Order: P1, P3, P4, P5, P6, then P2 last, then merge the release PR (0.6.2).
P2 itself changes Cargo.toml, which "is always included" in the package (Cargo reference, the exclude and include
fields), so P2 opens or updates the release PR whatever comes first; the include takes effect only after the next tag.
Putting P2 last makes the CI changes and P2 share that one release instead of producing several. (Sol, Opus review.)

P2. Package only what determines the released artifacts.
- Cargo.toml `[package] include = ["/src/**", "/templates/**", "/rust-toolchain.toml", "/dist-workspace.toml",
  "/.github/build-setup.yml"]`: src/ (code and its include_str! files), templates/ (include_str! from
  src/instructions.rs:33-53), the toolchain the release is built with, dist's targets and installers
  (dist-workspace.toml) and the build step that marks the binary released (.github/build-setup.yml, read at compile
  time by src/install.rs:14). Cargo.toml and a minimized Cargo.lock are included without being listed (Cargo
  reference).
- Check with `cargo package --list` that only these and Cargo's generated files (Cargo.toml.orig,
  .cargo_vcs_info.json, Cargo.lock) are listed, and with `cargo package --locked` that the package builds (Opus ran it
  on a clean copy: 85 files, verify build passed). `cargo package` warns that the 11 test targets under tests/ are not
  included; tests in src/ that read tests/fixtures/ (src/linkage/tests.rs:11, src/linkage/scan/tests.rs:5) cannot be
  built from the package. Nothing builds or tests from the package: CI, dist and mutants use the checkout.
- Effect, from the release after P2: commits that change only docs/, research/, tests/, CI workflows or tooling open
  no release PR.
- Not chosen: `release_commits = "^(feat|fix)"` (documented), since it decides by commit type, not by content: a
  `refactor` or `perf` commit that changes the binary would not be released.

P1. Check this repository's bundle with the code under review. Needs an owner decision (see Decisions).
- Remove `.github/workflows/emberdeck.yml` from this repository and add a job named `emberdeck` to ci.yml that runs
  `cargo run --locked -- check --strict --bundle docs`. The required check keeps its name, so the ruleset is unchanged.
- justfile `act-pr` stops copying emberdeck.yml (ci.yml carries the job).
- A setting removed by hand is a state `emberdeck install` handles on an update (research/2026-12-02-install-gaps/
  record.md:20-33): it is left absent, and the settings line carries `ask` ("Ask the user whether to add the settings
  not applied; on yes run again with `--enforcement`; on no, or when no user can answer, leave them as they are"),
  asked again at each update, since no manifest is kept. The release-plz reinstall step has no user to answer, so it
  leaves the workflow absent. Checked by Opus on a copy: the source build prints no `ask` (src/install.rs:1120, a
  source build does not offer the workflow) but its user_steps say "After a release of emberdeck X: run `emberdeck
  install --enforcement --bundle docs` to add the workflow" (src/install.rs:1164); a released build prints `ask`.
  Either would write emberdeck.yml back and give two workflows a job `emberdeck`, so the refusal must be recorded as
  an owner decision in ENGINEERING.md for an agent to answer no.
- Cost: the workflow `install` writes for users (src/install/emberdeck.yml) no longer runs on a real runner here;
  today's .github/workflows/emberdeck.yml differs from it only in the substituted values.
- ENGINEERING.md:61-63 names the required checks without `emberdeck`; corrected in the same PR.
- Effect: the bundle is checked by the code it describes in the same PR; no pin-bump PR after a release; the release
  PR's reinstall result is checked by the code being released.

P3. Cancel superseded PR runs.
- ci.yml and commitlint.yml: `concurrency: { group: ${{ github.workflow }}-${{ github.ref }}, cancel-in-progress:
  true }`, GitHub's documented example. On pull_request, GITHUB_REF is `refs/pull/<number>/merge`, unique per PR;
  `github.head_ref` is only the source branch name, so two forks' PRs from branches of the same name would cancel
  each other's required checks in this public repository (Sol, Opus).
- mutants.yml: the same group with `cancel-in-progress: ${{ github.event_name == 'pull_request' }}` (the documented
  conditional form), so a scheduled or dispatched whole run is never cancelled.
- release.yml is generated by dist and is not edited; release-plz.yml keeps its documented concurrency.
- act ignores concurrency (nektosact.com, not supported), so D15 is unaffected.

P4. Pin dist's actions.
- dist-workspace.toml `[dist.github-action-commits]` with the full commit of the tag dist 0.34.0 uses for each action
  release.yml references (actions/checkout v6, actions/upload-artifact v7, actions/download-artifact v8), each
  verified to be on that tag in the action's repository; regenerate release.yml with `dist generate --mode ci`, so
  `dist plan`'s up-to-date check passes.
- Alternative for the owner: GitHub's workflow dependency lockfile (`.github/workflows/actions.lock`, `gh
  actions-lock`), which GitHub ranks above SHA pinning and which covers release.yml and transitive actions without
  dist settings. Not chosen now: how act (which `just act-pr` runs for ci, commitlint, emberdeck and mutants,
  justfile:54) and actionlint treat it is not documented.
- Not covered: release.yml runs dist's installer with `curl | sh` unchecked (release.yml:67), against decision 12
  (every downloaded tool checked); dist documents no supported way to change that step, and a hand edit fails
  `dist generate --check`. Left open.

P5. Give the release job no persisted credential.
- release-plz.yml `release` job checkout: `persist-credentials: false`. release-plz docs (persist-credentials):
  "release-plz uses the GitHub API to push commits, branches, and tags. This allows to set persist-credentials: false
  [...] a good security practice"; true is needed only for signed tags or a git push, which the release job does
  not do. The release-pr job keeps it, since its reinstall step runs `git push`.
- Both jobs get `if: ${{ github.repository_owner == 'zipbul' }}`, as the quickstart advises "to avoid release-plz
  failing in forks".

P6. Run act for every CI and build file.
- .githooks/pre-push:14 does not list dist-workspace.toml, release-plz.toml or .config/nextest.toml, so a change to
  them alone runs `just fast` but not `just act-pr`, short of decision 13 ("CI or build files"). Add them.

D5 is closed by P1 (the file goes). No step adds merge_group: no merge queue is in use.

## Optimisations that need an owner decision

O1. ast-grep is built from source on every PR: "Install ast-grep" took 2 min 37 s of the fast job's 3 min 52 s
(run 49190476450), `just fast` itself 72 s. Decision 10 chose `cargo install --locked` because install-action does
not list ast-grep (still true). Supported alternatives: the release's prebuilt
`app-x86_64-unknown-linux-gnu.zip` with a SHA-256 pinned in the workflow, as decision 12 does for Bun (ast-grep
publishes no checksum file); or npm `@ast-grep/cli` locked in bun.lock, which ast-grep's quick start lists, but
whose install runs a postinstall script that `bun install --ignore-scripts` skips [unverified whether the binary
then works].

O2. No dependency cache. GitHub's Rust tutorial caches ~/.cargo/registry, ~/.cargo/git and target with actions/cache;
but a cache made by a pull_request run is scoped to its merge ref, and runs restore only caches of the current or
the default branch, so it helps only with a run on main that saves the cache (a push or schedule trigger), i.e. one
more CI run per merge.

O3. Keep the pins current: GitHub recommends Dependabot for pinned actions. After P4, release.yml's pins must change
in dist-workspace.toml only; whether Dependabot can skip release.yml is [unverified].

O4. Repository settings: turn on "Require actions to be pinned to a full-length commit SHA" after P4
(`sha_pinning_required: false` now); turn off "Allow GitHub Actions to create and approve pull requests"
(`can_approve_pull_request_reviews: true`), which only a GITHUB_TOKEN-made release PR needs, while release-plz here
uses the app token [unverified whether an organisation setting forces it].

## Decisions for the owner

1. P1: this repository stops using the workflow `emberdeck install` writes, checks its bundle from source, and records
   that refusal in ENGINEERING.md.
2. P4: SHA pins through dist settings now, or GitHub's lockfile.
3. O1-O4: which to take.

## Kept, with the source that supports it

- release-plz: two jobs on push to main, concurrency on the PR job only, an app token so the tag starts release.yml
  (quickstart; token page), the reinstall step on the release PR (decision 6; release-plz output docs, "Example:
  commit files to the release PR"), git_only with `release_always` at its default.
- dist `pr-run-mode = "plan"`, the default dist calls "recommended". Its build, host and announce jobs report skipped
  on a PR, and "A job that is skipped will report its status as Success" (GitHub); none is required.
- A transient failure in release.yml is retried with "Re-run failed jobs", never "re-run all jobs" (dist
  troubleshooting); neither GitHub nor dist documents an automatic retry.
- No path filters on required workflows: a workflow skipped by a path filter leaves its required check Pending and
  blocks the merge (GitHub, troubleshooting required status checks).
- D6 (mutants in `just check`, per PR and weekly) and D15 / decision 13 (pre-push `just fast`, and act when CI or
  build files change; act's own stated purpose is fast feedback on workflow changes) are owner decisions, unchanged.

## Not known, to be checked before or while applying

- The exact commit for each dist action tag: read from the action repository at the time of P4.
