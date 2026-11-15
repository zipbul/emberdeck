# Rust engineering: current state and essential tools (checked 2026-11-13)

Owner decision 2026-11-13: emberdeck is written in Rust. This file records the facts the engineering rules
(`ENGINEERING.md`) rest on. Every line cites its source; inferences are marked *(inference)*.

## Rust today

| Fact | Source |
|---|---|
| Latest stable: **Rust 1.100.0, 2026-11-12**; before it 1.99.1 (2026-10-15), 1.99.0 (2026-10-01), 1.98.0 (2026-08-20), 1.97.0 (2026-07-09), 1.96.0 (2026-05-28) | blog.rust-lang.org/releases |
| Latest edition: **2024**, stable since 1.85.0 (2025-02-20) | blog.rust-lang.org/releases |
| 1.100: never type `!` stable; `Infallible` is now an alias for `!`; `core::mem::DropGuard`; Cargo warns about unused `[dependencies]`, controlled by `[lints.cargo]`; Cargo dependency cooldown `global-min-publish-age`; build-directory layout changed | blog.rust-lang.org/2026/11/12/Rust-1.100.0 |
| 1.99: in edition 2024 packages, `default-features` on a package dependency overrides the workspace value | doc.rust-lang.org/cargo/reference/workspaces.html |
| 1.97: `CARGO_BUILD_WARNINGS` = `allow`/`warn`/`deny` controls warnings "without invalidating the build cache"; linker output reported under the `linker_messages` lint; v0 symbol mangling default | blog.rust-lang.org/2026/07/09/Rust-1.97.0 |
| 1.96: `assert_matches!` and `debug_assert_matches!` | blog.rust-lang.org/2026/05/28/Rust-1.96.0 |

## Cargo configuration that carries rules

| Mechanism | What it does | Source |
|---|---|---|
| `[lints]` / `[workspace.lints]` | levels `forbid`/`deny`/`warn`/`allow` with `priority` for `rust`, `clippy`, `cargo` lints; members inherit with `[lints] workspace = true`; "Cargo only applies these to the current package and not to dependencies" | Cargo reference, manifest and workspaces |
| `[workspace.package]`, `[workspace.dependencies]` | one place for edition, `rust-version`, versions and features | Cargo reference, workspaces |
| `resolver = "3"` | must be set explicitly in a virtual workspace | Cargo reference, workspaces |
| `rust-toolchain.toml` | `[toolchain]` with `channel`, `components`, `profile`; a closer toolchain file is preferred over a directory override | rustup book, overrides |
| `rustfmt.toml` `style_edition = "2024"` | recommended so editors that run `rustfmt` directly format like `cargo fmt` | Edition Guide, rustfmt style edition |

## Clippy groups

| Group | Description (Clippy book) | Default |
|---|---|---|
| correctness | "code that is outright wrong or useless" | deny |
| suspicious | "really _sus_ and should be fixed, though it may be intentional" | warn |
| style | "writing idiomatic code" | warn |
| complexity | "simplify code while preserving semantics" | warn |
| perf | "increase code performance" | warn |
| pedantic | "for Clippy power users who want an in-depth check" | allow |
| restriction | "restrict you from using certain parts of the Rust language"; "It is **not** recommended to enable the whole group, but rather cherry-pick lints" | allow |
| cargo | "improvements to your `Cargo.toml`" | allow |
| nursery | "buggy or need more work" | allow |

## Tools

