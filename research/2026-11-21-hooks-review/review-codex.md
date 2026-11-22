# Adversarial review of emberdeck check hooks

Date: 2026-11-21. One pass over the current working tree, not a release review. Only this report was authored. Severity: **blocker** prevents meaningful use; **major** compromises a claimed gate or can repeatedly obstruct work; **minor** is a bounded inefficiency or documentation defect. No blocker found.

The task's command restrictions override AGENTS.md's general instruction to run `just check`: neither that command nor `just fast`, mutants, coverage, deny, setup, or Git mutations were run. No deliberately broken source, staged-state experiment, cold rebuild, or lock-contention experiment was created. Allowed Cargo checks use their normal build artifacts. The repository began with extensive tracked changes and untracked files. Examples below are explicitly inferences unless observed.

Primary URLs were fetched through the web tool. Shell curl could not resolve raw.githubusercontent.com. The requested Claude hooks-guide `.md` URL failed twice; its official extensionless page was fetched instead. The requested Codex URL redirects to https://learn.chatgpt.com/docs/hooks. GitHub Rust's `master` URL redirects to `main`; the raw `main` script was fetched. README/YAML raw views supplement the requested GitHub pages. Moving upstream pages are evidence as fetched today, not pinned release contracts. The OpenAI Docs skill was used for the Codex protocol review; no messages were sent to third parties.

## A. Accurate and clean

### A1 — Major: the Git gates do not validate the submitted snapshot

**Locations:** `.githooks/pre-commit:2`, `.githooks/pre-push:2`, `.githooks/pre-push:6`, `ENGINEERING.md:59`, `ENGINEERING.md:91`, `justfile:15`.

**Evidence:** pre-commit runs against the working tree. Pre-push ignores untracked files only in its cleanliness predicate; the following tools do not ignore them uniformly. ast-grep explicitly disables ignore processing; typos does likewise in `_typos.toml:2`. Cargo can consume untracked modules, integration tests and fixtures. Neither hook reads the index as its test tree. Pre-push does not read its ref records at all.

