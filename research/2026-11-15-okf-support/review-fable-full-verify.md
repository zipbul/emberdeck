# Verification of the fix diff (Fable, 2026-11-16)

**Verdict: ready after listed fixes.** Every finding of both full-review reports is fixed or settled by a recorded owner decision, except one that is partly fixed. The fix diff introduces no blocker, high or medium defect; three low defects are listed below.

- Scope: `fix.diff` only (`review-snap` → `verify-snap`). My copy `verify-fable-work/emberdeck` has sources identical to `verify-snap`. Nothing under `/home/revil/projects/zipbul/emberdeck` or either snapshot was touched.
- Gate on a second copy (`verify-fable-work/gate`): ast-grep, fmt, Clippy pass; 276 tests pass; line coverage 99.51%. Mutants: 447 tested, 390 caught, 57 unviable, 0 missed; `just check` exits 0.
- Differential run: 2,500 random bundles through the old and the new binary. No exit code other than 0 or 1. The only changed findings are the three intended ones: date-shaped invalid log headings now cite "(OKF §9)" (217), a footnote after an even number of backslashes is now reported (2), a code block nested under `# Computation` now counts (1).

"Run" below means `target/release/emberdeck check <dir>` on the stated file, or `okf::read` through a temporary test in my copy.

## 1. Findings of both full-review reports

| Id | Finding | Now | Reproduction run |
|---|---|---|---|
| Fable M1 | partial model after strict findings | fixed | `title: 2024`, `resource: 5`, `description: true` → `"2024"`, `"5"`, `"true"`; `okf_version: 0.20 # c` → `Some("0.20")`; `title:` (null) and `resource: [a]` → `None`; index entry without a link left out; log entries under `## Notes` left out, `## 2026-13-45` is "(OKF §9)" and withholds the log |
| Fable M2 | six checks without fixtures | fixed | `tests/fixtures/checks/<check>/{pass,fail}` exist for all ten; `tests/checks.rs` runs them; snapshot lists one failing finding per check |
| Fable L1 | mixed-notation datetimes | owner decision | `2026-09-23T00:00:00+0000` still one finding, as decided |
| Fable L2 | label differs by field | fixed | `sources[0].title: 5`, `sources[0].id: 7` → "(emberdeck reads OKF §5.1 strictly)"; id `"7"` then joins footnote `[^7]` with no finding |
| Fable L3 | `.inf` reported as a limit | fixed | `usage_count: .inf` → "is not a non-negative integer (OKF §5.1)" |
| Fable L4 | no accessor for latest verification, effective window | fixed | `last_verified()` returns `2026-06-25T23:00:00Z` among three events with mixed offsets; `usage_window_of` returns the entry's window, then the shared one |
| Fable L5 | `//host/x.md` resolved into the bundle | fixed | target `None` |
| Fable L6 | `Log` kept no links | fixed | `LogEntry.links` holds `/tables/c.md` → `tables/c.md` and `./n.md` → `sub/n.md` |
| Fable L7 | pre-push hook undocumented | fixed | ENGINEERING.md "Where `just check` runs" has the `git push` row; Limits 12 names `--no-verify` |
| Fable L8 | directory without `.md` exits 0 | owner decision | deferred |
| Fable L9 | two tests returned early | fixed | `tests/filesystem.rs` now asserts; the `/dev/full` test is `cfg(target_os = "linux")` |
| Fable L10 | no property test for `link`, `index`, `log` | partly | `link/tests.rs` has a `proptest!` block; `index/tests.rs` and `log/tests.rs` have none |
| Fable L11 | small code points | fixed | `Problem::new`, `is_strict()` derived from `Cite`, no per-call `Rule`; a 1,000-character label is not reported, a 999-character one is |
| Codex B1 | 20,000 BOMs overflow the stack | fixed | exit 1, one finding, no abort |
| Codex H1 | fractional hours and minutes, `24:00:00` rejected | fixed | `T14.5Z`, `T14:30.5Z`, `T24:00:00Z` accepted and equal to `14:30:00`, `14:30:30`, next-day midnight; `T24:00:01Z`, `T24:30Z` rejected |
| Codex H2 | distinct instants compared equal | fixed | `…00.0000000001Z` < `…00.0000000002Z`; `23:59:60Z` < next midnight and > `23:59:59.999Z`; `is_stale` false one step before, true at the instant; both reversed windows give the strict finding |
| Codex H3 | encoded and colon paths not resolved | fixed | `a%20b.md` → `t/a b.md`; `%ED%95%9C.md` → `t/한.md`; `./a:b.md` → `t/a:b.md`; index entry `[A](a%20b.md) - wrong` gives the description finding |
| Codex M1 | paragraph boundary lost in list items | fixed | `* [A](a.md) - First` / blank / `  second` with description `First second`: exit 0; item text `"First\n\nsecond"` |
| Codex M2 | nested computation fences invisible | fixed | fence in a block quote: exit 0; fence in a list item with `computation: x.sql`: finding on line 9 |
| Codex M3 | escaped backslash before `[^x]` | fixed | `\\[^x]` reported, `\[^y]` and `\\\[^z]` not |
| Codex M4 | large integer depends on spelling | fixed | `0x8000000000000000`, `9223372036854775808`, `18446744073709551615` accepted; `18446744073709551616` and a 25-digit octal → strict limit finding |
| Codex M5 | property asserted an obsolete invariant | fixed | `concept/tests.rs:46` now requires `problems.iter().all(Problem::is_strict)` for a kept concept |
| Codex L1 | duplicate parameter reported at the wrong entry | fixed | `{}`, `x`, `x` → "`parameters[2].name` repeats", line 7 |
| Codex L2 | six check names unpinned | fixed | `tests/checks.rs` asserts `serde_json::to_value(check) == name(check)` for all ten |
| Codex L3 | alias expansion reported as invalid YAML | fixed | 24 doubling aliases → "expands to more than 100000 YAML nodes … (emberdeck reads OKF §4 strictly)"; a 69-step alias chain → the 64-level finding; 100,001 tags → limit, 90,000 pass |

