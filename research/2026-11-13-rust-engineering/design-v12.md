# Repository structure and mechanical checks: design v12, application plan (2026-11-15)

Scope: apply the owner's decisions (section 1) to this repository. v12 applies the fixes of the two adversarial
reviews of v11 (`review-fable-design-v11.md`, `review-codex-design-v11.md`; section 3) to v11
(`design-v11.md`). Out of scope: phase 1 features and dependency choices (PLAN.md), and rules that only stop
deliberate evasion (ENGINEERING.md, Limits).

What emberdeck is, for every decision below: one command-line executable, `emberdeck`, run by AI agents. Its code is
split as the Rust Book separates a binary project: a library crate with the logic, used by the binary crate that runs
the program. Nobody else uses the library; it is not published.

Verified copies, all under `/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/809f6dcb-2e1a-4a30-8c65-e046445a93dd/scratchpad/`:
`v12-files` (every file this plan writes), `v12-real` (section 7 run on a copy of the repository with its old build
output, then `just check`), `v12-proto` (a prototype with a library module `id` and a binary module `cli`; scripts
`v11-controls.sh`, `v11-controls-b.sh`, `v12-controls.sh`; logs `v11-control-*.log`, `v12-control-*.log`). "Run" =
reproduced there with Rust 1.100.0 and the pinned tools.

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
`@ed(<uuid>)` markers; first agents Claude Code and Codex. Review fixes that follow from these decisions, a primary
source or a reproduced failure are applied without a further decision ("무조건해야되는거면 해 필요없으면 하지말고",
2026-11-15).

The answer of D11 also approved `dead_code_pub_in_binary`; v11 withdrew it on evidence found after the approval
(section 3, C3 of v11), and both v11 reviews confirmed the withdrawal.

v10 proposals carried unchanged: A1 (`disallowed-types` for `HashMap`, `HashSet`), A2 (ast-grep `test-module`), P1 (no
newtype rule), P2 (error handling decided in phase 1; no `anyhow` ban).

## 2. Sources and their scope

| # | Source | What it says, for whom | v12 |
|---|---|---|---|
| 1 | Rust Book 12.3, "Separating Concerns in Binary Projects" | "Split your program into a main.rs file and a lib.rs file and move your program's logic to lib.rs"; "main.rs handles running the program and lib.rs handles all the logic of the task at hand. Because you can't test the main function directly, this structure lets you test all of your program's logic by moving it out of the main function." The listings keep `Config`, `build` and `run` (reading the file, printing) in `main.rs` and put `search` in `lib.rs` | D10 |
| 2 | matklad, "ARCHITECTURE.md" | "If you maintain an open-source project in the range of 10k-200k lines of code, I strongly encourage you to add an ARCHITECTURE document" | D11 |
| 3 | matklad, "Large Rust Workspaces" | "projects in between ten thousand and one million lines of code" | gone (D1) |
| 4 | `no_std` | targets without an operating system | gone (D2) |
| 5 | Rust API Guidelines | "idiomatic and interoperable Rust libraries" | P1: no rule requires newtypes; the technique stays available. A choice for a library with one user, not a claim that the guidelines forbid it |
| 6 | thiserror README | "Use thiserror if you care about designing your own dedicated error type(s) so that the caller receives exactly the information that you choose in the event of failure" | P2: no code returns an error yet; phase 1 decides by this criterion, with exit statuses |
| 7 | rustc `missing_debug_implementations` ("detects missing implementations of Debug"), `unreachable_pub` ("`pub` items not reachable from crate root") | they fire in binaries and libraries alike | not enabled: a policy choice, not a reading of their scope (v11 Fable L2, Codex) |
| 8 | Clippy `missing_errors_doc`, `missing_panics_doc` (pedantic) | ask for `# Errors` / `# Panics` doc sections on public functions | allowed in `Cargo.toml`: R19 bans doc comments; run, a `pub fn` returning `Result` in the library fails Clippy without the allow |
| 9 | Clippy book, pedantic group | "expect to also use `#[allow]` attributes generously throughout your code" | D8 leaves only a package-wide level in `Cargo.toml`; Limit 1 |
| 10 | Clippy lint configuration, `allow-*-in-tests` | the options cover `panic`, `unwrap_used`, `expect_used`, `indexing_slicing`, `dbg_macro`, `print_*`; none covers `panic_in_result_fn`, `unwrap_in_result`, `arithmetic_side_effects` | D11, R5 |
| 11 | rustc `dead_code_pub_in_binary` | "detect public items in executable crates that are never used" | not enabled: the library's unit-test target is an executable crate too (v11 C3) |
| 12 | Rust Book 11.3 | "integration tests can test the library crate with use"; integration tests need no `#[cfg(test)]`; the shared helper form `tests/common/mod.rs` | R12: integration tests use the library or run the binary; R11 limited to `src/` |
| 13 | rustc `dead_code` | "detect unused, unexported items" | Limit 8 |
| 14 | cargo-deny `[licenses] include-dev`, `[bans] multiple-versions-include-dev` | both default to false; licences: "`dev-dependencies` are not used by downstream crates, nor part of binary artifacts" | defaults kept; R20 states that the licence and duplicate checks cover the crates the binary is built from |
| 15 | Claude Code hooks | "after stop hooks have continued the turn eight times in a row, Claude Code overrides the next block … The count of consecutive continuations resets each time Claude calls a tool" | Limit 12 |

