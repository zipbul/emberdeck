# Review of emberdeck's OKF v0.2 support (Fable, 2026-11-15)

**Verdict: ready after listed fixes.** One high (wrong findings on ordinary bodies), five medium, six low. The gate reproduces on a copy: `just check` exits 0, 160 tests, 223 of 223 viable mutants caught (the brief says 224). All 11 concept, index and log examples in SPEC.md pass except the v0.1 form in Appendix A, which yields the two `okf-legacy` findings.

Work copy: `/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/809f6dcb-2e1a-4a30-8c65-e046445a93dd/scratchpad/fable-okf-work/` (`repo`, `cases`, `spec`). The repository was not modified.

## Findings

### High

**H1. The "footnote has no definition" check fires on any `[^…]` text: code blocks, prose and escaped brackets.**
- Evidence (each a concept with valid frontmatter, exit 1):
  - a fenced block `SELECT REGEXP_REPLACE(x, "[^0-9]", "")`: `the footnote `[^0-9]` has no definition, so Markdown reads it as plain text (OKF §5.1)`;
  - an indented block `[^abc]`: the same for `[^abc]`;
  - prose `Matches [^a-z] characters`: the same for `[^a-z]`;
  - `Literal \[^note] text.`: the same for `[^note]`.
- Cause: `Walker::end_text` (`src/markdown.rs:161-177`) splits every `Event::Text` on `[^`; pulldown-cmark delivers code-block content as `Text`, and escapes are already resolved.
- An Attested Computation holds its SQL in the body (§10.3), so a regular expression there is ordinary.
- The message cites OKF §5.1, but the spec says nothing about undefined footnotes.
- No test pins it: skipping `Text` inside a code block leaves 160 tests passing.
- Fix: do not scan text inside `Block::Code`; test the source byte before `[` for a backslash; label what remains as emberdeck's reading, or drop the check.

### Medium

**M1. The datetime grammar is RFC 3339, not "ISO 8601 … with an explicit UTC offset" (§5), and it disagrees with the reference parser in both directions.**
- Rejected, though ISO 8601 and accepted by the reference's `datetime.fromisoformat` (`document.py:142`): `2026-09-23T00:00Z`, `…T00:00:00+0000`, `…T00:00:00+00`, `20260923T000000Z`.
- Accepted, though the reference rejects them: lowercase `2026-09-23t00:00:00z` (`document.py:139` requires `"T"`), and second `60`.
- The message says "(OKF §5)" with no strict label.
- Fix: accept the ISO 8601 extended and basic forms with an offset, or keep the profile and label it "emberdeck reads OKF §5 strictly"; decide lowercase the same way.

**M2. Readings stricter than the text that carry an OKF label, not the strict label.**

| Finding | Label now | Text |
|---|---|---|
| `timestamp` present; `# Citations` heading present | "(OKF §13.1)" | §13.1 only says consumers "MAY fall back" and "MAY still parse"; §11: MUST NOT reject for "Unknown additional frontmatter keys" |
| `title: 2024`, `description:` (null) "is not a string" | "(OKF §4.1)" | §4.1 gives no type for them; the reference reads `str(fm.get("title") or child.stem)` (`index.py`), so a number is accepted and null is absent |
| `okf_version: 0.2` unquoted | "(OKF §12)" | §12 shows `"0.2"` in an example only |
| log: a second non-date heading; "only the first heading may be a title" | "(OKF §9)" | §9 never mentions a title |
| log: an entry with a nested list | "(OKF §9)" | "a flat list of date-grouped entries" describes the log, not an entry; the same case in an index is labelled strict |
| YAML nested deeper than 64 levels | "(OKF §4, §11)" | an emberdeck limit; such YAML is parseable |

Fix: relabel each as "emberdeck reads OKF §N strictly". No rule in the code is labelled strict that the text states.

**M3. Parts of the specification are not supported, against the owner's first priority.**
- §5.3 trust tiers ("Consumers derive a trust tier from `verified`") and §5.5 staleness ("stale when `now >= stale_after`"): no code; the reference has `trust_tier` and `is_stale`.
- §13.1 fallback: `timestamp` is reported, its value is not kept.
- §8 "Entries SHOULD include the description from the linked concept's frontmatter": decidable within a bundle, not checked.
- §6 links, §2 concept IDs, index entries, log entries and `okf_version` have no model.
- The model that exists cannot be used: `Concept` and its parts are `pub`, but the only constructor is `pub(crate) fn parse`, and `okf::problems` discards its result (`concept::parse(text).1`, `src/okf.rs:54`). Only tests read it. This is ENGINEERING.md Limit 8.
- Correctly not checked: §5.1 says `author` is "in the actor convention (§7)", but the spec's own examples use `team:ga4-docs` and `team:finance-fpa`.
- Fix: expose `pub fn parse`, or stop exporting the types; add the tier and staleness functions (staleness with the instant as an argument) and the description check, or record them as out of phase 1.

**M4. A missing or empty `type` hides every other finding in the file.**
- Evidence: frontmatter with `title: 5`, `status: bogus`, `stale_after: tomorrow`, `timestamp: x`, plus an unmatched footnote and `# Citations`, gives 1 finding without `type` and 6 with it.
- Cause: `Decoder::concept` returns at `root.zip(self.kind(root))?` (`src/okf/concept.rs:160`), and `body` runs only when a concept exists.
- Fix: decode the remaining fields and the body regardless; return `None` for the concept only.

**M5. Behaviours the tests do not pin** (manual mutations, 160 tests still pass).
- Footnote scanning inside code blocks (H1).
- The depth bound: `MAX_DEPTH` 64 → 1000.
- `timestamp` reported when `generated` is also present: restricting it to "`generated` absent" passes.
- Fix: one test each.

