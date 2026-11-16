# Final review: format v15 checks and verification of the OKF fixes (Fable, 2026-11-16)

**Verdict: ready after listed fixes.** No blocker, no high. Part 1 (format v15 checks, first review) has three medium and seven low findings. Part 2: every finding of the three earlier reports is fixed or settled by a recorded decision except one partly fixed; the diff adds one low defect in the OKF code.

- Gate on my second copy (`final-fable-work/gate`): ast-grep, fmt and Clippy pass; 302 tests pass; line coverage 99.59% (2,180 lines, 9 missed; the brief says 99.68%); `format.rs` and `format/document.rs` 100%. Mutants: 540 tested, 482 caught, 58 unviable, 0 missed; `just check` exits 0.
- Runs: 3,000 random format bundles and 2,500 random OKF bundles gave only exit 0 or 1, no panic, no finding with line < 1. The OKF findings of the final build equal those of the verified build on all 2,500 bundles.
- Snapshot `final-snap/emberdeck` and my copy have identical `src/` and `tests/`. The snapshot and `/home/revil/projects/zipbul/emberdeck` were not touched.

Reproductions use a three-file bundle built by `final-fable-work/cases/gen.py` (`project.md` type Project with the BCP 14 declaration; `refund/refund.md` type Domain with one rule, one decision, one use case, two requirements; `refund/label.md` type Feature). It passes with exit 0, also with CRLF line endings. Each case changes one thing and runs `target/release/emberdeck check b`. Scripts `t1.py`–`t4.py` in the same directory re-run every case.

## Part 1 findings (format v15 checks)

### Medium

**F-M1. Fields written before a section's first `##` heading are attached to the last item of the previous section.**
- Where: `src/format/document.rs:247-253` (`self.document.items.last_mut()`), not reset in `section`, `:195-227`.
- Reproduction: remove `- Source: Art. 9(1)[^law]` from the rule and add `- Source: late[^law]` directly under `# Decisions`.
- Observed: exit 0. Expected: "the rule has no `Source` field". The stray field satisfies the rule in the previous section.
- Second reproduction: add `- Statement: stray` and `- ID: 99999999-9999-4999-8999-999999999999` under `# Decisions` → "the rule has 2 `- ID:` lines" on the stray line. Expected: no change to the rule.
- The test `a_list_before_the_first_item_has_no_item` covers only the first item of a document.
- Fix: keep the current item as `Option<usize>` and clear it in `section`.

**F-M2. A reference whose link text wraps onto a second line is reported as having the wrong title.**
- Where: `src/format.rs:143` (`link.text.trim() != found.item.title`).
- Reproduction: in the use case step, write the reference as `[Confirm a` newline `   withdrawal](#<id>)`.
- Observed: "the link text is not the title of the item it names: \"Confirm a withdrawal\"". Expected: no finding; a soft line break is whitespace in Markdown.
- Templates wrap at 120 columns, and Rationale lines hold several references, so wrapping inside a link text is ordinary.
- Fix: compare `markdown::collapse(&link.text)` with the collapsed title.

**F-M3. A concept whose `type` is not exactly `Project`, `Domain` or `Feature` is skipped without a finding.**
- Where: `src/format/document.rs:135-140`; `src/format.rs:126-128`.
- Reproduction: change `type: Domain` to `type: domain` in `refund/refund.md`.
- Observed: exit 0. None of the document's items, references, terms or keywords is checked, and the two references into it from `refund/label.md` are skipped too.
- v15 "Bundle": `docs/project.md` (type Project), `docs/<domain>/<domain>.md` (type Domain), `docs/<domain>/<feature>.md` (type Feature). v15's "Checks" list does not name a type check, so v15 does not decide this; the effect is that one typo turns all checks off for a document.
- Fix: owner's decision. The smallest change is a finding for a concept type that differs from the three only in case; the fuller one is a finding for any other type inside the bundle.

### Low

