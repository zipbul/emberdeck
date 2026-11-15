# Review of design v9 (Fable, 2026-11-15)

**Verdict: ready after listed fixes.** No blocker. One high finding (a missing application step), one medium (the `test-module` rule), five low.

Work copies: `/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/809f6dcb-2e1a-4a30-8c65-e046445a93dd/scratchpad/fable-v9-work/` (`real` = the real repository with section 6 applied, `apply`, `proto`, `proto2`, `sg` = ast-grep snippets, `ctl` = control logs, `inst` = tool install). Nothing under the real repository, `v9-apply` or `v9` was modified.

## Findings

### High

**H1. Section 6 has no step that puts `just` and `ast-grep` on PATH; after application both hooks fail every turn.**
- Claim: "Run `just check`; it must pass" (step 5); hooks run `just check`.
- Evidence: `which just ast-grep` in the user's shell: `just not found`, `ast-grep not found`. They exist only in `scratchpad/tools/bin`, which is session-temporary. The Claude hook command without that directory on PATH: `bash: line 1: just: command not found`, `exit=2`, so the turn cannot end. `just setup` cannot bootstrap itself (the drafts' limit 10 says so, but section 6 has no step).
- Fix: add a step before step 5: `cargo install --locked just@1.59.0 ast-grep@0.51.2`. Reproduced into a scratch root with Rust 1.100.0: "Successfully installed just, ast-grep!", `just 1.59.0`, `ast-grep 0.51.2`. The other five tools are already in `~/.cargo/bin`.

### Medium

**M1. `lints/test-module.yml` matches the `cfg` attribute by regex over text: one false positive and two false negatives on non-evasive code.**
- Evidence (`ast-grep scan` over `fable-v9-work/sg/c/`, rule as in the plan):
  - False positive: `#[cfg(feature = "test-util")] pub mod support { … }` is reported (`\btest\b` matches inside the string).
  - False negative: a `cfg` that rustfmt wraps over several lines, `#[cfg(all(\n    test,\n    any(…)\n))] mod tests { … }`, is not reported (`.` does not cross a newline).
  - False negative: `#[cfg(test)]` / `// @ed(<uuid>)` / `mod tests { … }` is not reported; the marker is the one comment the repository allows, and `stopBy` stops at it. rustfmt leaves this form unchanged.
- Fix (run: all three corrected, the 10 existing cases still pass, no new match in the clap/serde/thiserror/proptest snippets): match the syntax tree instead of text.

```yaml
rule:
  kind: mod_item
  has:
    kind: declaration_list
  follows:
    stopBy:
      not:
        any:
          - kind: attribute_item
          - kind: line_comment
          - kind: block_comment
    kind: attribute_item
    has:
      kind: attribute
      all:
        - has: { kind: identifier, regex: '^cfg$' }
        - has:
            kind: token_tree
            has: { kind: identifier, regex: '^test$', stopBy: end }
```

Add the three forms to `lint-tests/test-module-test.yml`.

### Low

**L1. `deny.toml` is listed as unchanged but cites a rule number that moves.** `deny.toml:19`: `reason = "ENGINEERING.md R10: errors are typed enums"`; in the draft, typed errors are R9 and R10 is newtypes. Fix: change to R9 and drop `deny.toml` from the "Unchanged" list.

**L2. D4 is enforced only in part.** The rule rejects an inline body; it does not require the name `tests`. `#[cfg(test)] mod checks;` with `src/id/checks.rs` passes every step (inference from the rule text: it only matches a `declaration_list`). Either state this in ENGINEERING.md "Limits", or change R14's "Enforced by" to add "review" for the file name.

**L3. ENGINEERING.md R25 says "Tools at fixed versions", but both run-time checks are minimums.** `nextest-runner-0.129.0/src/config/core/nextest_version.rs:319`: "lets you specify the minimum required version"; just's setting is named `minimum-version`. Fix: word R25 as "installed at fixed versions by `just setup`; nextest and just refuse older versions".

**L4. ENGINEERING.md R23 lists the typos exclusions as `research/`, `target/`, `.git/`; `_typos.toml` also excludes `mutants.out*`.** Fix: add it to R23.

**L5. `--globs '!target/**'` is anchored to the repository root.** A `target/` elsewhere is scanned: a file `.claude/worktrees/w/target/debug/build/x/out/gen.rs` with a comment gives `error[comment]`. This is where Claude Code places worktrees. Fix, only if worktrees will be used: `--globs '!**/target/**'`.

