# Fable review of `research/2026-11-13-rust-engineering/design.md` (structure and mechanical checks)

Reviewer: Claude Fable 5.1, 2026-11-13. Line numbers are `cat -n` lines of design.md. Read: design.md, AGENTS.md,
PLAN.md, ENGINEERING.md, tools.md, templates/README.md, the seven rules under `scratchpad/sgtest/lints`. Tools used:
ast-grep 0.51.2, just 1.59.0, cargo/rustc 1.100.0, cargo-nextest 0.9.151, cargo-llvm-cov 0.9.1, cargo-mutants 27.1.0,
cargo-deny 0.20.2. Reproductions live in `scratchpad/fable-sg/` (ast-grep probes), `scratchpad/fable-ws/` (a two-package
workspace named `core` and `cli`, built offline with clap 4.6.7 and thiserror 2.0.21 from the local registry cache),
scripts `fable-ws.sh`, `fable-ws2.sh`. Nothing in the repository was written or run. Judgements are marked (inference).

## Verdict

Not final. Two claims in the "Verified" column are wrong and each one breaks the design as written, and one command
fails on the repository as it is today:

1. **A package named `core` does not build with the workspace's own dependencies.** Line 53 says it "builds and
   links with derives and `std` macros (tested with Rust 1.100.0)". That is true for built-in derives and `std`
   macros only. `thiserror::Error` and `clap::Parser` derives in `cli` expand to `::core::fmt`, `::core::option`,
   `::core::convert`, `::core::env` (clap), and with `--extern core=<our rlib>` those paths resolve to our crate:
   seven E0433/E0277 errors (reproduced, section 1, F1). Both derives are declared workspace dependencies
   (`Cargo.toml` `[workspace.dependencies]`, ENGINEERING R10). The design cannot be implemented as written.
2. **`[build] warnings = "deny"` does not fail the build on Cargo 1.100.0.** Line 136 marks it "Cargo docs", not a
   run. Reproduced three ways (config file, `CARGO_BUILD_WARNINGS=deny`, `--config`): an unused variable in a member
   crate prints a warning and exits 0 (section 1, F2). With the custom xtask lint step gone (line 204-206), every
   rustc default-warn lint (`unused_variables`, `dead_code`, `unused_imports`, …) and every clippy lint not in the
   denied groups passes `just check`. `[workspace.lints.rust] warnings = "deny"` does fail the build (reproduced).
3. **`ast-grep scan --no-ignore vcs` reads `target/` and `mutants.out/`.** The repository's `target/` already holds
   two `.rs` files written by dependency build scripts (`target/debug/build/thiserror/*/out/private.rs`,
   `target/debug/build/serde_core/*/out/private.rs`); a comment in such a file fails the comment rule (reproduced with
   planted files, section 2, H2). `just check` would fail on every machine that has built once. Fix reproduced:
   `--globs '!target/**' --globs '!mutants.out*/**'` (ast-grep: "This always overrides any other ignore logic").

Everything else in the Verified column that I could reproduce holds. The structure is sound for the three phases
with the `core` naming fixed and one owner decision (9.2, `no_std`) re-checked against the parsers the core needs.

Minimal changes to make it final: (a) in `crates/cli/Cargo.toml` depend on the library under another name
(`edcore = { package = "core", path = "../core" }`; reproduced to build with both derives) or rename the package, and
rewrite lines 53-54; (b) replace line 35/136 with `[workspace.lints.rust] warnings = "deny"` (or `cargo clippy …
-- -D warnings`) and re-verify by run; (c) add the two `--globs` exclusions to lines 154 and 164; (d) add
`autolib = false` to `cli` (line 92) and `.gitignore` to the tree (line 19-47); (e) state the three holes of section 2
(doc attributes, `cfg(not(test))`, Stop-hook cap) as limits in section 7 or add the two small rules.

## 1. Facts: the "Verified" column and cited sources

