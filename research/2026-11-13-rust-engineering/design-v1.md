# Repository structure and mechanical checks: final design (proposal, 2026-11-13)

Status: proposal for owner approval, after Codex and Fable review. It replaces the current `xtask` gate (one 1012-line
file that re-implemented checks the tools already provide).

Owner requirements: design the directory and file structure first; crate names without an `emberdeck-` prefix; unit
tests; mechanical checks done by the tools we use, not by a home-made runner. Fixed owner decisions: Rust; this
repository; every decidable check is an error; line coverage floor 90%; no comments in Rust code except `@ed(<uuid>)`
markers; first agents Claude Code and Codex.

## 1. Principle

Every check is a configured feature of an established tool. Configuration lives in each tool's own file. A `justfile`
only lists the commands in order. What no tool can check is written down as a limit or a review rule; it is never
filled with custom code.

## 2. Repository

```
emberdeck/
├── AGENTS.md               goal; standing rules for agents; "a change is done when `just check` passes"
├── ARCHITECTURE.md         bird's-eye view, code map, invariants
├── ENGINEERING.md          principles and rules, each with the tool that enforces it
├── PLAN.md                 implementation plan
├── Cargo.toml              virtual manifest: members, [workspace.package], [workspace.lints], [workspace.dependencies]
├── Cargo.lock
├── justfile                `just check` (definition of done), `just setup` (installs the pinned tools)
├── rust-toolchain.toml     Rust 1.100.0, rustfmt, clippy, llvm-tools
├── rustfmt.toml            style_edition 2024
├── clippy.toml             test exceptions (allow-unwrap-in-tests, ...)
├── deny.toml               cargo-deny
├── _typos.toml             typos
├── sgconfig.yml            ast-grep project file: rule directory `lints/`
├── lints/                  ast-grep rules, one YAML file per rule (section 5)
├── .cargo/config.toml      [build] warnings = "deny"
├── .cargo/mutants.toml     cargo-mutants
├── .config/nextest.toml    nextest
├── .claude/settings.json   Claude Code Stop hook
├── .codex/hooks.json       Codex Stop hook
├── crates/
│   ├── core/               package `core`: the pure library
│   └── cli/                package `cli`: the binary `emberdeck`
├── docs/                   emberdeck's own specification bundle (format v15: index.md, log.md, project.md,
│                           <domain>/<domain>.md, <domain>/<feature>.md)
├── templates/              format v15 templates (final)
└── research/               research archive
```

Removed: `xtask/`, the `cargo xtask` alias.

Sources: root virtual manifest, flat `crates/`, folder name equals crate name (matklad, "Large Rust Workspaces",
2021-08-22). Package names without a prefix: the packages are not published (`publish = false`), so crates.io naming
does not apply; a package named `core` builds and links with derives and `std` macros (tested with Rust 1.100.0). Inside
`cli`, the path `core::` names our crate, not Rust's built-in `core`; `cli` uses `std::` for the standard library.

## 3. Crates

`crates/core` (no I/O; `#![cfg_attr(not(test), no_std)]`):

