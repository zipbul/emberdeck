# emberdeck engineering

The owner's decisions on how emberdeck's Rust code is written and checked, with their sources, and the tools that
enforce them. A proposal becomes a rule here only when the owner decides it; each tool's settings are in its
configuration file, which is the source of truth.

## Owner decisions

| # | Decision | Date | Source |
|---|---|---|---|
| — | Rust; this repository; every decidable check is an error; no comments in Rust code except `@ed(<uuid>)` markers; first agents Claude Code and Codex | by 2026-11-13 | design-v12, section 1 |
| D1 | One package with one `Cargo.toml`; no workspace, no `crates/`, no monorepo | 2026-11-15 | design-v12, section 1 |
| D2 | No `no_std` | 2026-11-15 | design-v12, section 1 |
| D3 | Cargo's defaults for targets; no `auto*` or `build` keys | 2026-11-15 | design-v12, section 1 |
| D4 | Unit tests in `<module>/tests.rs` | 2026-11-15 | design-v12, section 1 |
| D5 | Line coverage: total at least 90%, each file above 90% | 2026-11-14 | design-v12, section 1 |
| D6 | No missed mutants: `cargo mutants --in-diff` over the change in `just check` before a change is done and over each pull request; `cargo mutants` over the whole package weekly | 2026-11-15, changed 2026-11-22 and 2026-11-30 | design-v12, section 1; commit 1663453; research/2026-11-27-tests/record.md, decision 8 |
| D7 | `just` and `ast-grep` as tools | 2026-11-14 | design-v12, section 1 |
| D8 | No lint-level attribute in source; lint levels only in `Cargo.toml` | 2026-11-15 | design-v12, section 1 |
| D9 | Binary `emberdeck` | 2026-11-15 | design-v12, section 1 |
| D10 | As the Rust Book separates a binary project: `src/main.rs` runs the program, `src/lib.rs` holds the logic | 2026-11-15 | design-v12, section 1 |
| D11 | No `ARCHITECTURE.md`; a test that asserts or unwraps returns `()`; test helpers only in `<module>/tests.rs` or `<module>/tests/` | 2026-11-15 | design-v12, section 1 |
| D12 | What a test asserts: the section below | 2026-11-27 | research/2026-11-27-tests/record.md |
| D13 | This file holds the owner's decisions and the tools that enforce them, nothing else | 2026-11-27 | research/2026-11-27-tests/record.md |
| D14 | Bun, not npm, installs and runs the JavaScript tools | 2026-11-30 | the owner, pull request #6 |
| D15 | actionlint checks the workflows; act runs them locally, and instead of `just fast` before each push that changes the CI or build files | 2026-11-30, changed 2026-12-14 | research/2026-11-27-release/record.md, decisions 11, 13 and 16 |
| D16 | This repository checks its bundle with the code under review: `cargo run --locked -- check --strict --bundle docs` in the job `emberdeck` of `.github/workflows/ci.yml`, not with the workflow `emberdeck install` writes; offered that workflow, the answer is no | 2026-12-14 | the owner, 2026-12-14 |

design-v12 is `research/2026-11-13-rust-engineering/design-v12.md`.

## What a test asserts (D12)

1. A test asserts only an observable outcome that the Statement of a requirement it declares with `@ed(<id>)`
   specifies: an exit status, the content of output, the files written or left, the findings reported.
2. It asserts nothing that no requirement specifies: the package version, wording, layout or order a requirement does
   not fix, internal counts, implementation types.
3. Where a requirement fixes a value itself, such as the precedence of versions, the form of a JSON line or a text
   printed unchanged, the test asserts that exact value.
4. Expected values come from the requirement and the input, not from what the code prints today; a snapshot pins an
   output only where a requirement specifies the whole output.
5. A test fails when its requirement's behaviour breaks, and passes when only the version, unspecified wording or the
   structure of the code changes.
6. A mutant that survives is caught by a test of specified behaviour; where no requirement specifies what the code
   does, the code is specified in the documents first or removed. An incidental output is never asserted to catch a
   mutant.

## Tools

| Check | Command | Configuration |
|---|---|---|
| Toolchain | Rust 1.100.0 | `rust-toolchain.toml` |
| Lints | `cargo clippy --all-targets --all-features --locked` | `Cargo.toml` `[lints]`, `clippy.toml` |
| Rules no lint expresses (D8, the comment rule, D11's test modules) | `ast-grep scan`, `ast-grep test` | `sgconfig.yml`, `lints/`, `lint-tests/` |
| Formatting | `cargo fmt --check` | `rustfmt.toml` |
| Spelling | `typos` | `_typos.toml` |
| Tests and coverage (D5) | `cargo llvm-cov nextest --fail-under-lines 90 --fail-under-file-lines 90` | `.config/nextest.toml` |
| Dependencies | `cargo deny --locked check --deny warnings` | `deny.toml` |
| Mutants (D6) | `just mutants <base>` (`cargo mutants --in-diff`), `cargo mutants` | `.cargo/mutants.toml`, `.github/workflows/mutants.yml` |
| Workflows (D15) | `just workflows` (actionlint's Docker image, with shellcheck), `just act-pr` (act, as a pull request) | `.github/actionlint.yaml`, `.actrc`, `.github/act/Dockerfile` |
| Commit messages (D14) | `bun x --bun commitlint`, `typos` | `commitlint.config.mjs`, `package.json`, `bun.lock` |

`just lint`, `just test`, `just fast` and `just check` run them (`justfile`); `just setup` installs the tools at
fixed versions. Each pull request runs `just fast` and the bundle check (D16) in `.github/workflows/ci.yml` and
`just mutants <base>` (`.github/workflows/mutants.yml`), and the ruleset on `main` requires them and the commit
message check.
