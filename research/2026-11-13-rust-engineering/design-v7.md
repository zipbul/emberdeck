# Repository structure and mechanical checks: design v7 (proposal, 2026-11-14)

Status: proposal. Reviews of v1 to v6 by Codex and Fable are in this directory (`review-*-design-v1.md` …
`review-*-design-v6.md`); section 9 lists what changed from v6. The ast-grep rules and their
tests are in `lints-prototype/`.

Owner requirements: design the structure first; no `emberdeck-` prefix on crates; unit tests; every mechanical check is
a configured feature of an established tool, never a home-made runner. Fixed owner decisions: Rust; this repository;
every decidable check is an error; line coverage floor 90%; no comments in Rust code except `@ed(<uuid>)` markers;
first agents Claude Code and Codex.

Evidence words: "run" = reproduced on 2026-11-13 with Rust 1.100.0 (or, for tools that do not compile Rust, with the
pinned tool version); "source" = read in the tool's installed source, with file and line; "docs" = the tool's
documentation, not run.

## 1. Principle

Every check is a configured feature of an established tool, configured in that tool's own file. The `justfile` lists
commands in order. Two lines of it are not tool configuration, because no tool in use offers these checks: a POSIX
`find` that rejects symbolic links, and a POSIX `grep` that rejects ast-grep's own suppression comment (section 5). Tests of emberdeck's own behaviour are product tests, not checks. What no
tool covers is a limit (section 8) or a review rule; it is never filled with custom code.

The source rules forbid the constructs that let code escape a check (raw identifiers, comments inside attributes or
macro arguments, conditional compilation other than `#[cfg(test)] mod tests;`, attributes inside macro arguments,
crate-level lint attributes) instead of trying to recognise every spelling of an escape. Two review rounds showed that
spelling-based matchers are always one spelling short.

## 2. Repository

```
emberdeck/
├── AGENTS.md               goal; standing rules; "a change is done when `just check` passes"
├── ARCHITECTURE.md         bird's-eye view, code map, invariants
├── ENGINEERING.md          principles and rules, each with the tool that enforces it
├── PLAN.md                 implementation plan
├── Cargo.toml              virtual manifest: members, [workspace.package], [workspace.lints], [workspace.dependencies]
├── Cargo.lock
├── .gitignore              /target, /mutants.out*
├── justfile                `just check` (definition of done), `just setup` (installs pinned tools)
├── rust-toolchain.toml     Rust 1.100.0 with rustfmt, clippy, llvm-tools
├── rustfmt.toml            style_edition 2024
├── clippy.toml             test exceptions (allow-unwrap-in-tests, ...)
├── deny.toml               cargo-deny
├── _typos.toml             typos
├── sgconfig.yml            ast-grep: rule directory `lints/`, test directory `lint-tests/`
├── lints/                  ast-grep rules, one YAML file per rule (19)
├── lint-tests/             ast-grep rule tests: valid and invalid snippets per rule (191 cases)
├── .cargo/mutants.toml     cargo-mutants
├── .config/nextest.toml    nextest
├── .claude/settings.json   Claude Code Stop hook
├── .codex/hooks.json       Codex Stop hook
├── crates/
│   ├── engine/             the pure library (name: owner decision 10.1)
│   └── cli/                the binary `emberdeck`
├── docs/                   emberdeck's own specification bundle (format v15)
├── templates/              format v15 templates (final)
└── research/               research archive
```

Removed from today's tree: `xtask/`, `.cargo/config.toml`.

Why not `core`: a crate named `core` takes the name of Rust's built-in `core` in the crates that depend on it, and
derive macros from other crates write absolute `::core::` paths. thiserror 2.0.21 emits `::core::fmt::Display`
(source, `thiserror-impl/src/expand.rs:158`), clap's derive `::core::option`; with our crate under that name both fail
with E0433 (run by Codex and Fable). `std` collides the same way; avoid the other sysroot crate names (`alloc`,
`proc_macro`, `test`) too. Layout sources: root virtual manifest, flat `crates/`, folder name equals crate name
(matklad, "Large Rust Workspaces", 2021-08-22).

