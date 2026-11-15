# Fable review of trust proposal v14 (final confirmation)

Reviewer: Claude Fable 5.1. Date 2026-11-12. Read: `proposal-v14.md` (line numbers are its `cat -n` lines),
`review-fable-v13.md`, `review-codex-v13.md`, OKF v0.2 SPEC §5.2-5.4, format proposal v15 (Checks), `templates/`,
`content-quality/RESULTS.md` and `PROTOCOL.md`, `doc-format/review/sim7/review-codex.md`. Judgements are marked
(inference).

## Verdict

Final (inference). Every finding on v13, mine and Codex's, is resolved by a change whose text is true against its
source and consistent with the rest of v14. The N4 answer is verified: the cited source reports exactly what v14 now
claims. Scope is kept, the format and templates are unchanged, and nothing is presented as an owner decision beyond
the two the owner made. Two wording points remain that are not defects (listed last); neither needs an edit before
approval.

## 1. Findings on v13

| Finding | v14 | Status |
|---|---|---|
| Fable F1 / K5 lost a naming when the defining document's entry was replaced | lines 79-80: naming removes the affected documents' `verified` and writes `status: draft` at once; "K5 covers an entry recorded without that step"; row 135 | resolved |
| Fable F2 / Codex N2 retitle row | row 131: referencing document confirmed; item's own document fails K3; buildable only after B2 and B0 | resolved; consistent with lines 52-53 and v15 Checks ("reference text equals the target's title") |
| Fable F3 / Codex N1 first confirmation, removed last definition | lines 39-41: every difference of the term set, "no previous entry means none were recorded", "a document whose last definition was removed is still assessed" | resolved; matches B3 line 104 ("or defined terms in its latest entry") |
| Fable F4 K3 and a vanished item | line 93 | resolved |
| Fable preference: OKF quotation | line 25 "…against its sources or `resource`" | resolved; equals SPEC lines 368-370 |
| Codex N3 success transition | lines 77-79: entry, single `verified` event, `status: draft` removed | resolved; K1 line 91 satisfiable |
| Codex N4 "passed every decidable check" | line 143 now says "whose validator reported `errors=0 warnings=0`" with the source | resolved; verified below |
| Codex N5 proposal labels | lines 14-15; lines 149-150 "Choices beyond the questions that are also proposed" | resolved |
| Codex "re-check schedule" | line 146 "requires a re-check policy, which is the owner's" | resolved |

## 2. N4 verification

`sim7/review-codex.md` line 9: "I reran validate7.py read-only: `docs=6 items=92 refs=118 terms=25 issues=11
errors=0 warnings=0`. That shows the implemented checks passed, not that the placement rules or approved constraints
were satisfied." `content-quality/PROTOCOL.md` lines 8-11: the study's material is "the sim7 bundle
(research/2026-11-07-doc-format/review/sim7/docs/)". So v14 line 143's claim, "the unreviewed sim7 bundle, whose
validator reported `errors=0 warnings=0`", is exactly what the source says, about the same bundle. It no longer
claims "every decidable check" of v15: the validator was format v7's `validate7.py`, run 2026-11-07, and the study
ran 2026-11-08 on the same folder. That the files did not change between the two dates is assumed, not shown
(inference); the claim as worded does not depend on it.

## 3. New or changed sentences against sources and the rest of v14

| Lines | Check | Result |
|---|---|---|
| 14-15 | consistent with 149-150 and the Q table | yes |
| 25 | SPEC 368-370 | exact |
| 39-41 | consistent with B3 (104), record (73), K5 (95), row 135 | yes |
| 77-81 | consistent with K1 (91), line 26, line 106, Limits Retention (121-122) | yes; see wording point W1 |
| 93 | consistent with B0 (unresolved reference fails anyway) | yes |
| 131 | lines 52-53, 56; v15 Checks | yes |
| 135 | lines 79-80, 104 | yes |
| 143 | RESULTS.md M2 (7 of 70; 8 contradictions); sim7/review-codex.md line 9; PROTOCOL.md 8-11 | true |
| 146 | wording only | fine |
| 157-170 | changes table | accurate; line 164 cites the right line |

## 4. Scope, format, templates, decisions

- Scope: lines 9 and 152-155 exclude the prohibited machinery; the new tool actions (lines 77-80, 106) act only on
  the documents' OKF fields and the record.
- Format and templates: unchanged; `status` and `verified` remain OKF fields outside the templates (line 10-11).
- Owner decisions named: the AI-only process and touchpoint 2 (lines 12-13, 113). Everything else is proposed (line
  14-15). No question in lines 141-147 is presented as approved.

## Wording points (not defects; optional)

- **W1.** Limits "Retention" (lines 121-122) says deleting a naming entry "lets those documents count as confirmed
  again (K5)". After lines 79-80 this holds only for an entry recorded without the at-once step, since in the normal
  path their `verified` is already gone. Optional: append "if their `verified` was not removed". The limit as written
  overstates the weakness, which is the safe direction.
- **W2.** K5 (line 95) says "entry of a term-defining document". A document whose last definition was removed is
  assessed (line 41) and its entry may name affected documents; a strict reader could exclude that entry from K5.
  Lines 79-80 make the naming effective regardless, so nothing is lost in the normal path. Optional: drop "of a
  term-defining document" from K5.