## Answers to the five questions

1. Correctness: every configured item behaves as claimed, apart from M1 and the wording in L3.
2. Application: section 6 applied to a copy of the real repository gives a tree where `just check` exits 0 (2 tests, 100% coverage, 2 mutants caught, `Cargo.lock` 35 → 22 packages, byte-identical to `v9-apply`), provided H1's step is added.
3. Contradictions: L1, L3, L4. None with D1–D9. D5 is implemented exactly: total fails when `< 90` (`cargo-llvm-cov-0.9.1/src/report.rs`), each file must be `> 90` (`src/json.rs:211`).
4. Additions:
   - A1 is a standard Clippy feature and works. Clippy's `iter_over_hash_type` is a narrower standard alternative (it rejects only iteration); A1 is the stricter of the two and needs no change.
   - A2: I found no rustc, Clippy or rustfmt mechanism that rejects an inline test module; the rule is needed, with M1's fix.
   - A3: correct; `main.rs` is 100% covered through the subprocess.
   - `lint-attribute`: needed. Levels at `forbid` in `Cargo.toml` fail the prototype on clap's derive output (`allow(dead_code) incompatible with previous forbid`, `error[E0453]: allow(clippy::restriction) incompatible with previous forbid`, exit 101), and `forbid` does not reject a source `#[deny(...)]` (rustc accepts it). I did not check the plan's narrower statement about `forbidden_lint_groups`.
5. Rule accuracy:
   - `lint-attribute`: no false positive in clap, serde, thiserror, `should_panic(expected = …)`, proptest and insta snippets; all stable attribute positions are caught (item, inner, statement, field, variant, parameter, generic parameter, multi-line and nested `cfg_attr`, raw identifiers).
   - `test-module`: see M1.

## Limits (out of scope)

- `mod tests { #![cfg(test)] … }` (inner attribute) and `#[cfg_attr(test, cfg(test))] mod t { … }` are not matched by `test-module`.
- A lint attribute inside `proptest! { … }` or a `macro_rules!` body is not matched (already limit 1).
- A repository `.cargo/config.toml` with `rustflags` sets lint levels outside source; limits 1 and 8 name only `RUSTFLAGS` and global configuration.
- cargo-llvm-cov's default filter drops any path under a directory named `tests`, `examples` or `benches`, and any `tests.rs`, from coverage (`src/report.rs:947`); a production module with such a name is unmeasured.
- The control scripts run `git checkout -- .`, which reverts the prototype's uncommitted `(r#)?` change, so controls A–M ran against the earlier regex; the final rule is a superset and I tested it separately.

## Verified, no defect

- All 13 planted controls (A–M) reproduce on a private copy, each failing at the step the plan lists.
- `ast-grep test --skip-snapshot-tests` exits 4 when a case is wrong; `ast-grep scan` exits 1 on a match.
- Inline `mod checks { #[test] fn t() {} }` without `#[cfg(test)]` fails Clippy `tests_outside_test_module`; a nested module inside `src/id/tests.rs` passes Clippy and ast-grep.
- `debug_assert!` fails with "use of a disallowed macro `std::cfg`", as R15 states.
- `#[r#allow(clippy::unwrap_used)]` does suppress the lint (one error fewer with it than without).
- `std::collections::hash_map::HashMap` is caught by `disallowed-types`.
- `unwrap`, `expect`-style code, `panic!` and indexing pass in `tests.rs`.
- proptest 1.12.0 (`proptest!`, `prop_assert_eq!`), insta 1.49.0 (`assert_snapshot!`) and serde derive pass Clippy, `cargo deny` and coverage under this configuration.
- `[lints.cargo] unused_dependencies` fires: "unused dependency `thiserror`", exit 101.
- `src/**/tests.rs` is excluded from coverage and yields no mutants.
- Hooks: failing tree exits 2 with empty stdout; Claude hook without `CLAUDE_PROJECT_DIR` exits 2 with the message; Codex hook from `src/` finds the root; clean tree exits 0.
- Files listed as unchanged are byte-identical between the real repository and `v9-apply`, except the point in L1; the two moved tests are identical; AGENTS.md differs only in the check sentence.
- Not re-verified: the Claude Code "8 consecutive Stop continuations" figure and the Codex hook semantics (unchanged from v8).
