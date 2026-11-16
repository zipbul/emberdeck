# Second review of emberdeck's OKF v0.2 support (Fable, 2026-11-16)

**Verdict: ready after listed fixes.** Of the 24 first-round findings, 18 are fixed, 5 partly, 1 not. The redesign adds one high defect (the new index-description check gives wrong findings), two medium and four low. The gate reproduces on a copy: `just check` exits 0, 231 tests, 342 of 342 viable mutants caught (the brief says 341).

Work copy: `/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/809f6dcb-2e1a-4a30-8c65-e046445a93dd/scratchpad/fable-okf2-work/` (`repo`, `cases`). The repository was not modified. Model values were read through `okf::read` with a temporary test in the copy.

## First-round findings

| Id | Finding | Now | Evidence |
|---|---|---|---|
| Fable H1, Codex H1 | `[^…]` in code, escapes, entities reported as footnotes | fixed | fenced and indented code, `\[^note]`, `&#91;^example]`: exit 0. Prose `Matches [^a-z] characters` is still a finding, now labelled strict |
| Fable M1, Codex H2 | datetime grammar narrower than ISO 8601 | partly | accepted now: `T00:00Z`, `+00`, basic `20260923T000000Z`, `,5` fraction, week and ordinal dates; lowercase `t`/`z` and `10:00:60` rejected. Still rejected: `2026-09-23T00:00:00+0000` and `2026-09-23T000000Z` (new L1) |
| Fable M2, Codex M1 | strict readings with an OKF label | fixed | legacy, non-string `title`, unquoted `okf_version`, log title, nested log list, depth limit all say "emberdeck reads OKF §N strictly"; `# Citations` over prose: exit 0 |
| Fable M3, Codex H4 | spec parts unsupported; model unreachable | partly | `okf::read` is public; `trust_tier`, `is_stale`, links with targets, index and log models, inline computation text exist and return correct values. The `timestamp` fallback cannot be reached (new M1) |
| Fable M4, Codex L1 | missing `type` hides other findings | fixed | 5 findings without `type` on the round-1 input |
| Fable M5 | unpinned behaviours | fixed | re-scanning code blocks and `MAX_DEPTH` 1000 each fail tests |
| Fable L1 | indented `---` closes the frontmatter | fixed | description reads `"line\n---\nmore\n"`, body `"body\n"` |
| Fable L2 | empty `computation` and `resource` pass | fixed | "`computation` is empty", "`sources[0].resource` is empty" |
| Fable L3 | log "first heading" was "first block" | fixed | one finding, for the paragraph only |
| Fable L4 | section citations disagree | partly | one mechanism now (`okf`, `strictly`, `Family`); a non-UTF-8 `log.md` or `index.md` still cites "(OKF §4)" |
| Fable L5 | parallel builders, repeated messages | fixed | one `Report`; messages built once (remaining duplication: new L4) |
| Fable L6 | BOM not named | fixed | "a byte order mark comes before the opening `---` line" |
| Codex H3 | only the first `# Computation` section checked | fixed | two sections with code: finding; file plus later inline code: finding on line 12 |
| Codex M2 | index description never checked | partly | checked now, but wrongly (new H1) |
| Codex M3 | `{}` root frontmatter passes | fixed | finding on line 1 |
| Codex M4 | `author` unchecked | fixed | `nonsense` and `team:` rejected, strict label; `team:x`, `human:a`, `a/b` pass |
| Codex M5 | `usage_count` above i64 rejected with a false message | partly | still rejected; the message now names "emberdeck's limit" but cites "(OKF §5.1)" |
| Codex L2 | date-shaped first heading; contracts; windows | fixed | `## 2026-02-30` alone: finding; duplicate parameter, `executor: {}`, `attester: {}`, backwards window: strict findings |

Not fixed: none outright except the citation in Fable L4's non-UTF-8 case.

## New findings

### High

