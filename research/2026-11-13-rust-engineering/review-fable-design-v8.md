# Review of design v8 (Fable, 2026-11-14)

Verdict: **not final**. Two settings fail on the structure the design itself requires (D1, D2), one owner-decision
text is factually wrong (D3), and one lint is broader than its row states (D4). All four are fixed by small edits;
the rest of the design ran as written.

Method: a scratch workspace built exactly as sections 2, 3 and 5 describe
(`/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/809f6dcb-2e1a-4a30-8c65-e046445a93dd/scratchpad/fable-v8`):
Rust 1.100.0, `engine` (`no_std` outside tests, thiserror, proptest unit tests in `src/path/tests.rs`, `tests/it/`)
and `cli` (clap derive, thiserror, insta tests in `tests/it/` running the real binary), today's `[workspace.lints]`
plus the five new Clippy lints and `warnings = "deny"`, today's `deny.toml`, the design's `justfile`, `sgconfig.yml`,
`lints/comment.yml`, the prototype `lint-tests/comment-test.yml`, `.cargo/mutants.toml`, `.config/nextest.toml`.
Tools: ast-grep 0.51.2, just 1.59.0, cargo-nextest 0.9.151, cargo-llvm-cov 0.9.1, cargo-deny 0.20.2,
cargo-mutants 27.1.0, typos-cli 1.52.2, clap 4.6.7, thiserror 2.0.21, proptest 1.12.0, insta 1.49.0.
"Run" below means I reproduced it there. Evasions (section 8) are not reported.

## Defects

### D1. `tests_outside_test_module = "deny"` rejects every test in `tests/it/` (run)

Section 5 sets the lint at `deny`; sections 3-4 put integration tests in `crates/*/tests/it/<name>.rs`, declared from
`tests/it/main.rs`. `just check` runs `cargo clippy --workspace --all-targets`, which lints the `it` targets.

Result with `mod check;` in `tests/it/main.rs`:

```
error: this function marked with `#[test]` is outside a `#[cfg(test)]` module
 --> crates/engine/tests/it/check.rs:5:1
  = note: requested on the command line with `-D clippy::tests-outside-test-module`
error: could not compile `engine` (test "it") due to 2 previous errors
error: could not compile `cli` (test "it") due to 6 previous errors
```

It fires on plain `#[test]` functions, on `proptest! { #[test] … }` and on `insta::assert_snapshot!` inside a test.
The Evidence cell ("run: a renamed `#[test]` outside a `#[cfg(test)]` module fails") was only run on `src/`; the
integration targets were not probed.

Blocks: phases 1-3 (each "done when" is a `tests/it/` file) and the cli tests.

Minimal change (run, Clippy passes): declare each integration module under the attribute in `tests/it/main.rs`,
and keep `main.rs` free of tests:

```rust
#[cfg(test)]
mod check;
```

Integration targets are always built with `--test`, so the attribute changes nothing at run time (nextest ran all
8 tests). It also puts helper functions in those files inside a test module, which is what `allow-unwrap-in-tests`
and the other `allow-*-in-tests` keys need. State this form in sections 3 and 4. The alternative is to drop the
lint; the first keeps the owner's intent.

### D2. Today's `deny.toml` rejects the `cli` → `engine` dependency (run)

`deny.toml` has `[bans] wildcards = "deny"` and no `allow-wildcard-paths`. Today `emberdeck-cli` does not depend on
`emberdeck-core`, so the "run" in section 5 never met a path dependency. With the dependency the structure requires:

```
error[wildcard]: found 1 wildcard dependency for crate 'cli'
24 │ engine = { path = "../engine" }
advisories ok, bans FAILED, licenses ok, sources ok        (exit 2; `just check` stops here)
```

The same happens with `engine.workspace = true` and `engine = { path = "crates/engine" }` in
`[workspace.dependencies]` (plus a `bug[unresolved-workspace-dependency]` diagnostic).

Blocks: phase 1, at the first commit where `cli` uses `engine`.

Minimal change, either one (both run, `bans ok`, exit 0):

- `[bans] allow-wildcard-paths = true` (cargo-deny applies it to `publish = false` crates, which both are), or
- a version on the path dependency: `engine = { path = "crates/engine", version = "2.0.0-alpha.0" }`.