| Tool | What it does (source wording) | Gate it gives |
|---|---|---|
| rustfmt | formats to the Rust Style Guide | `cargo fmt --check` fails on any difference |
| Clippy | the lint groups above | `-D warnings` / `[lints]` levels fail the build |
| cargo-nextest | "A next-generation test runner for Rust", "Up to 3× faster than `cargo test`", retries, filtersets, JUnit; doctests "currently not supported" (run `cargo test --doc`); versions 0.9.125-0.9.149 have a security advisory, use 0.9.150+ | failing tests fail the run |
| cargo-llvm-cov | "LLVM source-based code coverage", runs `cargo nextest`; `--fail-under-lines <MIN>` exits 1 below MIN (also `--fail-under-regions`, `--fail-under-functions`, `--fail-under-file-lines`) | coverage floor |
| cargo-mutants | "finding places where bugs could be inserted without causing any tests to fail"; manual covers "incremental testing of pull requests and full testing of the development branch" | missed mutants show weak tests |
| insta | snapshot testing; "the reference value is placed on the first test run in a separate snapshot file"; `cargo-insta` reviews changed snapshots | output contracts are pinned |
| proptest | property testing with explicit strategies and per-value shrinking; failing inputs saved in `proptest-regressions`, to be committed | invariants checked on generated inputs |
| cargo-deny | advisories ("security vulnerabilities"), bans ("specific crates… as well as duplicates"), licenses, sources | supply-chain gate |
| typos | spell checker that "corrects only known misspellings", low false positives, `_typos.toml` | spelling gate |
| dist (cargo-dist) | builds release binaries per platform, installers (shell, PowerShell, npm, Homebrew, MSI), generates its own release CI; command `dist` | release pipeline |
| xtask pattern | "free-form automation… a-la `make`"; needs only `cargo` and `rustc`; `.cargo/config.toml` alias `xtask = "run --package xtask --"` | one cross-platform entry point for all checks |
| thiserror / anyhow | thiserror "if you care about designing your own dedicated error type(s)… library-like code"; anyhow "if you don't care what error type your functions return… application-like code" | — |
| clap 4.6.7 | "A simple to use, efficient, and full-featured Command Line Argument Parser", derive API | — |

## Guidance documents

| Document | Point used | Source |
|---|---|---|
| Rust API Guidelines | Type safety: C-NEWTYPE, C-CUSTOM-TYPE ("not `bool` or `Option`"), C-BUILDER; Dependability: C-VALIDATE, C-DTOR-FAIL; Future proofing: C-SEALED, C-STRUCT-PRIVATE, C-NEWTYPE-HIDE | rust-lang.github.io/api-guidelines/checklist.html |
| ARCHITECTURE.md (matklad) | short; bird's-eye view, codemap, invariants ("especially those expressed as the absence of something"), layer boundaries; no links to code; revisit a few times a year | matklad.github.io/2021/02/06/ARCHITECTURE.md.html |
| pstack | "Encode the rule as a lint, metadata flag, runtime check, or script instead of more text"; `/correct` keeps "a table pairing each rule with what enforces it" | `research/2026-11-13-agent-delivery/delivery.md` |
| Claude Code hooks | a `Stop` hook exiting 2 "Prevents Claude from stopping, continues the conversation"; a `PreToolUse` hook exiting 2 blocks the tool call | code.claude.com/docs/en/hooks |
| AGENTS.md | "Test commands listed in the file are run by the agent, which tries to fix failures before finishing a task" (agents.md); read by Codex | agents.md |

## Not verified here

- rustfmt's per-option stability list (its configuration page did not render).
- cargo-mutants' CI flag names (the manual's CI chapter was not read).
- insta's CI behaviour (`INSTA_UPDATE`, `CI`).
- Rust YAML crates after the deprecation of `serde_yaml` and `serde_yml` (see the language discussion of 2026-11-13); to be checked before choosing one.

## Added after the Codex review of the environment (2026-11-13)

