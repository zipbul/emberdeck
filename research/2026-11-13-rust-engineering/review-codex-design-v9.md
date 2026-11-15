**Ready after listed fixes.**

All experiments used copies under `codex-v9-work`. Below, `$W` denotes that directory; `ast-grep` and `just` were the supplied versions.

1. **High — Section 6 misses cleanup required by the current repository.**

   **Claim:** Applying the steps produces a passing tree.

   **Evidence:** After copying the real repository and applying the prescribed changes, `cargo build --offline; just check` failed coverage:
   ```text
   crates/emberdeck-cli/src/main.rs ... 0.00%
   TOTAL ... 63.64%
   error: recipe `check` failed on line 9
   ```
   The old workspace’s instrumented binary remained in the copied target directory. `cargo llvm-cov clean --workspace` did **not** fix this; `cargo llvm-cov clean` did. The subsequent full sequence passed: two tests, 100% coverage, two caught mutants.

   **Minimal fix:** Add `cargo llvm-cov clean` before the first post-migration check.

2. **Medium — `lint-attribute` rejects legitimate conditional derive attributes.**

   **Claim:** The rule identifies lint-level attributes, including those inside `cfg_attr`.

   **Evidence:** This valid thiserror declaration passes `cargo clippy --offline --all-targets --all-features`:
   ```rust
   #[derive(Debug, thiserror::Error)]
   #[cfg_attr(unix, error("warning: {warn}", warn = .0))]
   pub struct Conditional(String);
   ```
   But `ast-grep scan src` reports:
   ```text
   error[lint-attribute]: Lint levels are set only in Cargo.toml...
   ```
   The recursive identifier search mistakes the formatting argument `warn` for an attribute.

   **Minimal fix:** Match attribute names in `cfg_attr`’s attribute positions, including nested `cfg_attr`; do not search arbitrary descendant identifiers. Add this valid case.

3. **Medium — D4’s file-placement requirement is not enforced.**

   **Claim:** Section 5 and draft ENGINEERING R14 attribute `<module>/tests.rs` placement to the configured checks.

   **Evidence:** Adding `#[cfg(test)] mod checks;` to `src/lib.rs` and an ordinary unit test in `src/checks.rs` passes **the entire `just check` sequence**:
   ```text
   3 tests run: 3 passed
   TOTAL ... 100.00%
   2 mutants tested in 2s: 2 caught
   ```
   See [reproduction log](/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/809f6dcb-2e1a-4a30-8c65-e046445a93dd/scratchpad/codex-v9-work/wrong-test-location.log). Neither check requires the filename `tests.rs`.

   **Minimal fix:** Extend the unit-module check to require the prescribed external `tests` declaration, preserving the separate integration-test naming convention. Until then, accurately label filename placement as review-enforced.

4. **Medium — `test-module` confuses configuration text with the `test` predicate.**

   **Claim:** It rejects inline test-configured modules.

   **Evidence:** With the applied configuration:
   ```sh
   ast-grep scan --config "$W/applied/sgconfig.yml" "$W/feature_test.rs"
   ```
   rejects ordinary `#[cfg(feature = "test")] mod implementation {}` with `error[test-module]`. A feature named `"test"` is not `cfg(test)`.

   Conversely, `ast-grep scan --config "$W/applied/sgconfig.yml" "$W/multiline.rs"` exits **0** for a rustfmt-produced multiline `#[cfg(all(test, any(...)))]` inline module: `.*` does not cross newlines. Clippy separately rejects its test function, so this second reproduction is a rule-level gap, **not a demonstrated whole-gate bypass**.

   **Minimal fix:** Match configuration predicate structure instead of the textual regex; add string-value and multiline cases.

5. **Low — Section 6 deletes the tests before instructing their move.**

   **Claim:** Step 2 moves the existing tests unchanged.

   **Evidence:** Step 1 deletes `crates/`, including `crates/emberdeck-cli/tests/cli.rs`; step 2 then requests its contents.

   **Minimal fix:** Move or preserve the tests before deleting `crates/`.

**Verified, no defect**

- After coverage cleanup, the migrated copy passes all gates. Cargo-deny required a sandbox-only wrapper using a copied advisory database and `--offline`; this verifies the cached database, not a fresh advisory fetch. [Passing log](/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/809f6dcb-2e1a-4a30-8c65-e046445a93dd/scratchpad/codex-v9-work/reapplied-check.log).
- D5 is correctly configured: cargo-llvm-cov 0.9.1 uses total `< threshold` for failure and per-file `> threshold` for success (`src/report.rs:88`, `src/json.rs:211`).
- A1 uses a working standard mechanism: Clippy rejects `HashSet` with `use of a disallowed type`; no additional custom rule is needed.
- A2 addresses inline modules that `tests_outside_test_module` permits. No equivalent standard lint was established; its implementation needs the fixes above.
- D8 needs more than `clippy::allow_attributes`: direct probes rejected `allow` but accepted `expect`, `warn`, `deny`, and `forbid`. Blanket forbids reproduced derive failures for clap, serde, and thiserror.
- Ordinary clap/serde/thiserror derives, `proptest!`, inline insta snapshots, and nested test modules passed Clippy and nextest; ordinary forms passed ast-grep.
- A3 works and achieves measured 100% binary coverage. It is an optional organizational choice: the [Rust Book](https://doc.rust-lang.org/book/ch12-03-improving-error-handling-and-modularity.html#separating-concerns-in-binary-projects) also permits small argument parsing in `main`.
- The 52 supplied ast-grep cases pass; `debug_assert!` really is rejected through `disallowed-macros`.
- Both hook shell commands returned exit 2 with empty stdout on a forced failure. Their documented contracts agree with [Codex](https://learn.chatgpt.com/docs/hooks) and [Claude Code](https://code.claude.com/docs/en/hooks); actual lifecycle execution was not exercised.
- No additional D1–D9 contradiction was established beyond the D4 enforcement claim.

**Limits (out of scope)**

- Macro-hidden attributes, source-skipping attributes, and deliberate configuration overrides.
- Redirected source paths, includes, symlinks, and scanner suppression.
- Deliberate coverage/mutation exclusions and replacement tool binaries.
- Dependency-internal hashing/I/O and panics inside called functions.
- No new deliberate-evasion controls proposed.