## 3. v11 review findings and what v12 does

| # | Finding | Run | v12 |
|---|---|---|---|
| F-M1 | `src/lib.rs` and `src/main.rs` both resolve `#[cfg(test)] mod tests;` to `src/tests.rs` | control M1: Clippy, `error[E0432]` in `bin "emberdeck" test` | R12: `src/tests.rs` belongs to `src/lib.rs`; `src/main.rs` has no unit tests (D10: logic is in the library; the Book: "you can't test the main function directly") |
| F-L1, C-L4 | Step 1's `mv` fails: no `tests/` at the root | — | step 1 creates it |
| F-L2, C-L3 | Section 2 row 7 misdescribed `unreachable_pub` | rustc `-W help` | row 7 |
| F-L3, C-L1 | Limit 8 too narrow (a `pub mod` of the binary) and too broad (mutants catch an unused function with a body even when coverage passes) | `pub mod cli;` with an unused `pub fn` passes Clippy; Codex: an unused `pub fn … -> bool` in a file at 94.44% fails mutants | Limit 8 rewritten; control X3 |
| F-L4 | `cargo clippy --bins -- -D dead_code_pub_in_binary` would keep the lint for the binary only | — | not adopted: it sets a lint level outside `Cargo.toml` (D8) |
| F-L5 | R12 said integration tests "run the binary"; the Book lets them use the library | an integration test using the library passes | R12 |
| F-L6 | `mod_module_files` fires in `src/` only, not on `tests/common/mod.rs` | passes Clippy | R11 says so |
| C-M1 | cargo-deny leaves dev-dependencies out of the licence and duplicate checks | Codex, with cached crates | section 2 row 14: defaults kept, R20 says what is checked |
| C-M2 | v11's ignore of `src/**/tests/**/*.rs` lets `#[test]` outside `tests.rs`, against D4 (v11 took Fable's v10 M2 without checking it against D4) | control V2 | ignore removed: helpers in `<module>/tests/` pass (V), a `#[test]` there fails (V2) |
| C-L2 | Section 6 of v11 quoted region coverage, not the line coverage D5 gates | — | section 6 quotes line coverage |
| C (verified) | Claude Code's continuation count resets at each tool call | hooks documentation | Limit 12 |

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
├── tests/cli.rs                integration tests
├── templates/  research/
```

`src/lib.rs` comes with the first check in phase 1: today there is no logic to put in it (`crates/emberdeck-core` holds
only `#![cfg_attr(not(test), no_std)]`). Phases then add library modules (`src/<module>.rs` with `src/<module>/`, unit
tests in `src/<module>/tests.rs`, helpers in `src/<module>/tests/`), integration test files `tests/<name>.rs`, and data
in `tests/fixtures/` (no `tests/fixtures/main.rs`: Cargo would build it as a test).

## 5. Files

Deleted: `xtask/`, `crates/` (its two tests move to `tests/cli.rs` unchanged), `.cargo/config.toml`, `ARCHITECTURE.md`.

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

`lints/test-module.yml` (26 cases):

```yaml
id: test-module
language: rust
severity: error
message: In src/, unit tests are only in <module>/tests.rs, declared as `#[cfg(test)] mod tests;`; helpers may be in <module>/tests/.
files:
  - src/**/*.rs
ignores:
  - src/**/tests.rs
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

The snippet cases cannot express file paths; controls V and V2 (section 6) check the `ignores` line.

