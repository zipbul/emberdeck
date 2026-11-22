# Review of the check hooks (Fable)

Date: 2026-11-21. Adversarial review, one pass, of the working tree. No file other than this report was changed.
Sources fetched 2026-11-21; every quote below was read in the fetched page.

Source URLs used:

- CC-H: https://code.claude.com/docs/en/hooks.md
- CC-G: https://code.claude.com/docs/en/hooks-guide.md
- CC-B: https://code.claude.com/docs/en/best-practices.md
- CX: https://developers.openai.com/codex/hooks
- GIT: https://git-scm.com/docs/githooks
- HUSKY: https://github.com/rhysd/cargo-husky (README)
- RUSTPP: https://github.com/rust-lang/rust/blob/master/src/etc/pre-push.sh
- RDG: https://rustc-dev-guide.rust-lang.org/building/suggested.html
- PCR: https://github.com/doublify/pre-commit-rust/blob/master/.pre-commit-hooks.yaml
- TYPOS: https://github.com/crate-ci/typos/blob/master/.pre-commit-hooks.yaml
- DENY: https://github.com/EmbarkStudios/cargo-deny/blob/main/.pre-commit-hooks.yaml
- MUT-D: https://mutants.rs/in-diff.html
- MUT-CI: https://mutants.rs/ci.html
- COV: https://github.com/taiki-e/cargo-llvm-cov (README)

## Measurements

Machine of this session, tree clean of failures. Warm = nothing to rebuild.

| Command | Time | Exit |
|---|---|---|
| `cargo fmt --check` | 0.23 s | 0 |
| `cargo fmt` on a file with an unclosed delimiter (in a scratch copy) | 0.19 s | 1, error on stderr |
| `just clippy` warm | 0.15 s | 0 |
| `just test` warm (499 tests) | 1.6 s | 0 |
| `just clippy test` warm (the Stop hook) | 1.7 s | 0 |
| `just clippy test` after one edit to `src/lib.rs` (scratch copy) | 4.7 s | 0 |
| `just clippy test` cold, empty `target/` (scratch copy, outside the repository) | 51.6 s | 0 |
| `just lint` warm | 0.37 s | 0 |
| `./.githooks/pre-commit` warm | 0.34 s | 0 |
| `./.githooks/pre-push </dev/null` (tracked changes present) | 0.12 s | 1, refuses as designed |
| `just clippy test` output size on success | 53 349 bytes | |

Not measured (forbidden in this review): `just fast`, `cargo llvm-cov`, `cargo deny`, `cargo mutants`, `ast-grep test`.
The pre-push hook's check part could not run (the tree has uncommitted tracked changes); its cost is `just lint` +
`just test`, about 2 s warm by the rows above (Inference).

## A. Accurate and clean

### A1. The Stop hooks leave out ast-grep, `cargo fmt --check` and typos, which cost 0.2 s (major)

- Where: `.claude/settings.json:19`, `.codex/hooks.json:19` (`just clippy test`); `justfile:14-18`.
- Evidence: `just lint` takes 0.37 s warm and `just clippy` 0.15 s of it, so ast-grep scan, `cargo fmt --check` and typos
  together cost about 0.2 s. The Stop hook does not run them, so R6, R12, R19 (ast-grep), R21 (typos) and R8 for files
  changed through shell commands are first checked at `git commit`. The committed Stop hook (`just check-changed`) ran all of
  them (`git diff -- justfile`).
- Source: CC-G, "Filter hooks with matchers": "Claude can also create or modify files by running shell commands. If your
  hook must see every file change ... add a `Stop` hook that scans the working tree once per turn." CC-B: "When it's done |
  ... | Tests, typecheck, a `Stop` hook, CI".
- Fix: both Stop hooks run `just lint test` (the same command as pre-push). The `clippy` recipe then has no caller of its own
  and folds back into `lint`, which removes one recipe from the justfile.

### A2. Claude Code can treat a failing Stop hook as non-blocking when its output names a missing file (major)

- Where: `.claude/settings.json:19` (`... 1>&2 || exit 2`, nothing on stdout).
- Evidence, CC-H "Exit code output": "`Stop`, `SubagentStop`, `TaskCompleted`, and a plugin's `UserPromptSubmit` hook: when
  your hook exits 2 with nothing on stdout and its stderr says a file is missing, such as `No such file or directory`,
  Claude Code treats the run as a non-blocking error."
