All four original v4 findings are **fixed for the reported inputs**:

| V4 finding | V5 status |
|---|---|
| Outer `#[warn(warnings)]` disables warning denial | **Fixed.** All 32 tested inner/outer lint-level spellings were rejected. |
| Multiline group expectations escape detection | **Fixed.** The revised regex spans lines. |
| Group names inside reasons cause rejection | **Fixed.** Ordinary, raw-string, and escaped-quote reasons passed. |
| Configured proptests are rejected | **Fixed for the reported forms.** Additional valid spellings still fail below. |

The prototype suite passes all 17 rules. No repository files were modified; excluded paths, `STANDARDS.md`, and Git history were not read. All compiler probes used **Rust 1.100.0**. Full repository gates were not run.

1. **High — `#[automatically_derived]` bypasses configured Clippy checks without an expectation.**

   This rustfmt-preserved code passes the applicable prototype rules:

   ```rust
   #[derive(Debug, Copy)]
   pub struct S(pub u8);

   #[automatically_derived]
   impl Clone for S {
       fn clone(&self) -> Self {
           Self(0)
       }
   }
   ```

   **Reproduced:** Clippy exits **0** with the proposed source-lint settings. Removing only `#[automatically_derived]` produces exit **1**, reporting both `expl_impl_clone_on_copy` and `non_canonical_clone_impl`. The probe included the current Rust/Clippy source settings plus `warnings=deny` and `allow_attributes=deny`; Cargo metadata lints were excluded from this standalone compilation.

   This defeats the configured checks promised at [design-v5.md:162](/home/revil/projects/zipbul/emberdeck/research/2026-11-13-rust-engineering/design-v5.md:162), without using a lint-level attribute or the permitted exception mechanism. It also challenges the escape-prevention claim at [line 23](/home/revil/projects/zipbul/emberdeck/research/2026-11-13-rust-engineering/design-v5.md:23).

   **Fix:** reject source-written `automatically_derived` attributes, including inside macro input, and add this control/bypass pair as regressions. Normal derive output need not be rejected because it is absent from the scanned source.

   **Limit:** this reproduces a source-lint escape, not a complete coverage/mutation-gate escape.

2. **Medium — The macro allowlist rejects valid string literals and trailing commas.**

   [macro-input-attribute.yml:10](/home/revil/projects/zipbul/emberdeck/research/2026-11-13-rust-engineering/lints-prototype/lints/macro-input-attribute.yml:10) recognizes strings through `"[^"]*"`. Consequently, these attributes inside `proptest!` are rejected:

   ```rust
   #[should_panic(expected = "invalid \"id\"")]
   #[should_panic(expected = r#"invalid "id""#)]
   #[should_panic(expected = "invalid id",)]
   #[ignore = "needs \"external\" fixture"]
   ```

   **Reproduced:** rustfmt preserves these macro inputs; the matcher rejects all four. Rust 1.100.0 accepts the first three on ordinary test functions under `-D warnings`, exiting **0**.

   Quoted identifiers in parser diagnostics are an ordinary application here **(inference)**. This makes the allowance described at [design-v5.md:190](/home/revil/projects/zipbul/emberdeck/research/2026-11-13-rust-engineering/design-v5.md:190) narrower than advertised. I did not dependency-compile these proptest examples.

   **Fix:** recognize string-literal syntax rather than quote-free contents, and accept the optional trailing comma. Add regressions for escaped quotes, raw strings, multiline formatting, and both `ignore` and `should_panic`.

3. **Low — The documented macro exemption is narrower than the implemented exemption.**

   [Design-v5.md:190](/home/revil/projects/zipbul/emberdeck/research/2026-11-13-rust-engineering/design-v5.md:190) describes exceptions for attributes that “`proptest!` takes in test files.” The [actual rule](/home/revil/projects/zipbul/emberdeck/research/2026-11-13-rust-engineering/lints-prototype/lints/macro-input-attribute.yml:5) checks neither the enclosing macro’s name nor the file path.

   **Reproduced:** this passes the source checks and Rust 1.100.0 with `-D warnings`:

   ```rust
   pub fn f() {
       assert_eq!({
           #[ignore]
           fn g() {}
           g();
           1
       }, 1);
   }
   ```

   The claim at [line 295](/home/revil/projects/zipbul/emberdeck/research/2026-11-13-rust-engineering/design-v5.md:295), “attributes (other than `#[test]`) … inside macro arguments are rejected,” is therefore false. The rule’s own diagnostic also still says only `#[test]` is allowed.

   **Fix:** align the documentation and diagnostic with the actual exemption, or constrain it to the stated macro/file context. **No additional lint, coverage, or mutation escape was demonstrated from this mismatch.**

The requested adversarial lint probes otherwise held: intervening attributes and markers did not hide an expectation on a module; Rust rejected brace/bracket lint lists and quoted arguments before lint names; raw or escaped-string reasons followed by another lint produced **E0452**. These are not bypasses.

**Verdict: not final.** Minimal changes: reject source-written `automatically_derived`; repair the macro string/trailing-comma matching; reconcile the macro-exemption claims; add regressions and rerun the suite. No section 10 owner preference needs reopening.