**H1. The index-description check compares rendered Markdown with the raw YAML string and reports correct entries.**
- Evidence (`okf::read`, each entry repeats the concept's description):
  - `description: >` followed by `One row per order.` and the entry `* [A](a.md) - One row per order.`: finding. The folded scalar's value ends in a newline.
  - description ``Rows of the `orders` table, see *notes* & A_B [x].`` with the same text in the entry: finding. The entry's text has lost the backticks and asterisks.
  - a description wrapped onto a second line of the entry: finding. The soft break is dropped, so the text reads "customerorder".
- The reference generator writes the description verbatim (`index.py`: `f"* [{title}]({link}){suffix}"`), so its own output fails the second case.
- The message cites "(OKF §8)"; substring equality is emberdeck's rule, not the spec's.
- Unpinned: replacing `contains` with `==` leaves 231 tests passing.
- Cause: `Item.text` joins `Text` and `Code` events only (`src/markdown.rs:200-213`); `entry` compares it to the YAML value (`src/okf/index.rs:247-248`).
- Fix: compare after normalising both sides (trim, collapse whitespace), take the entry text from the source range rather than from events, and label the comparison rule strict.

### Medium

**M1. A document with any finding is left out of the `Bundle`, including findings that are only emberdeck's strict readings.**
- Evidence: `timestamp: '2026-05-28T22:53:05+00:00'` (Appendix A's v0.1 form) gives the strict legacy finding and no concept. `Concept.timestamp` and the fallback branch of `last_changed()` can therefore never hold a value through `read`. A test pins this: `appendix_a_v0_1_form_gives_the_two_legacy_findings_and_no_concept`.
- §13.1: "A v0.1 bundle is consumable by a v0.2 consumer under the fallbacks noted here." §11: consumers "SHOULD treat all other constraints as soft guidance."
- Side effect: the description check silently skips entries that link to a concept with an unrelated finding (`title: 5` in `a.md`; the entry "something else" then passes).
- This puts priority 2 (strict readings) above priority 1 (complete OKF support).
- Fix: withhold a document from the bundle only for findings with an OKF label; keep it when every finding is strict. Or remove `timestamp` and `last_changed`'s fallback as dead.

**M2. `Decoder::citations` is quadratic in the number of body blocks.**
- Evidence: 200,000 paragraphs (1.2 MB) take 11.1 s; 100,000 `## h` + paragraph pairs take 8.9 s; the same with `# h` takes 0.06 s.
- Cause: `section(blocks, start).any(…)` is evaluated for every block before `is_titled` (`src/okf/concept.rs:645-647`).
- Fix: test `is_titled(block, "Citations")` first. Run on the copy: 11.1 s → 0.05 s, 231 tests pass.

### Low

**L1. Two datetime forms the reference accepts are still rejected, with an OKF label.** `2026-09-23T00:00:00+0000` and `2026-09-23T000000Z` mix extended and basic notation. Inference: ISO 8601 does not allow the mix, so the label may be right; Codex H2 listed the first as accepted by the reference's `fromisoformat`. Fix: accept them, or note the divergence from the reference.

**L2. Model text loses line breaks.** A log entry wrapped over two lines is stored as "…table reference forCustomer Metrics and x." (`Dated.entries`). The same applies to `Entry.description`, `Section.heading`, `Log.title` and `Link.text`. Fix: add a space for `SoftBreak` and `HardBreak` in `Walker`.

**L3. Three labels remain inexact.**
- `usage_count` above 9223372036854775807: "emberdeck's limit" in the text, "(OKF §5.1)" as the citation.
- "`executor.resource` is empty (OKF §10.2)" while its absence is "(emberdeck reads OKF §10.2 strictly)".
- Non-UTF-8 `index.md` and `log.md` cite §4, which is about concepts.

**L4. Remaining duplication.**
- `concept::parse`, `index::parse` and `log::parse` are the same three-line wrapper that drops the model when problems exist; M1's rule belongs in one place.
- `markdown::Link` to `okf::Link` conversion is written twice (`concept.rs:323-331`, `index.rs:260-265`); one constructor taking the file path would do.
- Datetimes are kept as strings and re-parsed by `Instant::parse` on each use (`is_stale`, the window order check).
- `timestamp` is read by a closure that reports and then calls `string`, which can report again.

## Limits (out of scope)

- `\\[^x]` (an escaped backslash before a real `[^x]`) is treated as escaped and not reported.
- `[^x]` inside an HTML block is not reported; inside inline HTML's surrounding text it is.
- Link targets are not percent-decoded: `my%20file.md` does not resolve to `my file.md`.
- YAML merge keys are not resolved.

## Verified, no defect

- All SPEC.md examples and both reports' reproductions were run; results are in the table.
- `Instant`: `2026-W39-3`, `2026-266` and `2026-09-23` denote the same day; `stale_after` equal to `now` is stale; `02:00:00+02:00` equals `00:00:00Z`; one nanosecond later is not stale; `23:59:60Z` is accepted and `10:00:60Z` is not.
- `trust_tier`: no `verified` and `verified: []` give `Unverified`.
- Links: `/tables/customers.md`, `./other.md#frag`, `../x.md` resolve from `t/a.md`; `../../y.md`, URLs and autolinks have no target; reference-style links resolve.
- Inline computation: the model holds `Inline("SELECT 1\n")`; the body is kept verbatim.
- Index: wrong and missing descriptions are reported with the right line; directory links and unknown targets are not; a loose list and a second link in an entry are accepted.
- Undefined-footnote lines are right inside a multi-line paragraph, a heading and a list item.
- Keeping concepts that have findings fails two tests, so the M1 behaviour is deliberate, not accidental.
