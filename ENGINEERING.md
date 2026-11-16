# emberdeck engineering rules

Rules for writing emberdeck's Rust code. Every rule names what enforces it; "review" marks what no tool decides, and a
reviewer of another model checks it. Owner decisions of 2026-11-13 to 2026-11-15; design and evidence:
`research/2026-11-13-rust-engineering/design-v12.md`.

## Principles

1. **Machines enforce, text explains the rest.** A rule a tool can check is a configured feature of an established tool
   and fails `just check`. Standard rustc and Clippy lints come first; an ast-grep rule exists only for an owner
   decision that no lint expresses.
2. **No panics, no `unsafe`.** Failures are values.
3. **Logic in the library, running in the binary.** As the Rust Book separates a binary project, `src/lib.rs` holds the
   logic: checks take text and return findings, and are tested with text in memory. `src/main.rs` runs the program:
   arguments, reading files, output, exit status.
4. **Deterministic.** The same input gives the same output and exit status on every machine: pinned toolchain and tools,
   locked dependencies, no dependence on time, hashing or directory order.
5. **Every behaviour is pinned by a test.** Each check has a passing and a failing fixture; output formats are
   snapshotted; invariants are property-tested; every mutant must be caught.
6. **Few, audited dependencies.** A dependency must earn its place; its licence, source and advisories are checked.
7. **One definition of done.** `just check` runs every check; a change is done only when it passes.

## Rules