**F-L1. A link with a fragment to something that is not a document is reported as a missing document.**
- Where: `src/format.rs:113-125`, `:208-216`.
- Reproduction: add `See [spec](spec.pdf#page=3), [dir](../#x).` to the Purpose.
- Observed: "the link's document `refund/spec.pdf` is not in the bundle" and "the link's document `` is not in the bundle". Only `.md` files are ever in `paths`, so the first is reported even when `spec.pdf` exists.
- Reading (a) against v15: rule 2 defines a reference as "the owning document's relative path plus `#<uuid>`". v15 does not say that every link with a fragment is a reference, so it does not decide this. For `.md` targets the reading is needed (rule 12: references to a removed item fail). For other targets it is over-strict.
- Same reading, same status: `[Terms](#terms)` and `[top](#)` give "`#terms` names no item" and "`#` names no item".
- Fix: treat a link as a reference only when its target ends in `.md` (or is the same document) and its fragment is not empty.

**F-L2. The footnote definition is compared with the raw source title, not its rendered text.**
- Where: `src/format/document.rs:475-480`.
- Reproduction: source `title: "Law *2011/83* `EU` & A_B [x]"` and the definition `[^law]: Law *2011/83* `EU` & A_B [x] https://example.com/law`.
- Observed: "the footnote `[^law]` is not the source's title followed by its URL". Expected: no finding; the definition repeats the title exactly.
- Fix: compare with `markdown::plain(&expected)`, as the index-description check does.

**F-L3. A term's label is the text before the first colon.**
- Where: `src/format/document.rs:283-290`.
- Reproduction: `- **refund: partial**: a.` and `- **refund: full**: b.` → "**refund** is already defined". Expected: two terms.
- Reverse: `- **refund** money returned.` and `- **refund** - again` (no colon) → exit 0; neither is read as a term.
- Fix: take the leading bold span as the label.

**F-L4. Any block of the Project Purpose that contains "BCP 14" exempts every keyword in that block.**
- Where: `src/format/document.rs:323-338`.
- Reproduction: write the declaration as a list: `- The key words "MUST" and "MAY" per BCP 14[^rfc2119].` and `- Another bullet with SHOULD.` → exit 0. Expected: `SHOULD` reported.
- Reading (b) against v15: rule 10 says "the declaration in project.md"; v15 does not define how to recognise it. The paragraph reading is defensible; a whole list is wider than "the declaration".
- Fix: exempt only the paragraph or list item that contains "BCP 14".