**Exact source quote:** “Information about what is to be pushed” — [Git githooks, pre-push](https://git-scm.com/docs/githooks#_pre_push). That section specifies stdin records containing local and remote object names.

**Inference:** (1) Stage a broken Rust change and repair it without staging: pre-commit may pass the repaired working file while committing the broken version. Conversely, unrelated unstaged breakage can block a valid staged change. (2) A committed reference to an untracked module/fixture can pass locally but fail in a clean checkout. Untracked typo-bearing material can also block a push. (3) Pushing another branch, an older commit, or several refs checks the current working tree, not each pushed object. This last limitation existed with the old `just check` hook too. The new tracked-dirty refusal improves one case but does not establish the documentation's committed-content guarantee.

**Concrete fix:** describe both hooks as working-tree feedback until they actually validate isolated snapshots. For pre-commit, use an index export in an isolated directory or an established staged-content runner; do not silently stash the owner's work. For pre-push, consume the stdin object records and validate the relevant commits in isolated checkouts, or make required CI validate those objects. Do not solve the untracked issue by rejecting every untracked note: exclude it from the validation snapshot instead. Which refs must be gated, and whether CI becomes authoritative, are owner decisions. Limits item 12 should say that untracked files bypass the dirty guard **but can influence checks**, not that the hook ignores them.

### A2 — Minor: documentation overstates source equivalence and omits one manual-only check

**Locations:** `ENGINEERING.md:55`, `ENGINEERING.md:59`, `ENGINEERING.md:60`, `ENGINEERING.md:100`; `research/2026-11-21-claude-hooks/findings.md:121`, `:299`, `:308`, `:324`.

**Exact source quotes:** “extracts the edited file path” — [Claude hooks guide](https://code.claude.com/docs/en/hooks-guide#auto-format-code-after-edits); “CI will automatically fail your build” — [Rust compiler suggested workflows](https://rustc-dev-guide.rust-lang.org/building/suggested.html#installing-a-pre-push-hook).

**Evidence:** the guide formats an individual edited file with Prettier; emberdeck formats the whole Cargo package, including after Markdown edits. The Rust script's dirty-tree predicate is indeed the same, but that script also skips deletion-only pushes and operates alongside an existing CI tidy gate. Neither fact establishes that emberdeck's tests consume only committed files. `ast-grep test --skip-snapshot-tests` is absent from the list of checks that now run only before done. “Not decided” omits the already-added pre-commit hook when listing existing locations.

The best-practices typecheck quotation in `ENGINEERING.md:56` matches the fetched text, apart from Markdown emphasis. The Claude eight-continuation statement, reset-on-tool-call qualification, and default 600-second timeout in Limits item 12 are accurate. The Codex alias, stderr continuation, trust requirement and `continue: false` precedence are accurate. Cargo-husky really defaults to pre-push tests: “runs `cargo test` by default” — [README](https://github.com/rhysd/cargo-husky#usage).

The research Addendum accurately separates the new implementation from historical Part 4. Do not treat Part 4's cache/skip behavior as still present. Counts are explicitly a sample, not a census. The study's own method says it did not bulk-fetch scripts outside `.claude/`; therefore the absence of detected mutation gates is not proof of absence in all 229 repositories. I did not reproduce its 502-file/229-repository collection. Its reported counts are prior research evidence, not independently verified facts in this review, and not a normative recommendation to leave checks manual.

**Concrete fix:** say “adapted from the guide's event/matcher example,” qualify the Rust precedent with its CI and deletion handling, list ast-grep rule tests among manual-only checks, and include pre-commit in the existing-location sentence. Preserve the Addendum and the sample limitations.

### Protocol and recipe audit — passing observations, not additional defects

- Both JSON files parse with `jq -e`. Their top-level `hooks`, event arrays, matcher entries, nested `hooks`, and `type: command` shape match the official examples. Claude's project-root environment variable is appropriate; Codex's Git-root lookup is appropriate for a session started in a repository subdirectory. A standalone project hooks.json is supported. No extra Codex config file is required.
- Codex explicitly supports `apply_patch` aliases `Edit` and `Write`; the matcher is not a Claude-only mistake. Neither matcher catches arbitrary shell writes. Stop needs no matcher. These conclusions use the [Codex hooks reference](https://developers.openai.com/codex/hooks) and [Claude hooks reference](https://code.claude.com/docs/en/hooks.md).
- `just clippy test 1>&2 || exit 2` executes both recipes sequentially, stops on failure, and sends diagnostics to stderr. Success leaves stdout empty, which is accepted; it does not emit invalid plain-text Stop JSON. The directory-change failure also reaches `exit 2`. Neither tool requires an extra JSON response for this successful empty-output case. Post-edit formatter failure is not translated into a blocking gate; see B2.
- In this non-bare repository Git invokes these hooks at the working-tree root, so no extra `cd` is needed. `exec just ...` preserves failure status. Stderr rejection text is appropriate. Both scripts were executable in this checkout. `.git/config` already has `core.hooksPath = .githooks`; `just setup` installs pinned tools before setting it. A failed install can leave a new clone without hooks. `--no-verify` bypass remains as documented. See [Git hook execution rules](https://git-scm.com/docs/githooks).
- The six recipes have distinct roles: complete gate, complete gate minus mutants, static lint gate, Clippy alone, ordinary tests, and installation. No extra `cargo check` is needed alongside Clippy. This is one package, so adding workspace flags is unnecessary. Denied warnings already come from Cargo.toml. `--locked`, all-feature selection, and `INSTA_UPDATE=no` are retained where applicable.
- There is no duplicate ordinary nextest run inside `just check`: the coverage command supplies that test execution. Exact source: “This internally calls `cargo nextest run`.” — [cargo-llvm-cov README](https://github.com/taiki-e/cargo-llvm-cov#readme). Mutation testing necessarily runs tests again under mutation. Separate Stop, commit and push events repeat Clippy; separate Stop and push events repeat tests. Those are independent boundaries, not accidental duplicate commands in one recipe. Removing a boundary requires an owner decision or correctly keyed evidence reuse, not simply deleting repeated command text.
- The justfile is reasonably minimal, but C1 identifies one missing lint responsibility. Nested `just` invocations add small dispatch overhead; replacing them with recipe dependencies is optional and not a substantive defect. The initial just bootstrap and setup's pinned just install are redundant provisioning work, not a recurring hook bottleneck.
- The requested third-party examples support available placements, not a uniquely correct command set: doublify defines “entry: cargo clippy” and `pass_filenames: false` in its [hook YAML](https://github.com/doublify/pre-commit-rust/blob/master/.pre-commit-hooks.yaml); typos lists “stages: [pre-commit, pre-merge-commit, pre-push, manual]” in its [hook YAML](https://github.com/crate-ci/typos/blob/master/.pre-commit-hooks.yaml). Their mutating formatter/typos defaults need not be copied into emberdeck's checking-only Git hooks.

## B. No bottleneck

### Measurements and limits

Single serial runs, existing warm build cache, repository root, `/usr/bin/time -p`:

| Command | Real | User | System | Result |
|---|---:|---:|---:|---|
| `cargo fmt --check` | 0.15 s | 0.11 s | 0.03 s | Passed |
| `just clippy test` | 2.60 s | 7.92 s | 2.26 s | Passed; 499 tests, nine binaries, none skipped; nextest test phase 2.302 s |
| `./.githooks/pre-commit` | 0.95 s | 0.60 s | 0.14 s | Passed; actual `just lint` path |
| `./.githooks/pre-push </dev/null` | 0.02 s | 0.00 s | 0.00 s | Refused tracked changes before running lint/tests |

The permitted non-writing formatter check is a proxy, **not a measurement of writing `cargo fmt`**. A real formatter write would violate this review's constraints. Similarly, the push timing measures refusal, not its successful path. Lint plus Stop's combined check suggests a few seconds for a warm successful push, but no clean-tree push timing was obtained. These observations establish neither cold-build latency nor a worst-case timeout. No concurrent build was started.

### B1 — Major: Stop repeats unchanged failures and runs after work that needs no build

**Locations:** `.claude/settings.json:19`, `.codex/hooks.json:19`, `ENGINEERING.md:93`, research `findings.md:327`.

**Exact source quote:** “condition that will never resolve” — [Claude Stop input](https://code.claude.com/docs/en/hooks.md#stop). Codex separately exposes “stop_hook_active” — [Codex Stop](https://developers.openai.com/codex/hooks).

**Evidence:** neither command reads event input or remembers checked content. Both run after a final response even if the turn merely answered a question. Every failure becomes continuation: a code defect, missing tool, permission error, unavailable dependency, or unrelated pre-existing failure all have the same treatment.

**Inference:** an agent can keep retrying an unrepairable environment failure. Claude's eight-continuation cap does not bound a loop that calls tools between attempts, because each tool resets the counter. Conversely, reaching the cap ends a turn without a passing gate. The Codex documentation supplies no equivalent cap to assume here. Warm successful runs are cheap; repeated failure is the more material problem.

**Concrete fix:** use a small wrapper that reads `stop_hook_active`, distinguishes repairable check failures from infrastructure failures, and bounds repeated attempts on identical content within a turn. An unchanged successful result can be reused only with a key covering source, tests, manifests, lockfile, relevant configuration and tools. After a repeated infrastructure failure, report “validation incomplete” and hand control back; do not label that a pass. Do not blindly return success whenever `stop_hook_active` is true, since that would skip validation after a repair. Owner must decide whether every conversational stop requires a fresh run and where the authoritative completion gate lives.

### B2 — Minor: whole-package formatting is excessive after each edit and interferes with intermediate states

**Locations:** `.claude/settings.json:5`, `:9`; `.codex/hooks.json:5`, `:9`; `ENGINEERING.md:55`.

**Exact source quotes:** “Formats all bin and lib files” — [Cargo fmt manual](https://doc.rust-lang.org/cargo/commands/cargo-fmt.html); “any part of the program does not parse” — [rustfmt limitations](https://github.com/rust-lang/rustfmt#limitations).

**Evidence:** no file-path or extension filter exists. A report or JSON edit starts the formatter too. No file-change batching exists. The scripts do not normalize rustfmt failures to exit 2.

**Inference:** an intermediate unclosed item or temporarily missing module can make formatting fail even though the next edit would repair it. This is post-tool execution: it cannot undo or veto the already-applied edit. A normal non-2 formatter error is diagnostic rather than the Stop continuation contract. A syntax error is therefore not itself a hard edit deadlock. It can still produce distracting errors; parseable intermediate files can be reformatted between dependent edits, invalidating later exact-text replacements or touching unrelated Rust files. Do not assume formatting is transactional across the whole package.

**Concrete fix:** filter to Rust-relevant edits using each tool's actual payload (Claude file paths and Codex patch input differ). Prefer one explicit formatter run after a coherent edit batch, followed by `cargo fmt --check` in the lint gate. If per-edit formatting remains an owner preference, bound its execution, treat incomplete-syntax failures as deferred formatting, and retain a non-mutating final formatting check. Avoid async writers racing subsequent edits. No syntax-error experiment was performed.

### B3 — Major: contention or a hung process can consume the hook budget or block Git indefinitely

**Locations:** `justfile:21`, `:24`; both agent hook files `:19`; `.githooks/pre-commit:2`; `.githooks/pre-push:6`; `ENGINEERING.md:94`.

**Exact source quotes:** “waiting for the lock” — [Cargo locking implementation](https://rust.googlesource.com/cargo/+/58bab51ca444e109a21ae9e0f17c27e38173a660/src/cargo/util/flock.rs); “renders no decision” — [Claude hook timeout behavior](https://code.claude.com/docs/en/hooks.md).

**Evidence:** neither Git script supplies a deadline; `.config/nextest.toml` contains only the minimum-version requirement, no project-specific termination policy. Agent commands omit timeout and inherit 600 seconds. `--locked` constrains dependency resolution; it does not mean nonblocking access to Cargo's artifact/cache locks.

**Inference:** Clippy/nextest can wait behind a concurrent build, IDE check or another agent. A stuck test or child process can stall commit/push without a script-level bound. Claude can spend its budget waiting, then discard the timed-out hook's decision; that is not a pass. Do not generalize that precise timeout disposition to Codex without runtime evidence. No timeout or lock wait occurred in the measured runs. `cargo fmt` does not compile and is not established here to acquire the build lock; metadata/toolchain startup is a separate possible delay, so there is no evidence that every formatter run serializes behind a build.

**Concrete fix:** serialize validation jobs deliberately, give them a measured cold-build budget and an inner deadline shorter than the agent's outer timeout, and terminate their process groups reliably. Report busy/timeout separately from a failed assertion and integrate it with B1's bounded retry policy. Separate build directories can reduce artifact contention but cost disk/compilation and do not eliminate shared cache waits. Set an explicit Git timeout policy or test termination policy; expiry must fail with useful diagnostics. Moving long authoritative checks to CI requires the owner decision in C. Merely lowering the outer timeout or making the gate async does not preserve enforcement.

### B4 — Minor: pre-push blocks branch deletion and unrelated dirty work

**Locations:** `.githooks/pre-push:2`, `:6`; `ENGINEERING.md:59`.

**Exact source quote:** “Skipping tidy check for branch deletion” — [Rust pre-push script](https://github.com/rust-lang/rust/blob/master/src/etc/pre-push.sh).

**Evidence:** Rust's source consumes stdin and skips deletion-only pushes before its dirty-tree check. Emberdeck omitted that branch. The empty-stdin invocation refused this review's dirty tree immediately. The same unconditional guard applies to deletion-only pushes; that case was inferred, not executed.

**Inference:** deleting a remote branch or pushing an already-valid commit while unrelated tracked work is in progress requires committing/stashing unrelated work or bypassing the entire hook. With a clean tree it still launches lint/tests for an empty/deletion-only push. That is unnecessary validation and encourages bypass.

**Concrete fix:** read all stdin records first; skip when no non-deletion update exists. For substantive pushes validate their snapshots as in A1 rather than imposing whole-worktree cleanliness. Keep deletion handling separate from the owner's choice of pushed-ref coverage.

### B5 — Minor: Codex hook trust is an installation prerequisite, not automatic enforcement

**Locations:** `.codex/hooks.json:1`, `justfile:26`, `ENGINEERING.md:57`, `:62`.

**Exact source quote:** “skipped until trusted” — [Codex hook trust](https://developers.openai.com/codex/hooks).

**Evidence:** the docs tie trust to the exact definition's hash. `just setup` configures Git, not Codex trust. The documentation correctly mentions `/hooks`; the current edited definitions need review if their hashes changed. This review did not inspect or change the user's trust store.

**Inference:** installation alone cannot demonstrate that the agent hooks execute. Trust prompts are intentional, not a performance bug to bypass. Moving script contents outside the JSON is not a justification for avoiding review of changed behavior.

**Concrete fix:** make `/hooks` review and verification part of the documented setup/update procedure; distinguish untrusted/skipped from successful checks. Owner performs that trust action. Required CI or another authoritative gate must cover developers who do not use or trust agent hooks.

## C. Still strict

### Rule-by-rule enforcement now

Evidence mapping from `ENGINEERING.md:27` through `:49`, the reviewed recipes, Cargo.toml, clippy.toml, rust-toolchain.toml and tests/checks.rs. “Automatic” assumes an installed/trusted, non-bypassed hook that completes; A and B limit its snapshot coverage. **S** = both agent Stop hooks; **C** = pre-commit; **P** = pre-push; **E** = both post-edit hooks. Every listed command is also reachable from manual `just check`, except E's mutating formatter (replaced there by `--check`). Running a tool does not prove that every semantic clause of a rule is automated.

| Rule | Automatic now | Manual gate / human remainder |
|---|---|---|
| R1 | S/C/P use the pinned Rust toolchain and Cargo rust-version; E invokes its formatter | `check` also uses llvm-tools; changing the pin contrary to policy needs review |
| R2 | S/C/P compile Cargo's declared/discovered targets and edition | One-package/standard-layout policy and future manifest changes require review |
| R3 | S/C/P compiler `unsafe_code = forbid` | Same through `check`; documented macro/config escape limitations remain |
| R4 | S/C/P compiler denied warnings, including dead code | Same through `check`; non-lint warnings and unused exported-item limitations remain |
| R5 | S/C/P Clippy groups/restrictions with configured test exceptions | Same through `check`; correctness of the policy configuration requires review |
| R6 | C/P ast-grep lint-attribute scan | S does not scan; `check` adds rule self-tests; macro/config bypasses remain review |
| R7 | S/C/P configured Cargo lints | Same through `check`; scope is named lints, not arbitrary manifest cleanliness |
| R8 | E formats matched edits; C/P verify formatting | S has no fmt check; `check` checks shell edits too |
| R9 | S/C/P Clippy bans printing macros | No-library-I/O architecture and dependency I/O remain review, even after `check` |
| R10 | S/C/P Clippy disallowed HashMap/HashSet types | Same through `check`; broader determinism remains review |
| R11 | S/C/P Clippy module-file lint | Same through `check` |
| R12 | C/P ast-grep test-module scan; S/C/P compilation catches conflicting root declarations | S lacks placement scan; main-only unit-test caveat remains review; rule self-tests only `check` |
| R13 | S/C/P configured macro/cfg Clippy checks | Same through `check`; listed conditional-compilation gaps remain review |
| R14 | S/P execute fixture enumeration and pass/fail tests | C only compiles tests; `check` executes through coverage |
| R15 | S/P nextest with `INSTA_UPDATE=no` | C only compiles; `check` uses the same setting for coverage tests; accepting changed expectations still needs review |
| R16 | S/P execute existing properties | Presence/adequacy of properties and committing regression files remain human review; `check` cannot decide them |
| R17 | **None** | Only manual `check` → `fast` → coverage thresholds |
| R18 | **None** | Only manual `check` → full mutants |
| R19 | C/P ast-grep comment scan | S lacks it; `check` adds rule self-tests; documented parser/doc-attribute gaps remain review |
| R20 | **None** | Only manual `check` → `fast` → deny; Clippy's cargo group is not cargo-deny |
| R21 | C/P typos, including hidden/ignored paths subject to configured exclusions | S lacks it; manual `check` includes it |
| R22 | Each just-based hook checks just's minimum; S/P check nextest's minimum | Setup installs pinned versions but hooks and `check` do not enforce exact versions of every installed tool; pre-existing documented limit |
| R23 | S/P run CLI/output/error/pipe tests | C only compiles; `check` runs them through coverage; all behavior not represented in tests remains review |

Cargo's primary reference confirms `[lints.cargo]` configuration: “Cargo lints can be configured” — [Cargo lints](https://doc.rust-lang.org/cargo/reference/lints.html). This is not a request to add another manifest-lint program.

### C1 — Major: ast-grep rule self-tests lost every automatic invocation

**Locations:** `justfile:9`, `justfile:14`, `.githooks/pre-push:6`, `ENGINEERING.md:60`.

**Exact source quote:** “run `ast-grep test` in the root folder to test your rule” — [ast-grep Test Your Rule](https://ast-grep.github.io/guide/test-rule).

**Evidence:** scans in lint apply the three rule files to the repository; they do not execute `lint-tests` configured in `sgconfig.yml`. Only `fast` invokes the self-tests, and no hook invokes fast. The prior pre-push `just check` did run them.

**Inference:** a rule regression can silently stop catching forbidden constructs while the repository scan stays green. This weakens confidence in R6, R12 and R19. It is an unaccounted strictness hole, not a source-recommended relocation of an expensive test.

**Concrete fix:** move the existing `ast-grep test --skip-snapshot-tests` command from fast into lint so C/P and manual check execute it once per invocation. Alternatively require it in CI for rule/config/test changes. The source supports testing rule behavior; placement in lint is this review's inference. Runtime was not measured because running it was not allowed. The existing skipped snapshot policy is unchanged by this proposal.

### C2 — Major: coverage R17 is manual-only without an established replacement gate

**Locations:** `justfile:11`, `.githooks/pre-push:6`, `ENGINEERING.md:43`, `:60`, `:100`, `AGENTS.md:18`.

**Exact source quote:** “on: [pull_request, push]” — [cargo-llvm-cov CI example](https://github.com/taiki-e/cargo-llvm-cov#continuous-integration).

**Evidence:** ordinary nextest cannot enforce either 90% threshold. No hook runs the instrumented coverage command. The old pre-push full gate did. There is no `.github` directory in this checkout; that does not prove there is no external CI.

**Inference:** the README demonstrates CI placement, not a recommendation to remove coverage enforcement until somebody decides on CI. Faster local hooks are defensible, but current automatic strictness is lower. `AGENTS.md` is an instruction to run a command, not a mechanism that runs it.

**Concrete fix:** owner chooses required PR/merge coverage (preserving both thresholds), or an equivalent explicit local submission gate pending CI. Retain manual `just check` before done meanwhile, and call the interim policy manual rather than automatic. If coverage is moved into a hook, replace its ordinary nextest phase instead of adding a second identical test phase, and measure cold runtime first. No coverage timing was obtained here.

### C3 — Major: full mutants R18 disappeared from hooks; diff-only is not equivalent

**Locations:** `justfile:6`, `.githooks/pre-push:6`, `ENGINEERING.md:44`, `:60`, research `findings.md:283`, `:308`, `:328`.

**Exact source quotes:** “Checking that all mutants are caught, on PRs or on the development branch.” — [cargo-mutants CI](https://mutants.rs/ci.html); “they're not a substitute for a full test run” — [cargo-mutants in-diff](https://mutants.rs/in-diff.html).

**Evidence:** there is no current automatic full or incremental mutation invocation. The previous pre-push ran the full gate; the supplied approximately 45-minute duration is historical context, not remeasured. The Git diff also confirms removal of the old changed-tree recipes, which could invoke incremental mutants from Stop.

**Inference:** removing a 45-minute synchronous Git hook resolves a real usability cost, and full CI runs are source-supported. Leaving only prose until CI is decided is still a strictness reduction. A diff gate misses effects outside changed production lines, especially test-only weakening. A full run only after merge can discover violations but does not enforce “none merged.”

**Concrete fix:** owner chooses required full mutation testing before merge for strict R18, or explicitly accepts development-branch/scheduled detection lag. An optional diff run provides earlier feedback alongside that full run. Until the replacement exists, either preserve an explicit full local submission gate or acknowledge the manual-only gap; do not claim equivalent protection. Do not move the 45-minute run into the default 600-second Stop hook.

### C4 — Major: cargo-deny R20 is also manual-only; no source justifies dropping it

**Locations:** `justfile:12`, `.githooks/pre-push:6`, `ENGINEERING.md:46`, `:60`, `AGENTS.md:18`.

**Exact source quote:** “run cargo-deny automatically as part of continuous integration” — [cargo-deny official documentation](https://embarkstudios.github.io/cargo-deny/#github-action).

**Evidence:** neither lint, clippy nor ordinary tests runs the advisory, ban, license and source-policy checks configured for R20. The previous full pre-push did. Deny remains executable through check, not automatic through a hook.

**Inference:** CI is a supported placement, but this task provides no evidence of an active required replacement. This is not inherently a 45-minute check, and there is no measurement supporting its omission for performance. Advisories can change even if Cargo.lock is unchanged; a cache keyed solely by source/lockfile is insufficient indefinitely.

**Concrete fix:** owner chooses an automatic CI dependency-policy job, including refreshed advisories on an appropriate schedule, or retains deny in a local submission gate pending that decision. Preserve the existing `--locked check --deny warnings` policy. Benchmark network/cache behavior before placing it in an interactive hook. No deny invocation was performed.

### Comparison and ownership conclusion

The exhaustive list of formerly pre-push checks now absent from **all** reviewed hooks is: ast-grep rule self-tests; coverage-instrumented nextest and its total/per-file thresholds (R17); full cargo-mutants (R18); cargo-deny (R20). Incremental mutation checks from the former changed-tree Stop path were also removed, but they were an optimization alongside the full gate, not a separate surviving requirement. Ordinary tests still run at S/P; ast-grep scan, fmt verification, Clippy and typos still run at C/P. Stop itself additionally lost ast-grep scan, fmt verification and typos relative to the prior fast-based path, so it is not a complete quick-rule gate even though Git hooks cover those checks later.

No source says every rule must run at every hook point. A small Stop gate, static pre-commit feedback and tests at push are supported patterns. However, none makes a missing required gate equivalent to a relocated one. Exact source: “works most of the time, not every time” — [Claude best practices on prose-only completion instructions](https://code.claude.com/docs/en/best-practices.md). Applied to AGENTS.md here, that is an inference about reliance on instructions, not a measured Codex failure.

Owner decisions remain: whether external CI already exists; which statuses must pass before merging or reporting done; whether full mutation testing may lag merges; which refs Git hooks cover; whether per-turn gates are worth repeated work; and whether Git checks must validate staged/committed snapshots or serve only as working-tree feedback. Restoring the old 45-minute pre-push by default is not the only fix. Removing it before choosing its authoritative replacement is not strictness-neutral.

A verdict: **No — core protocols and recipe composition are sound, but snapshot claims, source equivalence and omitted checks need correction.**
B verdict: **No — warm checks are fast, but unchanged failures, contention, formatter interference and unconditional push guards can obstruct work unnecessarily.**
C verdict: **No — four checks lost all hook enforcement; manual `just check` preserves the stated policy, not the previous automatic strictness.**