```
Cargo.toml                  name = "core"; build = false; autobins = autoexamples = autotests = autobenches = false;
                            [[test]] name = "it", path = "tests/it/main.rs"
src/
├── lib.rs                  no_std attribute, module declarations, public API
├── path.rs                 bundle-relative path
├── id.rs                   item ID (lowercase UUIDv4)
├── bundle.rs               (path, text) pairs from the shell → parsed bundle
├── document.rs  document/  frontmatter.rs  kind.rs  section.rs  item.rs  link.rs
├── finding.rs              Finding { check, location, message, fix }
├── check.rs                registry: CheckId → check; runs all checks
├── check/okf.rs  check/okf/        OKF v0.2 §11: frontmatter.rs  kind.rs  index.rs (§8)  log.rs (§9)
├── check/format.rs  check/format/  format v15, one file per check:
│     section_order.rs  required_fields.rs  id_form.rs  id_unique.rs  id_line.rs  reference_target.rs
│     reference_title.rs  parents_acyclic.rs  footnote.rs  rule_source.rs  rationale_citation.rs
│     decision_alternatives.rs  term_unique.rs  keyword.rs
├── trust.rs  trust/        phase 2 (trust v14): fingerprint.rs (§3)  record.rs (§4)  condition.rs (K1-K5, B0-B3)
│                           status.rs (status/verified)  role.rs (§6)
└── linkage.rs  linkage/    phase 3: marker.rs (find @ed(uuid), no language parsing)  matching.rs  index.rs
tests/
├── it/main.rs              the one integration test binary
├── it/check.rs             each check: its `pass` fixtures give none of its findings; `fail` fixtures give it
├── it/registry.rs          every CheckId has `pass` and `fail` fixtures
├── it/example.rs           a bundle made from templates/ and filled with example content passes (phase 1 done)
└── fixtures/<okf|format>/<check>/{pass,fail}/<case>/   small bundles
    fixtures/example/
proptest-regressions/       failing inputs found by proptest, committed
```

`crates/cli` (all I/O):

```
Cargo.toml                  name = "cli"; build = false; autobins = autoexamples = autotests = autobenches = false;
                            [[bin]] name = "emberdeck", path = "src/main.rs"; [[test]] name = "it", path = "tests/it/main.rs"
src/
├── main.rs                 parse arguments, run the command, write output, exit status
├── args.rs                 clap definitions
├── command.rs  command/<name>.rs   one file per command; command names are the owner's decision
├── load.rs                 read the bundle and code files from disk
├── render.rs               findings as JSON and text
├── error.rs                typed errors (thiserror)
└── exit.rs                 error → exit status
tests/
├── it/main.rs  it/<command>.rs     runs the real binary
├── it/snapshots/                   insta snapshots
└── fixtures/
```

