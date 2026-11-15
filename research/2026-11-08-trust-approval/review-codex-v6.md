# Codex adversarial review of trust proposal v6 (round 3), verbatim

**Major design defects remain; v6 is not ready to finalize (judgement—​inference).** The two-layer split resolves the central restoration contradiction, but term-review applicability and record validity still admit false-positive buildability.

I made no repository changes and read no excluded files or git history. The sandbox disallows writes, so I used `python3 -I -B` with in-memory snapshots and mocked repository/history I/O. Parsing, fingerprints, validation, term chaining, evaluation, and contributor selection used the actual implementation. These probes do **not** reproduce real Git merge behaviour. The supplied harness reports [24/24 passing](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/RESULTS-v6-raw.txt:26); I did not independently rerun it.

References: **V6** = [proposal-v6.md](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v6.md); **T6** = [ember_trust6.py](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust6.py); **T5** = [ember_trust5.py](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust5.py); **F15** = [format v15](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/review/proposal-v15.md). All statuses, severities, classifications, and fixes below are **judgements (inference)**. Probe outputs are reproduced results.

**Round-2 status**

| Round-2 finding | Status | Evidence |
|---|---|---|
| 1. Current validation omitted | **Partly** | **Design resolved:** B0 expressly requires current v15 validation (V6:39). Prototype coverage remains limited, now explicitly acknowledged (V6:153–154; T6:47–60). |
| 2. Incomplete writer provenance | **Partly** | All trailers, full ancestry traversal, shallow detection, and clean-merge handling improve coverage (T6:84–128). Record validity and parent-equal conflict resolution remain problematic; findings 3 and 5 below. |
| 3. Label inequality presented as model independence | **Resolved** | The guarantee explicitly says “different declared model labels,” with aliases and misdeclarations excluded (V6:87–89). Actual model independence remains a policy choice. |
| 4. Open questions versus mechanical additions | **Resolved** | Rule 8b is assigned to the confirmer; O4 is a conservative historical addition check (V6:27, 59–63). This corrects round 2’s overly broad exclusion of all open questions. |
| 5. Removal versus restoration | **Partly** | The own/buildable split resolves dependency restoration (V6:12–18, 120–125). O5 withdrawal can nevertheless disappear after a term revert; finding 2. |
| 6. Reusable term reviews | **Partly** | Source and destination fingerprints fix the particular A→B versus C→B reproduction; contributor checking now includes term context (T6:181–197). Repeated transitions and changed document populations remain unsafe; finding 1. |
| 7. References outside items lost | **Resolved, for supported syntax** | Dependency extraction now precedes normalization and examines covered text (T6:63–71). The supplied use-case-only test exercises this (test_trust6.py:239–247). |
| 8. Fixed point unspecified | **Resolved** | Greatest-fixed-point semantics and evaluation order are explicit (V6:44–47). T6:256–264 implements that result, although it uses repeated scans rather than the proposed worklist. |
| 9. Review scope and product-choice fidelity | **Partly** | Missing-step-reference review is included (V6:54–55). Fidelity remains expressly excluded and assigned to Q5 (V6:65–66, 136); this is an unresolved scope choice, not a hidden implementation defect. |
| 10. Exact event matching | **Partly** | Actor and time are compared exactly (T6:230–231). Event cardinality is not enforced; finding 6. |
| Scope: mechanisms presented as owner consequences | **Resolved** | Provenance, identity, and term mechanisms are marked proposed decisions; detailed policies remain deferred (V6:79, 87, 95, 138–141). |

**New and remaining findings**

1. **Major — fingerprint transitions still lack document-baseline applicability. Design underspecification and prototype defect.**

   V6:98–103 records a transition and commit and asserts that one review never covers another change. It does not specify how that commit binds the review to the examined document revisions. T6:201–212 matches only term labels and fingerprint edges; it never consults the review commit or the document’s confirmation commit.

   Counterexample sequence:

   - Review term A→B against feature revision F1, naming no affected documents.
   - Return the term to A.
   - Change the feature to F2 and independently confirm it under A.
   - Change the term A→B again, without reviewing its impact on F2.
   - Reconfirm the term-owning document.

   **Reproduced:** with F2’s valid baseline and the older A→B review, F2 returned `own: (True, [])`, `buildable: (True, [])`.

   This is the document-population problem from round 2, even though the two term fingerprints now match a transition rather than only a destination.

   **Fix:** bind reviews to actual transition occurrences and the document confirmation baselines they examined. Require compatible ancestry and baseline applicability along a chain; matching content hashes alone cannot establish either.