## 3. Crates

`crates/engine` (no I/O):

```
Cargo.toml        name = "engine"; autolib = autobins = autoexamples = autotests = autobenches = false; build = false
                  [lib] path = "src/lib.rs"; [[test]] name = "it", path = "tests/it/main.rs"
src/
├── lib.rs                  #![cfg_attr(not(test), no_std)], module declarations, public API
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
    (every module with logic has <module>/tests.rs)
tests/
├── it/main.rs              the one integration test binary
├── it/check.rs             each check over its fixtures
├── it/registry.rs          every CheckId has `pass` and `fail` fixtures (a product test)
├── it/example.rs           a bundle made from templates/ with example content passes (phase 1 done)
├── it/trust.rs             the 29 scenarios of trust v14 (phase 2 done)
├── it/linkage.rs           marker reports over several languages (phase 3 done)
└── fixtures/
    ├── okf/<check>/{pass,fail}/<case>/
    ├── format/<check>/{pass,fail}/<case>/
    ├── example/
    ├── trust/<scenario>/                    bundle + record + roles per scenario
    └── linkage/<language>/                  code files with markers, and their bundle
    (fixtures are data: never compiled, not scanned by ast-grep)
proptest-regressions/       failing inputs found by proptest, committed
```

`crates/cli` (all I/O):

```
Cargo.toml        name = "cli"; autolib = autobins = autoexamples = autotests = autobenches = false; build = false
                  [[bin]] name = "emberdeck", path = "src/main.rs"; [[test]] name = "it", path = "tests/it/main.rs"
src/
├── main.rs                 parse arguments, run the command, write output, exit status
├── args.rs                 clap definitions
├── command.rs  command/<name>.rs   one file per command; names are the owner's decision
├── load.rs                 read the bundle and code files from disk
├── render.rs               findings as JSON and text
├── error.rs                typed errors (thiserror)
├── exit.rs                 error → exit status
├── template.rs             format templates embedded with include_str! (data), when document creation is planned
└── asset.rs                phase 4 delivery files embedded from ../assets/, when phase 4 is designed
assets/                     phase 4: per-agent skills, the managed instruction block, hook templates
tests/
├── it/main.rs  it/<command>.rs     runs the real binary (cargo-llvm-cov measures the subprocess: run, `main.rs`
│                                   100% in today's workspace)
├── it/snapshots/                   insta snapshots
└── fixtures/
```

