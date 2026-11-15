# Repository structure and mechanical checks: design v9, application plan (2026-11-15)

Scope: apply the owner's decisions of 2026-11-15 (section 1) to this repository. v9 replaces v8's two-crate workspace
with one package and keeps v8's checks otherwise. Out of scope: phase 1 features and dependency choices (PLAN.md), and
rules that only stop deliberate evasion (section 7 lists them; review checks them).

The plan, with the review fixes of section 9, was applied to copies and run, all under
`/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/809f6dcb-2e1a-4a30-8c65-e046445a93dd/scratchpad/`: `v9-fix`
(the applied tree with the document drafts), `v9-real` (section 6 run on a copy of the repository with its old build
output) and `v9` (a prototype with one more module, used for the planted violations). "Run" = reproduced there with
Rust 1.100.0 and the pinned tools.

## 1. Owner decisions

| # | Decision | Date |
|---|---|---|
| D1 | One package with one `Cargo.toml`; no workspace, no `crates/`. `src/main.rs` runs the program, `src/lib.rs` holds the logic (Rust Book 12.3 "Separating Concerns in Binary Projects"; 11.3: integration tests in `tests/` can only `use` a library crate) | 2026-11-15 |
| D2 | No `no_std` | 2026-11-15 |
| D3 | Cargo's defaults for targets: no `auto*`/`build` keys | 2026-11-15 |
| D4 | Unit tests in `<module>/tests.rs` | 2026-11-15 |
| D5 | Coverage: total ≥ 90%, each file > 90% | 2026-11-14 |
| D6 | Full mutation run at every turn end | 2026-11-15 |
| D7 | `just` and `ast-grep` as tools | 2026-11-14 |
| D8 | No lint-level attribute in source at all; lint levels only in `Cargo.toml` | 2026-11-15 |
| D9 | Binary `emberdeck`; the phase 1 check command `check` | 2026-11-15 |

Earlier decisions kept: Rust; this repository; every decidable check is an error; no comments in Rust code except
`@ed(<uuid>)` markers; first agents Claude Code and Codex.

## 2. Additions for the owner to approve

| # | Addition | Why |
|---|---|---|
| A1 | `clippy.toml` `disallowed-types`: `std::collections::HashMap`, `HashSet` | the approved rule "output order never depends on hashing" (ENGINEERING.md R13 of 2026-11-13) was enforced by `no_std`; D2 removes that. Standard Clippy feature; run: a `HashSet` fails, clap and thiserror derives pass |
| A2 | ast-grep `lints/test-module.yml`: in `src/`, a `#[cfg(test)]` module is named `tests` and has no inline body | enforces D4. No rustc, Clippy or rustfmt mechanism expresses it (Codex, Fable); the Rust Book teaches inline `mod tests { … }`, so it is the form an agent writes by default |
| A3 | The `cli` module (arguments, I/O, exit status) lives in the library; `main.rs` is `emberdeck::cli::run()` | Rust Book 12.3: "lib.rs handles all the logic"; two crate roots declaring modules from the same `src/` could include one file twice; `main.rs` 100% covered through the subprocess (run) |

## 3. Tree after application

