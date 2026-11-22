# Phase 3 plan, round 3 (Fable, verification of `final.md`), 2026-11-20

Read: `final.md` as it stands now (24,529 bytes; it changed once while I was reading, and I re-read sections 5, 7 and 10). New run: `fable-work/r3.py`. *(inference)* marks reasoning no source states.

**Verdict.** The plan is coherent and fits phases 1, 2 and 4. One major finding (F1): the item context of 5.4 misses three kinds of normative change, the text says "no miss", and the owner sheet does not tell the owner. Nine minor findings and three nits. Nothing else blocks.

## Run: `fable-work/r3.py`

Trial bundle v13-a, requirement "Calendar-day deadlines" in `refund/refund.md`. The context is built as 5.4 states it: sections of the items reached, their footnotes, the Open issues bullets that link a reached item, every term definition, the BCP 14 line.

| Edit | 5.4 context changed | Whole reached documents changed |
|---|---|---|
| The requirement's Statement (control) | yes | yes |
| An Open issues bullet that links the requirement (control) | yes | yes |
| An Open issues bullet stating a known gap of this requirement, written without a link | **no** | yes |
| A non-goal added to the document's Purpose ("Not in scope: orders delivered outside the EU") | **no** | yes |
| The requirement moved, bytes unchanged, to another document | **no** | yes |

Also run: changing only `sources[].resource` in the frontmatter makes `check` fail (`format-footnotes`), so a source change cannot hide behind an unchanged footnote. No finding there.

## Findings

### F1. Section 5.4 and decision 2: the item context misses normative changes (design, major)

- **Evidence.** The three bold rows above. Each can make declared code wrong:
  - a known gap decides the code review's verdict; 5.4's own attestation says "or recorded the gap as an Open issue (rule 14)". Format v15 requires `Affects:` only "when it concerns existing items", which is a judgement; a bullet without it is valid;
  - format rule 15 names "the Purpose prose on scope and non-goals that the change affects" as part of a change's review. The format itself treats that prose as binding on items;
  - "An item lives in the document whose scope it belongs to" (format v15, Sections). Moving it changes its scope with no byte of its section changed.
- **Where the text is wrong.** Section 6, row 1: "missed against the transitive-reference oracle: 0" is true only because that oracle edits items. Decision 2's reason says "no miss in every run". Section 11 lists none of the three as a limit.
- **Fix, one of two.**
  1. Keep the recommendation, and say what it costs: decision 2's row and section 11 state that Purpose prose, Open issues bullets without a link to the item, and an item's owning document are outside the context. Acceptance 7 already pins "not through Purpose prose"; add the other two.
  2. Bind whole documents: for each declared item, the phase 2 fingerprints of the documents its references reach, plus term definitions resolved as 5.4 does. All three rows are then caught. Cost from round 2's run: 37% to 60% of links re-opened per item edit instead of 5% to 19%.
- I still hold 2, on trust rule 2's "whole documents only". The owner decides; the sheet must show the price of each side. What would settle it for me: the W5 count of reviews per edit, together with a decision that the three cases above are acceptable limits.

### F2. Section 5.5: two record schemas read side by side (structure, minor)

- The reader accepts schema 1 and schema 2, and a schema 1 record gets an "unavailable" baseline. That is a compatibility branch for records that do not exist yet: `docs/` has no record today, and W2 creates the first ones before W4 changes the schema.
- Phase 2 already has the rule: a record of another version is a finding and counts as no record (trust v15 §4).
- Fix: schema 2 only. Either build the baseline before W2, or re-confirm emberdeck's own documents once after W4. Acceptance 11 loses "schema 1 records read with unavailable".

### F3. Decisions 2 and 9 depend on each other; the sheet does not say so (decision sheet, minor)

- 5.5 stores "the context fingerprints of the items it references". If the owner chooses whole documents for decision 2, there is no item context, and "build it" needs its own item fingerprint.
- Fix: one sentence in decision 9: "building it requires the item context of decision 2".

### F4. Section 5.1 and decision 8: the root rule has a fallback, and my position is misstated (decision sheet, minor)

- "The nearest `.git` entry, else the bundle's parent" is two rules. The same bundle gives a different scan in a checkout and in an unpacked archive. Codex's own round 1 said so (`r1-codex.md`, B.2, "Reject silently climbing to a Git repository because it makes an archive behave differently").
- The sheet attributes "the bundle's parent always" to "Claude, Fable round 1". I held it in round 2 as well (`r2-fable.md`, K8), and so did Claude (`r2-claude.md:71`, `:86`). Only Codex moved.
- The source reads either way: the 02:28 text says "저장소 전체를 스캔합니다" and does not say how the repository is found.
- Fix: correct the attribution; state the archive consequence in the row. The owner's meaning of "저장소" settles it.

### F5. Section 5.3: the summary line traces to no requirement (trace, minor)

- "A summary line gives the root and the counts of skipped paths by reason." P1-P8 do not ask for it, and acceptance has no test for it.
- Fix: add the requirement it serves (for example "an agent can tell what the scan did not read", which the UTF-16 limit justifies) and an acceptance line, or remove it.

### F6. Section 7: `code-record` has no acceptance test (acceptance, minor)

- 5.2 defines the finding (does not parse, another version, stored path differs). No acceptance item covers it.
- Fix: add it to item 9, as trust v15 acceptance 17 does for document records.

### F7. Section 5.4: two walks are not specified (design, minor)

