# Repository structure and mechanical checks: design v10, application plan (2026-11-15)

Scope: apply the owner's decisions (section 1) to this repository. v10 corrects v9 after an audit of every source the
design cites, read in full with its stated scope (section 2). Out of scope: phase 1 features and dependency choices
(PLAN.md), and rules that only stop deliberate evasion (section 8 lists them; review checks them).

What emberdeck is, for every decision below: one command-line executable, `emberdeck`, run by AI agents. It is not a
library and not a large workspace.

Verified copies, all under `/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/809f6dcb-2e1a-4a30-8c65-e046445a93dd/scratchpad/`:
`v10-files` (every file this plan writes), `v10-real` (section 7 run on a copy of the repository with its old build
output, then `just check`), `v10-proto` (a prototype with two more modules, used for the planted cases; script
`v10-controls.sh`, `v10-controls2.sh`, `v10-controls3.sh`). "Run" = reproduced there with Rust 1.100.0 and the pinned
tools.

## 1. Owner decisions

| # | Decision | Date |
|---|---|---|
| D1 | One package with one `Cargo.toml`; no workspace, no `crates/`, no monorepo | 2026-11-15 |
| D2 | No `no_std` | 2026-11-15 |
| D3 | Cargo's defaults for targets; no `auto*`/`build` keys | 2026-11-15 |
| D4 | Unit tests in `<module>/tests.rs` | 2026-11-15 |
| D5 | Coverage: total ≥ 90%, each file > 90% | 2026-11-14 |
| D6 | Full mutation run at every turn end | 2026-11-15 |
| D7 | `just` and `ast-grep` as tools | 2026-11-14 |
| D8 | No lint-level attribute in source at all; lint levels only in `Cargo.toml` | 2026-11-15 |
| D9 | Binary `emberdeck`; the phase 1 check command `check` | 2026-11-15 |

Earlier decisions kept: Rust; this repository; every decidable check is an error; no comments in Rust code except
`@ed(<uuid>)` markers; first agents Claude Code and Codex.

## 2. Source audit: v9 judgments that did not fit what emberdeck is

| # | Source | What it says, for whom | v9 judgment | v10 |
|---|---|---|---|---|
| 1 | Rust Book 12.3 and 11.3 | `search` moves to `lib.rs` "so anyone else using our minigrep library" can call it; only library crates can be `use`d by `tests/` | `src/main.rs` + `src/lib.rs`, `cli` module in the library (A3) | binary only: `src/main.rs` and its modules |
| 2 | matklad, "Large Rust Workspaces" | "projects in between ten thousand and one million lines of code" | v1-v8 workspace with `crates/engine` and `crates/cli` | already gone (D1) |
| 3 | `no_std` | targets without an operating system | used to keep the checking code pure | already gone (D2) |
| 4 | Rust API Guidelines | "idiomatic and interoperable Rust libraries" | cited for R10 (newtypes, private fields, validated constructors) | rule removed (P1) |
| 5 | thiserror README | thiserror "most often applies to library-like code"; anyhow "is common in application-like code" | R9 typed errors with thiserror; `anyhow` banned in `deny.toml` | rule and ban removed (P2) |
| 6 | rustc `missing_debug_implementations`, `unreachable_pub`; Clippy `missing_errors_doc`, `missing_panics_doc` | public (exported) items of a library | enabled or allowed | removed (P3): in a binary nothing is exported; run: a type without `Debug` and functions with an assertion or a `Result` and no doc pass Clippy with the first and the docs lints at their group level |
| 7 | Clippy `tests_outside_test_module`; Rust Book 11.3; matklad, "Delete Cargo Integration Tests" | the lint wants `#[test]` inside a `#[cfg(test)]` module; the Book: integration tests need no `#[cfg(test)]`; matklad: a small project need not organise its tests, one `tests/it` binary is for large projects | `tests/it/main.rs` declaring `#[cfg(test)] mod <name>;` | Book form `tests/<name>.rs`; lint removed; `test-module` takes over its `src/` job (A2) |
| 8 | nextest `nextest-version`, just `minimum-version` | minimum versions | "fixed versions" | reworded (v9 review) |

