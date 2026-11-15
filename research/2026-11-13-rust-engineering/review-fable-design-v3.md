# Fable review of `design-v3.md` (third round)

Reviewer: Claude Fable 5.1, 2026-11-13. Line numbers are `cat -n` lines of design-v3.md. Rules: `lints-prototype/`
as of this run (15 rules; `ast-grep test --skip-snapshot-tests`: 15 passed). Every Rust probe ran on Rust 1.100.0
(`rust-toolchain.toml` in the scratch crate; `cargo --version` printed `cargo 1.100.0`). ast-grep probes: ast-grep
0.51.2 over a copy of the rules in `scratchpad/fable-sg3/` (`fable-sg3.sh`), scanned with the v3 command line
(`ast-grep scan --no-ignore … crates` from the tree root). Rust probes: `scratchpad/fable-ws3/`. Nothing in the
repository was written or run. Judgements are marked (inference).

## Verdict

Not final, by two defects; everything else I probed holds, and the ordinary code this product needs passes all 15
rules without a finding.

1. **A crate-level `#![allow(…, reason = "…")]` or `#![expect(…, reason = "…")]` silently defeats the lints table**
   (rule "Every warning is an error", line 161, and the R6 set, line 160). Reproduced on 1.100.0: with
   `[lints.rust] warnings = "deny"`, `#![allow(warnings, reason = "quiet")]` plus an unused variable builds
   (`Finished`); `#![expect(warnings, reason = "quiet")]` builds; with `[lints.clippy] pedantic = "deny"`,
   `#![allow(clippy::pedantic, reason = "quiet")]` plus a `needless_pass_by_value` case passes `cargo clippy`.
   Without the attribute each fails (`error: unused variable`). No ast-grep rule matches these attributes (probe
   `b_attrs.rs` lines 11-12: no finding). The source attribute overrides the command-line level that `[lints]` sets;
   only `forbid` resists (rustc lint-level semantics, inference). Fix, both parts tool features: Clippy
   `allow_attributes = "deny"` (reproduced: `error: #[allow] attribute found` on `#[allow(dead_code, reason = "x")]`;
   `#[expect(dead_code, reason = "x")]` passes), and one ast-grep rule: no inner `#![allow…]`/`#![expect…]`, and an
   `expect` attribute may not name `warnings` or a lint group (the groups are a closed list: `rustc -W help` "Lint
   groups provided by rustc", and Clippy's nine groups). ENGINEERING R7 then reads "`#[expect(…, reason)]`, never
   `#[allow]`".
2. **Rust fixtures under `tests/fixtures/` are scanned as source.** Only `test-attribute` and
   `macro-input-attribute` carry `ignores` for `crates/*/tests/**`; `comment`, `cfg-attribute`, `raw-identifier`,
   `include` and the rest apply. Reproduced: `crates/engine/tests/fixtures/linkage/rust/sample.rs` with
   `// a normal comment` and `#[cfg(windows)]` gives `error[comment]` and `error[cfg-attribute]`. Phase 3's fixtures
   are "code files with markers" in several languages (line 98, 104); a Rust fixture with an ordinary comment, a
   `cfg`, a `macro_rules!` or a raw identifier cannot exist as `.rs`. Fix: `--globs '!crates/*/tests/fixtures/**'`
   on the scan line (ast-grep: "This always overrides any other ignore logic", `--globs` help) and one sentence that
   fixtures are data; or give fixtures a non-`.rs` extension.

Minimal changes: (a) `allow_attributes = "deny"` in `[workspace.lints.clippy]`, the `expect` rule above, R7
reworded; (b) the `--globs` exclusion on line 233 and in section 5's command line; (c) the wording fixes in
section 4 below. After these the design is final (inference).

## 1. My v2 findings against v3

| v2 | v3 | Status |
|---|---|---|
| N1 `#[ test ]`, `#[core::prelude::v1::test]`, `#[cfg_attr(test, test)]` passed | `test-attribute` matches the attribute's own path (`kind: attribute`); `cfg-attribute` forbids `cfg_attr`; `raw-identifier` covers `#[r#test]` | fixed: probe `b_attrs.rs` lines 1, 3, 5, 7 all flagged |
| N2 `cfg(not(any(test)))` passed | `cfg-attribute` forbids every `cfg`/`cfg_attr` but the two allowed forms | fixed: lines 9, 14 flagged; `#![cfg(test)]`, `#[cfg(windows)]`, `#[cfg(test)] mod examples;` flagged (`f_mods.rs`) |
| N3 `#[cfg(test)]` on other items | same rule | fixed |
| N4 `#[cfg_attr(any(), mutants::skip)]` | `cfg-attribute`, `mutants-attribute` (`#[::mutants::skip]` flagged), `deny.toml` ban | fixed |
| N5 non-UTF-8 file skipped | limit 6 | stated |
| N6 platform `cfg` | `cfg-attribute` | fixed |
| C2 "Rust outside `crates/` cannot be compiled" | limit 4 reworded | fixed |
| `#[cfg(doc)]` false positive | `doc-attribute` matches the attribute name only | fixed (and `cfg(doc)` is now forbidden by `cfg-attribute`, by design) |
| marker between `#[cfg(test)]` and `mod tests;` | allowed (`stopBy` skips comments) | fixed |
| line 169 `>` per file unverified | `src/json.rs:207-211`: `file.summary.lines.percent > threshold` | verified |

## 2. New holes (inputs that pass `just check` while breaking a stated rule)

| # | Rule (line) | Input | Result | Severity |
|---|---|---|---|---|
| H1 | every warning is an error; R6 set (160-161) | `#![allow(warnings, reason = "quiet")]`, `#![expect(warnings, reason = "quiet")]`, `#![allow(clippy::pedantic, reason = "quiet")]` | build and clippy pass with the violation present (1.100.0); no rule finding | **defect** |
| H2 | the scan covers `crates/` (166) | a `.rs` fixture under `tests/fixtures/` | flagged by source rules; phase 3 fixtures impossible as `.rs` | **defect** (blocks, not a pass) |
| H3 | test code only where coverage skips it (191) | `#[rstest]` or any dependency attribute macro that generates `#[test]` functions in a production file | passes `test-attribute` (`b_attrs.rs` line 18: no finding); needs the dependency, which `deny.toml` review would see | limit 3 covers it ("a dependency's macro that builds items from its input"); add "including tests" |
| H4 | coverage (170) | `if cfg!(test) { … }` | compiled, so measured; the non-test branch is simply uncovered | none (fails closed) |

Checked and correctly flagged (probe B): comments inside parameters, match arms, arrays and attributes
(`comment-placement`); raw identifiers in lifetimes (`'r#x`), module names, bindings, field names, macro names;
`vec![#[allow(unused)] 1]` (`macro-input-attribute`); `std::assert_eq!(include!(…), 1)` (`include`);
`#![cfg(test)]`, `#[cfg(test)] #[cfg(windows)] mod tests;`, `#[cfg(test)] mod examples;` (`cfg-attribute`);
`#[cfg(test)] pub mod tests;` not flagged (correct). The `find` line: a symlinked file and a symlinked directory under
`crates/` both print and exit 1 under `bash -euo pipefail`; a clean tree exits 0 (reproduced).

Justfile and hooks: no new finding. `export RUSTFLAGS := ""` shadows config-file rustflags (Cargo precedence,
inference); the remaining uncleared inputs (`PATH`, `CARGO_HOME`, `[alias]`) are limit 2.

## 3. False positives on ordinary code

Probe A (`fable-sg3.sh`): a `cli` file with clap `#[derive(Parser)]`, `#[command(name, about, version)]`,
`#[arg(long, default_value_t, value_name)]`, `#[arg(long = "include", conflicts_with = "exclude")]`,
`#[command(subcommand)]`, `#[derive(Subcommand)]`; thiserror `#[error("…{0}")]`, `#[error(transparent)]`, `#[from]`,
`#[source]`, named-field `{path}`; `#[must_use]`, `#[inline]`, `#[non_exhaustive]`, `#[allow(…, reason)]`,
`#[expect(…, reason)]`, full derive lists; an engine file with thiserror derive under `no_std`, markers before a
field, a variant, an impl item, a statement and after a statement; a `tests.rs` with `#[test]`, `#[should_panic]`,
`#[ignore = "…"]`, `insta::assert_snapshot!(…, @"inline")`, `proptest! { #![proptest_config(…)] #[test] fn … }`;
a `tests/it/main.rs` with `mod check;`, `env!("CARGO_BIN_EXE_emberdeck")`, `insta::assert_json_snapshot!(…, { ".time"
=> "[time]" })`. **Result: no finding.**

Findings on code an author might write, all avoidable, preferences:

- `include` flags any identifier `include` inside a macro argument or attribute argument: `vec![include]`,
  `#[arg(long, group = include)]` (probe `g_include_fp.rs`). Name the variable `included` or `includes`.
- `comment-placement` rejects a marker before a match arm, a parameter or an array element (owner decision 10.9;
  probe `c_comments.rs` lines 1, 3, 8). Markers inside trait and `extern` blocks are accepted (`declaration_list`).
- `cfg-attribute` accepts `#[cfg(test)]` only in that spelling; `#[cfg( test )]` is flagged. rustfmt normalises it
  (inference), so this will not be seen in practice.
- serde, if added: `#[serde(rename = "…")]`, `#[serde(default)]`, `#[serde(skip)]` are ordinary attributes whose
  names are not `doc`/`path`/`test`/`mutants`/`cfg`; no rule matches them (inference from the rule shapes; not run).

## 4. Claims in the Evidence column, rule table and section 9

| Line | Claim | Result |
|---|---|---|
| 63 | thiserror `::core::fmt::Display`, `thiserror-impl/src/expand.rs:158` | verified: line 158 `impl … ::core::fmt::Display for …` |
| 147 | cargo-llvm-cov default ignore regex, `src/report.rs:943-947` | verified (lines 941-948 hold the two regexes) |
| 148 | cargo-mutants skips `cfg(test)`, test attributes, `mutants::skip`, `src/visit.rs:859-900` | verified at 859-865 (`attrs_excluded`) |
| 161 | `--cap-lints=warn`, `src/cargo.rs:176` | verified (v2 round) |
| 165 | ast-grep selects path-scoped rules by the canonicalised path, `src/scan.rs:272-276` | verified: `path.canonicalize()` then `strip_prefix(proj_dir)` before `get_rule_from_lang` |
| 170 | files compared with `>`, `src/json.rs:207-211` | verified |
| 174 | typos `NO_CHECK_TYPES = ["cert", "lock"]`, `file_type_specifics.rs:7` | verified (v2 round) |
| 246-247 | `CARGO_LLVM_COV_FLAGS`, `CARGO_LLVM_PROFDATA_FLAGS` deprecated fallbacks, `src/context.rs:202-215` | verified |
| 166 | reads git-ignored files under `crates/`; exit 1 on a finding | consistent with my runs (exit 1 with findings) |
| 199-202 | "Every reported bypass of v1 and v2 … is a case in `lint-tests/` and is flagged" | **overstated**: flagged on my tree probe, yes; but `#[ test ]`, `#[core::prelude::v1::test]`, `not(any(test))`, `#[cfg(test)] mod support`, `#[cfg_attr(any(), mutants::skip)]` and a platform `cfg` (`target_os`) are not literal cases in `lint-tests/` (the nearest are `#[test]`, `#[tokio::test]`, `not(test,)`, `#[cfg(test)] fn helper()`, `cfg_attr(test, mutants::skip)`, `cfg(not(debug_assertions))`). Either add the six cases or say "is flagged (tree probe); the nearest cases are in `lint-tests/`" |
| 182 | `comment-placement` allows a comment "directly in a file, module, block, struct field list or enum variant list" | true, and also in trait bodies, impl bodies and `extern` blocks (all `declaration_list`); say "item list" |
| 18-19 | the `find` line is the one non-tool line | true, and honest; it is POSIX `find`/`grep` |
| 64 | "`std` collides the same way" | true for every crate (`std` is in the extern prelude); `alloc`, `proc_macro`, `test` collide only where named (inference); the wording "avoid" is now right |

Section 9 rows are consistent with the rules as read; no false claim found.

## 5. Structure (PLAN phases 1-4)

Unchanged from v2 and complete (inference), with one consequence of H2: fixtures that are Rust source must be excluded
from the scan or stored under another extension; the design should say which. Owner decisions (section 10) causing a
concrete failure: none; 10.8 and 10.9 are what the rules enforce, and the probes show they admit the clap, thiserror,
proptest and insta code the phases need.

## Defects and preferences

Defects: H1 (crate-level `allow`/`expect` overrides; fix with Clippy `allow_attributes = "deny"` plus one rule), H2
(fixtures scanned; fix with `--globs`). Preferences: the six missing `lint-tests` cases behind line 199-202; "item
list" in line 182; "including tests" in limit 3; the `include` identifier false positive.
