**Verdict: not final.** V2 fixes much of v1, but coverage enforcement, source discovery, and environment isolation still have holes.

No repository files were modified. I did not read the excluded directory, `STANDARDS.md`, or Git history. The prototype test command passed: **11 rules, 64 cases**. Rust probes used **1.100.0**.

References below: **D** = [design-v2.md](/home/revil/projects/zipbul/emberdeck/research/2026-11-13-rust-engineering/design-v2.md); **L** = its `lints-prototype/lints/` directory. Full `just check` was not run: the configuration is proposed, and this session is read-only. Whole-gate consequences below are explicitly labelled **inference**.

1. **High — Alternate test attributes bypass the separate-file rule.**

   `L/test-location.yml:10–15` recognizes exactly `#[test]` and macro paths ending in non-raw `proptest`.

   These inputs returned **ast-grep exit 0**, survived rustfmt, and compiled successfully with `rustc +1.100.0 --test --emit=mir`:

   ```rust
   #[r#test]
   fn works() {}
   ```

   ```rust
   #[test /* @ed(12345678-1234-4234-8234-123456789abc) */]
   fn works() {}
   ```

   `#[cfg_attr(test, test)]` and `proptest::r#proptest! { … }` also escaped the matcher. The latter was a matcher probe, not a compiled proptest reproduction.

   **Consequence (inference):** tests can live directly in production files and inflate measured coverage, contrary to D:133,140–142,163. Passing tests do not inherently make another gate reject this placement.

   **Fix:** match attribute/token structure, including raw identifiers, comments, and `cfg_attr`; recognize raw macro names. Add these regression cases.

2. **High — `not-test` still misses ordinary, valid ways to exclude production code from test builds.**

   `L/not-test.yml:9` searches the text `not\s*\(\s*test\s*\)`. All these bypass it:

   ```rust
   #[cfg(not(r#test))]
   pub fn hidden() {}
   ```

   ```rust
   #[cfg(not(test,))]
   pub fn hidden() {}
   ```

   ```rust
   #[cfg(not(/* @ed(12345678-1234-4234-8234-123456789abc) */test))]
   pub fn hidden() {}
   ```

   ```rust
   #[cfg_attr(test, cfg(any()))]
   pub fn hidden() {}
   ```

   **Reproduced:** the scan returned 0; rustfmt retained these forms; Rust accepted them. For the raw-identifier example, MIR contained `hidden` without `--cfg test` and omitted it with `--cfg test`.

   **Consequence (inference):** the coverage-hiding route remains available where no separately measured non-test build exposes the omitted code. Mutation testing is not proof that every such omission is caught.

   **Fix:** structurally reject negative test predicates and conditional compilation that removes code under tests, with the narrowly defined `no_std` exception. Alternatively, explicitly narrow the coverage guarantee. D:163 and section 9’s correction at D:272 currently overstate closure.

3. **High — Following symlinks does not preserve engine-rule scope.**

   The engine rules depend on paths:

   - `L/engine-no-std.yml:5–6`: `crates/engine/src/lib.rs`
   - `L/engine-extern-crate.yml:5–6`: `crates/engine/**/*.rs`

   But ast-grep canonicalizes each discovered path before selecting path-scoped rules: installed `ast-grep-0.51.2/src/scan.rs:272–276`.

   **Source-based inference:** make `crates/engine/src/lib.rs` a symlink to `research/engine-lib.rs` within the repository. `--follow` reads its contents, but rule selection uses `research/engine-lib.rs`. Neither engine rule applies. Rust can compile that file as the engine root without the required `no_std` attribute. No manifest change is necessary.

   This also contradicts D:179’s categorical statement that Rust outside `crates/` cannot compile.

   **Fix:** define and enforce a symlink policy that preserves crate ownership—such as rejecting source symlinks crossing the permitted boundary—or redesign engine enforcement so it does not depend on canonical filenames. Add filesystem-level checks covering both internal and external destinations.

   Ordinary path filtering did work in probes against existing scratch fixtures: `crates/engine/src/tests.rs` and `crates/cli/tests/it/main.rs` were correctly exempted by `test-location`. The defect is not that all globs fail.

