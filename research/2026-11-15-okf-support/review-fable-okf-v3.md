# Third review of emberdeck's OKF v0.2 support (Fable, 2026-11-16)

**Verdict: ready after listed fixes.** No blocker, no high. All round-2 fixes hold except one low item left as it was. One new medium (documents kept after strict findings carry a silently partial model) and four new low. The gate reproduces on the work copy: `just check` exits 0, 240 tests, 344 of 344 viable mutants caught (the brief says 341).

Work copy: `/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/809f6dcb-2e1a-4a30-8c65-e046445a93dd/scratchpad/fable-okf3-work/` (`emberdeck`, `cases`). Its sources are identical to the repository's (`diff -rq` on `src` and `tests`). The repository was not modified. I made one commit, `base`, inside the copy's own `.git` to reset between mutations; the repository's history is unchanged (HEAD `7da9a30`). Model values were read through `okf::read` with a temporary test in the copy.

## Round-2 findings (review-fable-okf-v2.md)

| Id | Finding | Now | Evidence |
|---|---|---|---|
| H1 | index-description check reported correct entries | fixed | folded scalar, description with backticks and asterisks, and a wrapped entry: no finding. A wrong or missing description still gives a finding, now labelled strict. `contains` → `==` fails a test |
| M1 | any finding removed the document from the `Bundle` | fixed | a v0.1 `timestamp` gives the strict finding and the concept is kept: `timestamp = Some("2026-05-28T22:53:05+00:00")`, `last_changed()` returns it; with `generated` present, `last_changed()` follows `generated`. An OKF-labelled finding (`status: bogus`) still withholds the concept. Making strict findings drop the document fails a test |
| M2 | `citations` quadratic | fixed | 200,000 paragraphs: 0.05 s (was 11.1 s); 60,000 `# Citations` or `# Computation` sections: 0.04 s |
| L1 | `…T00:00:00+0000`, `…T000000Z` rejected | not changed | still one finding each, "(OKF §5)"; see L1 below |
| L2 | model text lost line breaks | fixed | log entry stored as "…Added a table for\nCustomer Metrics and x."; removing the break handling fails a test |
| L3 | three inexact labels | fixed | `usage_count` above the limit, empty `executor.resource` and non-UTF-8 `index.md`/`log.md` are labelled strict |
| L4 | duplication | fixed | one `Report::finish`, `Link::resolved`, `Timestamp` holding text and instant |

## First-round findings

| Id | Now | Evidence |
|---|---|---|
| Fable H1, Codex H1 | fixed | `[^0-9]` in fenced and indented code, `\[^note]`, `&#91;^example]`, `` `[^code]` ``: exit 0. Prose `Matches [^a-z] characters`: strict finding |
| Fable M1, Codex H2 | partly | accepted: `T00:00Z`, `+00`, basic format, `,5`, week and ordinal dates, `23:59:60Z`. Rejected: lowercase, `10:00:60Z`, `24:00:00Z`, and the two mixed forms (L1) |
| Fable M2, Codex M1 | fixed | legacy, non-string `title`, unquoted `okf_version`, log title, nested log list, depth limit: strict labels |
| Fable M3, Codex H4 | fixed | `okf::read` returns concepts, indexes, logs, links with targets, inline computation text, `trust_tier`, `is_stale`, the `timestamp` fallback |
| Fable M4, Codex L1 | fixed | five findings on the input without `type` |
| Fable M5 | fixed | mutations of the pinned behaviours fail tests |
| Fable L1 | fixed | indented `---` no longer closes the frontmatter |
| Fable L2 | fixed | "`computation` is empty", "`sources[0].resource` is empty" |
| Fable L3 | fixed | paragraph before the title: one finding |
| Fable L4 | fixed | one citation mechanism (`Cite`); non-UTF-8 index and log now strict |
| Fable L5 | fixed | one `Report` |
| Fable L6 | fixed | BOM named |
| Codex H3 | fixed | file plus later inline code: finding on line 12 |
| Codex M2 | fixed | see round-2 H1 |
| Codex M3 | fixed | `{}`: finding |
| Codex M4 | fixed | `author: nonsense`: strict finding, value kept in the model |
| Codex M5 | fixed | above the limit: strict finding naming the limit; a string: OKF finding; `9223372036854775807` accepted |
| Codex L2 | fixed | `## 2026-02-30` alone: finding; contract and window cases: strict findings |