## 2. Defects introduced by the fix diff

### Low

**N1. The authored text of a non-string scalar includes its anchor and tag.**
- Where: `src/okf/frontmatter.rs:127-143` (`source`, `authored`), used by `src/okf/concept.rs:757-770` (`name`).
- Reproduction (`okf::read`): `---\ntype: X\nresource: &a 5\ndescription: !!int 7\n---\n`.
- Observed: `resource = Some("&a 5")`, `description = Some("!!int 7")`. Expected: `"5"` and `"7"`, or the value left out. The anchor and tag are node properties, not the value, so this stores the value under another form than the decision states.
- A trailing comment is handled correctly (`title: 2024 # year` → `"2024"`), as are CRLF, flow mappings and non-ASCII text before the node.
- Fix: skip leading `&anchor` and `!tag` tokens in `authored`, or return `None` when the source slice starts with `&` or `!`.

**N2. A destination with a bare `%` loses its target.**
- Where: `src/okf/link.rs:45-58` (`decode`); pinned by `link/tests.rs:118` `invalid_percent_encoding_has_no_target`.
- Reproduction (`okf::read`, link in `t/a.md`): `[c](100%.md)`.
- Observed: `target = None`. The old snapshot gave `Some("t/100%.md")`. `50%25.md` resolves to `t/50%.md`.
- Inference: a file named `100%.md` linked the way Markdown writers type it is a local link, and CommonMark does not require percent-encoding; RFC 3986 calls the bare `%` invalid, which is the reading the test pins. Consequence: the index-description check silently skips such an entry.
- Fix: keep a `%` that is not followed by two hex digits as a literal character, or state the RFC reading in the test name and ENGINEERING.md.

**N3. R14's stated enforcement does not hold for a new check.**
- Where: `tests/checks.rs:10-37`; ENGINEERING.md R14 ("an exhaustive `match` over `Check`, one fixture directory per check").
- Reproduction (by reading; inference, not run): add a variant to `Check`. The `match` in `name` fails to compile until an arm is added, but `CHECKS: [Check; 10]` is a hand-written list; once the arm exists, all three tests pass without a fixture directory for the new check.
- Related: the new snapshot holds `path:line check` only, so the message text of the six newly covered checks is still in no snapshot (R15).
- Fix: derive the list from the same exhaustive `match` (for example a `next(check) -> Option<Check>` function walked from the first variant), and put the full JSON lines in the snapshot.

## Verified, no defect

- Strict findings keep the document; OKF findings withhold it; kept values are as authored or absent in every case run (title, description, resource, source id/title/resource, `okf_version`, `usage_count`).
- `Instant` ordering: trailing zeros in a fraction compare equal; `0.5 < 0.50001`; two fractions inside a leap second order correctly; a leap second written with a `+02:00` offset is accepted; `14,25Z` equals `14:15:00Z`.
- Log: a second paragraph in an entry is kept as `"para one\n\npara two"`; entries after a rejected heading are dropped until the next valid date; a top-level code block in a log or an index is still "holds only …".
- Computation: a code block before `# Computation` or under a later `# Examples` does not count.
- Links: `%2e%2e/x.md` climbs one directory; `a%2Fb.md`, `a%00.md` and invalid UTF-8 (`%E9.md`) have no target; `HTTP://x` and `a:b.md` are schemes; `1a:b.md` is a path.
- `sources[1].resource: [a]` stays "(OKF §5.1)"; only scalars are kept as authored.
- No panic or abort in any input run, including the 20,000-BOM file, the alias cases and the differential fuzz.