Modules use `a.rs` + `a/`; `mod.rs` is not used (Rust Reference, Modules: "It is encouraged to use the new naming
convention"). The repository's own `.claude/` and `.codex/` hooks are engineering, not phase 4 assets.

## 4. Tests

| Kind | Place | Covers |
|---|---|---|
| Unit | `<module>/tests.rs`, declared `#[cfg(test)] mod tests;` in `<module>.rs` | every function of the module, private ones included |
| Integration, engine | `crates/engine/tests/it/` | the public API over fixtures, per phase |
| Integration, cli | `crates/cli/tests/it/` | the real binary: arguments, output, exit status |
| Property | proptest, in unit tests | parser and fingerprint invariants |
| Snapshot | insta, cli integration tests | machine-readable output |
| Mutation | cargo-mutants, whole workspace | tests fail when code changes |

Unit tests go in `tests.rs` because tests in the same file count as covered production lines (run: 3 production lines
reported as 8 with inline tests, 3 with `tests.rs`); cargo-llvm-cov leaves `tests.rs`, `*_tests.rs`, `*-tests.rs` and
`tests/`, `examples/`, `benches/` directories out of its report by default (source, `src/report.rs:943-947`).
cargo-mutants skips items under `#[cfg(test)]` and test attributes (source, `src/visit.rs:859-900`), so test code is
neither measured nor mutated, and the rules keep production code out of those places. matklad, "Delete Cargo
Integration Tests" (2021-02-27), recommends one integration crate when integration tests are used, and for internal
libraries tests inside `src/`; this design uses unit tests for internals and one integration binary for the public
surface and the phase acceptance tests.

## 5. Checks

| Rule | Tool and configuration | Evidence |
|---|---|---|
| Toolchain | `rust-toolchain.toml` | in use |
| Formatting | rustfmt; `cargo fmt --all --check` | in use |
| Rust and Clippy lints (current R6 set) | `[workspace.lints]`, `clippy.toml` | in use |
| Lint levels only in `Cargo.toml`; exceptions only as `#[expect(lint, reason = "…")]` | Clippy `allow_attributes = "deny"`; ast-grep `lint-attribute` | run: `#![allow(warnings, reason = "quiet")]` silences the lints table and Clippy's `allow_attributes` itself (Fable; reproduced); an outer `#[warn(warnings)]` makes rustc report "the `unused_variables` lint ignores `-D warnings`" and the build passes (Codex; reproduced, exit 0); so the ast-grep rule is required. `allow_attributes` with thiserror and clap derives builds clean (run) |
| Every warning is an error | `[workspace.lints.rust] warnings = "deny"` | run: an unused variable fails; under cargo-mutants' `--cap-lints=warn` (source `src/cargo.rs:176`) it is lowered to a warning and the build finishes (run). Cargo's `build.warnings = "deny"` is not used: with `--cap-lints=warn` it fails any mutant build that has a warning ("warnings are denied by `build.warnings` configuration", run) |
| No `mod.rs` | Clippy `mod_module_files = "deny"` | run |
| rustfmt and Clippy cannot be told to skip code | ast-grep `tool-escape-attribute` | run: `#[automatically_derived]` on a hand-written `impl Clone` makes Clippy pass (exit 0; without it 101, Codex); `#[rustfmt::skip]` makes `cargo fmt --check` pass on unformatted code (exit 0; without it 1) |
| Manifest hygiene | `[workspace.lints.cargo]` (current set) | in use |
| Only declared targets; no build scripts in workspace packages | Cargo `autolib`/`autobins`/`autoexamples`/`autotests`/`autobenches = false`, `build = false`, explicit `[lib]`/`[[bin]]`/`[[test]]` | run: a panicking `build.rs` is not run with `build = false`; docs for `auto*` |
| No symbolic links under `crates/` | justfile line with POSIX `find` (below); prints the links, fails if any or if `find` fails | run: a symlinked file fails; an unreadable directory fails; none passes. Needed because ast-grep skips symlinked files and, when told to follow them, selects path-scoped rules by the target's path (source `ast-grep-0.51.2/src/scan.rs:272-276`, Codex) |
| No ast-grep suppression comments | justfile line with POSIX `grep -rnF ast-grep-ignore crates` (below); fails on a match or a read error | run: `#[rustfmt::skip] // ast-grep-ignore: comment, tool-escape-attribute` makes the scan pass (exit 0; Fable); ast-grep has no option to disable suppression comments, and its built-in `no-suppress-all` and `unused-suppression` diagnostics do not reject a used suppression that names rules (source `ast-grep-config/src/combined.rs`); the `grep` line fails with one (exit 1), passes without (0), fails on an unreadable file (1) |
| ast-grep source rules (below) | `ast-grep scan --no-ignore hidden --no-ignore dot --no-ignore vcs --no-ignore global --no-ignore parent --globs '!crates/*/tests/fixtures/**' crates` | run: exit 1 on any error finding, 0 on a clean tree; reads git-ignored files under `crates/`; fixtures excluded (`--globs` "always overrides any other ignore logic", ast-grep help) |
| The rules themselves | `ast-grep test --skip-snapshot-tests` over `lint-tests/` | run: 19 rules, 191 cases pass; one wrong case → exit 4 |
| Tests | cargo-nextest; `.config/nextest.toml` `nextest-version = { required = "0.9.151" }` | docs: nextest ≥ 0.9.55 exits 92 below the required version (Fable ran it) |
| Every check has fixtures | product test `crates/engine/tests/it/registry.rs` | design |
| Coverage | `cargo llvm-cov nextest --fail-under-lines 90 --fail-under-file-lines 90`: total ≥ 90%, each file > 90% (source: total compared with `<`, `src/report.rs:83-89`; files with `>`, `src/json.rs:207-211`); files without executable lines are not reported | run: a file at 83% fails with total 97% |
| Snapshots not updated by a check | `INSTA_UPDATE=no` on the test command (insta comes with the first output) | docs |
| No missed mutants | cargo-mutants `.cargo/mutants.toml`: `test_tool = "nextest"`, `all_features = true`, `cap_lints = true`; full run. The skip attribute is unavailable: rule `mutants-attribute`, and `deny.toml` bans the `mutants` crate | keys: source `src/config.rs`, `src/options.rs`; unknown keys rejected (Fable ran it) |
| Dependencies | cargo-deny `deny.toml`; `cargo deny --locked check --deny warnings` | run: fails on "license was not encountered" |
| Spelling | typos `_typos.toml`: `ignore-hidden`/`ignore-files`/`ignore-dot`/`ignore-vcs`/`ignore-global`/`ignore-parent = false`; `extend-exclude` `.git/`, `research/`, `target/`, `mutants.out*`; typos skips the contents of lock and certificate files by default (source `src/file_type_specifics.rs:7`) | run |
| One command | `just check`; `set minimum-version := '1.59.0'` | run: stops at the first failing line, exit 1; an older `just` refuses the file |

ast-grep rules (`lints/`, all `severity: error`; every rule has valid and invalid cases in `lint-tests/`):

| Rule | Forbids |
|---|---|
| `comment` | a comment whose whole text is not `// @ed(<lowercase uuidv4>)` or `/* @ed(…) */` (CRLF tolerated); doc comments |
| `comment-placement` | a comment anywhere but directly in an item list (file, module, impl, trait, extern block), a block, a field list (named or tuple) or a variant list (so never inside an attribute, a macro argument, a path, a parameter list, a match arm list or an expression) |
| `raw-identifier` | `r#name` identifiers of any kind |
| `parse-error` | a file tree-sitter cannot parse (it recovers from some errors silently; rustc parses every compiled file) |
| `doc-attribute` | an attribute named `doc` |
| `macro-definition` | `macro_rules!` |
| `macro-input-attribute` | an attribute (`#[…]`, `#![…]`) inside a macro argument whose name is not `test`, `ignore`, `should_panic` or `proptest_config` (the ones `proptest!` takes). The rule does not look at the file or the macro: outside test files `test-attribute` rejects `#[test]`, and the other three have no effect there or are rejected by rustc. Attributes nested inside an allowed one are checked too |
| `tool-escape-attribute` | `#[automatically_derived]` (any path), any `rustfmt::…` or `clippy::…` attribute |
| `cfg-macro` | `cfg!` and `cfg_select!` in any path form, in a `use`, or named inside a macro argument: test and production builds compile the same code |
| `include` | `include!` in any path form, `include` in a `use`, the identifier `include` inside a macro or attribute argument (a variable named `include` must be renamed) |
| `path-attribute` | an attribute named `path` |
| `cfg-attribute` | an attribute named `cfg` or `cfg_attr` except `#[cfg(test)]` directly before `mod tests;` (attributes and marker comments may stand between) and the `#![cfg_attr(not(test), no_std)]` line |
| `no-std-placement` | the `no_std` line anywhere but `crates/engine/src/lib.rs` |
| `lint-attribute` | any `allow`, `warn`, `deny` or `forbid` attribute, inner or outer; a crate-level `expect`; `#[expect]` on a module; a lint group (the 13 of rustc 1.100.0 `-W help`, Clippy's ten) among `#[expect]`'s lint names, also when the attribute spans lines. Only the text before the `reason` string is read: rustc requires `reason` last (E0452 otherwise, run), so a group cannot follow it, and words in the reason are free |
| `test-attribute` | outside `**/tests.rs` and `tests/`: an attribute with a path segment named `test` (`test`, `tokio::test`, `::core::prelude::v1::test`, `test::x`); `#[test]` inside a macro argument; `proptest!`; a `use` naming `test` or `proptest` (renaming, `use … test as check`) |
| `test-module` | a module named `tests`, `examples`, `benches`, `*_tests`, `*-tests` with a body, or not after `#[cfg(test)]` |
| `mutants-attribute` | an attribute whose path starts with `mutants::` |
| `engine-no-std` | `crates/engine/src/lib.rs` without the `no_std` attribute |
| `engine-extern-crate` | in `crates/engine/`, any `extern crate` but `extern crate alloc;` |

Attribute rules match the attribute's own name: `cfg_attr` is forbidden (`cfg-attribute`), comments cannot stand
inside an attribute (`comment-placement`) and raw identifiers are forbidden, so an attribute's name is always the first
word of its text. Words inside an attribute's arguments are not matched: clap and thiserror attributes that mention a
field named `path`, `doc` or `test` pass (run).

Path-scoped rules (`test-attribute`, `no-std-placement`, `engine-*`) were run on a directory tree as well as on
snippets: `tests.rs` and `tests/it/` are exempt from `test-attribute` (`use proptest::prelude::*;` and
`proptest! { #[test] … }` in `tests.rs` pass), a production file is not, the engine rules apply under
`crates/engine/` only (run). Rule tests check snippets only; path scoping was checked on trees (limit 5).

Every bypass reported in rounds 1-3 is a literal case in `lint-tests/` and is flagged (checked by grep): raw
identifiers, `#[test /* marker */]`, `#[ test ]`, `#[core::prelude::v1::test]`, `#[::core::prelude::v1::test]`,
`#[tokio::test]`, `#[cfg_attr(test, test)]`, `not(test,)`, `not(any(test))`, `cfg_attr(test, cfg(any()))`,
`#[cfg(test)] mod support`, `#[cfg(test)] fn helper()`, `#[cfg_attr(any(), mutants::skip)]`, `target_os`,
`std::assert_eq!(include!(…), 1)`, `#[doc]` inside a macro argument, a marker between `extern` and `crate`,
`use core::prelude::v1::test as check;`, `#[doc]` inside `assert_eq!` in a test file, `#![allow(warnings)]`.

`justfile`:

```
set minimum-version := '1.59.0'
set shell := ["bash", "-euo", "pipefail", "-c"]

export RUSTFLAGS := ""
export RUSTDOCFLAGS := ""
unexport CARGO_ENCODED_RUSTFLAGS
unexport CARGO_ENCODED_RUSTDOCFLAGS
unexport CARGO_BUILD_RUSTFLAGS
unexport CARGO_BUILD_WARNINGS
unexport RUSTC
unexport RUSTC_WRAPPER
unexport RUSTC_WORKSPACE_WRAPPER
unexport RUSTC_BOOTSTRAP
unexport RUSTUP_TOOLCHAIN
unexport CLIPPY_CONF_DIR
unexport LLVM_COV_FLAGS
unexport LLVM_PROFDATA_FLAGS
unexport CARGO_LLVM_COV_FLAGS
unexport CARGO_LLVM_PROFDATA_FLAGS
unexport NEXTEST_PROFILE
unexport NEXTEST_RETRIES
unexport INSTA_FORCE_PASS

check:
    links="$(find crates -type l)"; if [ -n "$links" ]; then echo "symbolic links under crates/:" >&2; echo "$links" >&2; exit 1; fi
    hits="$(grep -rnF ast-grep-ignore crates)" || [ $? -eq 1 ]; if [ -n "$hits" ]; then echo "ast-grep suppression comments under crates/:" >&2; echo "$hits" >&2; exit 1; fi
    ast-grep test --skip-snapshot-tests
    ast-grep scan --no-ignore hidden --no-ignore dot --no-ignore vcs --no-ignore global --no-ignore parent --globs '!crates/*/tests/fixtures/**' crates
    cargo fmt --all --check
    cargo clippy --workspace --all-targets --all-features --locked
    INSTA_UPDATE=no cargo llvm-cov nextest --workspace --all-features --locked --fail-under-lines 90 --fail-under-file-lines 90
    cargo deny --locked check --deny warnings
    typos
    cargo mutants --workspace

setup:
    cargo install --locked cargo-nextest@0.9.151 cargo-llvm-cov@0.9.1 cargo-deny@0.20.2 cargo-mutants@27.1.0 typos-cli@1.52.2 ast-grep@0.51.2 just@1.59.0
```

`export`/`unexport` run: a caller's `RUSTFLAGS=--cap-lints=allow` reached the recipe empty, `LLVM_COV_FLAGS` unset.
`CARGO_LLVM_COV_FLAGS` and `CARGO_LLVM_PROFDATA_FLAGS` are cargo-llvm-cov's older names for the same settings (source,
`src/context.rs:202-215`).

## 6. Every turn

| Agent | Hook | Command |
|---|---|---|
| Claude Code | `.claude/settings.json`, `Stop`, `timeout` 1800 | `if [ -z "${CLAUDE_PROJECT_DIR:-}" ]; then echo "CLAUDE_PROJECT_DIR is not set" >&2; exit 2; fi; cd "$CLAUDE_PROJECT_DIR" && just check 1>&2 \|\| exit 2` |
| Codex | `.codex/hooks.json`, `Stop`, `timeout` 1800; runs after the owner trusts it (`/hooks`) | `root="$(git rev-parse --show-toplevel)" && [ -n "$root" ] \|\| { echo "not inside the repository" >&2; exit 2; }; cd "$root" && just check 1>&2 \|\| exit 2` |

Exit 2 continues the agent (Claude Code: "Prevents Claude from stopping"; Codex: "exit code 2 and write the
continuation reason to stderr"); stdout stays empty, as Codex requires on exit 0.

## 7. Changes from today's state

- `xtask/` and `.cargo/config.toml` deleted; `serde_json` and `ra-ap-rustc_lexer` leave `[workspace.dependencies]`.
- `crates/emberdeck-core` → `crates/engine`, `crates/emberdeck-cli` → `crates/cli`; the binary stays `emberdeck`.
- New: `justfile`, `sgconfig.yml`, `lints/` (19 rules), `lint-tests/` (19 files), `.cargo/mutants.toml`,
  `.config/nextest.toml`; `[workspace.lints.rust] warnings = "deny"`; Clippy `mod_module_files = "deny"` and
  `allow_attributes = "deny"`; `deny.toml` bans `mutants`.
- ENGINEERING R7 becomes: an exception is `#[expect(lint, reason = "…")]`, never `#[allow]`; lint levels live only in
  `Cargo.toml`.
- New tools: `just`, `ast-grep`.
- ENGINEERING.md and ARCHITECTURE.md rewritten to this design; AGENTS.md names `just check`.

## 8. Limits (no tool covers them; not filled with custom code)

1. Non-lint warnings (for example an unused manifest key) do not fail the build; no Cargo setting turns them into
   errors.
2. The machine is partly trusted: the justfile clears the known environment overrides; global Cargo configuration,
   `[alias]` entries, `PATH` and tool binaries are not checked. A clean environment is CI's job, an open owner decision
   (PLAN.md).
3. cargo-mutants generates no mutants inside macro invocations (Codex: a function inside `cfg_select!` got none; inside
   std macro arguments only expressions remain, so `cfg_select!` and `cfg!` are forbidden). A dependency's macro that
   builds items from its input, including tests (for example `#[rstest]`), is not seen by ast-grep; adding such a dependency is visible in review of `Cargo.toml`. Our own macros are forbidden, and
   attributes (other than the four `proptest!` names), comments and `include` inside macro arguments are rejected, so
   std macros cannot carry them.
4. Manifest edits are review: an explicit `[[example]]` or `[[bench]]`, `build = "x.rs"`, or a target `path` outside the
   package or to a non-`.rs` file compiles code the scan does not cover. `include_str!` embeds any file as data.
5. Discovery (which files ast-grep reads, how `files`/`ignores` apply) was verified on directory trees once; the rule
   tests cover snippets only. The ast-grep version is pinned.
6. Non-UTF-8 `.rs` files are skipped by ast-grep without an error; rustc refuses them, so they cannot be compiled.
7. Tool versions: `just setup` installs exact versions; `just` (`minimum-version`) and nextest ≥ 0.9.55
   (`nextest-version`) refuse older versions; cargo-llvm-cov, cargo-mutants, cargo-deny, typos and ast-grep do not
   check their own version.
8. Hooks are not an absolute barrier: Claude Code ends the turn after 8 consecutive Stop-hook continuations and
   discards a hook that times out; in Codex a `continue: false` from another hook takes precedence.
9. Cost: every turn end runs the whole check, including a full mutation run; revisited with the enforcement-point
   decision (PLAN.md).
10. Review rules stay review: typed errors (R10), domain newtypes (R11), ARCHITECTURE.md (R23), I/O offered by a
    dependency of the engine, panics inside called functions.

## 9. Changes from v6

| v6 | v7 | Reported by |
|---|---|---|
| a trailing `// ast-grep-ignore[: rules]` switched off every named rule on its line, the comment rule included | `grep` line rejects the token under `crates/` | Fable |
| `cfg_select!` and `cfg!(test)` made test and production builds differ, and code inside `cfg_select!` got no mutants | rule `cfg-macro` | Codex 1 |
| `#[ should_panic(…) ]` with inner spaces rejected inside `proptest!` | the allowlist accepts spaces after `[`; production placement stays with `test-attribute` | Codex 2 |

Earlier changes: section 9 of `design-v6.md` … `design-v2.md`.

## 10. For the owner to decide

1. Library name `engine` (not `core` or `std`; avoid the other sysroot crate names).
2. The engine is `no_std` outside tests. Cost: phase 1 parses YAML frontmatter; whether a `no_std` YAML parser exists
   is not yet verified; if none, the frontmatter parser is written inside the engine.
3. No build scripts, examples or benches until a rule admits one.
4. Unit tests in `<module>/tests.rs`; no inline test modules.
5. Coverage: total ≥ 90% and each file > 90%.
6. A full mutation run at every turn end; no cache.
7. `just` and `ast-grep` as tools.
8. In our code: no `macro_rules!`, no documentation attributes, no raw identifiers, no conditional compilation except
   `#[cfg(test)] mod tests;`, no attributes inside macro arguments, no `#[automatically_derived]`, `rustfmt::…` or `clippy::…`
   attributes, no `cfg!` or `cfg_select!`, no `ast-grep-ignore` comments, no symbolic links under `crates/`.
9. Marker comments only between items, statements, fields or variants.
10. Lint levels only in `Cargo.toml`; the only lint attribute is `#[expect(lint, reason = "…")]` on an item other than a
    module, naming one lint, not a group; no `allow`, `warn`, `deny` or `forbid` attributes. As worded it admits
    `#[expect]` on an `impl` block (covering its methods); narrowing it to functions is possible.
11. Command names (`crates/cli/src/command/`).
