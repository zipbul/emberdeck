# cargo-mutants, mutation testing and Actions limits: sources, 2026-12-14

## cargo-mutants book (sourcefrog/cargo-mutants, book/src, main)
- ci.md: "You might want to use cargo-mutants in your continuous integration (CI) system". Two complementary ways:
  "Check for mutants produced in the code changed in a pull request" and "Checking that all mutants are caught, on PRs
  or on the development branch". "Recommendations for CI: Use the --in-place option to avoid copying the tree."
  Install: "The recommended way to install cargo-mutants is using install-action".
- in-diff.md, Caution: "it's certainly possible that edits in one region cause code in a different region or a
  different file to no longer be well tested. Incremental tests are helpful for giving faster feedback, but they're not
  a substitute for a full test run." "The diff is only matched against the code under test, not the test code. So, a
  diff that only deletes or changes test code won't cause any mutants to run".
- shards.md: shards `k/n` via a GitHub Actions matrix; "All shards must be run with the same arguments, and the same
  sharding denominator n"; "Sharding works with --baseline=skip [...] if you do this, then you must ensure that the
  tests suite is passing in the baseline, for example by checking it in a previous CI step."
- performance.md: a `[profile.mutants]` with `inherits = "test"`, `debug = "none"`, set as `profile = "mutants"` in
  .cargo/mutants.toml; faster linkers (mold, wild).
- examples/workflows/in-diff.yml: PR-only job, `git diff origin/${{ github.base_ref }}..`, Swatinem/rust-cache@v2,
  install-action, `cargo mutants --no-shuffle -vV --in-diff git.diff`, upload mutants.out with `if: always()`.
- examples/workflows/sharded.yml: matrix shard 0-7, `needs: [test]`, `fail-fast: false`, rust-cache,
  `--shard k/8 --baseline=skip --timeout 300 --in-place`, upload mutants.out per shard with `if: always()`.

## cargo-mutants' own CI (.github/workflows/tests.yml, main)
- Triggers: `schedule: cron "55 10 * * 0"` with the comment "Run weekly to see if anything was broken by upstream
  changes in Rust or any dependencies", push to main (paths), pull_request (paths), workflow_dispatch.
- Top-level `concurrency: group: ${{ github.workflow }}-${{ github.ref }}, cancel-in-progress: true`;
  env CARGO_TERM_COLOR: always, CARGO_INCREMENTAL: 0.
- pr-mutants: pull_request only, `--in-diff git.diff`, uploads mutants.out.
- cargo-mutants (full): `needs: [test, binary]`, matrix shard 0-9, `fail-fast: false`, rust-cache with
  `save-if: false`, wild linker, `--shard k/10 --baseline=skip --timeout=500 --build-timeout=500 --in-place`,
  uploads mutants.out.

## Google
- Petrović, Ivanković, "State of Mutation Testing at Google", ICSE-SEIP 2018
  (https://research.google/pubs/pub46584/): diff-based mutants on changed lines, surfaced during code review; 1.1M
  mutants over 70,000+ diffs.
- Petrović, Ivanković, Fraser, Just, "Practical Mutation Testing at Scale", TSE 2021 (https://arxiv.org/abs/2102.11378):
  17M mutants over 760,000 changes, during review.

## GitHub Actions billing and limits (docs.github.com)
- Billing: "The use of standard GitHub-hosted runners is free in public repositories"; larger runners are always
  billed. This repository is public; organisation zipbul is on the free plan (`gh api orgs/zipbul`).
- Limits (usage-limits-billing-and-administration): Free plan, 20 concurrent standard jobs; extra jobs are queued.
  Job execution time 6 hours (observed: mutants/whole of 2026-12-13 cancelled at 6 h).

## release-plz docs (release-plz/release-plz website/docs, main)
- No page documents running `release-pr` from workflow_dispatch. Default: every push to main runs `release-pr` and
  `release`. faq.md "Release-plz opens a PR too often": exclude files with Cargo.toml include/exclude.

## Measurements in this repository, 2026-12-14
- mutants/whole 2026-12-06: "Found 1871 mutants", "1871 mutants tested in 6h: 1593 caught, 278 unviable"; baseline
  26 s build + 6 s test on ubuntu-latest. 2026-12-13: cancelled at the 6 h job limit.
- Local (24 cores, 62 GB), `cargo mutants --shard 0/50 -j 6`: 44 mutants in 110 s: 1 missed, 30 caught, 13 unviable.
  MISSED: src/lib.rs:344:46: replace || with && in open_reviews.
- ci/fast: 150-238 s per PR; "Install ast-grep" (cargo install) 2 min 37 s of 3 min 52 s (run 49190476450).
