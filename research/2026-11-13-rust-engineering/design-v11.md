# Repository structure and mechanical checks: design v11, application plan (2026-11-15)

Scope: apply the owner's decisions (section 1) to this repository. v11 corrects v10 after its two adversarial reviews
(`review-fable-design-v10.md`, `review-codex-design-v10.md`; section 3). Out of scope: phase 1 features and dependency
choices (PLAN.md), and rules that only stop deliberate evasion (ENGINEERING.md, Limits).

What emberdeck is, for every decision below: one command-line executable, `emberdeck`, run by AI agents. Its code is
split as the Rust Book separates a binary project: a library crate with the logic, used by the binary crate that runs
the program. Nobody else uses the library; it is not published.

Verified copies, all under `/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/809f6dcb-2e1a-4a30-8c65-e046445a93dd/scratchpad/`:
`v11-files` (every file this plan writes), `v11-real` (section 7 run on a copy of the repository with its old build
output, then `just check`), `v11-proto` (a prototype with a library module `id` and a binary module `cli`, used for the
planted cases; scripts `v11-controls.sh`, `v11-controls-b.sh`, logs `v11-control-*.log`). "Run" = reproduced there
with Rust 1.100.0 and the pinned tools.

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
| D10 | Structure as the Rust Book separates a binary project: `src/main.rs` runs the program, `src/lib.rs` holds the logic ("정확한걸로") | 2026-11-15 |
| D11 | No `ARCHITECTURE.md`; a test that asserts or unwraps returns `()`; test helpers only in `<module>/tests.rs` or `<module>/tests/` ("정공법으로 정확하게") | 2026-11-15 |

Earlier decisions kept: Rust; this repository; every decidable check is an error; no comments in Rust code except
`@ed(<uuid>)` markers; first agents Claude Code and Codex.

The same answer approved `dead_code_pub_in_binary`; section 3 (C3) withdraws it on evidence found after the approval.

v10 proposals carried unchanged: A1 (`disallowed-types` for `HashMap`, `HashSet`), A2 (ast-grep `test-module`), P1 (no
newtype rule), P2 (error handling decided in phase 1; no `anyhow` ban). Their reasons are restated in section 2.

## 2. Sources and their scope

| # | Source | What it says, for whom | v11 |
|---|---|---|---|
| 1 | Rust Book 12.3, "Separating Concerns in Binary Projects" | "Split your program into a main.rs file and a lib.rs file and move your program's logic to lib.rs"; "main.rs handles running the program and lib.rs handles all the logic of the task at hand. Because you can't test the main function directly, this structure lets you test all of your program's logic by moving it out of the main function." The listings keep `Config`, `build` and `run` (reading the file, printing) in `main.rs` and put `search` in `lib.rs` | D10. v10 read the parenthetical "(or anyone else using our minigrep library)" as the purpose; the section's purpose is testing and separation (Fable H1, Codex 6) |
| 2 | matklad, "ARCHITECTURE.md" | "If you maintain an open-source project in the range of 10k-200k lines of code, I strongly encourage you to add an ARCHITECTURE document"; it shortens the time a contributor needs "to figure out where you should change the code" | D11: emberdeck is a few lines today, and every line of the draft repeated AGENTS.md, PLAN.md or ENGINEERING.md |
| 3 | matklad, "Large Rust Workspaces" | "projects in between ten thousand and one million lines of code" | gone (D1) |
| 4 | `no_std` | targets without an operating system | gone (D2) |
| 5 | Rust API Guidelines | "idiomatic and interoperable Rust libraries" | P1: no rule requires newtypes; the technique stays available. A proportional choice for a library with one user, not a claim that the guidelines forbid it (Codex 6) |
| 6 | thiserror README | "Use thiserror if you care about designing your own dedicated error type(s) so that the caller receives exactly the information that you choose in the event of failure" | P2: no code returns an error yet; phase 1 decides by this criterion, with exit statuses (Codex 6) |
| 7 | rustc `missing_debug_implementations`, `unreachable_pub` | public items of a library for other crates | not enabled: the library's only user is the binary |
| 8 | Clippy `missing_errors_doc`, `missing_panics_doc` (pedantic) | ask for `# Errors` / `# Panics` doc sections on public functions | allowed in `Cargo.toml`: run, a `pub fn` returning `Result` in the library fails Clippy, and R19 bans doc comments (Fable M1, Codex 1) |
| 9 | Clippy book, pedantic group | "expect to also use `#[allow]` attributes generously throughout your code" | D8 leaves only a package-wide level in `Cargo.toml`; ENGINEERING.md Limits 1 (Fable L2) |
| 10 | Clippy lint configuration, `allow-*-in-tests` | the options cover `panic`, `unwrap_used`, `expect_used`, `indexing_slicing`, `dbg_macro`, `print_*`; none covers `panic_in_result_fn`, `unwrap_in_result`, `arithmetic_side_effects` | D11, R5 (Codex 4) |
| 11 | rustc `dead_code_pub_in_binary` | "detect public items in executable crates that are never used" | not enabled (C3) |
| 12 | Rust Book 11.3 | integration tests in `tests/` need no `#[cfg(test)]`; `#[cfg(test)]` on the unit-test module | `tests/<name>.rs`; R12 requires `#[cfg(test)] mod tests;` |

