# Repository structure and mechanical checks: design v8, final proposal (2026-11-14)

Scope, as set by the owner on 2026-11-14: the repository and crate structure; the checks done by configured features of
established tools; one ast-grep rule for the owner's comment decision. Rules that only stop an author from deliberately
evading a check are out of scope: the evasions found in reviews of v3-v7 are listed in section 8 and left to review.
v1-v7 and their reviews (`review-*-design-v*.md`) are in this directory; v8 keeps v7's structure (sections 2-4, 6).

Owner requirements: structure first; no `emberdeck-` prefix on crates; unit tests; checks by tools' own features, never
a home-made runner. Fixed owner decisions: Rust; this repository; every decidable check is an error; line coverage floor
90%; no comments in Rust code except `@ed(<uuid>)` markers; first agents Claude Code and Codex.

"Run" = reproduced with Rust 1.100.0 and the pinned tools; "source" = read in the tool's installed source; "docs" = the
tool's documentation.

## 1. Principle

Every check is a configured feature of an established tool, configured in that tool's own file; standard rustc and
Clippy lints come first. The `justfile` only lists the commands. ast-grep is used once, for the comment decision, which no
rustc or Clippy lint expresses (the Rust ecosystem encourages comments; checked against the Clippy 1.100.0 lint list,
`tools.md`).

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
├── clippy.toml             test exceptions (allow-unwrap-in-tests, ...), disallowed-macros
├── deny.toml               cargo-deny
├── _typos.toml             typos
├── sgconfig.yml            ast-grep: rule directory `lints/`, test directory `lint-tests/`
├── lints/comment.yml       ast-grep rule: comments only as `@ed(<uuid>)` markers
├── lint-tests/comment-test.yml  its valid and invalid cases (15)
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
| Integration, engine | `crates/engine/tests/it/`; `main.rs` only declares `#[cfg(test)] mod <name>;` per module (Clippy `tests_outside_test_module` rejects `mod <name>;` without it and a `#[test]` at the root of `main.rs`, run) | the public API over fixtures, per phase |
| Integration, cli | `crates/cli/tests/it/`, same `main.rs` rule | the real binary: arguments, output, exit status |
| Property | proptest, in unit tests | parser and fingerprint invariants |
| Snapshot | insta, cli integration tests | machine-readable output |
| Mutation | cargo-mutants, whole workspace | tests fail when code changes |

Unit tests go in `tests.rs` because tests in the same file count as covered production lines (run: 3 production lines
reported as 8 with inline tests, 3 with `tests.rs`); cargo-llvm-cov leaves `tests.rs`, `*_tests.rs`, `*-tests.rs` and
`tests/`, `examples/`, `benches/` directories out of its report by default (source, `src/report.rs:943-947`).
cargo-mutants skips items under `#[cfg(test)]` and test attributes (source, `src/visit.rs:859-900`), so test code is
neither measured nor mutated. matklad, "Delete Cargo
Integration Tests" (2021-02-27), recommends one integration crate when integration tests are used, and for internal
libraries tests inside `src/`; this design uses unit tests for internals and one integration binary for the public
surface and the phase acceptance tests.

## 5. Checks

| Rule | Tool and configuration | Evidence |
|---|---|---|
| Toolchain | `rust-toolchain.toml` | in use |
| Formatting | rustfmt `rustfmt.toml`; `cargo fmt --all --check` | in use |
| Rust and Clippy lints | `[workspace.lints]` (current R6 set), `clippy.toml` | in use |
| Every warning is an error | `[workspace.lints.rust] warnings = "deny"` | run: an unused variable fails; under cargo-mutants' `--cap-lints=warn` it builds (Cargo's `build.warnings = "deny"` would fail those mutant builds, run) |
| Lint exceptions only as `#[expect(lint, reason = "…")]` | Clippy `allow_attributes = "deny"`, `allow_attributes_without_reason = "deny"` | docs; `allow_attributes` with thiserror and clap derives builds clean (run) |
| Test code only in test modules; no code excluded from test builds | Clippy `tests_outside_test_module = "deny"`, `cfg_not_test = "deny"` | run: a renamed `#[test]` outside a `#[cfg(test)]` module and `#[cfg(not(any(test)))]` both fail; in `tests/it/` the lint requires `#[cfg(test)] mod <name>;` (section 4; Codex, Fable) |
| Same code in test and production builds | `disallowed-macros = ["core::cfg", "std::cfg"]` in `clippy.toml` (Clippy `disallowed_macros` is in the `style` group, already `deny`) | run: `cfg!(test)` fails. It rejects every `cfg!`, whatever the predicate, and the macros that expand to it: `debug_assert!`, `debug_assert_eq!`, `debug_assert_ne!` (Fable, run) |
| No `mod.rs` | Clippy `mod_module_files = "deny"` | run |
| Manifest hygiene | `[workspace.lints.cargo]` (current set) | in use |
| Only declared targets; no build scripts | Cargo `autolib`/`autobins`/`autoexamples`/`autotests`/`autobenches = false`, `build = false`, explicit `[lib]`/`[[bin]]`/`[[test]]` | run (`build = false`); docs |
| Comments only as `// @ed(<uuid>)` or `/* @ed(<uuid>) */` (lowercase UUIDv4); no doc comments | ast-grep `lints/comment.yml`; its cases checked by `ast-grep test` | run in v7: the rule's 15 cases pass, including a comment hidden after a shebang with an open quote |
| Tests | cargo-nextest; `.config/nextest.toml` `nextest-version = { required = "0.9.151" }` | docs |
| Every check has fixtures | product test `crates/engine/tests/it/registry.rs` | design |
| Coverage | `cargo llvm-cov nextest --fail-under-lines 90 --fail-under-file-lines 90`: total ≥ 90%, each file > 90% (source `src/report.rs:83-89`, `src/json.rs:207-211`) | run |
| Snapshots not updated by a check | `INSTA_UPDATE=no` on the test command | docs |
| No missed mutants | cargo-mutants `.cargo/mutants.toml`: `test_tool = "nextest"`, `all_features = true`, `cap_lints = true`; full run | source |
| Dependencies | cargo-deny `deny.toml` with `[bans] allow-wildcard-paths = true`; `cargo deny --locked check --deny warnings` | run (Fable): without that key, `wildcards = "deny"` rejects the `cli` → `engine` path dependency ("found 1 wildcard dependency"); with it, `bans ok` (it applies to `publish = false` crates) |
| Spelling | typos `_typos.toml`: ignore settings off; `extend-exclude` `.git/`, `research/`, `target/`, `mutants.out*` | run |
| One command | `just check`; `set minimum-version := '1.59.0'` | run |