Checked and correct as used: Clippy book on nursery ("buggy or need more work"); Claude Code's 8-continuation cap
(hooks docs: "after stop hooks have continued the turn eight times in a row, Claude Code overrides the next block");
the seven Cargo lints (manifest fields and settings); `cfg_not_test`; cargo-llvm-cov thresholds.

## 3. For the owner to approve

| # | Item | Why |
|---|---|---|
| A1 | `clippy.toml` `disallowed-types`: `std::collections::HashMap`, `HashSet` | the approved rule "output order never depends on hashing" was enforced by `no_std`; D2 removed that. Standard Clippy feature; run: `HashSet` fails |
| A2 | ast-grep `lints/test-module.yml`: in `src/` outside `tests.rs` files, no `#[test]`, and a `#[cfg(test)]` module is `mod tests;` | enforces D4; no rustc, Clippy or rustfmt mechanism expresses it (v9 reviews); the Book teaches inline `mod tests { … }`, the form an agent writes by default |
| P1 | Remove ENGINEERING.md R10 (newtypes, private fields, validated constructors) | its only source is a guideline for libraries (section 2, row 4) |
| P2 | Remove R9 (thiserror errors) and `deny.toml`'s ban of `anyhow`; decide error handling with the first command in phase 1, together with exit statuses | thiserror's own README places it in library-like code and anyhow in applications (row 5) |
| P3 | Remove `missing_debug_implementations`, `unreachable_pub` and the allows of `missing_errors_doc`, `missing_panics_doc` | library-API lints (row 6) |
| S | Structure: one binary, `src/main.rs` with modules; integration tests `tests/<name>.rs`; no `src/lib.rs` | section 2, rows 1 and 7 |

## 4. Tree after application

```
emberdeck/
├── AGENTS.md  ARCHITECTURE.md  ENGINEERING.md  PLAN.md
├── Cargo.toml  Cargo.lock      one package, `emberdeck`, one binary
├── rust-toolchain.toml  rustfmt.toml  clippy.toml  deny.toml  _typos.toml
├── justfile                    `just check`, `just setup`
├── sgconfig.yml  lints/  lint-tests/      ast-grep: comment, lint-attribute, test-module
├── .cargo/mutants.toml  .config/nextest.toml
├── .claude/settings.json  .codex/hooks.json
├── .gitignore                  /target, /mutants.out*
├── src/main.rs                 arguments, files, output, exit status; declares the modules
├── tests/cli.rs                integration tests: run the binary
├── templates/  research/
```

Phases add modules (`src/<module>.rs` with `src/<module>/`, unit tests in `src/<module>/tests.rs`), integration test
files `tests/<name>.rs`, and data in `tests/fixtures/` (no `tests/fixtures/main.rs`: Cargo would build it as a test).
In a binary, a function that `main` never reaches is a `dead_code` error (run), so code is added together with its
use.

## 5. Files

Deleted: `xtask/`, `crates/` (its two tests move to `tests/cli.rs` unchanged), `.cargo/config.toml`.

`Cargo.toml`:

```toml
[package]
name = "emberdeck"
version = "2.0.0-alpha.0"
edition = "2024"
rust-version = "1.100"
publish = false

[dependencies]
clap = { version = "4.6.7", features = ["derive"] }

[lints.rust]
warnings = "deny"
unsafe_code = "forbid"

[lints.clippy]
correctness = { level = "deny", priority = -1 }
suspicious = { level = "deny", priority = -1 }
style = { level = "deny", priority = -1 }
complexity = { level = "deny", priority = -1 }
perf = { level = "deny", priority = -1 }
pedantic = { level = "deny", priority = -1 }
cargo = { level = "deny", priority = -1 }
unwrap_used = "deny"
expect_used = "deny"
panic = "deny"
todo = "deny"
unimplemented = "deny"
dbg_macro = "deny"
print_stdout = "deny"
print_stderr = "deny"
indexing_slicing = "deny"
unreachable = "deny"
panic_in_result_fn = "deny"
unwrap_in_result = "deny"
string_slice = "deny"
arithmetic_side_effects = "deny"
exit = "deny"
cfg_not_test = "deny"
mod_module_files = "deny"

[lints.cargo]
blanket_hint_mostly_unused = "deny"
manual_readme = "deny"
redundant_homepage = "deny"
text_direction_codepoint_in_comment = "deny"
text_direction_codepoint_in_literal = "deny"
unknown_lints = "deny"
unused_dependencies = "deny"
```