## 3. v10 review findings and what v11 does

| # | Finding | Run | v11 |
|---|---|---|---|
| F-H1 | Book read backwards for the structure | — | D10 |
| F-M1, C1 | Doc-section lints fire on public library functions | `pub fn parse(…) -> Result<…>` in `src/id.rs`: "docs for function returning `Result` missing `# Errors` section" | `missing_errors_doc`, `missing_panics_doc` allowed |
| F-M2 | `#[test]` in `src/<module>/tests/<name>.rs` rejected | — | `test-module` ignores `src/**/tests/**/*.rs`; control V passes |
| F-L1 | `ARCHITECTURE.md` source is for 10k–200k lines | — | D11 |
| F-L2 | Pedantic expects `#[allow]`; D8 bans it | — | Limit 1 |
| F-L3 | Coverage evidence was control H2, not H | — | v11 control H fails at coverage (`id.rs` 64.71%) |
| C2 | Steps ran `just setup` before writing the `justfile`; Codex hook trust missing | — | section 7 reordered; step 8 |
| C3 | An unused root `pub fn` in the binary passes | without the lint: control W passes Clippy | `dead_code_pub_in_binary` was proposed and approved, then withdrawn: run, with it Clippy's `lib test` target (the library's unit-test executable) rejects every `pub` library item that the unit tests do not use, also items `main.rs` uses (`describe`, `Conditional`, `NoDebug`: "in binaries, they cannot, so this `pub` item is unused"). Limit 8 records what is left |
| C4 | A test returning `Result` fails on `assert!` and `unwrap` | `panic_in_result_fn` fires in `src/id/tests.rs` | D11; R5 states it |
| C5a | `#[cfg(test)] mod support;` rejected | control U fails at ast-grep | kept (D11); helpers in `<module>/tests/` pass (control V) |
| C5b | `mod tests;` without `#[cfg(test)]` passes | tests using `super::Id` paths: Clippy and ast-grep pass | `test-module` rejects `mod tests` not preceded by exactly `#[cfg(test)]`; control T fails |
| C6 | Source audit overcorrected | — | section 2 rows 1, 5, 6 |
| C7 | `blanket_hint_mostly_unused` never fires on stable | a blanket `hint-mostly-unused` gives only "warning: ignoring `hint-mostly-unused` profile option" | removed |

## 4. Tree after application

```
emberdeck/
├── AGENTS.md  ENGINEERING.md  PLAN.md
├── Cargo.toml  Cargo.lock      one package, `emberdeck`
├── rust-toolchain.toml  rustfmt.toml  clippy.toml  deny.toml  _typos.toml
├── justfile                    `just check`, `just setup`
├── sgconfig.yml  lints/  lint-tests/      ast-grep: comment, lint-attribute, test-module
├── .cargo/mutants.toml  .config/nextest.toml
├── .claude/settings.json  .codex/hooks.json
├── .gitignore                  /target, /mutants.out*
├── src/main.rs                 runs the program: arguments, files, output, exit status
├── tests/cli.rs                integration tests: run the binary
├── templates/  research/
```

`src/lib.rs` comes with the first check in phase 1: today there is no logic to put in it (`crates/emberdeck-core` holds
only `#![cfg_attr(not(test), no_std)]`). Phases then add library modules (`src/<module>.rs` with `src/<module>/`, unit
tests in `src/<module>/tests.rs`), integration test files `tests/<name>.rs`, and data in `tests/fixtures/` (no
`tests/fixtures/main.rs`: Cargo would build it as a test).

## 5. Files

Deleted: `xtask/`, `crates/` (its two tests move to `tests/cli.rs` unchanged), `.cargo/config.toml`, `ARCHITECTURE.md`.

`Cargo.toml`: as v10 with three changes: `[lints.clippy]` adds `missing_errors_doc = "allow"` and
`missing_panics_doc = "allow"`; `[lints.cargo]` drops `blanket_hint_mostly_unused`.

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
missing_errors_doc = "allow"
missing_panics_doc = "allow"

[lints.cargo]
manual_readme = "deny"
redundant_homepage = "deny"
text_direction_codepoint_in_comment = "deny"
text_direction_codepoint_in_literal = "deny"
unknown_lints = "deny"
unused_dependencies = "deny"
```

`lints/test-module.yml` (26 cases; v10's 20 plus `mod tests;`, `mod tests {}`, `#[cfg(all(test, unix))] mod tests;`,
`#[cfg(not(test))] mod tests;`, `#[cfg(unix)] mod tests;`, `#[cfg(test)] mod support;`, all invalid):

```yaml
id: test-module
language: rust
severity: error
message: In src/, tests are only in <module>/tests.rs and its helpers in <module>/tests/, declared as `#[cfg(test)] mod tests;`.
files:
  - src/**/*.rs
ignores:
  - src/**/tests.rs
  - src/**/tests/**/*.rs
