# Fable review of `design-v2.md` (second round)

Reviewer: Claude Fable 5.1, 2026-11-13. Line numbers are `cat -n` lines of design-v2.md. Every Rust probe this round
ran on Rust 1.100.0 (`rust-toolchain.toml` with `channel = "1.100.0"` in each scratch crate; `cargo --version` printed
`cargo 1.100.0`). ast-grep probes used the prototype rules copied from `lints-prototype/` (its own tests: 11 passed).
Reproductions: `scratchpad/fable-sg2/` (`fable-sg2.sh`), `scratchpad/fable-ws3/` (`fable-ws3.sh`),
`scratchpad/fable-mut/`. Nothing in the repository was written or run. Judgements are marked (inference).

Correction accepted: my v1 F2 (`build.warnings = "deny"` has no effect) was run on the scratchpad's default cargo
1.91.1, not 1.100.0, and is withdrawn. My other v1 reproductions also ran on 1.91.1; the ones that matter were re-run
on 1.100.0 this round (coverage of `cfg(not(test))` code, `#[coverage(off)]` unstable, inline-test line inflation) and
hold; the `core` name failure is confirmed by v2 itself (line 55-58).

## Verdict

Not final, by three holes in the test-code rules and one in the mutation gate, all reproduced on 1.100.0 and all
closable with two small ast-grep rules (prototyped and run, section 2):

1. `test-location` matches the attribute's text `#[test]`. `#[ test ]`, `#[core::prelude::v1::test]`,
   `#[::core::prelude::v1::test]` and `#[cfg_attr(test, test)]` in a production file pass every rule, run as tests
   (`cargo test`: 4 passed), and their lines count as covered production lines (8 lines, 100%).
2. `not-test` matches the text `not(test)`. `#[cfg(not(any(test)))]` and `#[cfg(not(all(test)))]` pass; the function
   is absent from the coverage report (file 100% with the function uncovered).
3. `#[cfg(test)]` on anything but `mod tests;` passes (`#[cfg(test)] mod support { … }`, `#[cfg(test)] mod spec;`,
   `#[cfg(test)] fn helper()`); such code is compiled only in the test build, so its lines count as covered production
   lines (a helper module's 5 lines reported 100%), and cargo-mutants skips it (`visit.rs:861`).
4. `#[cfg_attr(any(), mutants::skip)]` compiles with no dependency and no configuration change, and cargo-mutants
   exempts the function (`cargo mutants --list` lists mutants for the other function only; `visit.rs:918-935`
   recognises `mutants::skip` inside `cfg_attr` textually). "No missed mutants" (line 171) is then bypassable from
   inside a source file.

Minimal changes: (a) replace `test-location.yml` and `not-test.yml` by one rule: an attribute containing the word
`test` is allowed only as `#[cfg(test)]` immediately before `mod tests;` (outside `tests.rs` and `tests/`) or as the
engine's exact `no_std` line (rule text in section 2; run over the probe files: 13 findings, none on
`#[cfg(test)] mod tests;` or the `no_std` line); (b) add `mutants-attribute.yml` (identifier `mutants` inside any
attribute; run: flagged) and, belt and braces, `bans.deny = [{ name = "mutants" }]` in `deny.toml`; (c) reword lines
178-180 and limit 4 (section 3, C2); (d) optional: `cfg(doc)` false positive (section 2).

## 1. My v1 findings against v2

| v1 | v2 | Status |
|---|---|---|
| F1 `core` breaks thiserror/clap derives | `engine`, lines 55-58, 10.1 | fixed |
| F2 `build.warnings` | withdrawn (1.91.1); v2 uses `[workspace.lints.rust] warnings = "deny"`; reproduced on 1.100.0: unused variable fails, and with `--cap-lints=warn` it builds with a warning (what cargo-mutants passes, `cargo.rs:176`) | fixed |
| H2 `target/` scanned | `… crates` argument, line 176-178; `.gitignore` line 31 | fixed |
| H3 doc attributes | `doc-attribute`, line 160; probe: `#[doc(alias)]`, `#![doc(html_root_url)]`, `cfg_attr(…, doc = …)` flagged | fixed; `#[cfg(doc)]` is flagged too (false positive, preference) |
| H4 `cfg(not(test))` | `not-test`, line 163 | **partly**: text match misses `not(any(test))`, `not(all(test))` (verdict 2) |
| H5 manifest target path | limit 4, line 251 | stated; see C2 |
| H6 Stop-hook cap | limit 6, line 256 | stated |
| H7 `autolib` | line 67, 105 | fixed |
| CRLF marker | `\r?\n?`, line 159; prototype test | fixed |
| `#[cfg(test)] #[allow] mod tests;` | `stopBy: not attribute_item`; prototype test | fixed; a marker comment between them is still flagged (preference) |
| `include` as a variable | `macro_invocation` field match | fixed |
| `no_std` YAML cost | 10.2 | stated |
| subprocess coverage of `cli/main.rs` | line 120-121, run | answered |

## 2. New holes (inputs that pass the v2 `just check` while breaking a stated rule)