`deny.toml`: today's file without the `anyhow` ban (P2). Unchanged from v10: `clippy.toml`, `_typos.toml`, `justfile`,
`sgconfig.yml`, `lints/comment.yml` (15 cases), `lints/lint-attribute.yml` (32 cases), `.cargo/mutants.toml`,
`.config/nextest.toml`, both hooks, `src/main.rs`, `AGENTS.md`. ENGINEERING.md: draft in `v12-files`.

## 6. Checks and evidence

Each case alone, from a passing tree of the prototype, through the whole `just check`. Coverage figures are line
coverage, the measure D5 gates.

| Case | Fails at | Message or measure |
|---|---|---|
| Z base tree (a `pub fn` returning `Result` without docs) | passes | 7 tests; `cli.rs`, `id.rs`, `main.rs` 100% |
| A `#[allow(dead_code)]`, B `#![allow(warnings)]`, C `#[cfg_attr(test, allow(dead_code))]`, M `#[expect]` on a statement, O `#[r#allow]` | ast-grep scan | `lint-attribute` |
| D inline `#[cfg(test)] mod more { #[test] … }`, N `#[cfg(test)] mod checks;`, P `#[test]` in `src/id.rs`, T `mod tests;` without `#[cfg(test)]`, U `#[cfg(test)] mod support;`, V2 `#[test]` in `src/id/tests/more.rs` | ast-grep scan | `test-module` |
| E `// explains`, K the same in a git-ignored file | ast-grep scan | `comment` |
| F `HashSet` | Clippy | "use of a disallowed type `std::collections::HashSet`" |
| G `cfg!(test)` | Clippy | "use of a disallowed macro `std::cfg`" |
| L unused variable, Q unused `pub(crate)` method | Clippy | `unused_variables`, `dead_code` |
| Y test returning `Result` with `assert_eq!` | Clippy | "used `panic!()` or assertion in a function that returns `Result`" |
| M1 `src/lib.rs` and `src/main.rs` both declare `#[cfg(test)] mod tests;` | Clippy | `error[E0432]` in `bin "emberdeck" test` |
| H library method called only on an untested branch of the binary | coverage | `id.rs` 60.00% |
| X unused `pub fn` with a body in the library | coverage | `id.rs` 75.00% |
| X2 unused empty `pub fn` in the library, W in `main.rs` | coverage | 90.00% and 75.00%, only because the files are small (Limit 8) |
| I library result computed, never checked | mutants | 2 missed |
| J `teh` in a test name | typos | |
| R thiserror `#[cfg_attr(unix, error("…{warn}", warn = .0))]`; S `pub` type without `Debug`, `pub fn` with `assert!` and `Result` without docs; V helper in `src/id/tests/support.rs` used by a test in `src/id/tests.rs`; X3 unused `pub struct` in the library | pass | X3 is Limit 8 |

`v12-real` (a fresh copy of the repository with its old build output, after section 7): `just check` passes: 2
tests, line coverage 100%, 1 mutant caught, `advisories ok, bans ok, licenses ok, sources ok`; `Cargo.lock` 35 → 22
packages.

## 7. Application steps

1. `mkdir tests`, then move `crates/emberdeck-cli/tests/cli.rs` to `tests/cli.rs` with `mv` (`crates/` is untracked:
   `git mv -k` skips it silently). Stop if the move fails: step 2 deletes `crates/`.
2. Delete `xtask/`, `crates/`, `.cargo/config.toml`, `ARCHITECTURE.md`.
3. Write the files of section 5, the `justfile` included.
4. Install the tools: `cargo install --locked just@1.59.0`, then `just setup`.
5. `cargo clean` (the old workspace's coverage build otherwise reports the deleted `crates/emberdeck-cli/src/main.rs`
   at 0%; run).
6. `cargo check` without `--locked` updates `Cargo.lock`.
7. Write ENGINEERING.md and AGENTS.md from the drafts.
8. The owner trusts the changed Codex `Stop` hook in Codex (`/hooks`); until then Codex skips it.
9. Run `just check`; it must pass. Commit only on the owner's request.

## 8. Changes from v11

`src/tests.rs` belongs to the library; the `test-module` ignore of `src/**/tests/**` removed (a `#[test]` there fails,
helpers pass); R11, R12, R20 and Limits 8, 12 corrected; section 2 rows 7 and 11–15; step 1 creates `tests/`;
evidence quotes line coverage.
