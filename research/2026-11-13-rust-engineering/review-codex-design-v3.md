**Verdict: not final.** The main remaining problems are a renamed-test bypass, an overly broad test-file exemption, and two false positives.

No repository files were modified. I did not read the excluded directory, `STANDARDS.md`, or Git history. The prototype suite passed: **15 rules, 107 cases**. Rust probes used **1.100.0**, with stdin/stdout rather than repository fixtures. Full `just check` was not run; whole-gate consequences below are labelled **inference**.

References: **D** = [design-v3.md](/home/revil/projects/zipbul/emberdeck/research/2026-11-13-rust-engineering/design-v3.md), **L** = its `lints-prototype/lints/` directory.

1. **High — Renaming the built-in test attribute bypasses test placement.**

   [test-attribute.yml:11](/home/revil/projects/zipbul/emberdeck/research/2026-11-13-rust-engineering/lints-prototype/lints/test-attribute.yml:11) recognizes the spelling `test`, but imports can rename that attribute:

   ```rust
   use core::prelude::v1::test as check;

   #[check]
   fn works() {}
   ```

   **Reproduced:** every applicable source rule returned no finding. Rustfmt retained the spelling. Rust 1.100.0 accepted both normal and test compilations with `--deny=warnings`; test-build MIR contained the generated test descriptor.

   **Consequence (inference):** this permits tests in production files, contrary to D:133–145, and reopens coverage inflation. The empty example need not introduce a surviving mutation: cargo-mutants explicitly recognizes empty bodies (`src/visit.rs`, `block_is_empty`).

   **Fix:** reject imports/re-exports that rename test attributes or `proptest`, including grouped imports. Add this regression. Merely adding more attribute-name spellings cannot resolve aliases.

2. **Medium — `cfg-attribute` still rejects ordinary attribute arguments.**

   [cfg-attribute.yml:9](/home/revil/projects/zipbul/emberdeck/research/2026-11-13-rust-engineering/lints-prototype/lints/cfg-attribute.yml:9) searches descendant identifiers with `stopBy: end`. It does **not** match only the attribute’s own name.

   ```rust
   #[derive(Debug, thiserror::Error)]
   #[error("bad config: {value}", value = .cfg)]
   pub struct Error {
       cfg: String,
   }
   ```

   **Reproduced:** Rust 1.100.0 compiled this using the existing thiserror artifact. Ast-grep rejected `#[error(...)]` with `cfg-attribute`.

   This contradicts D:197–200: “Words inside an attribute’s arguments are not matched.” The partial-round correction fixed the `path` example but left this equivalent failure.

   **Fix:** select the attribute’s own `cfg`/`cfg_attr` name, retaining the surrounding `attribute_item` context needed for `precedes`. Add valid cases containing `.cfg` and `.cfg_attr` in ordinary attribute arguments.

3. **Medium — Exempting all macro-input attributes in tests restores forbidden-documentation escapes.**

   [macro-input-attribute.yml:5](/home/revil/projects/zipbul/emberdeck/research/2026-11-13-rust-engineering/lints-prototype/lints/macro-input-attribute.yml:5) exempts whole test files. Consequently, this belongs to the exemption:

   ```rust
   #[test]
   fn works() {
       assert_eq!(
           {
               #[doc = "forbidden"]
               struct S;
               let _ = S;
               1
           },
           1
       );
   }
   ```

   **Reproduced:** rustfmt preserved this; Rust 1.100.0 test compilation succeeded. None of the remaining applicable source rules detected the documentation attribute. It is inside a token tree, not an `attribute` node.

   I also verified against the existing `crates/engine/src/tests.rs` scratch fixture that both path-scoped rules correctly exempt its `proptest! { #[test] … }`.

   **Consequence (inference):** the example can pass source checking in `tests.rs` while violating the repository-wide documentation ban. This uses a standard-library macro, so D:282–283’s claim that std macros cannot carry these attributes is false.

   **Fix:** permit the necessary test attributes without exempting forbidden macro-input attributes wholesale. Keep token-tree prohibitions for `doc`, `path`, conditional-compilation attributes, and other globally forbidden constructs active in tests. Add positive proptest and negative nested-doc cases.

