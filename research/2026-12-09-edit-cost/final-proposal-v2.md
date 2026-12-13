# Proposal v2: the cost of review after an edit (2026-12-13)

Status: for review. Replaces final-proposal.md after its three reviews (review-final-*.md), the blind answers
(blind-*.md), the method answers (agree-*.md), the surveys (survey/) and the measurement in measure-whole/.
Marks: [M] measured, with its file; [R] read in the repository; [J] judged.

## 1. Root cause

- One confirmation binds the whole document, every document of its closure and all term definitions; all 15
  records bind the other 14, so any changed byte ends all 15 confirmations [R docs/trust/trust.md, src/trust/graph.rs;
  agree-sol.md, agree-fable.md].
- The confirmer is told to review each whole document again, so each of the 15 reviews reads the bundle again
  [R src/instructions/confirmer.md].
- Fingerprints are over raw bytes, so a re-wrap counts as a change [R; agree-fable.md].

## 2. Method

1. One review per change set. Before a merge, one reviewer session reads the final bundle and the change set
   together and confirms every document it covers in one pass, in place of one review per document.
2. Change-directed review in addition. The tool reopens, by the declared item context of each changed part
   (src/context.rs, today used for code only), the parts that rest on it; dependents bind a part's Statement, not its
   Rationale. Those parts are reviewed against the old and new text.
3. Format-only skip. A change inside a defined class that cannot change meaning (parsed structure equal under
   CommonMark and YAML, literals and code blocks unchanged) needs no review.
4. Findings close before the merge. A fault found by 1 or 2 is fixed and reviewed before this merge; a dependence
   found that no link marked becomes an ordinary reference.
5. Instructions. The confirmer instruction changes from a whole review per document to the review of step 1.

## 3. Measured

| | Today, 0.5.1 | Step 1 only | Steps 1 and 2 |
|---|---|---|---|
| Cost of one edit | USD 5.80 to 11.92, four sessions, 15 to 34 min [M ask-cost-fable.md] | USD 1.09, 135k tokens, one session [M measure-whole/] | about USD 1.4 [J: step 1 plus Opus linked packet median 45k tokens, r6-fable.md 2.6] |
| Seeded faults named, of 118 | not measured: the runs hit the usage limit [M measure-whole/armA.json] | 103 | 106 |

- Opus 5.5, one reading per case, round 6 key and scorer; the source case s6 had no whole packet and is left out.
- Of the five unlinked faults every earlier design missed, step 1 named J1 and J3, not J2, U09, U10 [M].
- Case J1 under today's procedure (one complete run): the changed document was rejected; the two requirements that
  carry the fault were confirmed [M measure-a out J1].

## 4. Limits

- 12 of 118 seeded faults were named by neither step [M]. Dependence that no link records and no reviewer reads is
  not guaranteed to be found; selection is exact only relative to recorded dependence [J; survey/rts-cia.md].
- One reading per case; verdicts change on repeat (3 of 16 in round 6) [M r6-fable.md 2.3].
- Whether step 1 is at least as strict as today is not established (today's arm did not complete).

## 5. What changes in the tool

- Records: one confirmation of the change set, bound to the final snapshot, covering the documents it reviewed;
  per-part answers of step 2 bound to their inputs; format version and migration.
- Fingerprints: canonical structure in place of raw bytes, for step 3 only.
- status, check, the Stop hook: report the change set as unreviewed until step 1 is recorded; open findings block.
- Code review: code files that declare a changed or reopened item, as item context does today.
- Documents: trust.md decision 6cc2f9db and the confirmation, change-impact and trust-conditions documents.

## 6. Open

- Measure today's procedure on the same cases to settle 4.3 (USD 170 to 330 estimated).
- Owner: whether step 2 is worth its cost (3 more of 118 for about 30% more).