- Inference: this hook sends everything to stderr and prints nothing on stdout, so a failing test or compiler error whose
  text contains that phrase (this project tests missing-file errors, e.g. `tests/linkage.rs`;
  `include_str!` of a missing file prints it too) lets the turn end with the failure in place. The exact matching rule is
  not documented; not reproduced here.
- Fix (same page, "Stop decision control"): exit 0 and print `{"decision":"block","reason":...}` instead of exiting 2, for
  example `out=$(just lint test 2>&1) || jq -n --arg r "$out" '{decision:"block",reason:$r}'`. This also satisfies Codex
  (CX, Stop: "`Stop` expects JSON on `stdout` when it exits `0`", and the same `decision: "block"` shape).

### A3. A failing Stop hook feeds about 53 KB of PASS lines to the agent (minor)

- Where: `justfile:24`; `.config/nextest.toml` sets no status level.
- Evidence: the run prints one `PASS` line per test, 53 349 bytes. CC-B: "Whatever the command prints to stderr goes back
  to Claude as the reason it can't finish yet". CC-H caps plain stdout and `additionalContext` at 10 000 characters with a
  2 000-character preview ("keep anything Claude must always see within the cap"); it states no cap for stderr.
- Fix: a nextest profile or flags that print failures only (`--status-level fail --final-status-level fail`), used by the
  hook. Needed in any case if A2's JSON form is adopted, where the 10 000-character cap applies.

### A4. `|| exit 2` turns every failure into a block, including a missing tool (minor)

- Where: `.claude/settings.json:19`, `.codex/hooks.json:19`.
- Evidence: `cd ... && just ... || exit 2` exits 2 when `cd`, `git rev-parse` or `just` itself fails (exit 127 in a clone
  where `just setup` did not run). CC-H: "Check this value [`stop_hook_active`] or process the transcript to avoid blocking
  on a condition that will never resolve." Claude Code ends this after 8 continuations; CX documents `stop_hook_active` but
  no cap (none found on the page).
- Fix: owner decision between strictness and loop safety. The form the sources give is CC-G "Stop hook hits the block cap":
  "Parse the `stop_hook_active` field from the JSON input and exit early if it's `true`". For Codex, at least Limits item 12
  should say that no cap is documented.

### A5. PostToolUse formats the whole package on every edit, of any file type (minor)

- Where: `.claude/settings.json:9`, `.codex/hooks.json:9`; `ENGINEERING.md:55` ("as in the hooks guide's ...").
- Evidence, CC-G "Auto-format code after edits": "The command extracts the edited file path with `jq` and passes it to
  Prettier" (`f=$(jq -r '.tool_input.file_path') && npx prettier --write --ignore-unknown "$f"`). The project hook runs
  `cargo fmt` on the package after an edit to any file (Markdown included). Cost is 0.2 s, so this is accuracy of the
  "as in" wording, not a bottleneck. On Codex, `tool_input` of `apply_patch` is a patch, not a path, so whole-package
  formatting is the form that works for both (Inference).
- Fix: none required; reword `ENGINEERING.md:55` to "after the hooks guide's ..., on the whole package".

### A6. Protocol check: correct

- Claude Code Stop (Evidence): the command is the documented example with another check, CC-B: `"command": "pnpm tsc
  --noEmit 1>&2 || exit 2"`; exit 2 on Stop "Prevents Claude from stopping" (CC-H); `$CLAUDE_PROJECT_DIR` is "the project
  root where the session started" (CC-H); matcher `Edit|Write` is the guide's matcher (CC-G); Stop takes no matcher (CC-G).
- Codex (Evidence, CX): `.codex/hooks.json` is the "Trusted project" location; "For `apply_patch`, `matcher` values can
  also use `Edit` or `Write`"; "Commands run with the session `cwd`", "prefer resolving from the git root", which
  `$(git rev-parse --show-toplevel)` does; Stop "expects JSON on `stdout` when it exits `0`", and `1>&2` leaves stdout
  empty ("Exit `0` with no output is treated as success"); "You can also use exit code `2` and write the continuation
  reason to `stderr`"; default timeout "`600` seconds for most hooks".