4. **High — The environment cleanup leaves functional coverage overrides enabled.**

   D:200–201 clears `LLVM_COV_FLAGS` and `LLVM_PROFDATA_FLAGS`, but not their legacy aliases:

   ```text
   CARGO_LLVM_COV_FLAGS
   CARGO_LLVM_PROFDATA_FLAGS
   ```

   Installed `cargo-llvm-cov-0.9.1/src/context.rs:202–215` explicitly falls back to these aliases when the modern variables are unset. `src/report.rs:762–763` appends the supplied coverage flags to the LLVM command.

   **Reproduced:** LLVM export against existing scratch coverage artifacts accepted an additional `-ignore-filename-regex=weak.rs` and removed `weak.rs` from the exported file list.

   **Consequence (inference):**

   ```sh
   CARGO_LLVM_COV_FLAGS=-ignore-filename-regex=weak.rs just check
   ```

   can omit a poorly covered file from the coverage assessment while leaving the proposed cleanup intact. Mutation testing need not catch every line-coverage deficit.

   **Fix:** clear both legacy variables too, and add an environment regression probe. This is a configured tool control, not an unavoidable machine-trust limitation under D:247–249.

5. **Medium — Banning local macro definitions does not close token-tree imports; the stated guarantees need qualification.**

   This survives rustfmt and returns **ast-grep exit 0**:

   ```rust
   pub fn f() {
       std::assert_eq!(include!("outside.rs"), 1);
   }
   ```

   **Reproduced compilation:** I supplied the included expression through an anonymous in-memory file exposed at `/proc/self/fd/N`. Its contents were:

   ```rust
   1 /* forbidden comment */
   ```

   Rust 1.100.0 compiled the formatted caller to MIR successfully. No repository or disk fixture was created.

   The inner `include!` resides in the outer macro’s token tree, so `L/include.yml:7–10` never sees it as a `macro_invocation`. Likewise, a dependency macro’s token-tree input containing `#[doc = …]`, `#[path = …]`, or commented `extern crate std` escaped the corresponding structural matchers.

   **Classification:** D:250 already acknowledges external macro expansion as a limit. I am not treating that accepted limit as a new owner-policy defect. However, D:161’s “closes macro token-tree routes,” D:162’s “No code from outside the scanned files,” and D:179–180 are false without that qualification. A standard-library macro suffices; adding a dependency is unnecessary.

   **Fix:** qualify those claims and section 9 accordingly, or configure restrictions on token-tree inputs/macros sufficient to enforce the stronger promise.

   A direct `core::/* marker */include!(…)` also escaped ast-grep, but rustfmt removed the comment and exposed the invocation. **That direct spelling is not a demonstrated whole-gate bypass.**

6. **Medium — `test-module` rejects an explicitly permitted marker between attributes and the module.**

   ```rust
   #[cfg(test)]
   // @ed(12345678-1234-4234-8234-123456789abc)
   mod tests;
   ```

   **Reproduced:** rustfmt preserves this; ast-grep rejects it with `test-module`.

   `L/test-module.yml:15–17` stops searching at anything other than an `attribute_item`, including an allowed comment.

   **Fix:** allow permitted comment nodes while traversing the attribute group, while continuing to stop at unrelated items.

   The important negative controls worked: an intervening function or `use` prevented an earlier `#[cfg(test)]` from authorizing the module. Intervening attributes alone also worked. Do not replace this with unrestricted `stopBy: end`.

7. **Medium — Several Evidence/section 9 statements remain stronger than their evidence.**

   - **“Breaks every mutant build” — D:155,268.** The problem is warning-producing builds, not every mutation. Reproduced with Rust 1.100.0: `--deny=warnings --cap-lints=warn` allowed an unused-variable warning; a simple `pub fn f() -> u8 { 2 }` emitted no warning. The new lints-table approach fixes the original incompatibility, but the explanation overgeneralizes it.
   - **“tree-sitter can parse every scanned file” — D:165.** `fn main() { let x = 1 }` still returns scan exit 0. The adjacent caveat acknowledges missing-token recovery, but the rule-column guarantee contradicts it. Uncompiled files do not get rustc’s second check.
   - **Rule tests do not validate discovery.** The reported 11/64 result is true. However, the test schema contains only `id`, `valid`, and `invalid` snippets: installed `ast-grep-0.51.2/src/verify/test_case.rs:16–21,40–51`. Those cases do not establish `files`/`ignores`, symlink, or directory-boundary behavior.
   - **Nextest version wording — D:253–255.** It drops the qualification correctly present at D:167: enforcement applies to nextest ≥0.9.55. Keep that qualification consistent.

   **Fix:** narrow the wording and distinguish snippet matching, filesystem discovery, compiler acceptance, and complete-gate execution.