`lints/comment.yml`:

```yaml
id: comment
language: rust
severity: error
message: Only an @ed(<uuid>) marker comment is allowed.
rule:
  any:
    - kind: line_comment
      not:
        regex: '^// @ed\([0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}\)\r?\n?$'
    - kind: block_comment
      not:
        regex: '^/\* @ed\([0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}\) \*/$'
```

`justfile`:

```
set minimum-version := '1.59.0'
set shell := ["bash", "-euo", "pipefail", "-c"]

check:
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

ast-grep scans `crates/` with ignore files off, so git-ignored Rust files are read; fixtures under `tests/fixtures/` are
data and excluded.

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
- New: `justfile`, `sgconfig.yml`, `lints/comment.yml`, `lint-tests/comment-test.yml`, `.cargo/mutants.toml`,
  `.config/nextest.toml`; `[workspace.lints.rust] warnings = "deny"`; Clippy `allow_attributes`,
  `allow_attributes_without_reason`, `tests_outside_test_module`, `cfg_not_test`, `mod_module_files` at `deny`;
  `disallowed-macros` in `clippy.toml`; `allow-wildcard-paths = true` in `deny.toml`; `_typos.toml` gains the six
  ignore keys set to `false`; `.claude/settings.json` and `.codex/hooks.json` run `just check`.
- `cli` uses `#[command(name = "emberdeck")]`: clap's derive takes the command name from the package name `cli`
  otherwise.
- New tools: `just`, `ast-grep`.
- ENGINEERING.md and ARCHITECTURE.md rewritten to this design; AGENTS.md names `just check`.

## 8. Limits: left to review

No configured tool rejects the following. Each was found in the v3-v7 reviews (reproduction in the review files) and
is checked by review, not by a rule:

1. Lint levels changed in source: `#![allow(warnings)]` (silences `allow_attributes` too), `#[warn(warnings)]` on an
   item, a lint group in `#[expect]`, `#[expect]` on a module.
2. Code that rustfmt or Clippy skip: `#[rustfmt::skip]`, `#[automatically_derived]` on a hand-written `impl`,
   `clippy::` tool attributes.
3. Code compiled differently for tests: `#[cfg(test)]` on items other than test modules, `cfg_attr`, `core::cfg_select!`
   (`disallowed_macros` does not see it, run).
4. Code outside the scanned files: `include!` (`disallowed_macros` does not see it, run), `#[path]`, symbolic links,
   target paths in manifests.
5. Coverage and mutation exemptions: inline `#[cfg(test)] mod tests { … }` (its lines count as covered), `#[mutants::skip]`
   with the `mutants` crate, code inside `cfg_select!` (no mutants).
6. Comment-rule gaps: `#[doc = "…"]` attributes, ast-grep's own `// ast-grep-ignore` suppression comment, Rust files
   ast-grep cannot parse.
7. The engine's `no_std` attribute being removed (then `std` is reachable).
8. The machine: environment variables (`RUSTFLAGS`, `LLVM_COV_FLAGS`, …), global Cargo configuration, tool binaries.
9. Non-lint warnings (an unused manifest key) do not fail the build.
10. Tool versions: `just setup` installs exact versions; only nextest (`nextest-version`) and just (`minimum-version`)
    check theirs at run time; the first `just` is installed by hand.
11. Hooks: Claude Code ends a turn after 8 consecutive Stop-hook continuations and drops a timed-out hook; a Codex
    `continue: false` from another hook takes precedence.
12. Review rules: typed errors (R10), domain newtypes (R11), ARCHITECTURE.md (R23), I/O offered by a dependency of the
    engine, panics inside called functions.

## 9. Changes from v7

v8 removes the 18 ast-grep rules and two shell lines that only blocked deliberate evasion (scope above), keeps the
comment rule, and adds the standard Clippy lints that cover part of the same ground (`tests_outside_test_module`,
`cfg_not_test`, `disallowed_macros` for `cfg!`). The evasions those rules handled are section 8.

## 10. For the owner to decide

1. Library name `engine` (not `core` or `std`).
2. The engine is `no_std` outside tests. It keeps `std` out of the engine's own code only; dependencies may use `std`
   (Fable, run: a `std` crate links into the `no_std` engine), so any YAML or hashing crate can be used, and what a
   dependency does is review (section 8, item 12).
3. No build scripts, examples or benches until a rule admits one.
4. Unit tests in `<module>/tests.rs`.
5. Coverage: total ≥ 90% and each file > 90%.
6. A full mutation run at every turn end; no cache.
7. `just` and `ast-grep` as tools.
8. Lint exceptions only as `#[expect(lint, reason = "…")]`.
9. Command names (`crates/cli/src/command/`).
