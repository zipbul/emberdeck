# Adversarial review verdicts, 2026-12-15 (Opus, Codex, Neon)

## Accepted
1. dist attest action pinned: [dist.github-action-commits] actions/attest SHA; allowlist; (all three; dist generate reproduced by Opus, Neon)
2. dist runners off ubuntu-22.04 (deprecated 2026-09-17, EOL 2027-04-17, runner-images#14254): github-custom-runners ubuntu-24.04 for plan/global/host/announce; Linux build targets: owner decision (glibc)
3. cargo-auditable dropped: dist 0.34 installs it from releases/latest by unchecked curl|sh (decision 12)
4. release-plz run as CLI installed by taiki-e/install-action (checksum-checked), not release-plz/action (binstall unchecked, nested actions, semver-checks); known limit of plan-v3 removed
5. One commit identity in the release PR (App bot), so the squash gets no Co-authored-by trailers (f90c0cf); git add -A for files install creates
6. main ruleset: require branches up to date before merging; owner re-runs release-pr when main moved
7. zizmor online audits in CI (GH_TOKEN read), offline locally/act; ignores for generated release.yml; persist-credentials explicit
8. release.yml has no timeout/concurrency (dist template): documented exception
9. ENGINEERING.md D16 and tools table updated for the job renames
10. weekly deny uses --locked --deny warnings; renamed deny-weekly (duplicate check names are ambiguous)
11. documented: scheduled workflows stop after 60 days without activity
12. runs-on ubuntu-24.04 (act image is 24.04; ubuntu-latest moved)
13. release-pr: if ref == refs/heads/main and actor is the owner
14. act-pr: copy ci, commitlint, release; Linux matrix only; pre-push path list adds .config/nextest.toml and the other CI config files
15. tag ruleset covers all tags (dist triggers on '**[0-9]+.[0-9]+.[0-9]+*', not only v*)
16. release job verifies the merged PR is the App's, from this repository, base main; branch release-plz-* ruleset dropped (forks bypass it)
17. bun audit in the commitlint job (bun.lock is outside cargo-deny)
18. repo setting: squash commit message = PR title / PR body
19. pre-push refuses a push whose local object is not HEAD
20. commitlint ASCII rule drops \t
21. Scorecard weekly in Maintenance, not required
22. attestations phase host (covers installer and sha256.sum); checkout pin in dist-workspace.toml = v7.0.1; gh attestation verify documented in SECURITY.md
23. mutants-diff diffs HEAD^1..HEAD (merge commit), not the stale base.sha
24. zizmor and dogfood also in just fast (local = CI)
25. Actions default workflow token permission read
26. install step runs without --release

## Rejected
- release job if: duplicates release_always (Opus): kept; it keeps ordinary merges from starting a runner
- release environment (Neon, Codex): owner keeps the org secret; guards by if conditions
- rust-cache, merging deny/dogfood into other jobs: parallel jobs, no wall-time gain; no main CI to seed a cache
- OSV-Scanner, dependency-review: bun audit + cargo-deny cover the two lockfiles
- CODEOWNERS, harden-runner, controlled merge path, workflow lockfile, CodeQL advanced setup, cargo audit bin, SBOM now: one-person repo / third-party telemetry / not available / depends on rejected cargo-auditable; SBOM stays open
- pre-push untracked-file refusal: owner decision 16
- splitting release-plz.yml: no concurrency on the release job, so no lost run
- Docker actionlint inside act fails: act mounts the docker socket; act-pr passed on PR #44

## Owner decisions
1. Linux build targets on ubuntu-24.04 raise the glibc floor; or musl targets
2. Dependency update tool: Dependabot (owner rewrites body) / Renovate (prBodyTemplate) / none
3. LICENSE
4. D5 says "each file above 90%"; the tool fails only below 90%