## New findings

### Medium

**M1. A document kept after strict-only findings carries a model that silently omits or misstates the flagged value.**
- Evidence (`okf::read`; each document has only strict findings and is in the `Bundle`):
  - `title: 2024`, `resource: 5` → `title = None`, `resource = None`.
  - root `okf_version: 0.2` → `Index.okf_version = None`.
  - `usage_count: 9223372036854775808` → `usage_count = None`.
  - an index entry without a link, and a paragraph, are absent from `sections`.
  - log headings `## 2026-13-45` and `## Notes` → `Dated { date: "2026-13-45" }`, `Dated { date: "Notes" }`.
- A consumer of the `Bundle` cannot tell that these values are missing or are not dates: `read` returns findings by path, but the model has no marker.
- The reference reads the first case as a title (`str(fm.get("title") or child.stem)`, `index.py`).
- This follows from the round-2 fix (strict findings keep the document) combined with decoders that return `None` for the flagged field.
- Fix: for strict type findings keep the authored scalar as text (`title = "2024"`, `okf_version = "0.2"`); for the rest, either mark the document as partial in the model or withhold it. Pin each case.

### Low

**L1. Mixed-notation datetimes are still rejected with an OKF label** (round-2 L1, not changed). `2026-09-23T00:00:00+0000`, `2026-09-23T000000Z`, `20260923T00:00:00Z`. The reference's `fromisoformat` accepts the first (Codex H2). Inference: ISO 8601 does not allow mixing basic and extended notation, so the label may be right. Fix: accept them, or record the divergence from the reference.

**L2. The same defect is labelled differently by field.** `title: 5` on a concept is "(emberdeck reads OKF §4.1 strictly)"; `sources[0].title: 5` and `sources[0].id: 7` are "(OKF §5.1)". §5.1 gives no type for either ("Human-readable label", "A stable key"). Fix: one label for non-string scalars in optional text fields.

**L3. Any float at or above 2^63 is reported as "above … emberdeck's limit".** `usage_count: .inf` gives that message; it is not an integer at all. Cause: `as_floating_point() >= 9.22e18` (`src/okf/concept.rs`, `count`). Fix: test that the scalar's text is all digits before calling it a limit.

**L4. Two derived values the spec defines have no accessor.** §5.2: "'How recently' is the latest `at`"; §5.1: "A single entry MAY carry its own `usage_window` to override the shared one." Both are computable from the model; neither `Concept` nor `Source` offers them. Fix: `Concept::last_verified()`, `Concept::usage_window_of(&Source)`.

**L5. Small code points.**
- `okf.rs` builds a `Report` for the non-UTF-8 case only to call `report.finish(Some(())).1`; push the `Problem` directly, or give `Report` an `into_problems`.
- `Problem.strict` repeats what `Cite` already says; keep the `Cite` in `Problem` and derive both the text and the flag from it.
- `Decoder::timestamp` rebuilds a `Rule` with `Cite::Okf("§5")` at each call; make it a constant per family like the others.

## Limits (out of scope)

- By reading, not run: "more than one YAML document" and the 64-level limit are strict findings, yet the document is withheld because nothing was decoded.
- Prose `[^a-z]` outside code needs a code span or a backslash; this is the labelled strict reading.
- An index entry that repeats the description with different punctuation or case is reported.
- A description that Markdown renders to nothing (for example `***`) always passes the index check.
- `\\[^x]` is treated as escaped; link targets are not percent-decoded; YAML merge keys are not resolved.

## Verified, no defect

- Index-description comparison: literal underscores, `a*b*c`, `2 < 3 > 1`, `Vec<String>`, `&`, backslash escapes, brackets in title and description, a description beginning with `- `, and a description equal to the link text all behave correctly.
- An entry linking to a concept that has only strict findings is now checked against that concept's description.
- Kept after strict findings with the authored value intact: an invalid `author`, a backwards `usage_window`, repeated source ids, `executor` without `resource` (`resource: None`, `receipt` kept).
- A loose index item with a second paragraph, and `--- ` with trailing space as a delimiter, are accepted.
- Whitespace-only `type` is "(OKF §11)"; `tags: [1]` is "(OKF §4.1)", which the text supports ("list of short strings").
- All datetime results from round 2 are unchanged apart from the labels.