| # | Rule (line) | Input | Reproduction | Severity |
|---|---|---|---|---|
| N1 | "`#[test]` and `proptest!` only in `tests.rs` and `tests/`" (163) | `#[ test ]`, `#[core::prelude::v1::test]`, `#[::core::prelude::v1::test]`, `#[cfg_attr(test, test)] pub fn` in `crates/cli/src/a_test_forms.rs` | ast-grep: no finding; `cargo test`: `test t_spaced … ok`, `t_path`, `t_abs_path`, `t_cfg_attr` (4 passed); `cargo llvm-cov`: `lib.rs 8 lines 100%` | defect |
| N2 | "`cfg(not(test))` only in the engine's `no_std` attribute" (163) | `#[cfg(not(any(test)))] pub fn hidden`, `#[cfg(not(all(test)))]`, `#[cfg_attr(not(any(test)), allow(dead_code))]` | ast-grep: only `#[cfg(all(not(test)))]` flagged; llvm-cov: `hidden` absent, file 100% | defect |
| N3 | "Test code stays where coverage skips it, and only test code does" (163) | `#[cfg(test)] mod support { pub fn big() … }`, `#[cfg(test)] mod spec;`, `#[cfg(test)] fn helper()` | ast-grep: no finding; llvm-cov: `support::big`'s lines counted and covered (7 lines 100%); cargo-mutants skips `cfg(test)` items (`visit.rs:861`) | defect |
| N4 | "No missed mutants" (171) | `#[cfg_attr(any(), mutants::skip)] pub fn a(n: u8) -> u8 { n + 1 }` with no `mutants` dependency | `cargo build`: Finished; `cargo mutants --list`: mutants of `b` only | defect |
| N5 | comment rule (159) | non-UTF-8 `.rs` file containing `// hidden` | ast-grep: silently skipped, no finding, no error; rustc refuses non-UTF-8 sources, so it cannot compile (inference from rustc behaviour, not run) | none; worth one sentence in limit 4 |
| N6 | coverage (169) | `#[cfg(target_os = "windows")] fn h5()` | not flagged; not compiled on Linux, so unmeasured | minor; limit (platform cfgs) |

Checked and closed (no finding or correctly flagged): comments inside `vec![…]`, `assert!(…)` and `#[cfg(test /* c */)]`
token trees (all flagged); `std::prelude::v1::include!`, `r#include!` (flagged); `extern crate alloc as a;` (flagged);
`let … else`, `&raw const`, `#[expect(…, reason)]`, `c"//x"` (parse clean, nothing flagged); `#[coverage(off)]`
(E0658 on 1.100.0, "experimental feature"); a symlinked `.rs` (read with `--follow`, skipped without: line 176-177
confirmed); `files:` globs still apply with an absolute path argument; `#[test]` in `src/x/tests.rs` and `src/tests.rs`
ignored by `test-location`; `${X:?}` exits 127 (line 232 confirmed); `just` `unexport`/`export` (FOO unset, BAR empty:
line 220 confirmed); `set minimum-version` accepted by just 1.59.0.

Prototype rule that closes N1-N3 (run over the probe files: flags all N1 forms, all N2 forms, all N3 forms and
`#[cfg(test /* c */)]`; does not flag `#[cfg( test )] mod tests;`, `#[cfg(test)] mod tests;`, or the engine's
`#![cfg_attr(not(test), no_std)]`; `tests.rs` and `tests/` are ignored):