| Line | Claim | Result | Evidence |
|---|---|---|---|
| 51 | matklad, "Large Rust Workspaces": root virtual manifest, flat `crates/`, folder = crate name | not re-read; consistent with the current workspace | — |
| 52-53 | `publish = false`, so crates.io naming does not apply | true | Cargo manifest, `publish` |
| 53 | a package named `core` builds and links with derives and `std` macros | **true only for built-in derives**; thiserror and clap derives fail | F1: `cli` with `#[derive(thiserror::Error)]` and `#[derive(clap::Parser)]`: `error[E0433]: failed to resolve: could not find `option` in `core``, `could not find `env` in `core``, 7 errors; with built-in derives and `vec!`/`format!`/`assert_eq!` only: builds and runs |
| 54 | inside `cli`, `core::` names our crate | true, and that is the cause of F1: `::core::…` inside third-party derive output names our crate too | F1 |
| 108 | Rust Reference encourages `a.rs` + `a/` over `mod.rs` | not re-read; the quoted sentence is in the Reference's Modules section (memory, not verified today) | — |
| 122-127 | inline tests inflate covered lines; `tests.rs` excluded by default | true | F3: the same 6-line module reported as 8 lines with inline tests, 6 with `tests.rs`; `tests.rs` absent from the report |
| 136 | `[build] warnings = "deny"` makes every lint warning an error | **not reproduced**: exit 0 with a warning, three ways | F2; Cargo config docs read today: "`deny`: emit an error for a crate that has lint warnings … MSRV: Respected as of 1.97"; the reproduction contradicts the docs on 1.100.0 and the cause is unknown (inference) |
| 137 | clippy `mod_module_files` | not run; the lint exists in the restriction group | — |
| 139 | `autobins/autoexamples/autotests/autobenches = false`, `build = false` | true, incomplete: `autolib` (Cargo docs, "Respected as of 1.83") is not set, so a stray `crates/cli/src/lib.rs` becomes a target | Cargo docs read today |
| 140 | comment rule: six bad forms flagged, markers and `//` in strings not, shebang case flagged | true | H-table below; also: nested block comment flagged, comment inside `macro_rules!` body flagged, BOM file flagged, marker on a CRLF line **flagged** (false positive) |
| 141 | `kind: ERROR` flags a file that does not parse | not re-run for the unterminated string; ten current syntax forms (let chains, `use<'a>`, `unsafe extern`, async closures, raw lifetimes, `!` return, `#[diagnostic]`, inline `const`, `#[unsafe(no_mangle)]`, C-string literals) parse without ERROR and without false comment matches | `fable-sg/src/newsyntax.rs`, `cstr.rs` |
| 142 | include and path rules: four forms flagged, `include_str!` not | true | `fable-sg/src/paths.rs`; also flags a local variable named `include` (strict, by design) |
| 143 | test-module rule | true; `#[cfg(test)] #[allow(dead_code)] mod tests;` is **also flagged** (`follows` looks at the immediate previous sibling) | `fable-sg/src/mods.rs` |
| 144 | core rules: missing attribute, `extern crate r#std`, `extern crate` in a macro token tree flagged; `"extern crate std"` in a string not | true for the macro and string cases run | `fable-sg/crates/core/src/lib.rs` |
| 145 | nextest `nextest-version = { required = … }`, older exits 92 | true | `required = "0.9.999"` → exit 92, "update nextest with cargo nextest self update" |
| 147 | `--fail-under-lines`, `--fail-under-file-lines`; file at 83% fails | flags exist; a file at 0% failed with exit 1 | F3 |
| 149 | mutants.toml keys `test_tool`, `all_features`, `cap_lints` | true; an unknown key is rejected ("unknown field") | `cargo mutants --list` |
| 150 | `cargo deny --locked check --deny warnings` | `-D, --deny <DENY> Set lint denied` exists; the "license was not encountered" run not repeated | `cargo deny check --help` |
| 152 | just stops at the first failing line, exit 1 | true | "recipe `check` failed on line 5 with exit code 1" |
| 154-156 | ast-grep flags and exit 1 on error-severity matches | true, and the flags make it read `target/` (defect 3) | H2 |
| 183-185 | Claude Code Stop hook exit 2 "Prevents Claude from stopping" | true; incomplete: the docs add "Claude Code applies an 8-consecutive-continuation cap … overrides the next block and ends the turn", and `stop_hook_active` "Check this value … to avoid blocking on a condition that will never resolve" | code.claude.com/docs/en/hooks, Stop input, read today |
| 23 (tools.md 83) | cargo-llvm-cov default ignore regex | design omits `*-tests.rs` (`[_-]tests.rs` in the regex); harmless | tools.md line 83 |

