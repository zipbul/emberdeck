All three v5 findings are **fixed for the reported inputs**:

| V5 finding | V6 status |
|---|---|
| `automatically_derived` bypasses Clippy | **Fixed:** rejected by [tool-escape-attribute.yml:7](/home/revil/projects/zipbul/emberdeck/research/2026-11-13-rust-engineering/lints-prototype/lints/tool-escape-attribute.yml:7). |
| Valid strings and trailing commas rejected | **Fixed:** the reported forms are now passing [regression cases](/home/revil/projects/zipbul/emberdeck/research/2026-11-13-rust-engineering/lints-prototype/lint-tests/macro-input-attribute-test.yml:3). A separate whitespace defect remains below. |
| Macro exemption documented incorrectly | **Fixed:** [design-v6.md:191](/home/revil/projects/zipbul/emberdeck/research/2026-11-13-rust-engineering/design-v6.md:191) and the rule diagnostic describe the actual scope. |

1. **High — Built-in `cfg_select!` bypasses mutation generation and the conditional-compilation restriction.**

   This passes the applicable prototype rules, and Rust 1.100.0 rustfmt preserves it:

   ```rust
   core::cfg_select! {
       _ => {
           pub fn f(x: bool) -> bool { !x }
       }
   }
   ```

   **Reproduced:** cargo-mutants 27.1.0, using `--no-config --Zmutate-file /dev/stdin`, produces:

   | Input | Exit | Mutants |
   |---|---:|---|
   | Direct `pub fn f(x: bool) -> bool { !x }` | 0 | Three: return true, return false, delete `!` |
   | Same function inside `cfg_select!` above | 0 | Zero |

   This needs no dependency or manifest change. The dependency-review limitation at [design-v6.md:295](/home/revil/projects/zipbul/emberdeck/research/2026-11-13-rust-engineering/design-v6.md:295) therefore does not adequately describe the exposure.

   Conditional behavior also escapes the [attribute-only rule](/home/revil/projects/zipbul/emberdeck/research/2026-11-13-rust-engineering/lints-prototype/lints/cfg-attribute.yml:6):

   ```rust
   core::cfg_select! {
       test => { pub fn f(x: bool) -> bool { x } }
       _ => { pub fn f(x: bool) -> bool { !x } }
   }
   ```

   **Reproduced:** the scanner reports no findings. Rust 1.100.0 emits MIR returning `x` with `--cfg test`, versus `!x` without it. Ordinary `if cfg!(test)` also passes and produces that difference. Thus unit tests can exercise different behavior from production **(inference from the emitted MIR)**.

   **Fix:** reject `cfg_select!` and `cfg!`, including qualified calls, import aliases, and occurrences inside macro input. Add mutation control/bypass regressions. Update limit 3 to acknowledge built-in macros, rather than implying an added dependency is necessary.

   This demonstrates mutation omission and differing compiled behavior; it is not a reproduced full-gate escape.

2. **Medium — The macro allowlist still rejects ordinary attribute whitespace.**

   [macro-input-attribute.yml:10](/home/revil/projects/zipbul/emberdeck/research/2026-11-13-rust-engineering/lints-prototype/lints/macro-input-attribute.yml:10) requires the attribute name immediately after `[`. Consequently:

   ```rust
   proptest::proptest! {
       #[ should_panic(expected = "invalid id") ]
       #[test]
       fn p(x in 0u8..) {}
   }
   ```

   **Reproduced:** `macro-input-attribute` rejects `[ should_panic(expected = "invalid id") ]`; Rust 1.100.0 rustfmt preserves the whitespace. The rejection applies in test files too because this rule has no path restriction. This contradicts the name-based allowance at [design-v6.md:191](/home/revil/projects/zipbul/emberdeck/research/2026-11-13-rust-engineering/design-v6.md:191).

   **Fix:** change the prefix from `^\[(` to `^\[\s*(` and add whitespace/newline cases for all four allowed names. Replace the existing [whitespace-invalid case](/home/revil/projects/zipbul/emberdeck/research/2026-11-13-rust-engineering/lints-prototype/lint-tests/macro-input-attribute-test.yml:18); production placement remains `test-attribute`’s responsibility.

These are defects, not requests to revisit section 10 preferences.

Validation: all **18 rules / 179 cases pass**. No repository files were modified; prohibited paths, `STANDARDS.md`, and Git history were not read. All Rust probes used **1.100.0**. Compiler probes emitted MIR but subsequently failed when the read-only sandbox prevented temporary metadata creation; no successful full compilation or full repository gate is claimed.

**Verdict: not final.** Minimal changes: close the built-in conditional-macro escape, accept whitespace before allowed macro-attribute names, correct the limitation wording, and add regressions.