8. **Low — The repaired Claude hook still has a silent failure path.**

   D:227’s unset-directory expression now correctly exits 2.

   **Reproduced in bash with `CLAUDE_PROJECT_DIR` unset:**

   ```text
   exit status: 2
   stdout: empty
   stderr: empty
   ```

   Thus the exit-code defect is fixed, but the v1 request for actionable stderr feedback is not. D:230–231 itself emphasizes continuation feedback.

   **Fix:** emit a short diagnostic before exiting 2 when the project directory is missing. This is distinct from the hook timeout/continuation limits, which v2 now acknowledges at D:256–257.

For each finding in my v1 review:

| V1 # | Status | V2 evidence / remaining issue |
|---|---|---|
| 1 — `core` collision | **Fixed** | `engine`, D:55–59,64–68. |
| 2 — mutation warning policy | **Fixed** | Lints-table denial, D:155,171; Rust 1.100.0 cap-lint probe confirms compatibility. “Every mutant” wording remains inaccurate. |
| 3 — documentation attributes | **Partly fixed** | Direct/raw/conditional attribute identifiers covered by `L/doc-attribute.yml:6–12`; external macro token trees remain the acknowledged limit. |
| 4 — commented macro `extern crate` | **Partly fixed** | Local definitions rejected by `L/macro-definition.yml:6`; dependency token-tree route remains. |
| 5 — coverage placement | **Partly fixed** | Raw module names and inline named test modules addressed by `L/test-module.yml:9–12`; findings 1–2 remain. |
| 6 — strict per-file threshold | **Fixed** | Accurately described as `>90`, D:169,273,286. No objection to the owner’s threshold decision. |
| 7 — parser/false positives | **Partly fixed** | Tests added; ordinary `include` identifiers and intervening attributes improved. Parsing claim and allowed-marker false positive remain. |
| 8 — source discovery | **Partly fixed** | `crates/` and `--follow`, D:176–180; canonical-path scope hole remains. |
| 9 — target restrictions | **Fixed within stated scope** | Explicit targets/autolib, D:67–68,105–106; workspace build-script scope, D:158; manifest additions acknowledged as review, D:251–252. |
| 10 — hook failure handling | **Partly fixed** | Exit 2 repaired, D:227; silent missing-directory failure remains. Hook limits now documented. |
| 11 — available tool controls | **Partly fixed** | Just minimum version and environment controls added, D:185–204; legacy coverage overrides remain. |
| 12 — phase assets/tests | **Fixed as a structural proposal** | Trust/linkage acceptance fixtures, D:91–98; template/delivery ownership, D:115–118. |
| 13 — product-test boundary | **Fixed** | Explicit distinction, D:17–19,89,168. |
| 14 — attribution/scope | **Fixed for the cited issues** | Matklad distinction, D:143–146; typos exclusions, D:173. Historical measurements remain author-reported unless independently reproduced here. |

**Structure assessment:** sections 2–4 are adequate for phases 1–3: the check modules, findings, trust scenarios, and multilingual linkage fixtures map to PLAN:30–58. Phase 4 now has an asset owner and directory, but remains a placeholder rather than a completed delivery design: D:117–118 explicitly defers it, while PLAN:64–71 requires installation, updates, role skills, runtime queries, and native hooks. That deferral is not itself a defect because PLAN:73 leaves acceptance to the owner. Dedicated installation/update tests outside the checkout would be a recommendation, not a prerequisite imposed by this review.

**Minimal changes before “final”:** repair the test/cfg matchers and marker handling; resolve symlink-based engine scoping; clear the legacy coverage variables; add discovery-level validation; qualify the macro, parser, mutation, and version claims; and provide the hook’s missing-directory diagnostic. No crate-layout reversal or additional home-made checker is required.