Add the `deny.toml` change to section 7.

### D3. Section 10.2 states a cost that does not exist; `no_std` does not keep `std` out of dependencies (run)

"a YAML parser for frontmatter may have to be written inside the engine if no `no_std` parser exists" is wrong.
`#![no_std]` only stops the engine's own source from naming `std`; a dependency that uses `std` links normally on
a hosted target. Run: the `no_std` engine with `fnv = "1.0.7"` (default `std` feature) and
`fnv::FnvHashSet::default()` (a `std::collections::HashSet`) passes
`cargo clippy --workspace --all-targets --all-features` under the full lint set.

Consequences:

- The owner is asked to decide 10.2 on a false cost. Correct text: any YAML parser can be a dependency; `no_std`
  covers only code written in the engine; what a dependency does is review (already section 8, item 11).
- Section 3's "`crates/engine` (no I/O)" is enforced only for the engine's own code. Section 8.11 already says so;
  10.2 contradicts it.

Not a blocker; a correction of the text.

### D4. `disallowed-macros = ["core::cfg", "std::cfg"]` also rejects `debug_assert!` (run)

The row says "Same code in test and production builds … run: `cfg!(test)` fails". The setting bans every `cfg!`,
whatever its predicate, and every macro that expands to it:

```
error: use of a disallowed macro `core::cfg`
  --> crates/engine/src/path.rs:37:5
37 |     debug_assert!(!bytes.is_empty(), "probe");
```

So `debug_assert!`, `debug_assert_eq!`, `debug_assert_ne!` and `cfg!(windows)`-style platform checks in `cli` are
errors. Nothing in the design requires them, so nothing breaks; the row should state the real extent, or the owner
should confirm that `debug_assert*!` is meant to be banned. Clippy has no finer setting (inference: `disallowed-macros`
matches by path only).

Also: `disallowed_macros` is in Clippy's `style` group, which is already at `deny`; listing it in section 7 as a new
lint at `deny` is redundant (harmless). Only the `clippy.toml` entry is new.

## Verified as written (run unless marked)

| Claim | Result |
|---|---|
| `autolib`/`autobins`/`autoexamples`/`autotests`/`autobenches = false`, `build = false`, explicit `[lib]`/`[[bin]]`/`[[test]] name = "it"` in both crates | builds; nextest lists `engine`, `engine::it`, `cli::it` |
| `#![cfg_attr(not(test), no_std)]` with `cfg_not_test = "deny"` | no finding |
| `warnings = "deny"` beside `unsafe_code = "forbid"` and two `deny` lints at the same priority | no `lint_groups_priority` finding |
| `allow_attributes` + `allow_attributes_without_reason` with thiserror and clap derives, `proptest!`, `insta::assert_snapshot!` | clean |
| `#[expect(clippy::indexing_slicing, reason = "…")]` | accepted |
| `mod_module_files`, `a.rs` + `a/tests.rs`, `#[cfg(test)] mod tests;` | clean |
| proptest in `src/path/tests.rs`; regression file | written to `crates/engine/proptest-regressions/path/tests.txt`, as section 3 places it; typos passes over it |
| insta snapshots | written to `crates/cli/tests/it/snapshots/` |
| `INSTA_UPDATE=no cargo llvm-cov nextest --workspace --all-features --locked --fail-under-lines 90 --fail-under-file-lines 90` | runs; `cli/src/main.rs` 100% lines through the subprocess; `tests.rs` and `tests/` absent from the report; files with only derives (`args.rs`, `error.rs`) and `lib.rs` are not listed, so they do not trip the per-file floor |
| cargo-llvm-cov source lines | `--fail-under-lines` uses `<` (`src/report.rs:83-91`); per-file uses `percent > threshold` (`src/json.rs:207-213`); default ignore regex at `src/report.rs:943-947`. Line numbers off by at most 2 |
| cargo-mutants | `test_tool` (`src/options.rs:185`, flattened into the config), `all_features`, `cap_lints` (`src/config.rs`) are real keys; `cargo mutants --workspace`: 7 mutants, 6 caught, 1 unviable, exit 0, nextest used; `#[cfg(test)]`/test attributes skipped (`src/visit.rs:859-900`); it sets `INSTA_UPDATE=no` itself (`src/cargo.rs:51`) |
| thiserror `::core::fmt::Display` | `thiserror-impl-2.0.21/src/expand.rs:158` |
| `.config/nextest.toml` `nextest-version = { required = "0.9.151" }` | accepted |
| `ast-grep test --skip-snapshot-tests` | 15 cases pass (5 valid, 10 invalid) |
| `ast-grep scan --no-ignore … --globs '!crates/*/tests/fixtures/**' crates` | exit 0 on a clean tree with a commented fixture file; exit 1 on a planted comment in `tests/it/check.rs`, in a hidden directory, and in `src/` |
| `set minimum-version := '1.59.0'` | a real setting (`just-1.59.0/src/compile_error.rs:307`); the justfile parses and runs |
| `cargo deny --locked check --deny warnings` | flags valid; passes after D2 |
| typos with the six ignore keys `false` and the four `extend-exclude` entries | exit 0 |
| Claude Code hook command | exit 2 with the variable unset; exit 2 when `just check` fails; exit 0 with empty stdout when it passes |
| Codex hook command | exit 2 outside a repository |
| phase 2 "29 scenarios" | `sim/RESULTS-v14-raw.txt`: "29/29 passed" |

