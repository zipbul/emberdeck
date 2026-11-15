# Fable review of `design-v6.md` (sixth round)

Reviewer: Claude Fable 5.1, 2026-11-14. Rules: `lints-prototype/` (18 rules; `ast-grep test --skip-snapshot-tests`:
18 passed). Rust probes on 1.100.0 (`rust-toolchain.toml` pinned; `scratchpad/fable-ws3/`, `fable-ws4/`). ast-grep
0.51.2 probes over a copy of the rules with the v6 command line: `scratchpad/fable-sg6/` (`fable-sg6.sh`). Nothing in
the repository was written or run. Judgements are marked (inference).

## Verdict

Not final, by one defect that is new to this round and bigger than the two it fixes: **ast-grep's own suppression
comment switches off every rule for a line, including the rule that forbids comments.** Reproduced:

```
#[rustfmt::skip] // ast-grep-ignore
fn   a( ) {}
```

gives no finding from any of the 18 rules (`tool-escape-attribute` and `comment` both silent); so do
`//ast-grep-ignore`, `// ast-grep-ignore extra words` and `/* ast-grep-ignore */` on the same line. `// ast-grep-ignore:
comment` suppresses only the named rule (the tool-escape finding stays). A suppression comment on its own line is
flagged by `comment` and suppresses the next line. `ast-grep scan --help` has no option to disable suppression comments
(checked: the only "suppress"/"ignore" options concern ignore files and output). With this one trailing comment an
agent can place `#[rustfmt::skip]`, `#[automatically_derived]`, `#[allow(…)]`, `#[cfg(…)]`, `include!`, a raw
identifier or anything else on that line and pass `just check`.

Minimal change: one more POSIX line in the justfile beside the `find` line, same shape, same justification
(section 1 "no tool in use offers that check"):

```
hits="$(grep -rn "ast-grep-ignore" crates || true)"; if [ -n "$hits" ]; then echo "ast-grep suppression comments:" >&2; echo "$hits" >&2; exit 1; fi
```

Run on the probe tree: lists the three lines, exit 1; `ast-grep` recognises the token only in lower case (an upper-case
variant was flagged normally), so a fixed string suffices. Add the case to section 5, limit 3 or a new limit ("ast-grep
honours `ast-grep-ignore` comments; a `grep` line rejects the token"), and owner decision 10.8. After that the design is
final (inference).

## 1. The v5 items

| v5 | v6 | Status |
|---|---|---|
| wording: `macro-input-attribute` message "only `#[test]`, in test files" | message and line 191 reworded to what the rule does | fixed |
| wording: line 190 "in test files" | reworded; rustc rejects the allowed names on expressions outside `proptest!` (my v5 run) | fixed |
| preference: `#[expect]` on an `impl` | stated in 10.10 as admitted, narrowing possible | stated |

## 2. New holes

| Input | Result | Severity |
|---|---|---|
| `#[rustfmt::skip] // ast-grep-ignore` (and `//ast-grep-ignore`, `// ast-grep-ignore words`, `/* ast-grep-ignore */`) | no finding from any rule (run) | **defect** (verdict) |
| `#[automatically_derived]`, `#[::core::prelude::v1::automatically_derived]`, `#[std::prelude::rust_2024::automatically_derived]` | flagged by `tool-escape-attribute` (run) | closed |
| `use core::prelude::v1::automatically_derived as derived; #[derived] impl …` | not flagged by any rule, but rustc 1.100.0: `error[E0432]: unresolved import core::prelude::v1::automatically_derived` (run); it is a built-in attribute, not an importable macro, so the rename route does not exist (inference from the error) | none |
| an uninstantiated generic function | counted by cargo-llvm-cov as missed lines (run: `pub fn unused_generic<T: Copy>` lines reported missing, file 10%) | none |
| `#[rustfmt::skip]`, `#![rustfmt::skip]`, `#[rustfmt::skip::macros(x)]`, `#[clippy::msrv]` | `^(::\s*)?(rustfmt|clippy)\s*::` covers all | closed |
| `#[coverage(off)]` | unstable on 1.100.0 (E0658; v3 run) | closed |
| `#[mutants::skip]`, `#[cfg_attr(…, mutants::skip)]`, `mutants` crate | `mutants-attribute`, `cfg-attribute`, `deny.toml` | closed |
| `#[ignore]` on a test in `tests.rs` | skips the test; coverage and mutation then fail closed | none |
| `#[inline]`, `#[cold]`, `#[track_caller]`, `#[non_exhaustive]`, `#[deprecated]` | no effect on any check; `#[deprecated]` plus a use is a warning, so an error | none |
| `#![feature(…)]` | nightly only; `RUSTC_BOOTSTRAP` unexported; a global `[env]` is limit 2 | stated |

Other mechanisms considered and found not reachable from a source file: rustfmt `ignore` and Clippy configuration
(repository files `rustfmt.toml`, `clippy.toml`, reviewed), nextest `default-filter`/`retries` (`.config/nextest.toml`,
reviewed), cargo-mutants `exclude_re`/`examine_globs` (`.cargo/mutants.toml`, reviewed), typos (no inline directive I
know of; inference). Dependency macros remain limit 3.

## 3. False positives on ordinary code

Probe A: clap `#[derive(Parser)]`, `#[command]`, `#[arg]`; thiserror `#[error]`, `#[from]`; `#[must_use]`;
`#[expect(dead_code, reason)]`; `tests.rs` with `#[should_panic(expected = "invalid \"id\"")]` (escaped quotes, the v5
false positive), `proptest!` with `#![proptest_config(…)]` and `#[ignore = "slow"]`. **No finding.** The
`macro-input-attribute` name-based allowlist and the escaped-quote, raw-string and trailing-comma cases are in
`lint-tests/` and pass.

## 4. Claims

| Line | Claim | Result |
|---|---|---|
| 166 | `#[automatically_derived]` makes Clippy pass; `#[rustfmt::skip]` makes `cargo fmt --check` pass | not re-run; consistent with Clippy's and rustfmt's documented handling of these attributes (inference) |
| 171 | 18 rules, 179 cases | 18 passed (run); count not recounted |
| 191-192 | allowlist by name; nested attributes checked; no file scope | verified by the prototype cases and probe A |
| section 9 row 1-2 | as above | consistent |
| `lint-tests/tool-escape-attribute-test.yml` case `#[core::prelude::v1::automatically_derived]` | flagged by the rule, but rustc does not resolve that path (E0432 on the `use` form, run); harmless strictness, not an escape it closes | preference: note it |

## Defects and preferences

Defect: the `ast-grep-ignore` suppression comment (one `grep` line fixes it). Preferences: note the unreal path form in
the tool-escape test; nothing else. Owner decisions (section 10) causing a concrete failure: none.