## 2. Holes: inputs that pass `just check` while breaking a stated rule

| # | Rule broken | Input | Result | Severity | Fix |
|---|---|---|---|---|---|
| H1 | "Every lint warning is an error" (136) | `let unused = 1;` | passes (F2) | **defect** | `[workspace.lints.rust] warnings = "deny"` (reproduced: `error: unused variable`) |
| H2 | "One command" (152) | a built tree | fails on `target/**/out/*.rs` | **defect** (blocks, not a pass) | `--globs '!target/**' --globs '!mutants.out*/**'` (reproduced: 17 → 15 findings, the two planted files gone) |
| H3 | "no doc comments" (140) | `#[doc = "…"] fn d() {}`, `#![doc = include_str!("../README.md")]`, `#[cfg_attr(doc, doc = "x")]` | not flagged | minor | a rule like `path-attribute.yml` for identifier `doc` inside an attribute, or state it as a limit |
| H4 | coverage ≥ 90% per file (147) | `#[cfg(not(test))] pub fn h(n: u8) -> u8 { … }` | the function is not compiled into the test build, so it has no lines in the report; the file shows 100% (F3). cargo-mutants still lists its mutants (3 found), so an uncalled function with a mutable operator is caught as *missed*; one with nothing to mutate is not | minor | a rule flagging `cfg(not(test))` except the `no_std` attribute that `core-no-std.yml` already pins, or a limit |
| H5 | "No code from outside the checked files" (142) | `[[bin]] path = "src/main.txt"` or `[lib] path = …` naming a non-`.rs` file | ast-grep scans `.rs` only; rustc compiles any path | minor (manifest edit, visible) | limit, or `--globs` a manifest check is not available; leave as review |
| H6 | "the hook keeps the agent working until the tree passes" (183) | eight consecutive hook blocks without a tool call | Claude Code ends the turn | minor | state the cap in section 6 or 7 |
| H7 | section 2 structure | `src/lib.rs` added to `cli` | becomes a library target (no `autolib = false`) | minor | add `autolib = false` |

False positives found (strict, not holes): a marker comment on a CRLF line (the node text ends in `\r`; the regex
allows `\n?` only); `#[cfg(test)]` followed by any other attribute before `mod tests;`; any identifier `include` or
`path` (a local variable `include`, an attribute argument `path`). The first two will bite real code; CRLF appears
whenever a file is edited on Windows. Preference: allow `\r?\n?` in the comment regexes and use `follows` with
`stopBy: end` plus `any` of attributes, or accept the strictness and say so.

Not holes, checked: nested block comments, comments inside `macro_rules!` bodies, a BOM before a comment, a shebang
with an open quote, `c"//"` and raw strings, all ten current syntax forms above; `#[coverage(off)]` is unstable
(E0658) so it cannot hide code on the pinned stable toolchain; an unknown key in `.cargo/mutants.toml` is rejected.

## 3. Structure

- **Package `core` (defect, see verdict 1).** Besides the build failure, two practical costs even after a dependency
  rename (inference): every `::core::` path in future third-party macro output used in `cli` depends on the rename
  being in place, and tooling that keys on crate names (`cargo mutants --package core`, rust-analyzer's crate graph,
  error messages such as "could not find `option` in `core`") reads ambiguously. The owner excluded only the
  `emberdeck-` prefix (line 6); a name such as `spec` or `edcore` meets that. If `core` is kept, line 54 must be
  rewritten: inside `cli` the crate is used under its renamed dependency name, and `core::` stays Rust's `core`.
- **`no_std` core (owner decision 9.2) has a concrete cost the design does not mention.** Phase 1 must parse YAML
  frontmatter (OKF v0.2) and v15's Markdown structure. The YAML crates tools.md leaves open (line 74) are, as far as
  I know, `std`-only (`serde_yaml` and `serde_yml` deprecated, `yaml-rust2`, `saphyr`): not verified today
  (inference). If none is `no_std`, the frontmatter parser is hand-written inside `core`. That is in-scope product
  code, not a check, so it does not break section 1; but the decision should be taken knowing it. `thiserror` with
  `default-features = false` compiles in the `no_std` core (reproduced); `sha2` and `uuid` have `no_std` modes.