```yaml
id: test-word
language: rust
severity: error
message: The word `test` in an attribute is allowed only as `#[cfg(test)]` before `mod tests;`, or in the engine's no_std line.
ignores:
  - crates/*/src/**/tests.rs
  - crates/*/tests/**
rule:
  any:
    - kind: attribute_item
    - kind: inner_attribute_item
  regex: '\btest\b'
  not:
    any:
      - regex: '^#!\[cfg_attr\(not\(test\), no_std\)\]$'
      - all:
          - pattern: '#[cfg(test)]'
          - precedes:
              stopBy:
                not:
                  kind: attribute_item
              kind: mod_item
              has:
                field: name
                regex: '^tests$'
              not:
                has:
                  kind: declaration_list
```

It also makes `test-module`'s `follows` branch redundant for `tests` (keep `test-module` for `examples`, `benches`,
`*_tests` names and inline bodies). `proptest!` outside `tests.rs` still needs the existing `macro_invocation` branch
of `test-location`; keep that branch. The `mutants-attribute` rule is `doc-attribute.yml` with `doc` replaced by
`mutants`.

Justfile and hooks: the `export`/`unexport` list covers what Cargo, rustc, clippy, llvm-cov, nextest and insta read
that could change a verdict; `RUSTFLAGS := ""` also shadows `target.<triple>.rustflags` and `build.rustflags` from
any config file (Cargo precedence: `CARGO_ENCODED_RUSTFLAGS`, `RUSTFLAGS`, then config) (inference from Cargo's
documented precedence, not run). Not covered and not claimed: `PATH`, `CARGO_HOME`, `RUSTUP_HOME`, `[alias]` in a
user config (limit 2 covers them as "tool binaries" and "global Cargo configuration"). `cargo mutants` with
`cap_lints = true` and the lints table: reproduced that `--cap-lints=warn` lowers `warnings = "deny"` to a warning and
the build finishes, so mutants build (line 155 confirmed). Hooks: nothing new beyond limit 6.

## 3. Claims in the Evidence column and section 9

| Line | Claim | Result |
|---|---|---|
| 55-58 | thiserror emits `::core::fmt::Display`, clap `::core::option`; both fail with a crate named `core` | consistent with my v1 F1 (E0433 on `core::option`, `core::env`, `core::fmt`, `core::convert`) |
| 58 | "The names reserved this way are the sysroot crates `core`, `std`, `alloc`, `proc_macro`, `test`" | overstated (inference): only `core` and `std` are in every crate's extern prelude; `alloc` and `test` collide only where macro output or `extern crate` names them. Harmless as a caution list; say "names of sysroot crates" without "reserved" |
| 120-121 | subprocess coverage, `main.rs` 100% | not re-run; plausible (cargo-llvm-cov instruments the binary and sets `LLVM_PROFILE_FILE` for children) |
| 140-141 | 3 lines reported as 8 with inline tests | consistent with my v1 run (6 → 8) |
| 155 | lints-table `warnings = "deny"` fails an unused variable; capped to warn under `--cap-lints=warn` | reproduced on 1.100.0, both |
| 165 | tree-sitter recovers from some errors without `ERROR`; rustc rejects them in compiled files | true as far as tested; no rustc-valid input was found that tree-sitter mis-parses |
| 167 | nextest ≥ 0.9.55 exits 92 | my v1 run: exit 92 on 0.9.151 |
| 169 | file floor compares with `>` (source `src/report.rs`, `src/json.rs`) | `report.rs:88` shows `<` for the total; the per-file comparison was not found by my grep of `report.rs` and `json.rs`; **unverified**, not shown false |
| 171 | unknown keys rejected | my v1 run: "unknown field" |
| 173 | typos skips lock and certificate files | `file_type_specifics.rs:7`: `NO_CHECK_TYPES: &[&str] = &["cert", "lock"]` |
| 176-177 | symlinked `.rs` skipped without `--follow` | reproduced |
| 178-180 | "Rust outside `crates/` cannot be compiled: workspace members are in `crates/`, targets are declared, and `include!` and `#[path]` are rejected" | **overstated (C2)**: a declared target's `path` may point anywhere (`[[test]] path = "../../research/x.rs"`), and `include_str!` embeds any file (data, allowed). Limit 4 names a target `path` "to a non-`.rs` file" only. Reword: "… cannot be compiled without a manifest edit (limit 4)". |
| 220-221 | export/unexport run | reproduced |
| 232 | `${VAR:?}` exits 127 | reproduced (`bash: line 1: NOPE_UNSET: parameter null or not set`, exit 127) |
| 269 | cargo-mutants passes `--cap-lints=warn` (`src/cargo.rs`) | `cargo.rs:176`: `let cap_lints_arg = "--cap-lints=warn";` |
| 271 | `extern crate` regex bypassed by a marker comment between the words | not re-run; consistent with the rule's shape (inference) |
| 273 | `--fail-under-file-lines 90` is `> 90%` | unverified (above) |
| 277 | v1 experiments ran on 1.91.1 | true for mine |

Nothing in section 9 is false; two rows (169/273) rest on a source read I could not confirm, and line 58/178 overstate.

## 4. Structure for PLAN.md phases 1-4

Complete (inference): phase 1 (`check/okf`, `check/format`, `it/check.rs`, `it/registry.rs`, `it/example.rs`),
phase 2 (`trust/`, `it/trust.rs`, fixtures `trust/<scenario>/` with bundle, record and roles as data; the Python
scenarios of `sim/test_v14.py` port to fixtures), phase 3 (`linkage/marker.rs` without language parsing, fixtures per
language), phase 4 (`crates/cli/assets/`, `asset.rs` embedding, commands for install/update; the repository's own
hooks kept apart, line 127). `template.rs` embedding `templates/` with `include_str!` is data, not code, so it does
not conflict with the include rule (the rule matches `include` only, run). The record's storage layout and command
names stay the owner's. Nothing missing that blocks a phase.

Owner decisions (section 10) causing a concrete failure: none. 10.2's cost is stated; 10.4 is what N3 enforces once
the rule above is in; 10.8 (no `macro_rules!`) removes the token-tree route and is consistent with the probes.

## Defects and preferences

Defects: N1, N2, N3 (one rule), N4 (one rule plus a `deny.toml` ban), C2 (two sentences). Preferences: `#[cfg(doc)]`
flagged by `doc-attribute`; a marker comment between `#[cfg(test)]` and `mod tests;` flagged; line 58 wording;
one sentence on non-UTF-8 files and platform `cfg`s in limit 4; re-verify the per-file `>` claim or drop the source
citation.