2. **Major — reverting a term erases an O5 withdrawal. Lifecycle design gap and prototype defect.**

   V6:30–33 says own confirmation never returns without a new confirmation after failure. V6:100 says a term review naming a document withdraws its own confirmation.

   Sequence: F is confirmed under A; an A→B review names F; the term later returns to A without reconfirming F.

   T6:245–247 skips term reviews altogether when current and baseline fingerprints match. Consequently, the earlier review naming F is forgotten.

   **Reproduced:** preserving the original record and naming review, but returning the term to A, produced `own: (True, [])`, `buildable: (True, [])`, `stale_verified: False`.

   **Fix:** make applicable naming reviews durable withdrawal evidence until superseded by a new confirmation. Determine O5 independently of whichever chain currently reaches the destination. This is the same persistence principle already applied to O4.

3. **Major — hand-edited records bypass declared independence. Design omission and prototype defect.**

   Eligibility is required by V6:90–93, but O1–O5 contain no condition establishing that the record represents an eligible confirmation. T6:154–160 checks independence when `confirm()` runs; T6:215–252 does not validate that property when consuming a committed record.

   **Reproduced:** I changed a record’s confirmer and the matching `verified` actor to the document’s known writer, leaving `writers` explicitly containing that same actor. Both the document and its dependent remained buildable.

   This does not require an alias or a falsely declared identity: the record openly identifies the same label as writer and confirmer. It is therefore distinct from V6’s admitted misdeclaration boundary.

   **Fix:** require mechanically valid confirmation evidence before O1–O5 can authorize use. Check the reviewed snapshot, recompute declared contributors, enforce label inequality, and establish the predecessor confirmation used to delimit the window. Comparing only the stored writer list would still permit that list or the baseline to be edited.

   Whether an agent actually performed a semantic review remains an attestation boundary; rejecting an explicitly self-confirmed record is mechanically decidable.

4. **Major — initial term dependencies can be unreviewed. Design defect under the intended dependency assurance.**

   F15:29–30 allows terms defined in one document to be used anywhere without item links. B2 covers item-reference dependencies only (V6:41); B3 requires review only when a definition differs from the confirmation baseline (V6:42).

   Counterexample: A writes feature F using “working days”; B writes that definition in domain D. B confirms F, whose own writer is A. D stays draft and unconfirmed. No term transition has occurred since F’s confirmation.

   **Reproduced:** using the existing fixtures with F’s item reference removed and its statement changed to “14 working days,” evaluation returned:

   - D: not own-confirmed and not buildable;
   - F: own-confirmed and buildable.

   The provenance check for confirming F considers F’s covered text, not the term-owning document (T6:155–156, 131–135). Thus this sequence does not establish independent review of the definition F consumes.

   **Fix:** require independent evidence for baseline term definitions too. A conservative, decidable option is to require confirmation of term-owning documents; another is separately recorded term confirmation with its own contributor check. Choosing the mechanism is a proposed decision, not a reason to change v15.

5. **Moderate — parent-equal conflict resolution escapes the provenance rule. Design inconsistency and prototype gap.**

   V6:79–82 combines two rules: commits differing from every parent need attribution, and conflict resolutions must declare their agent.

   T6:108–109 skips a commit immediately if its document content equals **any** parent, before checking whether the merge was clean. A conflict resolved by selecting one parent’s entire document therefore escapes the conflict-resolution requirement.

   **Reproduced with a synthetic DAG:** a merge without a trailer, equal to its left parent, returned the right-branch writer set rather than `None`; the conflict resolver was absent.

   **Fix:** specify whether selecting a side counts as a contribution. Under the currently stated rule that conflict resolutions contribute, check clean-merge equivalence before granting the parent-equality exemption.

   I did **not** establish that this case introduces previously unreviewed bytes; the demonstrated defect is incomplete resolution provenance relative to the stated invariant.

6. **Moderate — “one event” is not enforced. Prototype gap.**

   O1 requires one event (V6:24). T6:39–42 delegates to T5:58–62, which returns the first matching frontmatter key.

   **Reproduced:** adding a second `verified` key with a different actor still returned own-confirmed and buildable.

   **Fix:** reject duplicate trust keys and validate event cardinality before comparing the structured actor and time.

**History and decidability assessment**

The additional synthetic history probes did fail closed for an octopus merge without attribution and for deletion/recreation without a recreation trailer. A cherry-pick represented with both declared contributors retained both labels. These are bounded contributor-function results, not real-Git integration evidence.

I found no demonstrated undecidability blocker in the intended mechanical checks. The failures above are insufficient evidence binding, omitted conditions, and incorrect evaluation—not a need for mechanical interpretation of arbitrary prose. Semantic term-impact judgement can remain with AI, as V6:97 already acknowledges.

**Verdict:** the original current-validation design blocker is resolved, and the two-layer architecture is viable. **Major design defects remain** in term-review applicability, persistent withdrawal, record eligibility, and initial term evidence. Those defects still permit buildability without the independent review the proposal intends to establish. Finalization should wait for their invariants and counterexamples to be addressed **(judgement—​inference)**.