The dependencies `ra-ap-rustc_lexer`, `serde_json`, `thiserror` leave with xtask.

`clippy.toml`:

```toml
allow-unwrap-in-tests = true
allow-expect-in-tests = true
allow-panic-in-tests = true
allow-indexing-slicing-in-tests = true
disallowed-macros = ["core::cfg", "std::cfg"]
disallowed-types = [
    { path = "std::collections::HashMap", reason = "iteration order is random; use BTreeMap" },
    { path = "std::collections::HashSet", reason = "iteration order is random; use BTreeSet" },
]
```

The `allow-*-in-tests` keys cover `tests.rs` and `tests/<name>.rs`; run: the helper with `.expect(…)` in `tests/cli.rs`
passes.

`deny.toml`: today's file without the `deny = [{ crate = "anyhow", … }]` line (P2).

`_typos.toml`, `justfile`, `sgconfig.yml`, `.cargo/mutants.toml`, `.config/nextest.toml`, both hooks: as in v9
(`design-v9.md` section 4), unchanged. `justfile` `check`:

```
    ast-grep test --skip-snapshot-tests
    ast-grep scan --no-ignore hidden --no-ignore dot --no-ignore vcs --no-ignore global --no-ignore parent --globs '!.git/**' --globs '!target/**' --globs '!mutants.out*/**' --globs '!research/**' --globs '!tests/fixtures/**' .
    cargo fmt --check
    cargo clippy --all-targets --all-features --locked
    INSTA_UPDATE=no cargo llvm-cov nextest --all-features --locked --fail-under-lines 90 --fail-under-file-lines 90
    cargo deny --locked check --deny warnings
    typos
    cargo mutants
```

`lints/comment.yml` (15 cases) and `lints/lint-attribute.yml` (32 cases): as in v9 after its review.

`lints/test-module.yml` (A2; 20 cases):

```yaml
id: test-module
language: rust
severity: error
message: In src/, tests are only in <module>/tests.rs, declared as `#[cfg(test)] mod tests;`.
files:
  - src/**/*.rs
ignores:
  - src/**/tests.rs
rule:
  any:
    - kind: attribute_item
      has:
        kind: attribute
        has:
          kind: identifier
          regex: '^test$'
    - kind: mod_item
      follows:
        stopBy:
          not:
            any:
              - kind: attribute_item
              - kind: line_comment
              - kind: block_comment
        kind: attribute_item
        has:
          kind: attribute
          all:
            - has:
                kind: identifier
                regex: '^cfg$'
            - has:
                kind: token_tree
                has:
                  kind: identifier
                  regex: '^test$'
                  stopBy: end
      any:
        - has:
            kind: declaration_list
        - not:
            has:
              field: name
              regex: '^tests$'
```

`src/main.rs` (today's `crates/emberdeck-cli/src/main.rs` without `name = "emberdeck"`, which clap now takes from the
package name):

```rust
use std::process::ExitCode;

use clap::Parser;

#[derive(Parser)]
#[command(version)]
struct Cli {}