- git (Evidence, GIT): "it changes its working directory to ... the root of the working tree", so `just` finds the
  justfile; a non-zero exit aborts the commit or push. `just test` passes with `GIT_DIR` and `GIT_INDEX_FILE` exported
  (ran it: 499 passed).
- `cargo fmt` on a syntax error exits 1, a "Non-blocking error" on Claude Code (CC-H) and "marks the hook run as failed,
  reports the error, and continues" on Codex (CX).

### A7. pre-push does not skip a push that only deletes refs (minor)

- Where: `.githooks/pre-push:1-6`.
- Evidence: RUSTPP reads stdin and exits 0 when every line is a delete ("Skipping tidy check for branch deletion");
  GIT: "If a ref is to be deleted, the <local-ref> will be supplied as (delete)". The project hook never reads stdin, so
  deleting a remote branch is refused on a dirty tree and otherwise runs lint and tests. `ENGINEERING.md:59` says "as
  rust-lang/rust's `src/etc/pre-push.sh` does", which holds for the dirty-tree refusal (same `git status --porcelain
  --untracked-files=no` test) but not for this part.
- Fix: copy RUSTPP's delete loop, or record the difference in Limits item 12.

### A8. ENGINEERING.md accuracy (minor, four places)

- `ENGINEERING.md:59`: "so the checks run on committed content" is not true for untracked files: the hook ignores them in
  the dirty test but ast-grep, typos, Cargo's target discovery (`tests/<name>.rs`) and `mod` resolution read them. Limits
  item 12 (`ENGINEERING.md:91-92`) says "ignores untracked files", which reads as harmless. Evidence: `.githooks/pre-push:2`,
  `justfile:15` (`--no-ignore` flags). Fix: say that an untracked file can make the hook pass or fail differently from
  the pushed commit.
- `ENGINEERING.md:60`: "the only place coverage, cargo-deny and mutants run" omits `ast-grep test` (`justfile:9`), which
  also runs nowhere else.
- `ENGINEERING.md:100`: "besides the agents' hooks and the pre-push hook" omits the pre-commit hook.
- `ENGINEERING.md:41` (R15): "`INSTA_UPDATE=no` in `just check`" is now also in `just test` (`justfile:24`), which is
  what the hooks run.
- Correct as written (Evidence): the Stop quotes (CC-H, CC-B), the Codex sentence (CX), the cargo-husky sentence (HUSKY:
  "cargo-husky generates a hook script which runs `cargo test` by default"; `prepush-hook` Enabled), the 8-continuation
  cap and 600 s default (CC-H), "a Codex `continue: false` ... takes precedence" (CX), mutants.rs "ci".
- `research/2026-11-21-claude-hooks/findings.md` Part 4 describes `check-quick`, which is neither in the committed
  justfile (`check-changed`) nor in the current one; the Addendum corrects the current state. Minor.

### A9. Justfile: minimal apart from A1

Six recipes, each called by a hook, by `check`, or by AGENTS.md. `fast` has no hook caller but is the non-mutants half of
`check`. No finding.

## B. No bottleneck

### B1. Hook run time: no hook stalls work (no finding)

Evidence: table above. Per edit 0.2 s; per turn 1.7 s warm, 4.7 s after a source edit, 52 s worst case; commit 0.3 s;
push about 2 s. All far below the 600 s default timeout of both tools (CC-H, CX). The previous pre-push (`just check`,
about 45 minutes) and the previous Stop hook (`just check-changed`, timeout 1800) are gone.

### B2. The 45-minute gate still stands in AGENTS.md, by hand, for every change (major)

- Where: `AGENTS.md:18-19`; `ENGINEERING.md:21`, `ENGINEERING.md:60`; `justfile:4-6`.
- Evidence: "A change is done only when `just check` passes; run it before finishing." `just check` is `just fast` plus
  the full `cargo mutants`. The bottleneck moved from the push to the agent's own "done" step; it applies to a
  documentation-only change as well, and nothing scopes mutants to the diff any more (the removed `check-changed` did).
- Source: MUT-D: "You can use cargo-mutants --in-diff to test only mutants generated from recently changed code." and
  "Before submitting code, check your uncommitted changes with git diff." MUT-CI: full runs "on PRs or on the development
  branch".
- Fix: owner decision on what "done" requires. The sources-backed shape is `cargo mutants --in-diff` for the change and the
  full run where MUT-CI puts it (see C2).

### B3. Stop hook blocks on failures the turn did not cause (minor)

- Where: `.claude/settings.json:19`, `.codex/hooks.json:19`.
- Evidence: CC-G: "`Stop` hooks fire whenever Claude finishes responding, not only at task completion." The hook has no
  guard, so a question-only turn, or one agent of several sharing this working tree, is sent back to work when another
  writer's half-finished edit fails clippy or a test. The cap is 8 consecutive blocks, and "The count of consecutive
  continuations resets each time Claude calls a tool" (CC-H), so an agent that keeps calling tools is not released by it.
- Inference: with several agents in one tree (as in this session) concurrent Stop hooks also queue on Cargo's build lock;
  each waits, none fails.
- Fix: none that keeps strictness; this is the intended cost of a per-turn gate. Record it in Limits item 12. An owner
  decision if agent teams in one tree are a normal way of working.

### B4. PostToolUse on a half-finished edit: no stall (no finding)

Evidence: `cargo fmt` on an unclosed delimiter exits 1 in 0.19 s with the error on stderr; non-blocking on both tools
(A6). `cargo fmt` takes no build lock, so it does not wait for a concurrent build (Inference from 0.2 s runs while other
agents were building).

### B5. Git hooks check files that are not part of the commit or push (minor)

- Where: `.githooks/pre-commit:2`, `.githooks/pre-push:6`, `justfile:15`, `justfile:18`.
- Evidence: `just lint` reads the working tree with every ignore rule off, so an unstaged change or an untracked scratch
  file with a typo, a comment or a compile error stops a commit that does not contain it. PCR and TYPOS are written for
  the pre-commit framework, which checks staged content (`types: [rust]`, `pass_filenames`); the project hook has no such
  filter. Recorded in Limits item 12 for pre-commit; not recorded for untracked files (A8).
- Fix: document (cheap), or owner decision to check the index instead of the tree.

### B6. Codex trust (no stall; strictness point, see C4)

Evidence, CX: "new or changed hooks are marked for review and skipped until trusted." A skipped hook does not block.

## C. Still strict

### C1. Where each rule is enforced now

Stop = both agents' Stop hooks (`just clippy test`). Commit = pre-commit (`just lint`). Push = pre-push (`just lint test`).
Hand = `just check`, run by the agent because AGENTS.md says so.

| Rule | Automatic | Hand only |
|---|---|---|
| R1 toolchain | every cargo call (all hooks) | |
| R2 layout | Cargo (all hooks) | review part |
| R3, R4 rustc lints | Stop, Commit, Push (clippy) | |
| R5 Clippy | Stop, Commit, Push | |
| R6 lint attributes (ast-grep) | Commit, Push | not at Stop (A1) |
| R7 `[lints.cargo]` | Stop, Commit, Push | |
| R8 rustfmt | PostToolUse fixes; Commit, Push check | not checked at Stop |
| R9 no print macros | Stop, Commit, Push | no-I/O part: review |
| R10, R11, R13 | Stop, Commit, Push (clippy) | |
| R12 test modules (ast-grep, compiler) | Commit, Push; compiler part at Stop | ast-grep part not at Stop |
| R14 fixtures | Stop, Push (tests) | |
| R15 snapshots | Stop, Push (`INSTA_UPDATE=no` in `just test`) | |
| R16 properties | run at Stop, Push | existence: review |
| R17 coverage 90% | none | `just check` |
| R18 mutants | none | `just check` |
| R19 comments (ast-grep) | Commit, Push | not at Stop (A1) |
| R20 cargo-deny | none (Clippy `cargo` group covers wildcards and duplicate versions at Stop) | `just check` |
| R21 typos | Commit, Push | not at Stop (A1) |
| R22 tool versions | nextest and just minimums at every run | |
| R23 exit status, findings | Stop, Push (tests) | |
| ast-grep rule tests (`ast-grep test`) | none | `just check` |

### C2. Coverage, cargo-deny, mutants and `ast-grep test` are enforced by no hook (major; owner decision)

- Where: `justfile:4-12`; `ENGINEERING.md:60`; `AGENTS.md:18`.
- Previous state (Evidence, `git diff`): pre-push ran `just check` (all four, full mutants); the Stop hook ran
  `just check-changed`, that is `just fast` (coverage, deny, `ast-grep test`) and `cargo mutants --in-diff` on the changed
  `src` lines. Now all four depend on the agent following one sentence in AGENTS.md.
- Is that the recommended placement?
  - Full mutants out of the hooks: yes. MUT-CI places it in CI: "Checking that all mutants are caught, on PRs or on the
    development branch", and limits PR runs "because mutant tests can take a long time". The findings file counted no
    hook running cargo-mutants in 229 Rust repositories.
  - But the same sources place these checks in CI, and this project has none (no `.github/`; `ENGINEERING.md:100`).
    COV's only documented automation is a workflow `on: [pull_request, push]`. Without CI, the enforcement is an
    instruction, and CC-B says of instructions: "A line like `Always typecheck before you finish` in this file works most
    of the time, not every time." So today this is a strictness hole against principle 1 ("Machines enforce") and
    principle 7, not a recommended end state. `ENGINEERING.md:60` states it openly ("until CI is decided").
- Sources-backed fixes, each a separate owner decision:
  1. CI (or a scheduled local run) for `just check`: MUT-CI, COV. Whether CI exists is the owner's open decision
     (`ENGINEERING.md:100`).
  2. Mutants on the diff before pushing: MUT-D, "Before submitting code, check your uncommitted changes with git diff" and
     "In CI, or locally, check the diff between the current branch and the base branch". Caveat from the same page:
     "they're not a substitute for a full test run" and "a diff that only deletes or changes test code won't cause any
     mutants to run". Run time here is unmeasured.
  3. cargo-deny at commit only when the manifests change: DENY's own hook is `files: Cargo\.(toml|lock)`,
     `args: ["--all-features", "check"]`. Advisories also change with time, which only a scheduled run or CI catches
     (Inference).
  4. Coverage at push: `cargo llvm-cov nextest` runs the tests itself (COV: it supports "`cargo nextest`"), so in pre-push
     it would replace `just test`, not add a second test run. Cost is an instrumented build; unmeasured here. HUSKY and
     RDG ("automatically run `./x test tidy` on each push") support cheap checks at push, not specifically coverage
     (Inference for coverage).
  5. `ast-grep test` belongs with `lint` if it is as fast as the scan (unmeasured); it matters only when `lints/` changes.

### C3. Stop is weaker than it needs to be, and can fail open (major)

A1 (five rules not checked per turn at a cost of 0.2 s) and A2 (a failure whose text names a missing file is treated as
non-blocking). Both have fixes that cost no time.

### C4. Ways around the automatic checks that remain (minor; all but two are recorded in Limits item 12)

- Recorded: `--no-verify`; pre-commit reads the working tree, not the index; pre-push checks the checked-out commit;
  the 8-continuation cap; a timed-out hook is dropped (CC-H: "a timed-out hook renders no decision").
- Recorded elsewhere (`ENGINEERING.md:57`, `:62`): Codex skips an untrusted or changed hook (CX); git hooks exist only
  after `just setup`. After this change the Codex hooks are new hashes, so they do not run until the owner trusts them
  again (Evidence: CX quote in B6).
- Not recorded: an untracked file needed by the pushed commit (for example a new module file that was never added) passes
  pre-push locally while the pushed commit does not build (A8). Stop hooks do not fire "on user interrupts" (CC-G), so an
  interrupted turn is unchecked until the next one.

## Verdicts

- A. Accurate and clean: protocols, cwd, exit codes and matchers are correct for all three tools and the quotes hold; not yet exact, because Stop omits ast-grep, fmt-check and typos (0.2 s) and its exit-2 form can fail open on "No such file or directory".
- B. No bottleneck: yes for every hook (0.2 s per edit, 2 to 5 s per turn, 52 s worst case, seconds at commit and push); the 45-minute full gate remains as the hand-run "done" rule in AGENTS.md for every change.
- C. Still strict: weaker than before; coverage (R17), mutants (R18), cargo-deny (R20) and `ast-grep test` now rest on an instruction alone, which the sources accept only with CI, and CI is an open owner decision.