- **Crate split and phases.** `core` pure over `(path, text)` pairs; `cli` loads and renders: fits phases 1-3 and
  trust v14 (the record is data the shell loads; roles are configuration data). `linkage/marker.rs` without language
  parsing matches the owner's decision. `check.rs` as a registry keyed by `CheckId` with the `registry.rs` test
  enumerating every variant is the right place for PLAN's "each check has a passing and a failing fixture".
- **Tests.** `<module>/tests.rs` with `#[cfg(test)] mod tests;` is consistent with the llvm-cov exclusion and the
  test-module rule. One integration binary per package is standard. `proptest-regressions/` under the crate matches
  where proptest writes. Not verified: that `cli`'s integration tests, which run the real binary as a subprocess,
  produce coverage for `cli/src/main.rs` under `cargo llvm-cov nextest`; cargo-llvm-cov instruments the binary and
  propagates `LLVM_PROFILE_FILE`, so it should (inference); worth one check before the 90% per-file floor is relied
  on, because `main.rs` is otherwise 0% (F3 shows 0% with no tests).
- **Missing from the tree:** `.gitignore` (`target/`, `mutants.out*/`); `README.md` and a licence file (release is
  undecided, fine); `rust-toolchain.toml` lists `llvm-tools` (needed by cargo-llvm-cov) correctly.
- **`[workspace.lints]` and `clippy.toml`:** unchanged from ENGINEERING; `cargo_common_metadata` is skipped for
  `publish = false` packages, so the `cargo` group at deny is harmless (inference, not run).
- **Mutation at every turn end (9.6):** with `cap_lints = true` and `warnings = "deny"` in the lints table, a mutant
  that only introduces a warning is still built (cap-lints lowers rustc lints), so the two settings do not conflict
  (inference from `--cap-lints` help: "Turn off all rustc lints").

## 4. Section 7 limits versus tool features; custom code

- **Limit 2 (environment) is partly coverable by `just` itself:** `export RUSTFLAGS := ""` and `export
  CARGO_BUILD_RUSTFLAGS := ""` at the top of the justfile override the caller's values for every recipe line; `env -u
  NAME` (coreutils) removes one. Not custom code. Tool binaries and global Cargo config remain a limit.
- **Limit 1 (non-lint warnings):** no tool feature; stays.
- **Limit 3 (macro-generated code):** no tool feature; stays. The design's own rules already cover `extern crate` in
  token trees and comments inside macro bodies (reproduced).
- **Limit 4 (tool versions):** `cargo install --locked name@version` pins at install; only nextest checks at run time.
  cargo-llvm-cov, cargo-mutants, cargo-deny, typos, ast-grep, just have no required-version setting I know of
  (inference). Stays.
- **Limit 5 (no cache):** stays; cargo-mutants `--in-diff` is correctly rejected (tools.md line 85).
- **Limit 6 (review rules):** stays; `anyhow` banned in `deny.toml` is the one mechanical part and is kept.
- **Anything called a tool feature that is custom code?** No. `lints/*.yml` are ast-grep configuration; the justfile
  is a list; the hook commands are one-line shells; `registry.rs` is a test, labelled "design" not "tool". The one
  item that is *neither* a tool feature nor working is line 136 (H1).

## Defects and preferences

Defects (each with a reproduction above): F1 `core` name breaks thiserror and clap derives (line 53); F2
`build.warnings = "deny"` has no effect on 1.100.0 (line 136); H2 ast-grep reads `target/` (lines 154, 164); H7
`autolib` missing (line 92, 139). Minor holes to state or close: H3 doc attributes, H4 `cfg(not(test))`, H6 hook cap,
H5 manifest target paths.

Preferences: CRLF-tolerant marker regex; `follows` tolerant of intervening attributes; a name other than `core`
rather than a dependency rename; `.gitignore` in the tree listing; drop "tested with Rust 1.100.0" from any claim
that was not run against the dependencies the workspace declares.

Section 9 items: 9.1 causes a concrete failure (F1) and is counted; 9.2 has an unstated cost (YAML parser) but no
failure shown; 9.3-9.8 cause none.