Not verified by me: the Claude Code "8 consecutive Stop-hook continuations" figure and the Codex `continue: false`
precedence (section 8, item 10); `just setup` (not executed; `cargo install a@x b@y` is documented Cargo syntax).

## Structure against PLAN.md phases 1-4

No structural blocker beyond D1 and D2. Points to record, none a defect:

1. Phase 1 output needs JSON (`render.rs`), so `serde_json` returns to `[workspace.dependencies]` with the first
   command; section 7 removes it now, which `unused_workspace_dependencies = "deny"` requires. Consistent.
2. Phase 2 needs SHA-256 (trust v14 §3); as D3 shows, any crate can supply it, `no_std` or not.
3. Phase 2 "pass against the tool": `it/trust.rs` tests the engine API, not the binary. Whether "the tool" means the
   binary is the owner's reading of PLAN.md; the structure allows either (`crates/cli/tests/it/`).
4. Package name `cli`: clap's derive takes the default command name and `--version` text from `CARGO_PKG_NAME`, so
   `#[command(name = "emberdeck")]` is needed (used in the probe). *(inference from clap's derive defaults for the
   `--version` text; the name attribute itself was run.)*

## Preferences and gaps (not defects)

1. Section 7 omits files that change: `deny.toml` (D2), `_typos.toml` (the ignore keys move from command flags into
   the file; today's file has only `extend-exclude`), `.claude/settings.json` and `.codex/hooks.json` (from
   `cargo xtask check --if-changed` to `just check`).
2. Tool versions are pinned only by `just setup`. `just check` verifies nextest (`required`) and just (a minimum,
   not a pin); cargo-llvm-cov, cargo-deny, cargo-mutants, typos and ast-grep are not compared, which today's R25
   `tools` step did. This is drift, not evasion.
3. `just setup` installs `just` with `just`: the first installation needs `cargo install --locked just@1.59.0` by
   hand.
4. `just check` stops at the first failing line; the xtask reported every failing step.
5. Decision 10.6 with the 1800-second hook timeout: the full mutation run grows with the code (7 mutants took 8 s
   plus a 3 s baseline here). When it passes 30 minutes the hook is dropped (section 8, item 10) and mutation stops
   gating; the earlier steps still fail fast. *(inference; not measured at phase-1 size.)* It also runs on turns
   that changed nothing, since `--if-changed` is gone.

## Minimal changes to reach final

1. D1: sections 3-4 state that `tests/it/main.rs` declares each module as `#[cfg(test)] mod <name>;` and holds no
   tests; correct the Evidence cell.
2. D2: `deny.toml` gains `allow-wildcard-paths = true` (or the path dependency carries a version); list it in
   section 7.
3. D3: rewrite 10.2's cost sentence.
4. D4: the `disallowed_macros` row names `debug_assert*!` and every `cfg!` as rejected.
5. Section 7: add `_typos.toml` and the two hook files.