4. **Medium — Permitted markers between tuple fields are rejected.**

   [comment-placement.yml:12](/home/revil/projects/zipbul/emberdeck/research/2026-11-13-rust-engineering/lints-prototype/lints/comment-placement.yml:12) allows named field lists but omits tuple-field lists.

   ```rust
   pub struct Id(
       // @ed(12345678-1234-4234-8234-123456789abc)
       pub u8,
   );
   ```

   **Reproduced:** rustfmt preserves this; `comment-placement` rejects it. The same happens inside a tuple enum variant.

   D:328 explicitly permits markers between “fields”; it does not restrict that permission to named fields. Tuple newtypes are also consistent with the product’s domain-newtype engineering rule.

   **Fix:** allow the tuple-field-list parent (`ordered_field_declaration_list` in the Rust grammar), with tests for tuple structs and tuple variants.

5. **Low — The symlink check succeeds when `find` fails, even after finding a link.**

   D:237 uses:

   ```sh
   ! find crates -type l | grep .
   ```

   With `pipefail`, a traversal error makes the pipeline fail; `!` then converts that failure to success.

   **Reproduced with the specified Bash options:**

   ```sh
   ! find /proc/self/exe /proc/self/nonexistent-emberdeck-review -type l | grep .
   ```

   Result: **exit 0**, stdout `/proc/self/exe`, stderr reporting the nonexistent path.

   **Consequence (inference):** a traversal error under `crates/` can invalidate the symlink verdict. This is a demonstrated failure of this check, not a demonstrated complete-gate pass.

   **Fix:** preserve `find`’s status separately, then reject nonempty output. Do not negate a pipeline that combines “found a link” with “failed to inspect the tree.”

6. **Low — Several evidence and rule descriptions still overstate the implementation.**

   Besides findings 2–3:

   - **D:205–208 says every listed earlier bypass is a case in `lint-tests/`.** Several listed forms are absent, including `#[cfg(not(any(test)))]`, `#[cfg_attr(any(), mutants::skip)]`, and `#[core::prelude::v1::test]`. Related cases exist, and my probes confirmed the first two are rejected, but that is different from having the claimed regression cases.
   - **D:303 says “any attribute containing `test`.”** The corrected implementation intentionally does not do that.
   - **D:191 says the attribute path “ends in `test`.”** The regex accepts a word boundary after `test`; my `#[test::helper]` probe was rejected too. This is a matcher/description discrepancy, not a demonstrated product blocker.
   - **D:190 describes the engine’s `no_std` exception.** `cfg-attribute.yml:15` exempts that exact text everywhere. A non-engine crate root containing it passed the source rules.

   **Fix:** add the specifically claimed regressions, update section 9 to describe the final matchers, and either scope the `no_std` exception to the engine root or accurately describe the broader exception.

For each finding in my v2 review:

| V2 finding | V3 status | Evidence |
|---|---|---|
| 1 — alternate test attributes | **Partly fixed** | Raw/commented/conditional forms are addressed; renamed imports remain, finding 1. |
| 2 — conditional-compilation escapes | **Fixed for the reported forms** | `cfg-attribute`; `not(any(test))` and conditional mutants probes rejected. |
| 3 — symlink engine scoping | **Partly fixed** | Rejecting symlinks resolves ordinary canonical-path escapes; traversal-error handling remains defective, finding 5. |
| 4 — legacy coverage variables | **Fixed** | D:230–231 unexports both aliases. |
| 5 — macro token-tree escapes | **Partly fixed** | Nested `include` is rejected; forbidden documentation survives in test macros, finding 3. |
| 6 — marker before test module | **Fixed** | Marker plus intervening attribute passed; intervening `use`/constant and inline test-module controls were rejected. |
| 7 — overstated evidence | **Fixed for the original specific corrections** | Mutation wording, parser caveat, discovery limitation and nextest qualification corrected. New inaccuracies are listed in finding 6. |
| 8 — silent hook failure | **Fixed** | Missing `CLAUDE_PROJECT_DIR` reproduced exit 2, empty stdout and actionable stderr. |

Other requested checks produced no additional defect: raw lifetimes, labels and shorthand fields were caught; qualified nested `include` and absolute/spaced `mutants` attributes were caught. Ordinary serde attributes, `#[derive]`, `#[must_use]`, reasoned `#[allow]`, `#[expect]`, and insta/proptest snippets passed the applicable matching checks. These were matcher checks, not full dependency-build validations. The per-file coverage comparison is indeed strict `>` in installed cargo-llvm-cov `src/json.rs:207–211`.

**Minimal changes before final:** close renamed-test imports; correct `cfg-attribute` name matching; narrow the test macro exemption; permit tuple-field markers; preserve `find` failures; and align the evidence text and regression cases with the final implementation. No section 10 owner decision needs reversal.
