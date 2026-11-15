**Verdict: not final.** Three lint-enforcement defects remain, plus a proptest compatibility regression.

No files were modified. I avoided the excluded directory, `STANDARDS.md`, and Git history. The prototype suite passed: **17 rules, 148 cases**. Rust probes used **1.100.0**; matcher probes used **ast-grep 0.51.2**. Full `just check` was not run; whole-gate consequences below are explicitly **inference**.

References: **D** = [design-v4.md](/home/revil/projects/zipbul/emberdeck/research/2026-11-13-rust-engineering/design-v4.md); **L** = `research/2026-11-13-rust-engineering/lints-prototype/lints/`.

For each Codex v3 finding:

| V3 finding | V4 status | Evidence |
|---|---|---|
| 1. Renamed test attributes | **Fixed for reported forms** | Direct/grouped renamed imports are rejected; module-qualified test attributes and token-tree `#[test]` are rejected. L/test-attribute.yml:10–26. |
| 2. `.cfg` in ordinary attribute arguments | **Fixed** | `.cfg` and `.cfg_attr` probes pass. L/cfg-attribute.yml:11 now selects the attribute name. |
| 3. Documentation inside test macro arguments | **Fixed** | Nested `#[doc = "forbidden"]` is rejected without a test-file exemption. A compatibility regression remains: finding 4 below. |
| 4. Tuple-field markers | **Fixed** | Rustfmt-preserved tuple-struct and tuple-variant probes pass. L/comment-placement.yml:16. |
| 5. `find` failures converted to success | **Fixed** | D:246 returns failure for a link, a traversal error, and both together; a clean control succeeds. |
| 6. Evidence/description inaccuracies | **Fixed for the reported corrections** | Previously missing forms now appear in regression cases; D:196 describes path segments; directory probes confirm the conditional `no_std` line is accepted at the engine root and rejected in another file. New overstatements are identified below. |

Fable’s **H1 is partly fixed**: its original inner attributes are rejected, but findings 1–2 still defeat the intended policy. **H2 is fixed**: scanning the existing scratch tree rejects its Rust fixture without `--globs`, then exits 0 with the exact v4 exclusion. H3 is explicitly documented at D:293.

1. **High — Outer `#[warn(warnings)]` still defeats “every warning is an error.”**

   [lint-attribute.yml:7](/home/revil/projects/zipbul/emberdeck/research/2026-11-13-rust-engineering/lints-prototype/lints/lint-attribute.yml:7) rejects `warn` only on **inner** attributes. Outer `warn`, `deny`, and `forbid` remain accepted.

   Put this in an allowed `tests.rs`:

   ```rust
   #[test]
   #[warn(warnings)]
   fn works() {
       let x = 1;
   }
   ```

   **Reproduced:** rustfmt preserves it; applicable source rules return no findings. Rustc and Clippy 1.100.0 test compilations both exit **0**, using the current Rust/Clippy lint settings plus the proposed `warnings=deny` and `allow_attributes=deny`. Both print:

   > the `unused_variables` lint ignores `-D warnings`

   This contradicts D:163–164 and D:281–282: lint levels are not confined to `Cargo.toml`, and warnings need not fail.

   **Whole-gate consequence (inference):** this passing test introduces no production coverage or mutation obligation, so those gates do not repair the escape.

   **Fix:** reject outer `warn`/`deny`/`forbid` as well as `allow`; retain only permitted outer `expect` exceptions. Add the warning-producing regression above.

2. **High — Multiline `#[expect]` bypasses the lint-group prohibition.**

   [lint-attribute.yml:14](/home/revil/projects/zipbul/emberdeck/research/2026-11-13-rust-engineering/lints-prototype/lints/lint-attribute.yml:14) uses `.*` without multiline-spanning behavior. Rustfmt can preserve this spelling:

   ```rust
   #[test]
   #[expect(
       unused,
       reason = "This is an intentionally long explanation for unused bindings needed by this specific interface and its adapters"
   )]
   fn works() {
       let x = 1;
   }
   ```

   **Reproduced:** rustfmt preserves the multiline attribute; applicable source rules return no findings. Rustc and Clippy test compilations exit **0**, without warnings, under the same settings as finding 1.

   Thus D:195 and section 9’s D:316 claim—“no lint groups in `#[expect]`”—overstates enforcement.

   **Whole-gate consequence (inference):** the group exception can survive `just check` in test code without affecting measured production coverage or mutation results.

   **Fix:** match lint-name tokens across formatting boundaries, rather than searching the entire attribute text. Add rustfmt-preserved multiline cases for both Rust and Clippy groups.

3. **Medium — The group regex rejects ordinary exception reasons.**

   The same regex searches string contents:

   ```rust
   #[expect(unused_variables, reason = "unused parameter required by interface")]
   pub fn f(x: u8) {}
   ```

   **Reproduced:** rustfmt preserves it; Rustc and Clippy exit **0** under the proposed lint settings. Ast-grep rejects the attribute with `lint-attribute`, because the reason contains the standalone word `unused`.

   This is an individual-lint exception expressly permitted by D:163 and D:281. The rejection is a false positive, not an owner-policy disagreement.

   **Fix:** inspect only lint-name arguments, excluding the `reason` string. Add valid cases with group names such as `unused`, `warnings`, and `clippy::pedantic` in explanatory text. Merely enabling multiline regex matching for finding 2 does not fix this.

4. **Medium — Removing the macro exemption rejects configured proptest tests.**

   [macro-input-attribute.yml:9](/home/revil/projects/zipbul/emberdeck/research/2026-11-13-rust-engineering/lints-prototype/lints/macro-input-attribute.yml:9) permits only the exact token tree `[test]`:

   ```rust
   proptest::proptest! {
       #![proptest_config(ProptestConfig::with_cases(32))]
       #[test]
       fn property(x in 0u8..10) {
           assert!(x < 10);
       }
   }
   ```

   **Reproduced:** scanning with the rules applicable to `tests.rs` rejects `[proptest_config(...)]`. `#[should_panic]` inside `proptest!` is also rejected. Basic `proptest! { #[test] … }` remains accepted.

   This is a concrete compatibility regression: the previously accepted ordinary-code probe explicitly included `proptest_config` ([Fable v3 review:83](/home/revil/projects/zipbul/emberdeck/research/2026-11-13-rust-engineering/review-fable-design-v3.md:83)), while D:143 selects proptest for property tests. I did not dependency-compile this example in this round.

   **Classification:** an intentional restriction with a concrete cost, rather than an enforcement bypass. D:190 accurately describes the narrow allowance; it does not establish compatibility with configured proptest tests.

   **Fix:** narrowly permit supported proptest configuration in test files, retaining the global forbidden-attribute checks. Alternatively, explicitly document the restriction and the supported way to configure these property tests.

The fixtures exclusion, revised `find` command, reported renamed-test forms, and scoped conditional `no_std` line produced no additional defect in these probes. I found no reason to reopen unrelated section 10 decisions.

**Minimal changes before final:** reject outer lint-level changes; replace the group regex with lint-argument matching that handles multiline formatting and ignores reason strings; add these regressions; and resolve or explicitly document the proptest configuration restriction.
