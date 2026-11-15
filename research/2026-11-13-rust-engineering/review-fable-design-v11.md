# Review of design v11 (Fable, 2026-11-15)

**Verdict: ready after listed fixes.** No blocker, no high. One medium (D4 and D10 collide at the crate roots), six low (wording and one application step). Section 7 applied to a fresh copy of the real repository, with its old build output, passes `just check` (exit 0) once step 1 is corrected.

Work copies: `/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/809f6dcb-2e1a-4a30-8c65-e046445a93dd/scratchpad/fable-v11-work/` (`fresh` = real repository with section 7 applied, `proto`, `proto2`, `sg` = ast-grep snippets, `ctl` = control logs). Nothing outside it was modified.

## Findings

### Medium

**M1. D4 and D10 together: `src/lib.rs` and `src/main.rs` both resolve `#[cfg(test)] mod tests;` to `src/tests.rs`.**
- The Book's listings put code in both roots (`search` in `lib.rs`; `Config`, `build`, `run` in `main.rs`), so unit tests for both are ordinary. Under D4 they claim the same file.
- Evidence (prototype: a function plus `#[cfg(test)] mod tests;` in each root, `src/tests.rs` testing the library's): ast-grep passes; `cargo clippy --all-targets` gives `error[E0432]: unresolved import `super::double` --> src/tests.rs:1:5`, `could not compile `emberdeck` (bin "emberdeck" test)`.
- Fix: one sentence in ENGINEERING.md R2 or R12 saying which root owns `src/tests.rs`. The smallest is "`src/lib.rs` only declares modules", which leaves `src/tests.rs` to `main.rs`. Which root is the owner's choice.

### Low

**L1. Step 1 fails as written.** `mv crates/emberdeck-cli/tests/cli.rs tests/cli.rs` on the real tree: `mv: cannot move … to 'tests/cli.rs': No such file or directory` (there is no `tests/` at the root). Fix: `mkdir tests` first.

**L2. Section 2 row 7 still misdescribes `unreachable_pub`.** The row says "public items of a library for other crates". rustc: it "triggers for `pub` items not reachable from other crates". Not enabling it is fine: an unused `pub fn` in a private library module is already a `dead_code` error (run). Fix: correct the row's wording.

**L3. Limit 8 is narrower than the behaviour.** It names a `pub` item "at the root of `src/main.rs`". Run: with `pub mod cli;` in `main.rs`, an unused `pub fn` and `pub struct` inside `src/cli.rs` also pass Clippy (exit 0). Fix: "or in the binary under `pub` modules".

**L4. C3's withdrawal is correct for `[lints]`, but the lint does work on the binary target alone.**
- Reproduced C3: with the lint in `Cargo.toml`, a library method used only by `main.rs` fails in `lib test` ("in binaries, they cannot, so this `pub` item is unused"); `cargo clippy --lib` and `--bins` pass, `--tests` fails.
- Run: `cargo clippy --bins --locked -- -D dead_code_pub_in_binary` passes that same tree and rejects `pub fn unused_root() {}` in `main.rs` ("function `unused_root` is never used").
- This sets a lint level outside `Cargo.toml`, which D8 excludes as written. No change needed; record it in C3 as the alternative considered, for the owner.

**L5. R12 says integration tests "run the binary"; the Book section D10 follows says more.** Book 11.3: "Using that structure, integration tests *can* test the library crate with `use`". Run: `tests/id.rs` with `use emberdeck::id::Id;` passes the whole check (8 tests, 7 mutants caught). No tool enforces the restriction and no decision D1–D11 states it. Fix: "run the binary or use the library", or record the restriction as an owner decision.

**L6. R11 says "no `mod.rs`", but the lint does not fire in `tests/`.** Run: `tests/common/mod.rs` (Book 11.3's form for shared integration-test helpers) passes Clippy; `src/extra/mod.rs` and `src/cli/sub/mod.rs` fail. That is the useful behaviour: the alternative `tests/common.rs` is built as its own test target and fails there. Fix: R11 "in `src/`".

## Answers to the five questions

1. Sources: rows 1, 2, 5, 6, 8, 9, 10, 11, 12 are read correctly. Row 7 is not (L2).
   - Book 12.3: at the end of the chapter only `search` is in `src/lib.rs` (Listing 12-13); `Config`, `build` and `run` stay in `src/main.rs` (Listing 12-14), as the plan says.
   - Clippy lint configuration: nine `*-in-tests` options exist; none names `panic_in_result_fn`, `unwrap_in_result` or `arithmetic_side_effects`.
   - `dead_code_pub_in_binary`: the plan's quote is the `rustc -W help` line; the lint docs add "This lint only applies to executable crates."
2. Correctness: every configured item behaves as claimed. C3 reproduces; the new `test-module` branch, the `src/**/tests/**` ignore, the doc-section allows, coverage and mutants over lib + bin all work. Limit 8 holds but is worded too narrowly (L3).
3. Application: passes after L1's fix. Without step 5 the check fails at coverage as the plan says (`crates/emberdeck-cli/src/main.rs` 0.00%, total 18.18%); after `cargo clean` it passes. I did not run `just setup` itself.
4. Contradictions: M1 (D4 with D10), L5 and L6 (draft wording). None other with D1–D11.
5. ast-grep rules: no false positive or negative found on ordinary Book-structure code. `test-module` accepts `#[cfg(test)] mod tests;` with a marker comment, a second attribute, `pub(crate)`, or nested in another module, and rejects the six new invalid forms. `comment` and `lint-attribute` are unchanged from v10.

## Limits (out of scope)

- The same module file declared in both `lib.rs` and `main.rs` compiles twice; it fails only if the binary's copy has unused items.
- Production code under `src/tests/` is ignored by `test-module` and left out of coverage (already Limit 5 in part).

## Verified, no defect

- All 27 control runs reproduce on a private copy with the steps and messages section 6 lists (H at coverage, I at mutants, W, X, X2 at coverage, Y at Clippy, T and U at ast-grep, R, S, V pass).
- `ast-grep test`: 26 + 15 + 32 cases pass.
- A test returning `Result` that uses only `?` passes Clippy; one with `assert_eq!` fails (control Y), as R5 states.
- `fresh` matches `v11-real` outside build output; no stale reference to `ARCHITECTURE.md`, `xtask` or old rule numbers remains outside `research/`.
- matklad's scope sentence and the thiserror README sentence are quoted correctly.