Modules use the `a.rs` + `a/` form; `mod.rs` is not used (Rust Reference, Modules: "It is encouraged to use the new
naming convention").

## 4. Tests

| Kind | Place | Covers |
|---|---|---|
| Unit | `<module>/tests.rs`, declared `#[cfg(test)] mod tests;` at the end of `<module>.rs` | every function of the module, including private ones |
| Integration, core | `crates/core/tests/it/` | the public API over fixture bundles |
| Integration, cli | `crates/cli/tests/it/` | the real binary: arguments, output, exit status |
| Property | proptest, inside unit tests | parser and fingerprint invariants |
| Snapshot | insta, cli integration tests | machine-readable output |
| Mutation | cargo-mutants, whole workspace | that tests fail when code changes |

Why unit tests in a separate `tests.rs`: with tests in the same file, test lines count as covered production lines.
Measured with cargo-llvm-cov 0.9.1: 3 production lines plus inline tests were reported as 8 lines; with the tests in
`tests.rs`, 3 lines. cargo-llvm-cov leaves `tests.rs`, `*_tests.rs` and `tests/`, `examples/`, `benches/` directories
out of the report by default (`src/report.rs`). The same layout is matklad's for internal libraries ("Delete Cargo
Integration Tests", 2021-02-27: tests in `src/tests.rs`, one integration binary). One integration binary per package:
same source ("compile time dropped about 3x, artifacts about 5x" in Cargo's case).

## 5. Checks and the tool that enforces each

| Rule | Tool and configuration | Verified 2026-11-13 |
|---|---|---|
| Toolchain pinned | `rust-toolchain.toml` | in use |
| Formatting | rustfmt, `rustfmt.toml`; `cargo fmt --all --check` | in use |
| Rust and Clippy lints (current R6 set) | `[workspace.lints]`, `clippy.toml` | in use |
| Every lint warning is an error | `.cargo/config.toml` `[build] warnings = "deny"` (Cargo: affects "only warnings that are lints") | Cargo docs |
| No `mod.rs` | clippy `mod_module_files = "deny"` | error "`mod.rs` files are not allowed" |
| Manifest hygiene | `[workspace.lints.cargo]` (unused dependencies, missing lints inheritance, unused workspace entries, unknown lints, text-direction codepoints) | in use |
| Only declared targets compile; no build scripts, examples, benches | Cargo `autobins`/`autoexamples`/`autotests`/`autobenches = false`, `build = false`, explicit `[[bin]]`/`[[test]]` | a panicking `build.rs` was not run with `build = false` |
| No comments except `// @ed(<uuid>)` and `/* @ed(<uuid>) */`, lowercase UUIDv4; no doc comments | ast-grep `lints/comment.yml`: `kind: line_comment` / `block_comment`, `not: regex` on the whole text | 6 bad forms flagged, markers and `//` in a string not flagged; the shebang case (`#!/bin/echo "`) flagged |
| Files must parse | ast-grep `lints/parse-error.yml`: `kind: ERROR` | an unterminated string flagged, and the comment after it |
| No code from outside the checked files | ast-grep `lints/include.yml` (any identifier `include`, so `include!` and `use core::include as load`), `lints/path-attribute.yml` (`path` inside any attribute, including `cfg_attr`) | all four forms flagged; `include_str!` not flagged |
| Coverage-skipped module names only under `#[cfg(test)]` | ast-grep `lints/test-module.yml`: a `mod` named `tests`, `examples`, `benches` or `*_tests` must follow `#[cfg(test)]` | `mod tests;` and `mod parser_tests;` without it flagged |
| Core: no `std` outside tests | the compiler (`no_std`); ast-grep `lints/core-no-std.yml` (the attribute is present) and `lints/core-extern-crate.yml` (only `extern crate alloc;`, also inside macro token trees) | missing attribute, `extern crate r#std;` and `macro_rules! m { ($x:ident) => { extern crate $x; } }` flagged; `std::fs::read` in a no_std crate: "cannot find module or crate `std`" |
| Tests | cargo-nextest; `.config/nextest.toml` `nextest-version = { required = "0.9.151" }` (older nextest exits 92) | nextest docs |
| Every check has pass and fail fixtures | the test `crates/core/tests/it/registry.rs` | design |
| Line coverage ≥ 90% in total and in every file | `cargo llvm-cov nextest --fail-under-lines 90 --fail-under-file-lines 90` | a file at 83% failed with total 97% (exit 1); files with no executable lines are not reported |
| Snapshots not updated by tests | insta, `INSTA_UPDATE=no` on the test command (insta is added with the first output) | insta docs |
| No missed mutants | cargo-mutants, `.cargo/mutants.toml`: `test_tool = "nextest"`, `all_features = true`, `cap_lints = true` (so a warning does not make a mutant unviable); full run | keys read from cargo-mutants 27.1.0 `src/config.rs`, `src/options.rs` |
| Dependencies | cargo-deny, `deny.toml`; `cargo deny --locked check --deny warnings` | `--deny warnings` failed on "license was not encountered" |
| Spelling | typos, `_typos.toml`: `ignore-hidden`, `ignore-files`, `ignore-dot`, `ignore-vcs`, `ignore-global`, `ignore-parent` = false; `extend-exclude` `.git/`, `research/`, `target/`, `mutants.out*` | a typo in a `.ignore`d file flagged with ignore files off |
| One command | `just check`: the recipe runs the commands in order and stops at the first failure | `just` 1.59.0: "recipe `check` failed on line 3 with exit code 1", exit 1 |

ast-grep runs as `ast-grep scan --no-ignore hidden --no-ignore dot --no-ignore vcs --no-ignore global --no-ignore parent`
so that ignored Rust files are read too; it exits 1 when an error-severity rule matches ("Scan succeeded and found
error level diagnostics").

`justfile`:

```
set shell := ["bash", "-euo", "pipefail", "-c"]

check:
    ast-grep scan --no-ignore hidden --no-ignore dot --no-ignore vcs --no-ignore global --no-ignore parent
    cargo fmt --all --check
    cargo clippy --workspace --all-targets --all-features --locked
    INSTA_UPDATE=no cargo llvm-cov nextest --workspace --all-features --locked --fail-under-lines 90 --fail-under-file-lines 90
    cargo deny --locked check --deny warnings
    typos
    cargo mutants --workspace

setup:
    cargo install --locked cargo-nextest@0.9.151 cargo-llvm-cov@0.9.1 cargo-deny@0.20.2 cargo-mutants@27.1.0 typos-cli@1.52.2 ast-grep@0.51.2 just@1.59.0
```

## 6. Every turn

| Agent | Hook | Command |
|---|---|---|
| Claude Code | `.claude/settings.json`, `Stop` | `cd "${CLAUDE_PROJECT_DIR:?}" && just check 1>&2 \|\| exit 2` |
| Codex | `.codex/hooks.json`, `Stop` (runs after the owner trusts it with `/hooks`) | `root="$(git rev-parse --show-toplevel)" && [ -n "$root" ] && cd "$root" && just check 1>&2 \|\| exit 2` |

Exit 2 keeps the agent working (Claude Code: "Prevents Claude from stopping"; Codex: "exit code 2 and write the
continuation reason to stderr"). Stdout stays empty, as Codex requires on exit 0. A failed root lookup or an unset
project directory exits 2 (tested with stubs).

## 7. Limits (no tool covers them; not filled with custom code)

1. Non-lint warnings (for example an unused manifest key) do not fail the build: Cargo's `build.warnings` covers lints
   only.
2. The machine is trusted: environment variables (`RUSTFLAGS`, `LLVM_COV_FLAGS`, `NEXTEST_*`, ...), global Cargo
   configuration and tool binaries can change results. A clean environment is CI's job, an open owner decision
   (PLAN.md).
3. ast-grep reads tree-sitter's syntax tree, not rustc's: code a macro generates from pieces (other than the patterns
   above) is not seen. Review.
4. Tool versions: `just setup` installs exact versions; only nextest refuses an older version at run time.
5. No cache: every turn end runs the whole check, including a full mutation run. The cost grows with the code; it is
   revisited with the enforcement-point decision (PLAN.md).
6. Review rules stay review: typed errors (R10), domain newtypes (R11), ARCHITECTURE.md (R23), I/O offered by a
   dependency of the core, panics inside called functions.

## 8. Changes from the current state

- `xtask/` deleted (its checks move to rustfmt, Clippy, Cargo, ast-grep, nextest, cargo-llvm-cov, cargo-deny, typos,
  cargo-mutants, just). Dropped with it: the environment scrubbing, the `--if-changed` cache, the dep-info inputs check,
  the per-package coverage parsing.
- `crates/emberdeck-core` → `crates/core`, `crates/emberdeck-cli` → `crates/cli`; the binary stays `emberdeck`.
- New files: `justfile`, `sgconfig.yml`, `lints/*.yml`, `.cargo/mutants.toml`, `.config/nextest.toml`.
- New dependencies of the toolchain: `just`, `ast-grep`. `serde_json` and `ra-ap-rustc_lexer` leave the workspace.
- ENGINEERING.md and ARCHITECTURE.md rewritten to this design; AGENTS.md names `just check`.

## 9. For the owner to decide

1. Package names `core` and `cli` (binary `emberdeck`).
2. `core` is `no_std` outside tests.
3. No build scripts, examples or benches until a rule admits one.
4. Unit tests in `<module>/tests.rs`.
5. Coverage floor 90% also per file (stricter than a total floor).
6. A full mutation run at every turn end; no cache.
7. `just` as the command list and `ast-grep` for the source rules.
8. Command names (`crates/cli/src/command/`).