utils:
  attributes-before:
    not:
      any:
        - kind: attribute_item
        - kind: line_comment
        - kind: block_comment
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
          matches: attributes-before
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
    - kind: mod_item
      has:
        field: name
        regex: '^tests$'
      not:
        follows:
          stopBy:
            matches: attributes-before
          kind: attribute_item
          regex: '^#\[cfg\(test\)\]$'
```

Unchanged from v10: `clippy.toml`, `deny.toml`, `_typos.toml`, `justfile`, `sgconfig.yml`, `lints/comment.yml` (15
cases), `lints/lint-attribute.yml` (32 cases), `.cargo/mutants.toml`, `.config/nextest.toml`, both hooks,
`src/main.rs`, `AGENTS.md`. ENGINEERING.md: draft in `v11-files` (principle 3 and R2 for D10; R5 for C4; R12 for D11;
R22 `ARCHITECTURE.md` removed and the rules after it renumbered; Limits 1, 3, 5, 7, 8 revised).

## 6. Checks and evidence

Each case alone, from a passing tree of `v11-proto`, through the whole `just check`:

| Case | Fails at | Message or measure |
|---|---|---|
| Z base tree (a `pub fn` returning `Result` without docs) | passes | 7 tests; coverage `cli.rs` 93.75%, `id.rs` and `main.rs` 100% |
| A `#[allow(dead_code)]`, B `#![allow(warnings)]`, C `#[cfg_attr(test, allow(dead_code))]`, M `#[expect]` on a statement, O `#[r#allow]` | ast-grep scan | `lint-attribute` |
| D inline `#[cfg(test)] mod more { #[test] … }`, N `#[cfg(test)] mod checks;`, P `#[test]` in `src/id.rs`, T `mod tests;` without `#[cfg(test)]`, U `#[cfg(test)] mod support;` | ast-grep scan | `test-module` |
| E `// explains`, K the same in a git-ignored file | ast-grep scan | `comment` |
| F `HashSet` | Clippy | "use of a disallowed type `std::collections::HashSet`" |
| G `cfg!(test)` | Clippy | "use of a disallowed macro `std::cfg`" |
| L unused variable, Q unused `pub(crate)` method | Clippy | `unused_variables`, `dead_code` |
| Y test returning `Result` with `assert_eq!` | Clippy | "used `panic!()` or assertion in a function that returns `Result`" |
| H library method called only on an untested branch of `main`'s code | coverage | `id.rs` 64.71% |
| X unused `pub fn` with a body in the library | coverage | `id.rs` 78.57% |
| X2 unused empty `pub fn` in the library, W in `main.rs` | coverage | here 90.00% and 75.00%: small files; in a larger file it passes (Limit 8) |
| I library result computed, never checked | mutants | 2 missed |
| J `teh` in a test name | typos | |
| R thiserror `#[cfg_attr(unix, error("…{warn}", warn = .0))]`; S `pub` type without `Debug`, `pub fn` with `assert!` and `Result` without docs; V helpers and a `#[test]` in `src/id/tests/support.rs`, `src/id/tests/more.rs` | pass | |

The same cases with `dead_code_pub_in_binary = "deny"` (`v11-control-*.with-lint.log`): H, I, X, X2, R and S fail at
Clippy in the `lib test` target (C3).

`v11-real` (the repository after section 7): before `cargo check` updates the lock file, `just check` stops at Clippy
("cannot update the lock file … because --locked was passed"); after steps 5–6 it passes: 2 tests, coverage 100%, 1
mutant caught, `advisories ok, bans ok, licenses ok, sources ok`; `Cargo.lock` 35 → 22 packages.

## 7. Application steps

1. Move `crates/emberdeck-cli/tests/cli.rs` to `tests/cli.rs` with `mv` (`crates/` is untracked: `git mv -k` skips it
   silently, and step 2 then deletes the file; it happened in this run).
2. Delete `xtask/`, `crates/`, `.cargo/config.toml`, `ARCHITECTURE.md`.
3. Write the files of section 5, the `justfile` included.
4. Install the tools: `cargo install --locked just@1.59.0`, then `just setup`.
5. `cargo clean` (the old workspace's coverage build otherwise reports the deleted `crates/emberdeck-cli/src/main.rs`
   at 0%; v9 review, run).
6. `cargo check` without `--locked` updates `Cargo.lock`.
7. Write ENGINEERING.md and AGENTS.md from the drafts.
8. The owner trusts the changed Codex `Stop` hook in Codex (`/hooks`); until then Codex skips it.
9. Run `just check`; it must pass. Commit only on the owner's request.

## 8. Changes from v10

Book structure (D10) instead of binary only; `ARCHITECTURE.md` removed (D11); doc-section lints allowed again;
`blanket_hint_mostly_unused` removed; `test-module` requires `#[cfg(test)]` on `mod tests` and ignores
`src/**/tests/**`; R5 states which lints apply to tests; application steps reordered; `dead_code_pub_in_binary`
withdrawn (C3); ENGINEERING.md renumbered R1–R22.