```
emberdeck/
├── AGENTS.md  ARCHITECTURE.md  ENGINEERING.md  PLAN.md
├── Cargo.toml  Cargo.lock      one package, `emberdeck`
├── rust-toolchain.toml  rustfmt.toml  clippy.toml  deny.toml  _typos.toml
├── justfile                    `just check`, `just setup`
├── sgconfig.yml  lints/  lint-tests/      ast-grep: comment, lint-attribute, test-module
├── .cargo/mutants.toml  .config/nextest.toml
├── .claude/settings.json  .codex/hooks.json
├── .gitignore                  /target, /mutants.out*
├── src/
│   ├── main.rs                 fn main() -> ExitCode { emberdeck::cli::run() }
│   ├── lib.rs                  module declarations
│   └── cli.rs                  clap arguments, run()
├── tests/it/main.rs  tests/it/cli.rs      one integration test binary (`it`, Cargo discovers `tests/*/main.rs`)
├── templates/  research/
```

Phases add modules to the library (`src/<module>.rs` with `src/<module>/`, unit tests in `src/<module>/tests.rs`), test
files to `tests/it/`, and data to `tests/fixtures/` (no `tests/fixtures/main.rs`: Cargo would build it as a test).

## 4. Changes

Deleted: `xtask/`, `crates/` (its two tests move to `tests/it/cli.rs` unchanged), `.cargo/config.toml`.

`Cargo.toml` (replaces the virtual manifest; the dependencies `ra-ap-rustc_lexer`, `serde_json`, `thiserror` leave with
xtask; thiserror returns with the first error type):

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
missing_debug_implementations = "deny"
unreachable_pub = "deny"

[lints.clippy]
correctness = { level = "deny", priority = -1 }
suspicious = { level = "deny", priority = -1 }
style = { level = "deny", priority = -1 }
complexity = { level = "deny", priority = -1 }
perf = { level = "deny", priority = -1 }
pedantic = { level = "deny", priority = -1 }
cargo = { level = "deny", priority = -1 }
missing_errors_doc = "allow"
missing_panics_doc = "allow"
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
tests_outside_test_module = "deny"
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

Removed from today's lints: `allow_attributes_without_reason` (D8 leaves no attribute to check) and the workspace-only
Cargo lints `missing_lints_inheritance`, `unused_workspace_dependencies`, `unused_workspace_package_fields`; `resolver`
(edition 2024 implies `"3"`).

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

`deny.toml`: the `anyhow` ban's reason cites `ENGINEERING.md R9` (typed errors are R9 in the new numbering); v8's
`allow-wildcard-paths` is not needed (no path dependency).

`_typos.toml`:

```toml
[files]
ignore-hidden = false
ignore-files = false
ignore-dot = false
ignore-vcs = false
ignore-global = false
ignore-parent = false
extend-exclude = [".git/", "research/", "target/", "mutants.out*"]
```

`justfile`:

```
set minimum-version := '1.59.0'
set shell := ["bash", "-euo", "pipefail", "-c"]

check:
    ast-grep test --skip-snapshot-tests
    ast-grep scan --no-ignore hidden --no-ignore dot --no-ignore vcs --no-ignore global --no-ignore parent --globs '!.git/**' --globs '!target/**' --globs '!mutants.out*/**' --globs '!research/**' --globs '!tests/fixtures/**' .
    cargo fmt --check
    cargo clippy --all-targets --all-features --locked
    INSTA_UPDATE=no cargo llvm-cov nextest --all-features --locked --fail-under-lines 90 --fail-under-file-lines 90
    cargo deny --locked check --deny warnings
    typos
    cargo mutants

setup:
    cargo install --locked cargo-nextest@0.9.151 cargo-llvm-cov@0.9.1 cargo-deny@0.20.2 cargo-mutants@27.1.0 typos-cli@1.52.2 ast-grep@0.51.2 just@1.59.0
```

ast-grep scans the whole repository with ignore files off, so git-ignored Rust files are read (run: a comment in a
git-ignored `src/hidden.rs` fails); `target/`, `mutants.out*/`, `research/` and fixtures are excluded.

`sgconfig.yml`: `ruleDirs: [lints]`, `testConfigs: [{testDir: lint-tests}]`.

`lints/comment.yml` and its 15 cases: unchanged from v8.

`lints/lint-attribute.yml` (D8; 32 cases in `lint-tests/lint-attribute-test.yml`). Inside `cfg_attr` it checks only the
attribute-name positions (an identifier followed by its arguments, in the argument list of a `cfg_attr`, nested ones
included), so an argument named `warn` inside another attribute is not a match:

```yaml
id: lint-attribute
language: rust
severity: error
message: Lint levels are set only in Cargo.toml [lints]; no lint attribute in source.
rule:
  any:
    - kind: attribute
      has:
        kind: identifier
        regex: '^(r#)?(allow|expect|warn|deny|forbid)$'
    - kind: identifier
      regex: '^(r#)?(allow|expect|warn|deny|forbid)$'
      precedes:
        kind: token_tree
      inside:
        kind: token_tree
        follows:
          kind: identifier
          regex: '^(r#)?cfg_attr$'
        inside:
          kind: attribute
          stopBy: end
```

Why ast-grep and not rustc: `forbid` blocks source overrides only together with `forbidden_lint_groups = "forbid"`, and
then the `#[allow(...)]` that clap and thiserror derives emit fails the build ("allow(unused_variables) incompatible with
previous forbid", "allow(clippy::used_underscore_binding) incompatible with previous forbid"; run 2026-11-14). Clippy's
`allow_attributes` covers `#[allow]` only. `r#allow` is accepted by rustc and suppresses the lint (run), hence `(r#)?`.

`lints/test-module.yml` (A2; 17 cases). It reads the `cfg` predicate's structure, not its text (so
`cfg(feature = "test")` is not a match and a multi-line `cfg(all(\n test, …))` is), skips marker comments between the
attribute and the module, and applies to `src/` only (integration test modules in `tests/it/` have other names):

```yaml
id: test-module
language: rust
severity: error
message: Unit tests go in <module>/tests.rs, declared as `#[cfg(test)] mod tests;`.
files:
  - src/**/*.rs