### Low

**L1. An indented `---` closes the frontmatter.** `description: |` followed by `  line`, `  ---`, `  more` exits 0 with the description cut at `line` and the rest moved to the body. The reference does the same (`lines[i].strip()`, `document.py:63`), so this matches where the spec is silent; YAML reads that line as scalar content. Fix, if wanted: compare with `trim_end`.

**L2. Empty strings satisfy "required" and "path".** `computation: ""` with no body passes; `sources[].resource: ""` passes. `type` and `runtime` are checked for emptiness, these are not.

**L3. `log.md`: "first heading" is implemented as "first block".** `Intro\n\n# Log\n## 2026-05-22\n* x` reports the paragraph and also "`# Log` is not an ISO 8601 date; only the first heading may be a title", although it is the first heading (`position == 0`, `src/okf/log.rs:37`).

**L4. Section citations come from two mechanisms and disagree.** `section(check)` supplies some, literals supply others: a bad `status` says "(OKF §5.4, §5.5)", a bad datetime under any family says "(OKF §5)", invalid YAML says "(OKF §4, §11)" in a concept and "(OKF §4)" in an index, non-UTF-8 index and log files cite §4 (concepts). Fix: pass the section with each message, one way.

**L5. Duplicated and parallel code.**
- Two finding builders: `Problems` (index, log) and `Decoder::report/at/reject` (concept).
- "the frontmatter has no closing `---` line" is written three times, the YAML error message twice, the strict label as a constant in two modules and as literals in `concept.rs`.
- `optional(root, "", "title", …)` passes an empty string as "no parent" twelve times; the `text` closure is redefined four times.
- `frontmatter::parse` maps the YAML error twice (depth scan, then load).
- `markdown::Walker` carries index-only state (`starts_with_link`, `nested`) and the footnote heuristic beside block building.

**L6. A UTF-8 BOM before `---` is "no frontmatter"**; the message does not name the BOM. The reference also treats it as no frontmatter.

## Q1. Statements of SPEC.md against the code

| § | Statement | Code |
|---|---|---|
| 3.1 | `index.md`, `log.md` reserved at any level; other `.md` are concepts | correct |
| 4 | UTF-8; frontmatter delimited by `---` lines at the start | correct (L1, L6) |
| 4.1 | `type` REQUIRED, a short string | correct |
| 4.1 | `title`, `description`, `resource` | parsed; type check stricter than text (M2) |
| 4.1 | `tags`: a YAML list of short strings | correct |
| 4.1 | unknown keys MUST NOT be rejected | correct (run) |
| 4.2 | body is free; conventional headings | not checked, correctly |
| 5 | timestamps: ISO 8601 with explicit UTC offset | too strict and too loose (M1) |
| 5.1 | `sources[].resource` REQUIRED; `id`, `title` optional | correct (L2) |
| 5.1 | `author`, `usage_count`, `last_modified`; `usage_window` shared and per entry | parsed; `usage_count` must be a non-negative integer |
| 5.1 | footnote label is a `sources[].id` | strict, labelled; H1 |
| 5.2 | `generated.by` REQUIRED; `generated.at` | correct |
| 5.2 | `verified` list of `{by, at}`; bare mapping = one element | correct |
| 5.3 | trust tiers | missing (M3) |
| 5.4 | `status` draft, stable, deprecated; absent ⇒ stable | correct |
| 5.5 | `stale_after`; stale when `now >= stale_after` | parsed; comparison missing (M3) |
| 6.1 | broken links MUST be tolerated | correct (links not read) |
| 6.2 | path-valued fields | strings only (L2) |
| 7 | actor forms for `generated.by`, `verified[].by` | correct |
| 8 | no frontmatter except root `okf_version`; one or more sections | correct; extras strict and labelled |
| 8 | entries SHOULD include the description | missing (M3) |
| 9 | date headings MUST be `YYYY-MM-DD`; newest first | correct; M2, L3 |
| 10.2 | `runtime` REQUIRED; `parameters` `{name, type, required}`; `computation`, `executor`, `attester` | correct |
| 10.3 | one code block under `# Computation`, or `computation` and no fence | correct; indented blocks accepted, as the spec's own examples use them |
| 11 | conformance 1–3; consumer MUST NOTs | correct |
| 12 | `okf_version: "0.2"` in the root index only | correct; M2 |
| 13.1 | `timestamp`, `# Citations` superseded | reported, mislabelled (M2); fallback missing (M3) |
| App. A | worked example | v0.2 files pass |

## Limits (out of scope)

- YAML merge keys (`<<: *base`) are not resolved.
- `window.from` later than `window.to` passes; the spec states no order.
- `type: "Attested Computation "` with a trailing space is not treated as that type.

## Verified, no defect

- 40 concept inputs, 18 computation inputs and 17 index and log inputs run; results other than those above match the text.
- The earlier stack overflow is gone: 100,000 nested sequences give a finding ("nested deeper than 64 levels"), exit 1.
- A second list under the same log date and level-1 date headings are now accepted.
- The reference generator's index shape (`# Type`, `* [title](link) - desc`, `sub/index.md` links) passes.
- `usage_count` rejects a string, a float and a negative number; `parameters[].required` rejects `"yes"` and bare `yes`.
- Sorting, symbolic links, non-UTF-8 paths, the closed pipe and `.MD` are now pinned (`src/tests.rs`, `tests/filesystem.rs`, `tests/check.rs`); removing `findings.sort()` fails a test.
- proptest is present for `text` and `markdown`, and `is_datetime` is tested against its grammar.
