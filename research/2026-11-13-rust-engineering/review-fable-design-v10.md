# Review of design v10 (Fable, 2026-11-15)

**Verdict: ready after listed fixes.** No blocker. One high (the source for S is read backwards), two medium, three low. Section 7 applied to a fresh copy of the real repository passes `just check` (exit 0).

Work copies: `/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/809f6dcb-2e1a-4a30-8c65-e046445a93dd/scratchpad/fable-v10-work/` (`fresh` = real repository with section 7 applied, `proto`, `proto2`, `sg` = ast-grep snippets, `ctl` = control logs). Nothing else was modified.

## Findings

### High

**H1. Section 2 row 1 misreads the Rust Book: 12.3 and 11.3 recommend `main.rs` + `lib.rs` for binary programs, so the Book cannot be the source for S.**
- Claim (row 1): the Book moves logic to `lib.rs` "so anyone else using our minigrep library" can call it, hence a library concern; v10 goes binary only.
- Evidence, Book 12.3, section "Separating Concerns in Binary Projects": "The organizational problem of allocating responsibility for multiple tasks to the `main` function is common to many binary projects. … Split your program into a *main.rs* file and a *lib.rs* file and move your program's logic to *lib.rs*." The stated reason is testing, not reuse: "Because you can't test the `main` function directly, this structure lets you test all of your program's logic by moving it out of the `main` function." The quoted "anyone else" phrase is a parenthesis: "which will let us (or anyone else using our `minigrep` library) call the searching function from more contexts".
- Evidence, Book 11.3, "Integration Tests for Binary Crates": "This is one of the reasons Rust projects that provide a binary have a straightforward *src/main.rs* file that calls logic that lives in the *src/lib.rs* file."
- Also: v9 recorded the `lib.rs` split inside owner decision D1 ("`src/main.rs` runs the program, `src/lib.rs` holds the logic"); v10's D1 drops that sentence under the same date.
- S itself works mechanically: unit tests in `tests.rs` reach all logic in a binary, and the whole check passes on the prototype. What it gives up is the Book's stated benefit only: `tests/` cannot `use` the logic.
- Fix: remove row 1's claim. Either keep v9's `main.rs` + `lib.rs` (the Book's form for a binary), or put S to the owner as a departure from the Book with its real reasons (D4 unit tests cover the logic; stricter `dead_code` in a binary), and restore or explicitly retire the `lib.rs` sentence of D1.

### Medium

**M1. P3's premise "in a binary nothing is exported" is false when a module is declared `pub mod` in `main.rs`; removing the two doc-lint allows then demands doc comments that R20 bans.**
- Evidence (prototype, v10 config, `pub mod id;` in `src/main.rs`, items `pub`): `cargo clippy` gives `error: docs for function returning `Result` missing `# Errors` section` (2), `error: docs for function which may panic missing `# Panics` section`, exit 101. The plan's own control (S3) used `pub(crate)` items only.
- Same cause, second false claim (section 4): "a function that `main` never reaches is a `dead_code` error". With `pub mod id;`, an unused `#[must_use] pub fn never()` and `pub struct Orphan;` pass Clippy (exit 0). Coverage catches the function later (`id.rs` 75%), nothing catches the type.
- Row 6 is also wrong about `unreachable_pub`: it is not a library-API lint. rustc: it "triggers for `pub` items not reachable from other crates". Run in the binary with a private `mod id;`: 6 × `error: unreachable `pub` item`. Removing it loses nothing a binary needs; only the stated reason is wrong.
- Fix: keep `missing_errors_doc = "allow"` and `missing_panics_doc = "allow"`, with the v9 reason (doc comments are banned), not the library reason. Run: with both restored, the `pub mod` tree passes Clippy. Correct section 4's sentence to "for items not `pub` under a `pub mod`", and add "`pub mod` in `main.rs` switches off `dead_code` for its `pub` items" to the limits.

**M2. `test-module` rejects `#[test]` in submodule files of a tests module.**
- Evidence: `src/id/tests/more.rs` with a `#[test]` gives `error[test-module]`. That path is where `mod_module_files` forces a submodule of `src/id/tests.rs` to live, so a large `tests.rs` cannot be split.
- Fix (run: whole check passes, 8 tests, no missed mutant): add `- src/**/tests/**/*.rs` to `ignores`. cargo-llvm-cov already treats that directory as test code.
- Related, no fix needed if intended: `#[cfg(test)] mod testutil;` and `#[cfg(any(test, feature = "x"))] mod support;` are rejected; shared test helpers must live in a module named `tests`.

### Low

**L1. R22 (ARCHITECTURE.md) keeps a source scoped to larger projects, and the audit does not list it.** matklad, "ARCHITECTURE.md": "If you maintain an open-source project in the range of 10k-200k lines of code, I strongly encourage you to add an `ARCHITECTURE` document". Same class as row 2. Fix: add the row and let the owner keep R22 as their own decision or drop it.

**L2. Clippy's own scope for the pedantic group assumes `#[allow]`, which D8 bans.** Clippy book: "If you enable this group, expect to also use `#[allow]` attributes generously throughout your code. Lints in this group are designed to be pedantic and false positives sometimes are intentional". D8 stands; the only outlet is a crate-wide level in `Cargo.toml`. Fix: one sentence in ENGINEERING.md R6 saying so.

**L3. Section 6's coverage row is evidenced by control H2, not H.** Re-run: `H-uncovered` fails at `cargo mutants` (exit 2); `H2-uncovered` fails at the coverage step. Wording only.

## Answers to the six questions

1. Source scope: rows 2, 3, 4, 5, 7, 8 are read correctly (quotes confirmed for matklad "Delete Cargo Integration Tests", the API Guidelines, the thiserror README, the Book on `#[cfg(test)]` in `tests/`). Rows 1 and 6 are not (H1, M1). L1 and L2 are remaining mismatches.
2. Correctness: every configured item behaves as claimed except the two claims in M1.
3. Application: yes. Steps 2–8 on a fresh copy give exit 0 (2 tests, 100% coverage, 1 mutant caught, `Cargo.lock` 35 → 22). Step 1: the five other tools are already installed at the pinned versions and re-installing `just` is a no-op ("already installed"); I did not run the full `just setup`, nor re-test that step 5 (`cargo clean`) is necessary.
4. Contradictions: D1's text differs from v9 (H1). None other between the plan, the drafts and D1–D9.
5. A1: correct, standard. A2: needed, with M2's fix. P1, P2: nothing mechanical is lost; thiserror's sentence is about frequency ("most often"), and deferring the decision is consistent with it. P3: removing the two rustc lints loses nothing; removing the two allows breaks `pub mod` (M1). S: workable, wrongly sourced (H1).
6. Rule accuracy: `comment` unchanged. `lint-attribute`: no false positive in clap, serde, thiserror, proptest, insta and `cfg_attr(…, serde(default = "allow"))` snippets; all stable positions caught. `test-module`: M2.

## Limits (out of scope)

- `#[tokio::test]`, `#[rstest]`, `#[test_case]`, `#[test_log::test]` and `#[test]` inside `proptest! { … }` in a non-test file are not matched by `test-module`.
- `mod tests;` without `#[cfg(test)]` is not matched; it normally fails on unused imports.
- `#[cfg_attr(test, clippy::allow(x))]` is matched by `lint-attribute` although it is not a lint attribute.
- `arithmetic_side_effects` has no in-tests exemption: `first + n` in a `tests/cli.rs` helper fails Clippy.

## Verified, no defect

- All 24 control runs reproduce on a private copy with the results the plan states (apart from L3).
- `test-module` file scope: `#[test]` in `src/main.rs` and `src/cli/args.rs` fails; `src/tests.rs`, a nested module inside `tests.rs`, and `tests/cli.rs` pass.
- `unwrap`, indexing and `panic!` in a non-`#[test]` helper of `tests/cli.rs` pass Clippy, as the plan says.
- `missing_debug_implementations` does fire in a binary under `pub mod` (run), so it is not a no-op there; removing it is the owner's P3.
- Claude Code cap, hooks docs: "after stop hooks have continued the turn eight times in a row, Claude Code overrides the next block and ends the turn."
- Clippy book on nursery: "contains lints which are buggy or need more work."
- `v10-files` lints, lint tests and `[lints]` tables are identical to the prototype's; `fresh` differs from `v10-real` in nothing outside build output.
