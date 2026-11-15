# Repository structure and mechanical checks: design v2 (proposal, 2026-11-13)

Status: proposal. v1 (`design-v1.md`) was reviewed by Codex (`review-codex-design-v1.md`) and Fable
(`review-fable-design-v1.md`); both judged it not final. This version fixes every confirmed defect. The ast-grep rules
and their tests are in `lints-prototype/` and pass (section 5).

Owner requirements: design the structure first; no `emberdeck-` prefix on crates; unit tests; every mechanical check is
a configured feature of an established tool, never a home-made runner. Fixed owner decisions: Rust; this repository;
every decidable check is an error; line coverage floor 90%; no comments in Rust code except `@ed(<uuid>)` markers;
first agents Claude Code and Codex.

"Run" below means reproduced on 2026-11-13 with the pinned toolchain (Rust 1.100.0) unless another version is named;
"source" means read in the tool's installed source; "docs" means read in the tool's documentation and not run.

## 1. Principle

Every check is a configured feature of an established tool, configured in that tool's own file. The `justfile` only
lists commands in order. Tests of emberdeck's own behaviour are product tests, not checks. What no tool covers is a
limit (section 8) or a review rule; it is never filled with custom code.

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
├── lints/                  ast-grep rules, one YAML file per rule
├── lint-tests/             ast-grep rule tests: valid and invalid snippets per rule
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

**Why not `core`.** A crate named `core` takes the name of Rust's built-in `core` in every crate that depends on it.
Derive macros from other crates write absolute `::core::` paths: thiserror 2.0.21 emits `::core::fmt::Display`
(`thiserror-impl/src/expand.rs`, source), clap's derive emits `::core::option`; with our crate in that name both fail
(E0433, reproduced by Codex and Fable). The names reserved this way are the sysroot crates `core`, `std`, `alloc`,
`proc_macro`, `test`. Sources for the layout: root virtual manifest, flat `crates/`, folder name equals crate name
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
    ├── okf/<check>/{pass,fail}/<case>/      small bundles
    ├── format/<check>/{pass,fail}/<case>/
    ├── example/                             filled templates
    ├── trust/<scenario>/                    bundle + record + roles per scenario
    └── linkage/<language>/                  code files with markers, and their bundle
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
├── template.rs             format templates embedded with include_str!("../../../templates/…"), when document
│                           creation is planned (not in phases 1-3)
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

Unit tests go in `tests.rs` because tests in the same file count as covered production lines (run: 3 production
lines reported as 8 with inline tests, 3 with `tests.rs`); cargo-llvm-cov leaves `tests.rs`, `*_tests.rs`,
`*-tests.rs` and `tests/`, `examples/`, `benches/` directories out of its report by default (source, `src/report.rs`).
One integration binary per package follows matklad, "Delete Cargo Integration Tests" (2021-02-27), which recommends
one integration crate when integration tests are used; for internal libraries the same article prefers tests inside
`src/` (`src/tests.rs`). This design uses both: unit tests for internals, one integration binary for the public
surface and the phase acceptance tests.

## 5. Checks