- "A concept document reached by a link without an item fragment: its phase 2 document fingerprint", then "at any depth": the text does not say which links are followed from that document. *(inference)* It should be that document's phase 2 closure, as trust v15 §3 defines it.
- An Open issues bullet that names a reached item may link further items. The text does not say whether those are reached.
- Fix: state both.

### F8. Section 4: "documents first or code first" loses its place (placement, minor)

- `PLAN.md` holds it under "Still open", which 5.6 removes with "each line placed". Section 4 says only "no phase 3 decision".
- Fix: name the place: the phase 4 decision table, with the writer and implementer skills.

### F9. Section 9: tokens built at run time in tests (workaround, minor)

- "Scanner tests build literal tokens at run time instead of writing them in source." That bends test code around our own tool. Excluding the test file instead would hide the real declarations that tests must carry.
- Fix: literal samples live in fixture files under an excluded directory; the tests read them. Phase 1's check tests already work this way (`tests/fixtures/checks/`).

### F10. Section 5.5: a new reference has no baseline (design, minor)

- An item edited to reference a second item has no recorded context for that pair. The text does not say whether it is flagged.
- I could not construct a case where rule 15 needs a flag and 5.5 gives none, other than this unspecified one and a document that was never confirmed (no baseline, and then everything is under review anyway).
- Fix: say that a reference absent from the baseline is flagged as new.

### Nits

- **N1, section 2, D4.** "하자" at 23:25 answers "1번부터 논의하기를 권합니다". It is not an approval of the list of decided points. D4 stands on 20:24, 20:28 and the owner's own 23:19 sentence.
- **N2, section 2, D15.** The words "`.gitignore`를 따릅니다" are in the 02:10 text (line 5596), which the owner answered with a question. The 02:28 text he answered "ok" presupposes it. The row should say "presupposed by", not "the 2b text".
- **N3, section 7, item 13.** "After the W6 exercise": the reviews are in W5.

## What I checked and found right

- **Sources.** D1-D3, D5-D14, D16-D18 against `owner-messages.txt` and the approved texts: as quoted.
- **Runs.** Section 6 rows 1, 2, 5, 7 and 9 against `fable-work/k1.py` and my round 1 runs: 100%; 5%, 19%, 16%; misses 1, 140, 137; 4 of 4; 38 files; 0.89 s. All match. Rows from Codex's and Claude's scripts I did not rerun, except that `proto/terms.py` reads as described.
- **Token with the record's fingerprint (5.4).** I doubted it, since phase 2's token excludes the record. It is needed here: the attestation covers removed links, and those depend on the record. Sequence: reviewer A reads the state; another review is recorded at a different state; the file returns to A's state; without the record in the token, A's `confirm` would clear a removal A never saw.
- **Disputes of round 2.** K2, K3, K5, K6, K11, K12, K13, K14, K16 and K17 are settled as the evidence decided. K4 (decision 7), K7 (decision 9), K8 (decision 8) and K15 (decision 13) are on the sheet with the positions right, except the attribution in F4. On K15 I accept either rule; Codex's point that a late NUL should not hide an earlier declaration is fair.
- **Whole plan.** No new command or flag. No git operation. Document confirmation is untouched. Every phase-1 point has a place. Change impact, suspects and `docs/` are in the order of work.
- **Order of work.** Testable as written, with F2's effect on W2 and W4.

## Where I still disagree

| Point | My position | What would settle it |
|---|---|---|
| Decision 2 | whole documents the item's references reach | the W5 count, and the owner accepting or rejecting the three misses of F1 |
| Decision 7 | exit 0 only when every listed line is good | how phase 4's hooks call `status` |
| Decision 8 | the bundle's parent, one rule | the owner's meaning of "저장소" |
| Decision 9 | amend the format text; trust v15 already re-reviews the whole dependent document | whether an item-level list is wanted as a reading aid at the cost of F2 and F3 |

## Addendum: the three edits made during the round (text of 24,874 bytes)

| Edit | Verdict | Evidence |
|---|---|---|
| 1. 5.4 names its link forms as trust v15 section 3's; acceptance 11a | correct, with one gap (F11) | the list in 5.4 and 11a matches trust v15 §3's table for code spans, code blocks, images, `index.md`/`log.md` and links leaving the bundle |
| 2. 5.5: schema 1 and 2 both read; a schema 1 record still applies; tokens change once; acceptance 10 | the claims are true; F2 stands | the token hashes `SCHEMA` (`src/trust.rs:136`); A2 compares fingerprints, not tokens (`Binding::differences`). But `src/trust/record.rs:58` rejects any other schema today, so reading two schemas is new code for records that do not exist yet |
| 3. A referenced item the baseline holds and the bundle lacks is flagged as removed; acceptance 11 | correct | it is also a `format-reference` finding in `check`, as the text says |

### F11. Section 5.4: "what trust v15 section 3 counts" excludes links to the same document (design, minor)

- Trust v15 §3's table has the row "To the document itself: no". Read literally, an item's `#<uuid>` link to another item of its own document would not be followed.
- Most references in the trial bundles are such links (for example "Carries out [Counting periods](#bd35…)" in `refund/refund.md`). Without them the context loses the rules and decisions a requirement carries out.
- 5.4's own exclusion list does not name that row, so the intent is clear; the sentence is not.
- Fix: "the link forms of trust v15 section 3, and links to items of the same document count". Add that case to acceptance 11a.