| # | Rule | Enforced by |
|---|---|---|
| R1 | Rust 1.100.0 with `rustfmt`, `clippy`, `llvm-tools`; `rust-version = "1.100"` | `rust-toolchain.toml`; Cargo |
| R2 | One package, `emberdeck`, edition 2024, in Cargo's standard layout with its target discovery as it is: `src/main.rs` (the binary), `src/lib.rs` (the library, created with the first check in phase 1), their modules, integration tests `tests/<name>.rs` | `Cargo.toml`; review |
| R3 | No `unsafe` | `[lints.rust] unsafe_code = "forbid"` |
| R4 | Every lint warning is an error, unused code included (`dead_code`) | `[lints.rust] warnings = "deny"` |
| R5 | Clippy groups correctness, suspicious, style, complexity, perf, pedantic and cargo at `deny`; nursery off (Clippy: "buggy or need more work"); `missing_errors_doc` and `missing_panics_doc` allowed (they ask for doc sections; R19 bans doc comments). Restriction lints at `deny`: `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `unreachable`, `dbg_macro`, `print_stdout`, `print_stderr`, `indexing_slicing`, `string_slice`, `arithmetic_side_effects`, `panic_in_result_fn`, `unwrap_in_result`, `exit`. Tests may use `unwrap`, `expect`, `panic` and indexing; `panic_in_result_fn`, `unwrap_in_result` and `arithmetic_side_effects` have no test exemption, so a test that asserts or unwraps returns `()` | `[lints.clippy]`; `clippy.toml` (`allow-*-in-tests`) |
| R6 | Lint levels are set only in `Cargo.toml` `[lints]`: no `allow`, `expect`, `warn`, `deny` or `forbid` attribute in source, also inside `cfg_attr` and as a raw identifier (`r#allow`) | ast-grep `lints/lint-attribute.yml` |
| R7 | Manifest is clean: no unused dependencies, unknown lints or misleading Unicode | `[lints.cargo]` |
| R8 | Formatting is rustfmt's, style edition 2024 | `rustfmt.toml`; `cargo fmt --check` |
| R9 | The library does no I/O (principle 3); nothing prints with `print!`-family macros (output goes through `std::io` handles) | review; `print_stdout`, `print_stderr` |
| R10 | No `HashMap` or `HashSet`: their iteration order is random | `clippy.toml` `disallowed-types` |
| R11 | In `src/`, modules are `a.rs` with `a/`; no `mod.rs` (the Book's `tests/common/mod.rs` stays allowed) | Clippy `mod_module_files` |
| R12 | In `src/`, unit tests are only in `<module>/tests.rs`, declared `#[cfg(test)] mod tests;` in `<module>.rs`; their helpers are in that file or in `<module>/tests/<name>.rs`. `src/tests.rs` belongs to `src/lib.rs`; `src/main.rs` has no unit tests (both roots declaring `mod tests` resolve to the same file and fail to compile). Integration tests are `tests/<name>.rs`; they use the library or run the binary | ast-grep `lints/test-module.yml`; the compiler (both roots); review (`src/main.rs` alone) |
| R13 | Test and production builds compile the same code: no `cfg!` (so no `debug_assert!` family), no `cfg(not(test))` | `clippy.toml` `disallowed-macros`; Clippy `cfg_not_test` |
| R14 | Each check has at least one passing and one failing fixture, `tests/fixtures/checks/<check>/pass` and `fail` | `tests/checks.rs`: every `Check` variant, listed through its serde variant index, has a name from an exhaustive `match` and one fixture directory |
| R15 | Machine-readable output is pinned by insta snapshots; a new or changed snapshot fails | `INSTA_UPDATE=no` in `just check` |
| R16 | Parser and fingerprint invariants are proptest properties; regression files committed | review |
| R17 | Line coverage: total at least 90%, each file above 90% | `cargo llvm-cov nextest --fail-under-lines 90 --fail-under-file-lines 90` |
| R18 | No missed mutants: over the whole package in `just check`; in `just check-changed`, over the lines of `src/` changed since the last pass | `cargo mutants`; `.cargo/mutants.toml` |
| R19 | No comments in Rust code except `@ed(<uuid>)` markers, line or block form, with a lowercase UUIDv4; no doc comments | ast-grep `lints/comment.yml` |
| R20 | Dependencies: no advisories, no yanked, unmaintained or unsound crates, no wildcards; crates.io only. Among the crates the binary is built from, no duplicate versions and licences MIT, Apache-2.0, Unicode-3.0, Zlib (cargo-deny leaves out dev-dependencies by default: they are "not part of binary artifacts") | `cargo deny --locked check --deny warnings`; `deny.toml` |
| R21 | No typos outside `research/`, `target/`, `mutants.out*` and `.git/`, hidden and ignored files included | typos; `_typos.toml` |
| R22 | Tools at fixed versions | `cargo install --locked just@1.59.0`, then `just setup`, installs them; at run time nextest (`.config/nextest.toml` `nextest-version`) and just (`minimum-version`) check a minimum version |
| R23 | Checks return findings, never errors; `src/main.rs` turns a failure to read the bundle or write the findings into a message on stderr. Exit status: 0 without findings, 1 with findings, 2 on an error. A closed output pipe ends the output quietly | tests (`tests/check.rs`, `tests/filesystem.rs`) |

## Where `just check` runs

| Where | Mechanism |
|---|---|
| Claude Code, every turn | `.claude/settings.json` `Stop` hook runs `just check-changed`, which compares the working tree (tracked and untracked files, `.gitignore` applied) with the one the last pass checked (a Git tree ID in `target/check-passed`, written by `just check` and `just check-changed`): unchanged, or changed only under `research/`, runs nothing; changed only in top-level `.md` files runs `typos`; any other change runs `just fast` (every step but mutants) and `cargo mutants` on the lines of `src/` that changed; no earlier pass runs `just check`. A failure exits 2, which "Prevents Claude from stopping" |
| Codex, every turn | `.codex/hooks.json` `Stop` hook runs the same; exit 2 with the reason on stderr continues the turn. Codex runs a project hook only after the owner trusts it (`/hooks`), again after each change |
| `git push` | `.githooks/pre-push` runs `just check`; a failure stops the push. `just setup` sets `git config core.hooksPath .githooks`, so the hook is active only in a clone where `just setup` ran |

## Limits

No configured tool rejects the following; review checks them:

1. Lint levels set outside source attributes: inside a macro's input or a `macro_rules!` body, or by `RUSTFLAGS` or a
   `.cargo/config.toml`. A pedantic lint that misfires can be allowed only for the whole package, in `Cargo.toml`.
2. Code that rustfmt or Clippy skip: `#[rustfmt::skip]`, `#[automatically_derived]` on a hand-written `impl`,
   `clippy::` tool attributes.
3. Code compiled differently for tests: `#[cfg(test)]` on items other than test modules, `#![cfg(test)]` inside a
   module, `#[cfg_attr(test, cfg(test))]`, `core::cfg_select!`; test attributes other than `#[test]`
   (`#[tokio::test]`, `#[rstest]`, `#[test]` inside `proptest! { … }`) outside test files.
4. Code outside the scanned files: `include!`, `#[path]`, symbolic links, target paths in `Cargo.toml`.
5. Coverage and mutation exemptions: `#[mutants::skip]` with the `mutants` crate, code inside `cfg_select!`, code that
   `#[path]` places in a file cargo-llvm-cov leaves out of its report (`tests.rs`, a directory `tests`, `examples` or
   `benches`).
6. Comment rule gaps: `#[doc = "…"]` attributes, ast-grep's `// ast-grep-ignore` comment, files ast-grep cannot parse.
7. I/O in the library (R9), logic in `src/main.rs`, and I/O or hashing done inside a dependency.
8. Unused exported items: `dead_code` checks only "unused, unexported items", so an unused `pub` item in a public
   module of the library, at the root of `src/main.rs` or inside a `pub mod` of the binary is not an error. Coverage
   (R17) and mutants (R18) still catch one with code to run or mutate; one without, such as an empty function or a
   type, passes while its file stays above 90%.
9. The machine: environment variables (`RUSTFLAGS`, `LLVM_COV_FLAGS`, …), global Cargo configuration, tool binaries.
10. Warnings that are not lints (an unused manifest key) do not fail the build.
11. Tool versions: at run time only nextest and just check theirs, and only a minimum.
12. Hooks: `git push --no-verify` skips the pre-push hook. Claude Code ends a turn after 8 consecutive Stop-hook continuations (the count resets at each tool call)
    and drops a timed-out hook (1800 s); a Codex `continue: false` from another hook takes precedence.
13. Panics inside called functions.
14. Git worktrees or other checkouts placed inside the repository are scanned as part of it.

## Not decided

- Where checks run besides the agents' hooks and the pre-push hook (CI, before a merge): PLAN.md, "Decisions needed before phase 4".
- Release: licence, platforms, build and installation.
- A cooldown before new dependency versions are used (Cargo `[registry] global-min-publish-age`).