**F-L5. Decidable statements of v15 that the "Checks" list does not name are not checked.** v15 does not make these validator checks, so each is the owner's call; listed so the gap is explicit.
- "Fields marked optional are omitted when empty": `- Consequences:` with no text → exit 0.
- Rule 3, "the requirements it refines": `- Parents:` pointing to a rule → exit 0 (author's reading d).
- Items, requirement Statement "with a BCP 14 keyword": not checked (reading d).
- Rule 10, "appear only in": a keyword in frontmatter `description` → exit 0 (reading b). Rule 10 does not exclude frontmatter, so v15's text covers it; inline code is excluded by the author's choice, on which v15 is silent.
- A second `- Statement:` line → exit 0. An item heading with no title (`## `) → no finding for the title. An item written `### Title` is not seen as an item; its fields go to the previous item.
- "Each section is … omitted when empty": an empty `# Open issues` → exit 0.
- Reading (c), Actor required: v15's use-case format shows `- Actor:` and Sections says "one per goal of one primary actor"; requiring it is supported.

**F-L6. Messages echo unbounded authored text.** `src/format/document.rs:400`. With the fields nested under the ID line, the `format-id` message contains the whole nested text over several lines. Fix: truncate, as the footnote label is.

**F-L7. The format parser has no property test (ENGINEERING.md R16).** `src/format/tests.rs` and `src/format/document/tests.rs` contain no `proptest!` block. Fix: "never panics" and "every finding line ≥ 1" over generated documents; F-M1 and F-M2 are the kind of case such a generator reaches.

## Part 2: verification of the earlier findings

The OKF sources differ from the verified snapshot in three places only (`frontmatter.rs:139`, `link.rs:45-60`, `concept.rs` `body_line`). Each reproduction below was re-run on the final build.

| Report / id | Finding | Now | Reproduction run |
|---|---|---|---|
| Codex B1 | 20,000 BOMs overflow the stack | fixed | exit 1, one finding |
| Codex H1 | fractional hours/minutes, `24:00:00` rejected | fixed | `T14.5Z`, `T14:30.5Z`, `T24:00:00Z` accepted; `T24:00:01Z` rejected |
| Codex H2 | distinct instants compared equal | fixed | both reversed usage windows give the strict finding |
| Codex H3 | encoded and colon paths | fixed | `a%20b.md` → `t/a b.md`; `%2Fb`, `%E9`, `%00` → no target |
| Codex M1 | paragraph boundary lost in items | fixed | loose index entry with a second paragraph: exit 0 |
| Codex M2 | nested computation fences | fixed | fence in a quote: exit 0; with `computation`: finding |
| Codex M3 | escaped backslash before `[^x]` | fixed | `\\[^x]` reported, `\[^y]` not |
| Codex M4 | large integer by spelling | fixed | hex and decimal 2^63 accepted; 2^64 → strict limit |
| Codex M5 | obsolete property invariant | fixed | `concept/tests.rs:46` |
| Codex L1 | duplicate parameter position | fixed | "`parameters[2].name` repeats", line 7 |
| Codex L2 | check names unpinned | fixed | `tests/checks.rs` asserts every serialized name; snapshot holds full JSON lines |
| Codex L3 | alias expansion as invalid YAML | fixed | strict 100000-node finding; 69-step alias chain → depth finding |
| Fable M1 | partial model after strict findings | fixed | `title: 2024` → `"2024"`; null and lists left out |
| Fable M2 | checks without fixtures | fixed | 19 directories, one per `Check`, each with `pass` and `fail` |
| Fable L1 | mixed-notation datetimes | decision | `…T00:00:00+0000` still one finding |
| Fable L2 | label differs by field | fixed | source `title`/`id` non-string → strict |
| Fable L3 | `.inf` as a limit | fixed | "is not a non-negative integer" |
| Fable L4 | accessors | fixed | `last_verified`, `usage_window_of` (verified earlier; code unchanged) |
| Fable L5 | `//host/x.md` | fixed | no target |
| Fable L6 | log links | fixed | `LogEntry.links` (verified earlier; code unchanged) |
| Fable L7 | pre-push hook undocumented | fixed | ENGINEERING.md "Where `just check` runs" |
| Fable L8 | `.md`-less directory | decision | deferred |
| Fable L9 | tests returning early | fixed | assertions in `tests/filesystem.rs` |
| Fable L10 | no property test for link, index, log | fixed | `index/tests.rs`, `log/tests.rs` and `link/tests.rs` each have a `proptest!` block; regression files committed |
| Fable L11 | small code points | fixed | 1,000-character label not reported |
| Verify N1 | authored text included anchor and tag | fixed | `resource: &a 5`, `description: !!int 7`, `title: *a` → left out; `title: 2024` → `"2024"` |
| Verify N2 | bare `%` lost the target | fixed | `100%.md` → `t/100%.md`; `x%zz.md` → `t/x%zz.md`; `50%25.md` → `t/50%.md` |
| Verify N3 | hand-written check list; messages unpinned | fixed | `every_check()` walks serde variant indexes; directory names must equal the names of all variants; snapshot has 33 full JSON lines |

### Defect introduced by the diff in the OKF code

**P-L1 (low). An anchored or tagged scalar gets a different label and outcome from the same scalar written plainly.**
- Where: `src/okf/frontmatter.rs:139` with `src/okf/index.rs:126-142` and `src/okf/concept.rs` `name`.
- Reproduction 1: root `index.md` with `okf_version: &v 0.2`. Observed: "`okf_version` is not `<major>.<minor>`, such as \"0.2\" (OKF §12)" and the index is withheld. With `okf_version: 0.2`: "is not a quoted string … (emberdeck reads OKF §12 strictly)" and the index is kept. The value is `<major>.<minor>` in both; the first message is false.
- Reproduction 2: `sources: [{resource: &a 9}]` → "is not a string (OKF §5.1)", concept withheld; `resource: 9` → strict, concept kept with `"9"`.
- Expected under the decision ("left out"): the strict finding, the value left out, the document kept.
- Fix: when a scalar is a number or boolean but `authored` returns `None`, report it with the strict citation and leave the value out.

## A. Spec matrix (format v15)

Status: E exact; M missing; W wrong; O over-strict; U under-strict; n/c not in v15's Checks list. `D` = `src/format/document.rs`, `F` = `src/format.rs`. Fixture names are under `tests/fixtures/checks/`.

| v15 | Statement | Checked at | Test, fixture | Status |
|---|---|---|---|---|
| Bundle | Project, Domain, Feature documents | `D:135-140` | `kinds_follow_the_type`, `only_project_domain_and_feature_concepts_are_format_documents` | U (F-M3) |
| Bundle | frontmatter follows OKF | `src/okf/` | okf fixtures | E |
| Bundle | empty keys are omitted | — | — | n/c |
| Sections | seven `#` sections, this order, once | `D:195-227` | `sections_appear_once_in_order`; `format-sections` | E (setext and closed ATX headings accepted; `# Use Cases` rejected) |
| Sections | no topic sections | `D:197-209` | `format-sections/fail` (`# Security`) | E |
| Sections | omitted when empty | — | — | n/c (F-L5) |
| Sections | Terms: `- **term**: definition`; defined once; capitals do not distinguish | `D:283-290`, `F:218-236` | `a_term_is_defined_once_in_the_bundle_whatever_its_capitals`; `format-terms` | E for the plain form (run: `Consumer`, `` `consumer` ``, `Épargne`/`épargne` reported); W for labels with a colon or without one (F-L3) |
| Sections | Open issues end with `Affects:` | — | — | n/c |
| Items | `## title` under Rules, Decisions, Requirements | `D:229-245` | `the_model_holds_items_use_cases_terms_and_links` | E; fields before the first `##` W (F-M1) |
| Items | rule: Statement, Source required | `D:80-86, 412-425` | `items_need_their_fields`; `format-fields` | E |
| Items | decision: Statement, Rationale, Alternatives | same | same | E |
| Items | requirement: Statement, Rationale | same | same | E |
| Items | optional fields omitted when empty | — | — | n/c (F-L5) |
| Items | requirement Statement carries a keyword | — | — | n/c (reading d) |
| Rule 1 | lowercase UUIDv4 | `D:445-454` | `ids_are_lowercase_uuid_v4`; `format-id` | E (run: uppercase, v1, trailing text rejected) |
| Rule 1 | unique in the bundle | `F:73-101` | `an_id_used_twice_in_the_bundle_is_reported_where_it_repeats` | E |
| Rule 1, Checks | one `- ID:` line per item | `D:380-411` | `an_item_has_one_valid_id_line` | E |
| Rule 2, Checks | every reference target resolves | `F:111-142` | `references_resolve_in_the_same_and_other_documents`; `format-reference` | E for `.md` targets (run: same document by path, absolute path, query, link title, angle brackets, reference-style all resolve; uppercase or encoded fragment rejected); O for other targets (F-L1) |
| Rule 2, Checks | reference text equals the title | `F:143-154` | `a_reference_names_an_existing_item_by_its_title` | W for wrapped text (F-M2); otherwise E (emphasis and code in text or title compare as plain text) |
| Rule 3, Checks | no Parents cycles | `F:158-206` | `parents_may_form_a_chain_but_no_cycle`; `format-parents` | E (run: self, two documents; 4,000-step chain 0.8 s) |
| Rule 3 | Parents name requirements | — | — | n/c (reading d) |
| Rule 9, Checks | footnotes match sources | `D:456-474`, `src/okf/concept.rs` footnotes | `footnote_definitions_are_the_source_title_and_url`; `format-footnotes` | E |
| Rule 9 | definition = title followed by URL | `D:475-492` | same | E for plain titles (run: autolink and wrapped forms accepted; link form, extra punctuation rejected); W for titles with Markdown (F-L2) |
| Rule 9, Checks | every rule has a Source, cited | `D:429-441` | `a_rule_needs_a_cited_source`; `format-citation` | E (footnote on a continuation line accepted; undefined footnote not counted) |
| Items, Checks | a rule Rationale, when present, carries a citation | `D:429-441` | same | E |
| Checks | every decision has Alternatives | `D:83` | `items_need_their_fields` | E |
| Rule 10, Checks | keywords only in requirement Statements and the declaration | `D:258-260, 322-359, 496-499` | `keywords_belong_in_requirement_statements_and_the_declaration`, `keywords_are_whole_capitalised_words_outside_code`; `format-keywords` | E in the body (run: headings, emphasis, links, quotes, tables, use cases, Open issues, rule and decision Statements, requirement Rationale reported; lowercase and longer words not); U for the declaration block (F-L4) and frontmatter (F-L5) |
| Use case | `- Actor:` | `D:274-282, 303-317` | `a_use_case_needs_an_actor`; `format-fields` | E (reading c supported) |
| Use case | steps, extensions, markers | — | — | n/c |
| Rule 13 | log links are not checked | by design | run: log and index links with unknown ids → exit 0 | E |
| Checks | change impact | — | — | n/c (reading d; needs two versions) |
| PLAN | each check has a passing and a failing fixture | `tests/checks.rs` | 19 directories | E |
| PLAN | a template-made bundle passes | `tests/example.rs` | `tests/fixtures/example` | E |

## B. File table

| File | Reviewed | Findings |
|---|---|---|
| `src/format.rs` | yes | F-M2, F-M3, F-L1 |
| `src/format/document.rs` | yes | F-M1, F-M3, F-L2, F-L3, F-L4, F-L5, F-L6 |
| `src/format/tests.rs` | yes | F-L7 |
| `src/format/document/tests.rs` | yes | F-L7 |
| `src/finding.rs` | yes | none |
| `src/lib.rs` | yes | none |
| `src/markdown.rs` | yes | none |
| `src/markdown/tests.rs` | yes | none |
| `src/okf.rs` | yes | none |
| `src/okf/concept.rs` | yes | P-L1 |
| `src/okf/concept/tests.rs` | yes | none |
| `src/okf/frontmatter.rs` | yes | P-L1 |
| `src/okf/frontmatter/tests.rs` | yes | none |
| `src/okf/index.rs` | yes | P-L1 |
| `src/okf/index/tests.rs` | yes | none |
| `src/okf/link.rs` | yes | none |
| `src/okf/link/tests.rs` | yes | none |
| `src/okf/log.rs` | yes | none |
| `src/okf/log/tests.rs` | yes | none |
| `src/okf/time.rs` | yes | none |
| `src/okf/time/tests.rs` | yes | none |
| `tests/checks.rs` | yes | none |
| `tests/filesystem.rs` | yes | none |
| `tests/fixtures/checks/format-*/{pass,fail}/*.md` (24 files) | yes | none; each failing fixture reports only its own check |
| `tests/fixtures/checks/okf-*/{pass,fail}/*.md` (22 files) | yes | none |
| `tests/snapshots/checks__every_failing_fixture_reports_only_its_check.snap` | yes | none; 33 full JSON lines |
| `proptest-regressions/okf/index/tests.txt`, `…/log/tests.txt` | yes | none |
| `ENGINEERING.md` | yes | none; R14 and R15 hold as stated |

Code quality in the changed lines: `format.rs` and `document.rs` are one pass each with one `Notes` sink and one `Cite`; no dead code found. The one structural point is F-M1 (the current item is implicit in `items.last_mut()`).

## D. Tests and gate

- R14 holds: `every_check()` enumerates all variants through serde; the fixture directory names must equal their serialized names; every `pass` directory exits 0; every `fail` directory reports only its check.
- R15 holds for the checks: the snapshot contains the complete JSON lines of all 19 failing fixtures.
- Missing negative cases: F-M1, F-M2, F-L1, F-L2, F-L3 have no test; the existing tests pass because they never write a field before a section's first item, wrap a link text, or use a non-document fragment link.

## Limits (out of scope)

- `M&#85;ST` (an entity inside a keyword) is not reported.
- A reference into a document that has an OKF finding is skipped, because that document is withheld from the bundle.
- `BCP&nbsp;14` is not recognised as the declaration.
- A second definition of the same footnote label is reported as a mismatch rather than as a duplicate.

## Verified, no defect

- The template-made example bundle and the three-file base bundle pass, also with CRLF.
- Setext section and item headings, closed ATX headings, `- **Statement**:` with a bold name, an ID in a code span and a numbered `1. ID:` line are read correctly.
- A keyword in a nested bullet or second paragraph of a requirement Statement is allowed; the same keyword in the requirement's Rationale is reported.
- Duplicate IDs in one document and across documents are reported at the repeating `- ID:` line with the first location.
- A document with an OKF finding gets no format findings and causes none in other documents.
- A non-format concept (`type: Reference`) gets no format findings; `log.md` and `index.md` links are not treated as references.
- The Actor is found in any list under the use case; an empty Actor is reported.
- Performance: 4,000 requirements in a Parents chain 0.8 s; a 4,000-step cycle 2.0 s with 4,000 findings.