rule:
  kind: mod_item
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

`.cargo/mutants.toml`: `test_tool = "nextest"`, `all_features = true`, `cap_lints = true` (with `cap_lints`, a mutant
that only causes a warning is built and tested).
`.config/nextest.toml`: `nextest-version = { required = "0.9.151" }`.

`src/main.rs`:

```rust
use std::process::ExitCode;

fn main() -> ExitCode {
    emberdeck::cli::run()
}
```

`src/lib.rs`: `pub mod cli;`. `src/cli.rs`:

```rust
use std::process::ExitCode;

use clap::Parser;

#[derive(Debug, Parser)]
#[command(version)]
struct Args {}

pub fn run() -> ExitCode {
    Args::parse();
    ExitCode::SUCCESS
}
```

clap takes the command name from the package name, now `emberdeck`; v8's `#[command(name = "emberdeck")]` goes.
`tests/it/main.rs`: `#[cfg(test)] mod cli;` (Clippy `tests_outside_test_module` requires the `#[cfg(test)]`).

Hooks:

| File | `Stop` command (`timeout` 1800) |
|---|---|
| `.claude/settings.json` | `if [ -z "${CLAUDE_PROJECT_DIR:-}" ]; then echo "CLAUDE_PROJECT_DIR is not set" >&2; exit 2; fi; cd "$CLAUDE_PROJECT_DIR" && just check 1>&2 \|\| exit 2` |
| `.codex/hooks.json` | `root="$(git rev-parse --show-toplevel)" && [ -n "$root" ] \|\| { echo "not inside the repository" >&2; exit 2; }; cd "$root" && just check 1>&2 \|\| exit 2` |

Documents: `ENGINEERING.md` (principles, rules R1-R25 with what enforces each, hooks, limits, open items),
`ARCHITECTURE.md` (one package; `cli` is the only module with I/O) and AGENTS.md ("A change is done only when
`just check` passes"; how to install the tools) are rewritten; the drafts are in `v9-fix`. Unchanged:
`rust-toolchain.toml`, `rustfmt.toml`, `.gitignore`, `PLAN.md`, `templates/`, `research/`.

## 5. Checks

| Rule | Tool | Evidence |
|---|---|---|
| Toolchain | `rust-toolchain.toml` | in use |
| Formatting | `cargo fmt --check` | run: unformatted test file fails |
| Lints; every warning an error | `[lints]`, `clippy.toml` | run: unused variable fails |
| No lint attribute in source (D8) | ast-grep `lint-attribute` | run: `#[allow]`, `#[r#allow]`, `#![allow(warnings)]`, `#[cfg_attr(test, allow(..))]`, `#[expect]` on a statement each fail; a thiserror type with `#[cfg_attr(unix, error("…{warn}", warn = .0))]` passes the whole check |
| Unit tests in `tests.rs` (D4) | ast-grep `test-module`; Clippy `tests_outside_test_module` | run: inline `#[cfg(test)] mod more { … }` fails; `#[cfg(test)] mod checks;` with `src/id/checks.rs` fails |
| Same code in test and production builds | `disallowed-macros`, `cfg_not_test` | run: `cfg!(test)` fails |
| No hash-ordered collections (A1) | `disallowed-types` | run: `HashSet` fails |
| No `mod.rs` | `mod_module_files` | v8 run |
| Comments only as markers | ast-grep `comment` | run: `// explains` fails, also in a git-ignored file |
| Tests | cargo-nextest | run |
| Coverage (D5) | cargo-llvm-cov | run: an untested method gives `id.rs` 75% and fails; `main.rs` measured through the subprocess, 100% |
| Mutants (D6) | cargo-mutants | run: a test that calls without asserting leaves 2 missed mutants and fails |
| Dependencies | cargo-deny | run: `advisories ok, bans ok, licenses ok, sources ok` |
| Spelling | typos | run: `teh` in a test name fails |
| Hooks | Claude Code, Codex | run: failing tree exits 2 with empty stdout; Claude hook without `CLAUDE_PROJECT_DIR` exits 2; Codex hook from `src/` finds the root |

`v9-fix` and `v9-real` pass `just check` (2 tests, coverage 100%, 2 mutants caught). The 16 planted cases were run
on the prototype with the final rules, one at a time: 15 violations each fail at the step listed, and the thiserror
case passes.

## 6. Application steps

1. Install the tools: `cargo install --locked just@1.59.0`, then `just setup` (`just` and `ast-grep` are not installed
   on this machine yet; without them both hooks fail on every turn, Fable).
2. Move `crates/emberdeck-cli/tests/cli.rs` to `tests/it/cli.rs`.
3. Delete `xtask/`, `crates/`, `.cargo/config.toml`.
4. Write the files of section 4 and change `deny.toml`'s reason to R9.
5. `cargo clean`: the old workspace's instrumented binaries in `target/` otherwise put the deleted
   `crates/emberdeck-cli/src/main.rs` into the coverage report at 0% (Codex; run in `v9-real`: fails without, passes
   with). Within the one package a deleted module or test target leaves no such data (run), so `just check` needs no
   clean step.
6. `cargo check` without `--locked` updates `Cargo.lock` (35 → 22 packages).
7. Rewrite ENGINEERING.md, ARCHITECTURE.md, AGENTS.md from the drafts.
8. Run `just check`; it must pass. Commit only on the owner's request.

## 7. Limits: left to review

1. Lint levels set outside source attributes: inside a macro's input or a `macro_rules!` body (ast-grep sees token
   trees there), or by `RUSTFLAGS` or a `.cargo/config.toml`.
