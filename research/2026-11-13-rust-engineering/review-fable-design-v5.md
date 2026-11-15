# Fable review of `design-v5.md` (fifth round)

Reviewer: Claude Fable 5.1, 2026-11-14. Line numbers are `cat -n` lines of design-v5.md (same numbering as v4 except
the changed lines listed in `diff`). Rules: `lints-prototype/` (17 rules; `ast-grep test --skip-snapshot-tests`: 17
passed). Rust probes on Rust 1.100.0 (`rust-toolchain.toml` pinned, `scratchpad/fable-ws4/`). ast-grep probes:
0.51.2 over a copy of the rules, `scratchpad/fable-sg5/` (`fable-sg5.sh`), v5 command line. Nothing in the repository
was written or run. Judgements are marked (inference).

## Verdict

Final (inference), with two wording corrections that do not change a rule or a check. Every v4 finding is fixed and
verified by run; no new escape was found; the ordinary code this product needs (clap, thiserror, `#[must_use]`,
single-line and multi-line `#[expect(lint, reason)]` on functions and an impl, `insta` in both test places, `proptest!`
with `#![proptest_config(…)]`, `#[ignore = "…"]` and `#[should_panic(expected = "…")]`) produces no finding.

Wording to fix (preferences): (1) `lints/macro-input-attribute.yml` `message` still says "only `#[test]`, and only in
test files"; the rule now allows six forms and has no file scope. (2) Line 190 "except the ones `proptest!` takes in
test files": the rule does not look at the file; outside test files rustc rejects the allowed forms on expressions
(`error: the `ignore` attribute cannot be used on expressions`, `the `should_panic` attribute cannot be used on
expressions`, `cannot find attribute `proptest_config``; run, 1.100.0) and `test-attribute` rejects `#[test]`. Say
"the rule allows them everywhere; outside test files rustc and `test-attribute` reject them".

## 1. My v4 findings against v5

| v4 | v5 | Status |
|---|---|---|
| D1 group regex read the `reason` string | `([^"]*[^\w:"])?` before the group; `reason` must be last (E0452, run by the proposer) | fixed: `reason = "… unused and warnings-free …"` and `reason = "generated table"` pass (probe A); `#[expect(warnings,reason="x")]`, multi-line `clippy::all` flagged (probe B lines 6, 10) |
| D2 `#![proptest_config(…)]` rejected | allowlist in `macro-input-attribute` | fixed: block form with `ProptestConfig { cases: 8, ..Default }`, `#[ignore = "slow"]`, `#[should_panic(expected = "boom")]` inside `proptest!` pass (probe A `tests.rs`) |
| P1 `#[expect]` on `mod` | rejected (`precedes mod_item`, attributes and markers skipped) | fixed: `#[expect(…)] pub mod sub { … }` flagged (probe B line 1); prototype case with `#[cfg(test)]` between |
| wording "item list"; limit 3 | unchanged from v4 | fine |

## 2. New holes in v5

| Input | Result | Severity |
|---|---|---|
| `#[warn(warnings)] fn main() { let unused = 1; }` under `[lints.rust] warnings = "deny"` | rustc: "the `unused_variables` lint ignores `-D warnings`", build passes (run; Codex 1 confirmed); `lint-attribute` flags every `warn`/`deny`/`forbid`/`allow` (probe: `#[warn(warnings)]`, `#[deny(dead_code)]`, `#[forbid(unsafe_code)]` are prototype cases) | closed |
| `fn f() { #![expect(dead_code, reason = "inner in fn")] }` | flagged (inner attribute anywhere) | closed |
| `#[expect(unused_imports, reason)] use std::io;` | allowed; a `use` is an item other than a module (10.10) | none |
| `#[expect(unfulfilled_lint_expectations, reason)]` | allowed; names one lint; it cannot widen another `expect` beyond its own lint (inference) | none |
| `#[expect(lint, reason)]` on an `impl` block | allowed by 10.10 ("an item other than a module"); suppresses that lint for every method (rustc attribute scoping, inference; my probe hit a different lint and is not evidence) | owner's call, stated |
| `vec![#[ignore] 1]`, `vec![#[should_panic] 1]`, `vec![#[proptest_config(1)] 1]` in production | not flagged by `macro-input-attribute` (allowlist has no file scope); rustc rejects all three (run) | none; wording (verdict) |
| `vec![#[proptest_config(#[doc = "x"] 1)] 1]`, `vec![#[should_panic(expected = "a")] #[doc = "d"] 1]` | the inner `#[doc]` flagged | closed |
| `#[rustfmt::skip]` | not a lint attribute; allowed | none |

`find` line, `--globs`, justfile, hooks: unchanged from v4, verified there.

## 3. False positives on ordinary code

Probe A: none. The set covers clap (`#[command]`, `#[arg(… allow_hyphen_values = true)]`), thiserror (`#[error]`,
`#[from]`), `#[must_use]`, `#[expect]` with free-text reasons containing `unused` and `warnings`, a multi-line
`#[expect]`, `#[expect]` on an `impl`, `tests.rs` with `insta::assert_snapshot!(…, @"1")`, `#[should_panic(expected)]`,
`#[ignore = "slow"]`, `proptest!` block form with struct-literal config, `tests/it` with
`insta::assert_json_snapshot!(…, { ".time" => "[time]" })` and `env!`.

## 4. Claims

| Line | Claim | Result |
|---|---|---|
| 163 | outer `#[warn(warnings)]`: "the `unused_variables` lint ignores `-D warnings`", exit 0 | verified (run) |
| 190 | allowlist forms "in test files" | the rule has no file scope; see verdict wording (2) |
| 195 | `reason` last (E0452), group check across lines, text after the first `"` not read | consistent with the regex; multi-line case flagged (run); E0452 not re-run |
| 170 | 17 rules, 164 cases | 17 passed (run); case count not recounted |
| section 9 | five rows | each verified above |

## Defects and preferences

Defects: none. Preferences: the two wording corrections in the verdict. Owner decisions (section 10) causing a
concrete failure: none; 10.10's "on an item other than a module" admits `#[expect]` on an `impl`, which the owner may
want to narrow to functions, but nothing fails because of it.