| Fact | Source |
|---|---|
| `build.warnings` / `CARGO_BUILD_WARNINGS`: "Only warnings that are lints (i.e. level is adjustable) are affected, e.g. leaving as-is non-lint warnings or warnings from dependencies" | doc.rust-lang.org/cargo/reference/config.html#buildwarnings |
| `[registry] global-min-publish-age`: "An integer followed by \"seconds\", \"minutes\", \"hours\", \"days\", \"weeks\", or \"months\""; default `"0"`; respected as of 1.100 | doc.rust-lang.org/cargo/reference/config.html#registryglobal-min-publish-age |
| Cargo lints (15): `blanket_hint_mostly_unused`, `manual_readme`, `missing_lints_inheritance` ("packages without a `lints` table while `workspace.lints` is present"), `non_kebab_case_bins`, `non_kebab_case_features`, `non_kebab_case_packages`, `non_snake_case_features`, `non_snake_case_packages`, `redundant_homepage`, `text_direction_codepoint_in_comment`, `text_direction_codepoint_in_literal`, `unknown_lints`, `unused_dependencies`, `unused_workspace_dependencies`, `unused_workspace_package_fields` | doc.rust-lang.org/cargo/reference/lints.html |
| cargo-llvm-cov leaves out of reports paths matching `(tests\|examples\|benches)/` and files `tests.rs`, `[0-9a-zA-Z_-]+[_-]tests.rs` | cargo-llvm-cov 0.9.1 `src/report.rs`, default ignore regex |
| rustc_lexer: callers lexing a whole file call `strip_shebang` first; `tokenize` alone reads a shebang such as `#!/bin/echo "` as an open string that hides the rest of the file (reproduced) | ra-ap-rustc_lexer 0.184.0 `src/lib.rs`; xtask test `a_shebang_does_not_hide_comments` |
| cargo-mutants `--cap-lints`: "Turn off all rustc lints, so that denied warnings won't make mutants unviable"; incremental `--in-diff` runs do not replace full runs and miss test-only changes | `cargo mutants --help`; mutants.rs/in-diff.html |
| insta: `INSTA_FORCE_PASS=1` disables assertion failures | insta.rs/docs/advanced |
| Codex hooks: project hooks in `<repo>/.codex/hooks.json`; `Stop` continues the turn on exit 2 with the reason on stderr; on exit 0 it expects JSON or nothing on stdout; project hooks run only after the user trusts "the exact hook definition" (`/hooks`), again after a change | developers.openai.com/codex/hooks (redirects to learn.chatgpt.com/docs/hooks) |
| A `no_std` crate cannot name `std`: `std::fs::read` in the core fails with "cannot find module or crate `std` in this scope" (reproduced) | rustc 1.100.0 |

## Standard lints checked against the custom source rules (2026-11-14, Rust 1.100.0, run)

| Mechanism | Result |
|---|---|
| Clippy `cfg_not_test` (restriction) | rejects `#[cfg(not(test))]` and `#[cfg(not(any(test)))]` ("code is excluded from test builds") |
| Clippy `tests_outside_test_module` (restriction) | rejects a test outside a `#[cfg(test)]` module, also when the attribute is renamed (`use core::prelude::v1::test as check; #[check]`) |
| Clippy `items_after_test_module` (style) | rejects items after an inline `#[cfg(test)] mod tests { … }`; inline test modules themselves are allowed |
| Clippy `disallowed_macros` + `clippy.toml` | rejects `cfg!` ("use of a disallowed macro `core::cfg`"); does not reject `include!` (direct or renamed) or `core::cfg_select!` |
| Clippy `allow_attributes`, `allow_attributes_without_reason`, `mod_module_files` | exist (restriction); already in the design |
| rustc `forbid` from `[lints]` | a source `#![allow(unused_variables)]` against `unused_variables = "forbid"` fails (E0453); against `warnings = "forbid"` it is only a warning ("allow(warnings) incompatible with previous forbid", future-incompatible) and the allow takes effect |
| No lint found for | comments other than markers, `#[doc]` attributes, `#[path]`, `include!`, `cfg_select!`, `#[automatically_derived]`, `#[rustfmt::skip]`, crate-level `allow(warnings)` / item `warn(warnings)`, `#[cfg(test)]` on items other than test modules, symbolic links, `ast-grep-ignore` |