2. Code that rustfmt or Clippy skip: `#[rustfmt::skip]`, `#[automatically_derived]` on a hand-written `impl`,
   `clippy::` tool attributes.
3. Code compiled differently for tests: `#[cfg(test)]` on items other than test modules, `#![cfg(test)]` inside a
   module, `#[cfg_attr(test, cfg(test))]`, `core::cfg_select!`.
4. Code outside the scanned files: `include!`, `#[path]`, symbolic links, target paths in `Cargo.toml`.
5. Coverage and mutation exemptions: `#[mutants::skip]` with the `mutants` crate, code inside `cfg_select!`,
   production code in a file named `tests.rs` or under a directory named `tests`, `examples` or `benches`
   (cargo-llvm-cov leaves them out, `src/report.rs:947`).
6. Comment rule gaps: `#[doc = "…"]`, ast-grep's `// ast-grep-ignore`, files ast-grep cannot parse.
7. I/O outside `cli`, and I/O or hashing inside a dependency.
8. The machine: environment variables, global Cargo configuration, tool binaries.
9. Warnings that are not lints (an unused manifest key).
10. Tool versions: at run time only nextest and just check theirs, and only a minimum.
11. Hooks: Claude Code's limit of 8 consecutive Stop continuations and dropped timed-out hooks; Codex `continue: false`
    from another hook.
12. Panics inside called functions.
13. Git worktrees or other checkouts placed inside the repository are scanned as part of it (`!target/**` is
    root-anchored).

## 8. Changes from v8

One package instead of `crates/engine` and `crates/cli` (D1); no `no_std` (D2); no `auto*`/`build`/`[lib]`/`[[bin]]`/
`[[test]]` keys (D3); lint attributes banned instead of `#[expect]` with a reason (D8); `disallowed-types` (A1);
`test-module` rule (A2); `cli` inside the library (A3); `deny.toml` without `allow-wildcard-paths`.

## 9. Reviews of this plan and fixes

Reviews: `review-codex-design-v9.md` (ready after fixes) and `review-fable-design-v9.md` (ready after fixes; no
blocker). Every finding was reproduced before it was fixed.

| Finding | Reviewer | Fix |
|---|---|---|
| `just` and `ast-grep` are not installed outside the session; both hooks then fail on every turn | Fable (high) | step 1 installs them |
| Old workspace build output puts the deleted `main.rs` in coverage at 0% | Codex (high) | step 5 `cargo clean` |
| `lint-attribute` flags an argument named `warn` inside `cfg_attr(unix, error(…, warn = .0))` | Codex | checks attribute-name positions only; 5 cases added |
| `test-module` reads the cfg as text: `cfg(feature = "test")` matched, multi-line cfg and a marker comment between attribute and module missed | Codex, Fable | structural match (Fable's form), comments skipped; 7 cases added |
| D4's file name not enforced: `#[cfg(test)] mod checks;` passed the whole check | Codex, Fable | in `src/`, a `#[cfg(test)]` module must be named `tests` |
| Steps deleted `crates/` before moving its tests | Codex | step order |
| `deny.toml` cites R10 for typed errors (R9 in the draft) | Fable | reason changed |
| R25 says "fixed versions" but the run-time checks are minimums; R23 omits `mutants.out*` | Fable | draft reworded |
| Controls had run with the earlier `lint-attribute` regex (`git checkout` reverted it) | Fable | all 16 rerun with the final rules |

Recorded as limits, not rules (scope): `#![cfg(test)]` inside a module and `cfg_attr(test, cfg(test))`; a repository
`.cargo/config.toml` with `rustflags`; production files named `tests.rs`; worktrees inside the repository.
