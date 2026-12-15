# Adversarial review v2 verdicts, 2026-12-15 (Codex 16, Opus 16, Neon 27)

## Accepted
1. release-pr: release-plz release-pr -o json; if prs is empty stop; else fetch and switch to prs[0].head_branch, set git identity, install, commit, push with the App token; GIT_TOKEN passed explicitly (all three; release_pr copy_to_temp_dir)
2. release job: first step reads GET /commits/{sha}/pulls with GITHUB_TOKEN pull-requests: read and checks branch prefix, App author, head repo, base; App token only after (Opus, Neon)
3. mutants-diff: official cargo-mutants form, checkout fetch-depth 0, diff from merge-base(origin/<base_ref>, HEAD); same command in act (all three)
4. .actrc maps ubuntu-24.04; act-pr fails when act prints "Skipping unsupported platform" (all three; act run_context.go)
5. act: GITHUB_TOKEN set empty (act otherwise takes the gh login token, root.go:437), --container-daemon-socket -, actionlint as a binary, zizmor --offline under act (Codex 1, Opus 16)
6. Dependabot body: separate job with pull-requests: write and no checkout writes the ASCII body and passes it as output; commitlint job read-only, needs it, checks that body (Codex 3/4, Opus 4); official docs show pull_request + pull-requests: write for Dependabot, so Neon's 403 claim is wrong
7. dependabot.yml: commit-message prefix chore, include scope; ecosystems + rust-toolchain, docker; security updates on (Opus 8, Neon D2, Codex 13)
8. dist pins: lint checks that dist-workspace.toml action SHAs equal the other workflows' SHAs (Codex 11, Neon G5)
9. aarch64-unknown-linux-musl on ubuntu-24.04-arm (all three; cross path installs cargo-zigbuild by unpinned pip)
10. product workflow src/install/emberdeck.yml downloads the linux-gnu archive; switch to x86_64-unknown-linux-musl in the same change (Neon D6) - code for requirement, implementer flow
11. main ruleset: require a pull request (0 approvals, squash only), block force pushes, restrict deletions (all three)
12. CodeQL: advanced setup as job codeql in ci.yml (rust, actions; default setup skips fork PRs), required; ruleset requires code scanning results (Codex 7/8, Opus 7)
13. bun audit moves from commitlint to the deny jobs (PR and weekly) (all three)
14. allowlist lists every action used (Neon D9)
15. macos-15 instead of macos-latest; check name test (macos-15) (Neon N3)
16. dist pr-run-mode = "upload": every target is built on each PR, so a release never builds a target for the first time after its tag (Opus 12, Neon G4)
17. attestations: dist default phase build-local-artifacts (host is experimental and signs after artifact transfer) (Opus 12, Neon N2)
18. scorecard in Maintenance with publish_results false, job permissions security-events: write, persist-credentials false; no cache-mode key (Opus 15, Neon G3)
19. release.yml exceptions documented in full: top-level contents: write, template expansions, curl|sh of dist; zizmor ignores scoped to that file (Codex 2, Neon N5)
20. operating rule: when main moved, re-dispatch release-pr instead of Update branch (Opus 14)
21. org setting: require 2FA (Codex 16)

## Rejected
- workflow lockfile (Opus 9): GitHub Enterprise Cloud only ("Who can use this feature? ... GitHub Enterprise Cloud")
- cargo-auditable, cargo-cyclonedx (Opus 13, Neon W1, Codex 15): dist installs both by curl|sh without checksum (cyclonedx 0.5.5 installer), against decision 12; SBOM stays open
- apt-get without -y (Neon D3): runner images set APT::Get::Assume-Yes (configure-apt.sh)
- advisories as a non-blocking check (Opus 11): every decidable check is an error
- zizmor online only weekly (Neon N4): same principle
- ci on push main (Neon N1): PR required + up to date: main is the tested merge
- dogfood into test, rust-cache (Neon O1/W3, Opus 16): parallel jobs, no wall-time gain
- dependency-review (Neon W2): dependency graph does not read bun.lock; SHA-pinned actions get no alerts
- splitting release-plz.yml (Neon W4): skipped-job noise only
- post-merge commitlint on main (Opus 16): only the owner merges
- narrower act-pr trigger, no mutants in act (Neon O2): act-pr mirrors CI
- Bun arm64 in act, act offline cache (Neon D8): host is x64; act fetches an action missing from its cache