| Rule | Tool and configuration | Evidence |
|---|---|---|
| Toolchain | `rust-toolchain.toml` | in use |
| Formatting | rustfmt; `cargo fmt --all --check` | in use |
| Rust and Clippy lints (current R6 set) | `[workspace.lints]`, `clippy.toml` | in use |
| Every warning is an error | `[workspace.lints.rust] warnings = "deny"` | run: an unused variable fails; Cargo's `build.warnings = "deny"` is not used because with cargo-mutants' `--cap-lints=warn` it fails every mutant build ("warnings are denied by `build.warnings` configuration", run), while the lints-table setting is capped and builds (run) |
| No `mod.rs` | Clippy `mod_module_files = "deny"` | run: "`mod.rs` files are not allowed" |
| Manifest hygiene | `[workspace.lints.cargo]` (current set) | in use |
| Only declared targets; no build scripts in workspace packages | Cargo `autolib`/`autobins`/`autoexamples`/`autotests`/`autobenches = false`, `build = false`, explicit `[lib]`/`[[bin]]`/`[[test]]` | run: a panicking `build.rs` is not run with `build = false`; docs for the `auto*` keys |
| Comments: only `// @ed(<uuid>)`, `/* @ed(<uuid>) */`, lowercase UUIDv4; no doc comments | ast-grep `comment` (`line_comment`/`block_comment` whose whole text is not a marker; CRLF tolerated) | rule tests below |
| No documentation attributes | ast-grep `doc-attribute` (identifier `doc` in any attribute, `cfg_attr` and `doc(hidden)` included) | rule tests |
| No macro definitions (closes macro token-tree routes) | ast-grep `macro-definition` | rule tests |
| No code from outside the scanned files | ast-grep `include` (`include!` in any path form, `include` in a `use`), `path-attribute` (`path` in any attribute) | rule tests |
| Test code stays where coverage skips it, and only test code does | ast-grep `test-module` (a `tests`/`examples`/`benches`/`*_tests` module, raw names included, must be `#[cfg(test)] mod name;` with no body), `test-location` (`#[test]` and `proptest!` only in `tests.rs` and `tests/`), `not-test` (`cfg(not(test))` only in the engine's `no_std` attribute) | rule tests |
| Engine has no `std` outside tests | the compiler (`no_std`); ast-grep `engine-no-std` (the attribute is present), `engine-extern-crate` (only `extern crate alloc;`) | run: `std::fs::read` in a no_std crate fails "cannot find module or crate `std`"; rule tests |
| tree-sitter can parse every scanned file | ast-grep `parse-error` (`kind: ERROR`); rustc parses every compiled file | rule tests; tree-sitter recovers from some errors without `ERROR` (Codex), rustc still rejects them in compiled files |
| The rules themselves | `ast-grep test --skip-snapshot-tests` over `lint-tests/` | run: 11 rules, 64 cases pass; one wrong case → exit 4 |
| Tests | cargo-nextest; `.config/nextest.toml` `nextest-version = { required = "0.9.151" }` | docs: nextest ≥ 0.9.55 exits 92 below the required version (Fable ran it) |
| Every check has fixtures | product test `crates/engine/tests/it/registry.rs` | design |
| Coverage | `cargo llvm-cov nextest --fail-under-lines 90 --fail-under-file-lines 90`: total ≥ 90%, each file > 90% (0.9.1 compares the total with `<`, files with `>`, source `src/report.rs`, `src/json.rs`); files without executable lines are not reported | run on 1.100.0: a file at 83% fails with total 97% |
| Snapshots not updated by a check | `INSTA_UPDATE=no` on the test command (insta comes with the first output) | docs |
| No missed mutants | cargo-mutants `.cargo/mutants.toml`: `test_tool = "nextest"`, `all_features = true`, `cap_lints = true`; full run | keys in source `src/config.rs`, `src/options.rs`; unknown keys rejected (Fable ran it) |
| Dependencies | cargo-deny `deny.toml`; `cargo deny --locked check --deny warnings` | run: fails on "license was not encountered" |
| Spelling | typos `_typos.toml`: `ignore-hidden`/`ignore-files`/`ignore-dot`/`ignore-vcs`/`ignore-global`/`ignore-parent = false`; `extend-exclude` `.git/`, `research/`, `target/`, `mutants.out*`; typos skips the contents of lock and certificate files by default (source `src/file_type_specifics.rs`) | run: a typo in a `.ignore`d file is found |
| One command | `just check`; `set minimum-version := '1.59.0'` | run: stops at the first failing line, exit 1; an older `just` refuses the file |

ast-grep scans `crates/` only (no `target/`, `research/`), follows symbolic links (without `--follow` a symlinked
`.rs` file is skipped, run) and reads ignored files: `ast-grep scan --follow --no-ignore hidden --no-ignore dot
--no-ignore vcs --no-ignore global --no-ignore parent crates`. It exits 1 on an error-severity finding (run). Rust
outside `crates/` cannot be compiled: workspace members are in `crates/`, targets are declared, and `include!` and
`#[path]` are rejected.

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
unexport NEXTEST_PROFILE
unexport NEXTEST_RETRIES
unexport INSTA_FORCE_PASS

check:
    ast-grep test --skip-snapshot-tests
    ast-grep scan --follow --no-ignore hidden --no-ignore dot --no-ignore vcs --no-ignore global --no-ignore parent crates
    cargo fmt --all --check
    cargo clippy --workspace --all-targets --all-features --locked
    INSTA_UPDATE=no cargo llvm-cov nextest --workspace --all-features --locked --fail-under-lines 90 --fail-under-file-lines 90
    cargo deny --locked check --deny warnings
    typos
    cargo mutants --workspace

setup:
    cargo install --locked cargo-nextest@0.9.151 cargo-llvm-cov@0.9.1 cargo-deny@0.20.2 cargo-mutants@27.1.0 typos-cli@1.52.2 ast-grep@0.51.2 just@1.59.0
```

`export`/`unexport` run: a caller's `RUSTFLAGS=--cap-lints=allow` reached the recipe as empty, `LLVM_COV_FLAGS` as
unset.

## 6. Every turn

| Agent | Hook | Command |
|---|---|---|
| Claude Code | `.claude/settings.json`, `Stop`, `timeout` 1800 | `test -n "${CLAUDE_PROJECT_DIR:-}" && cd "$CLAUDE_PROJECT_DIR" && just check 1>&2 \|\| exit 2` |
| Codex | `.codex/hooks.json`, `Stop`, `timeout` 1800; runs after the owner trusts it (`/hooks`) | `root="$(git rev-parse --show-toplevel)" && [ -n "$root" ] && cd "$root" && just check 1>&2 \|\| exit 2` |

Exit 2 continues the agent (Claude Code: "Prevents Claude from stopping"; Codex: "exit code 2 and write the
continuation reason to stderr"); stdout stays empty, as Codex requires on exit 0. v1's `${CLAUDE_PROJECT_DIR:?}` was
wrong: bash ends with 127 before `|| exit 2` (run). Limits of hooks are in section 8.

## 7. Changes from today's state

- `xtask/` and `.cargo/config.toml` deleted; `serde_json` and `ra-ap-rustc_lexer` leave `[workspace.dependencies]`.
- `crates/emberdeck-core` → `crates/engine`, `crates/emberdeck-cli` → `crates/cli`; the binary stays `emberdeck`.
- New: `justfile`, `sgconfig.yml`, `lints/` (11 rules), `lint-tests/` (11 files), `.cargo/mutants.toml`,
  `.config/nextest.toml`; `[workspace.lints.rust] warnings = "deny"`; Clippy `mod_module_files = "deny"`.
- New tools: `just`, `ast-grep`.
- ENGINEERING.md and ARCHITECTURE.md rewritten to this design; AGENTS.md names `just check`.

## 8. Limits (no tool covers them; not filled with custom code)

1. Non-lint warnings (for example an unused manifest key) do not fail the build; no Cargo setting turns them into
   errors.
2. The machine is partly trusted: the justfile clears the known environment overrides, but global Cargo configuration
   (`~/.cargo/config.toml`, parent directories) and tool binaries are not checked. A clean environment is CI's job, an
   open owner decision (PLAN.md).
3. Code that an external macro builds from its input is not seen by ast-grep (our own `macro_rules!` are forbidden).
4. Manifest edits are review: an explicit `[[example]]`, `[[bench]]`, `build = "x.rs"`, or a target `path` to a
   non-`.rs` file is not checked by any configured tool.
5. Tool versions: `just setup` installs exact versions; `just` (`minimum-version`) and nextest (`nextest-version`)
   refuse older versions; cargo-llvm-cov, cargo-mutants, cargo-deny, typos and ast-grep do not check their own
   version.
6. Hooks are not an absolute barrier: Claude Code ends the turn after 8 consecutive Stop-hook continuations and discards
   a hook that times out; in Codex a `continue: false` from another hook takes precedence.
7. Cost: every turn end runs the whole check, including a full mutation run; revisited with the enforcement-point
   decision (PLAN.md).
8. Review rules stay review: typed errors (R10), domain newtypes (R11), ARCHITECTURE.md (R23), I/O offered by a
   dependency of the engine, panics inside called functions.

## 9. Corrections to v1

| v1 claim | Fact |
|---|---|
| a package named `core` builds with derives | only with built-in derives; thiserror and clap derives fail |
| `[build] warnings = "deny"` | works on 1.100.0 but breaks every mutant build with `cap_lints`; replaced by the lints table |
| `cap_lints = true` turns lints off | cargo-mutants passes `--cap-lints=warn` (source `src/cargo.rs`) |
| comment rule covers documentation | `#[doc = …]` attributes passed; new rule |
| macro token-tree regex for `extern crate` | bypassed by a marker comment between the words, false positive on a string; replaced by forbidding `macro_rules!` |
| test-module rule | missed `r#tests`, inline test modules, `#[test]` elsewhere, `cfg(not(test))`; flagged `#[cfg(test)] #[allow(..)] mod tests;`; rewritten |
| `--fail-under-file-lines 90` is ≥ 90% | it is > 90% per file |
| ast-grep scan of `.` | read `target/` and skipped symlinks; now `crates/` with `--follow` |
| `autolib` not set | set |
| `${CLAUDE_PROJECT_DIR:?}` exits 2 | exits 127 in bash |
| several experiments "tested with Rust 1.100.0" | they ran on the scratch directory's default 1.91.1; re-run on 1.100.0 |

## 10. For the owner to decide

1. Library name `engine` (`core` is not possible; any name outside `core`, `std`, `alloc`, `proc_macro`, `test`).
2. The engine is `no_std` outside tests. Cost: phase 1 parses YAML frontmatter; whether a `no_std` YAML parser exists
   is not yet verified; if none, the frontmatter parser is written inside the engine.
3. No build scripts, examples or benches until a rule admits one.
4. Unit tests in `<module>/tests.rs`; no inline test modules.
5. Coverage: total ≥ 90% and each file > 90%.
6. A full mutation run at every turn end; no cache.
7. `just` and `ast-grep` as tools.
8. No `macro_rules!` and no documentation attributes in our code.
9. Command names (`crates/cli/src/command/`).