fn main() -> ExitCode {
    Cli::parse();
    ExitCode::SUCCESS
}
```

Documents: ENGINEERING.md (principles; rules R1-R23 with what enforces each; hooks; limits; open items, now including
error handling), ARCHITECTURE.md (one executable; checks are functions over text) and AGENTS.md (`just check`; how to
install the tools) are rewritten; drafts in `v10-files`. Unchanged: `rust-toolchain.toml`, `rustfmt.toml`,
`.gitignore`, `PLAN.md`, `templates/`, `research/`.

## 6. Checks and evidence

| Rule | Tool | Run in `v10-proto` (each case alone, from a passing tree) |
|---|---|---|
| Formatting | `cargo fmt --check` | unformatted code fails (v9) |
| Every warning an error | `warnings = "deny"` | unused variable fails; a never-used method fails (`dead_code`) |
| No lint attribute in source (D8) | ast-grep `lint-attribute` | `#[allow]`, `#[r#allow]`, `#![allow(warnings)]`, `#[cfg_attr(test, allow(..))]`, `#[expect]` on a statement each fail; a thiserror type with `#[cfg_attr(unix, error("…{warn}", warn = .0))]` passes the whole check |
| Tests only in `tests.rs` (D4, A2) | ast-grep `test-module` | inline `#[cfg(test)] mod more { … }`, `#[cfg(test)] mod checks;` with `src/id/checks.rs`, and a `#[test]` function in `src/id.rs` each fail |
| Same code in test and production builds | `disallowed-macros`, `cfg_not_test` | `cfg!(test)` fails |
| No hash-ordered collections (A1) | `disallowed-types` | `HashSet` fails |
| Comments only as markers | ast-grep `comment` | `// explains` fails, also in a git-ignored file |
| Coverage (D5) | cargo-llvm-cov | a method reached only on an untested branch: `id.rs` 60%, fails |
| Mutants (D6) | cargo-mutants | a result computed but never checked by a test: missed mutants, fails |
| Spelling | typos | `teh` in a test name fails |
| Library-API lints gone (P3) | — | a type without `Debug`, a `Result` function and an asserting function without docs: the whole check passes |
| Dependencies | cargo-deny | `advisories ok, bans ok, licenses ok, sources ok` |
| Hooks | Claude Code, Codex | v9: failing tree exits 2 with empty stdout; no `CLAUDE_PROJECT_DIR` exits 2; Codex hook from a subdirectory finds the root |

`v10-real` (the repository after section 7) passes `just check`: 2 tests, coverage 100% (`main.rs` through the
subprocess), 1 mutant caught; `Cargo.lock` 35 → 22 packages.

## 7. Application steps

1. Install the tools: `cargo install --locked just@1.59.0`, then `just setup` (`just` and `ast-grep` are not installed
   on this machine; without them both hooks fail on every turn).
2. Move `crates/emberdeck-cli/tests/cli.rs` to `tests/cli.rs`.
3. Delete `xtask/`, `crates/`, `.cargo/config.toml`.
4. Write the files of section 5.
5. `cargo clean` (the old workspace's coverage build otherwise reports the deleted `crates/emberdeck-cli/src/main.rs`
   at 0%; v9 review, run).
6. `cargo check` without `--locked` updates `Cargo.lock`.
7. Write ENGINEERING.md, ARCHITECTURE.md, AGENTS.md from the drafts.
8. Run `just check`; it must pass. Commit only on the owner's request.

## 8. Limits: left to review

1. Lint levels set outside source attributes: inside a macro's input or a `macro_rules!` body, or by `RUSTFLAGS` or a
   `.cargo/config.toml`.
2. Code that rustfmt or Clippy skip: `#[rustfmt::skip]`, `#[automatically_derived]` on a hand-written `impl`,
   `clippy::` tool attributes.
3. Code compiled differently for tests: `#[cfg(test)]` on items other than test modules, `#![cfg(test)]` inside a
   module, `#[cfg_attr(test, cfg(test))]`, `core::cfg_select!`.
4. Code outside the scanned files: `include!`, `#[path]`, symbolic links, target paths in `Cargo.toml`.
5. Coverage and mutation exemptions: `#[mutants::skip]` with the `mutants` crate, code inside `cfg_select!`,
   production code in a file named `tests.rs` or under a directory named `tests`, `examples` or `benches`.
6. Comment rule gaps: `#[doc = "…"]`, ast-grep's `// ast-grep-ignore`, files ast-grep cannot parse.
7. I/O inside a check, and I/O or hashing inside a dependency.
8. The machine: environment variables, global Cargo configuration, tool binaries.
9. Warnings that are not lints (an unused manifest key).
10. Tool versions: at run time only nextest and just check theirs, and only a minimum.
11. Hooks: Claude Code's 8-continuation cap and dropped timed-out hooks; Codex `continue: false` from another hook.
12. Panics inside called functions.
13. Git worktrees or other checkouts placed inside the repository are scanned as part of it.
14. A `src/lib.rs` added later (Cargo discovers it).

## 9. Changes from v9

Binary only, no `src/lib.rs` (S); integration tests `tests/<name>.rs` without `#[cfg(test)]`; Clippy
`tests_outside_test_module` removed and `test-module` extended to `#[test]` in `src/`; R9, R10 and the `anyhow` ban
removed (P1, P2); library-API lints removed (P3); ENGINEERING.md renumbered R1-R23.
