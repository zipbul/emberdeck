# Fable review of `design-v4.md` (fourth round)

Reviewer: Claude Fable 5.1, 2026-11-14. Line numbers are `cat -n` lines of design-v4.md. Rules: `lints-prototype/`
(17 rules; `ast-grep test --skip-snapshot-tests`: 17 passed). Every Rust probe ran on Rust 1.100.0
(`rust-toolchain.toml` pinned in the scratch crates; `rustc +1.100.0 -W help` for the group list). ast-grep probes:
0.51.2 over a copy of the rules in `scratchpad/fable-sg4/` (`fable-sg4.sh`), scanned with the v4 command line
including `--globs '!crates/*/tests/fixtures/**'`. Rust probes: `scratchpad/fable-ws4/`. Nothing in the repository was
written or run. Judgements are marked (inference).

## Verdict

Not final, by two small defects, both false positives on code the product's own design asks for; each is a one-line
change. No new escape was found: every bypass I tried is flagged, the lint-group list equals rustc 1.100.0's, and the
Rust probes confirm the claims about `allow_attributes`, item-level `#[warn]` and the `find` line.

1. **`lint-attribute`'s group regex reads into the `reason` string.** `#[expect(clippy::too_many_lines, reason =
   "generated table, unused otherwise")]`, `#[expect(dead_code, reason = "unused in phase 1")]` and `#[expect(dead_code,
   reason = "warnings are noise here")]` are flagged (probe A line 28, probe B lines 1 and 3). The regex
   `(.*[^\w:])?(warnings|…|unused|…)([^\w:]|$)` matches the word `unused` or `warnings` anywhere, quotes included.
   Reasons are free text and these are ordinary words. Fix: forbid crossing a quote, `'^expect\s*\(([^"]*[^\w:"])?(…the
   same alternatives…)([^\w:"]|$)'`; rustc requires `reason` to be the last argument (inference from rustc's lint
   attribute diagnostics, not re-run), so a group never follows the quote.
2. **`macro-input-attribute` now rejects proptest's documented block configuration.** v4 removed the test-file
   exemption and allows only `[test]` inside macro arguments (line 190). `proptest! { #![proptest_config(
   ProptestConfig::with_cases(16))] #[test] fn … }` in `tests.rs` is flagged (probe A, `tests.rs:9`); v3 accepted it.
   The proptest docs offer a second form, `proptest!($config:expr, |($parm in $strategy),+| $body)` (docs.rs,
   `macro.proptest.html`, read today), so the design can either say "configuration uses the closure form" in section 4
   or exempt `^\[proptest_config\(` in test files. One sentence or one regex alternative.

Minimal changes: (a) the regex above in `lints/lint-attribute.yml` and three valid cases with `reason` strings
containing `unused`, `warnings`, `style`; (b) one sentence in section 4 (closure form) or the `proptest_config`
exemption, with a valid case. Preference P1 below is the owner's call. After (a) and (b) the design is final
(inference).

## 1. My v3 findings against v4

| v3 | v4 | Status |
|---|---|---|
| H1 crate-level `#![allow(…, reason)]` / `#![expect(…)]` / `#![allow(clippy::pedantic)]` silenced the lints table | `lint-attribute` + Clippy `allow_attributes = "deny"` | fixed: probe B flags `#![expect(clippy::unwrap_used, reason)]` in a module file (`sub.rs:1`), `#[expect(clippy::all, reason)]`; the prototype tests hold the three v3 inputs; the group list in the regex equals `rustc +1.100.0 -W help` (13 names: warnings, deprecated-safe, future-incompatible, keyword-idents, let-underscore, nonstandard-style, refining-impl-trait, rust-2018-compatibility, rust-2018-idioms, rust-2021-compatibility, rust-2024-compatibility, unknown-or-malformed-diagnostic-attributes, unused) plus Clippy's ten |
| H2 Rust fixtures scanned as source | `--globs '!crates/*/tests/fixtures/**'`, line 106 | fixed: `crates/engine/tests/fixtures/linkage/rust/deep/sample.rs` with a plain comment, `#[cfg(windows)]` and `macro_rules!` gives no finding |
| H3 dependency macros that generate tests | limit 3 names `#[rstest]` | stated; `#[test_case::test_case(1)]` passes `test-attribute` (probe B line 2), as the limit says |
| `include` identifier false positive | documented, line 191 | stated |
| "item list" wording, line 182 | line 185 lists file, module, impl, trait, extern block, tuple fields | fixed |
| six bypasses missing from `lint-tests/` | all present (`cfg-attribute-test.yml`, `test-attribute-test.yml`, `lint-attribute-test.yml`, `macro-input-attribute-test.yml` read) | fixed |

## 2. New holes in v4

| # | Input | Result | Severity |
|---|---|---|---|
| — | `std::assert_eq!(#[test] 1, 1)` in production | `test-attribute` (token-tree branch) | flagged |
| — | `vec![#[ test ] 1]` | `macro-input-attribute` (`[ test ]` is not `[test]`) | flagged |
| — | `use proptest::prelude::*;`, `use core::prelude::v1::test as check;` in production | `test-attribute` (use branch) | flagged |
| — | `#![cfg_attr(not(test), no_std)]` in another engine file; `#![cfg_attr(not(test),no_std)]` | `no-std-placement`; `cfg-attribute` | flagged |
| — | `#[warn(clippy::pedantic)]` on a function with a pedantic violation | not flagged by any rule; `cargo clippy` still errors (`warnings = "deny"` turns the warning into an error; run) | none |
| — | `#[deny(dead_code)]`, `#[forbid(unsafe_code)]` on items | not flagged; only tighten | none |
| — | `#[expect(rustdoc::all, reason)]` | not flagged; rustdoc lints never run in `just check` | none |
| P1 | `#[expect(clippy::needless_pass_by_value, reason = "module-wide")] mod sub;` with two violations inside | not flagged; `cargo clippy`: `Finished` (run on 1.100.0) | preference: one `#[expect]` on a `mod` declaration suppresses one lint for the whole module tree. Inside the letter of owner decision 10.10, outside its spirit ("lint levels only in `Cargo.toml`"). Optional rule: an `expect` attribute may not precede a `mod_item` |
| — | `find` line with an unreadable directory under `crates/` | `find: Permission denied`, exit 1 (run); clean tree exit 0 | claim line 168 verified |

Justfile, hooks, Cargo settings: unchanged from v3 except the `find` line and `--globs`; both verified above. The
`allow_attributes` lint does not fire on thiserror's and clap's generated `#[allow(…)]` (run with both derives: the only
error was the planted pedantic violation), so line 163 holds.

## 3. False positives on ordinary code

Probe A (`fable-sg4.sh`): clap `#[derive(Parser)]`, `#[command(name, about, version)]`, `#[arg(long, default_value_t,
value_name, allow_hyphen_values = true)]`, `#[arg(long = "include", conflicts_with)]`, `#[command(subcommand)]`,
`#[derive(Subcommand)]`; thiserror `#[error("…{0}")]`, `#[from]`, `{path}` field; `#[must_use]`;
`#[expect(dead_code, reason)]`; a marker before a tuple field; engine `#[expect(clippy::module_name_repetitions,
reason)]` in a module file; `tests.rs` with `#[should_panic]`, `insta::assert_snapshot!(…, @"1")`; `tests/it` with
`insta::assert_json_snapshot!` and `env!`. Two findings, both the defects above: the `reason` string containing
`unused` (D1) and `#![proptest_config(…)]` inside `proptest!` (D2). Everything else passes. `#[arg(allow_hyphen_values
= true)]` is not touched by `lint-attribute` (the attribute's name is `arg`), confirming the first-word design of
line 202-205.

## 4. Claims in the Evidence column, rule table and section 9

| Line | Claim | Result |
|---|---|---|
| 163 | `#![allow(warnings, reason)]` silences `allow_attributes` itself; `allow_attributes` with thiserror and clap derives builds clean | second half verified (run); first half not re-run, consistent with rustc lint-level semantics (inference) |
| 168 | `find` fails on a link, on an unreadable directory, passes on none | verified (run) |
| 169 | fixtures excluded by `--globs` | verified (run) |
| 190, 196 | `[test]` the only attribute allowed inside macro arguments; `#[test]` inside a macro outside test files flagged by `test-attribute` | verified (run); consequence D2 |
| 195 | rustc 1.100.0 `-W help` groups and Clippy's ten | the regex's 13 rustc names equal `rustc +1.100.0 -W help` "Lint groups provided by rustc"; Clippy's `all, correctness, suspicious, style, complexity, perf, pedantic, restriction, cargo, nursery` are the ten in the Clippy book (tools.md lines 29-39) |
| 202-205 | attribute rules match the attribute's first word; argument words pass | verified (`allow_hyphen_values`, `value = .cfg` cases) |
| 212-217 | every reported bypass is a literal case | verified for the listed items in the four test files read; the tuple-field case (Codex 4) not checked |
| 9, row "`! find … \| grep .` passed when `find` failed" | replaced | verified: new line exits 1 on a `find` error under `set -e` (the assignment carries `find`'s status) |

No false claim found. One overstated phrase: line 190 "except `#[test]` (needed by `proptest!` in test files)" — the
exemption is needed for `#[test]` *and* `#![proptest_config(…)]` if the block form is to be used (D2).

## Defects and preferences

Defects: D1 (regex crosses into the `reason` string), D2 (`#![proptest_config]` rejected without a stated
alternative). Preference: P1 (`#[expect]` on `mod` declarations). Owner decisions (section 10) causing a concrete
failure: none; 10.10 as worded admits P1.
