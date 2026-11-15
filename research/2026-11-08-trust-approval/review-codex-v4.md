# Codex adversarial review of trust proposal v4 (round 1), verbatim

**Verdict: v4 is not ready to be final.** Its recorded fingerprints can establish that selected text is unchanged. They do not yet establish that the current specification received the independent review that `confirmed` promises.

I made no repository changes and read no excluded files or git history. The probes below executed prototype functions in memory; I did not run the writing simulation harness. All severity assessments, counterexamples and fixes below are **inferences**, unless identified as reproduced results.

Reference abbreviations: [V4](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v4.md), [V3](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v3.md), [V15](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/review/proposal-v15.md), [OKF](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/sources/okf-v0.2/SPEC.md), [Quality](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-content-quality/RESULTS.md), [Prototype](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust.py).

1. **Blocker — `confirmed` lacks an operational truth condition tied to the reviewed revision.**

   **Evidence:** V3:38–44 explicitly required an appropriate status, a verification event and a matching record, and identified when checking occurred. V4:30–43 describes fields, records and invalidation triggers but does not explicitly require their agreement when confirmation is consumed. Starting confirmation is deferred at V4:61.

   **Failure sequence:** a confirmer reads revision A; a writer changes it to B; confirmation records the current fingerprint, B. The record and document agree, but B was never reviewed. Nothing in v4 explicitly binds the review’s input revision to the recorded fingerprint or rejects an intervening edit.

   A second gap is record loss: v4 does not say that losing the external record makes a retained `verified` unusable. Nor does its retained phrase “no move detection” explicitly reinstate V3:59’s requirement to reconfirm moved or copied documents.

   **Fix:** define confirmation as a predicate over the exact reviewed revision, matching event and record, current dependency evidence, lifecycle and required checks. A changed review input or missing/mismatched evidence must prevent confirmation. State when consumers must evaluate that predicate. This is core semantics; it requires no command names.

2. **Blocker — the writer set has no defined lifecycle, and “confirmer may edit” cannot be left as an independent detail.**

   **Evidence:** V4:30 describes one current writing actor. V4:35–40 requires every writer since the previous confirmation, but describes the record as being “per confirmed document.” It does not state how writers accumulate while draft, before the first confirmation, or across merged edits. V4:60 defers whether the confirmer may edit.

   **Failure sequence:** A writes one requirement; B writes another; `generated.by` now identifies B. If confirmation reconstructs authorship from that field, A can confirm A’s own requirement because the retained writer appears to be B. A complete accumulated set would prevent this, but v4 does not specify how that set survives.

   Likewise, if C reviews A’s document, changes an obligation and then confirms, C has become a writer. Allowing that confirmation would contradict point 5, regardless of whether the edit happened “in the same pass.”

   **Fix:** require complete writer provenance throughout draft work, including initial creation and merged changes. Unknown provenance must not satisfy independence. Any covered edit by a confirmer makes that actor a writer and requires a subsequent eligible confirmer.

   Also reconcile point 2’s “other than the writers” with point 5’s shorter “since the last confirmation” window. Either the latest event attests a fully independent review, or it relies partly on preserved earlier review evidence; those are different claims.

3. **Major — declared actor inequality does not define model independence.**

   **Evidence:** OKF:489–498 defines actor strings for agents **and tools**, using `<producer>/<version>`. It does not define canonical model identity. V4:35–37 nevertheless uses these declarations to compare models and acknowledges that they cannot establish which model ran.

   **Counterexamples:**

   - `writer/model-x` and `reviewer/model-x` are different actor strings for the same declared model.
   - Two aliases can name the same model.
   - Different version strings might mean different model revisions, or merely different tool releases.
   - A renamed model can appear independent without changing the underlying model.
   - A misdeclaring agent can supply whatever distinct identifier satisfies the comparison.

   These are logical failures of string inequality as proof of model inequality; no empirical claim about particular models is needed.

   **Fix:** separate actor identity from the model identity used by the eligibility rule, and define an explicit, decidable equivalence policy. Unknown identities cannot establish difference. State the trust boundary: independently supplied execution metadata and self-declared metadata support different assurances.

   `generated` is appropriate for production provenance under OKF:368–380. It is **not sufficient** as a multiwriter ledger, canonical model identifier or authentication mechanism. Excluding it from content hashes also means its integrity must be checked elsewhere if eligibility relies on it.

4. **Blocker — the proposed attestation omits checks that approved format v15 requires before work is finished.**

   **Evidence:** V4:20–23 attests source checking and decidable checks, expressly excluding completeness and cross-document consistency. V15:133–141 requires completeness, consistent exceptions and safe treatment of open readings. V15:156–173 requires review of affected content before documents leave draft and classifies these checks as nondecidable.

   Quality:48–53 reports seven incorrect/overstated/understated standards claims, eight contradictions and only 53 of 63 footnotes fully supporting their sentences. Quality:67–70 separately reports incomplete coverage.

   **Failure sequence:** two requirements choose incompatible outcomes in a case where the external standard permits either choice. Both can pass individual source checks and every decidable check. V4 can confirm them while explicitly declining to attest their consistency. Yet V15:136–137 forbids the contradictory outcomes.

   This is not a demand that mechanical checks decide semantics. The missing work belongs to AI review under the owner’s fixed constraints.

   **Fix:** make completion of V15’s required AI reviews a prerequisite to confirmation, or explicitly identify a separate prerequisite that must also hold before building. Quality assurance implementation may remain outside this proposal; its relationship to the build gate cannot.

   Q1’s evidence supports requiring substantive review. It does not establish that v4’s narrower review is sufficient.

5. **Major — “not contradicted by sources” neither establishes support nor validates product intent.**

   **Evidence:** V4:20–23 uses “found no claim the sources contradict.” V3:19–23 additionally required acceptance of requirements and decisions as intended behaviour. V15:32–33 and 124–127 explicitly allow product choices and values that external sources do not settle. V4:45–47 sends source-unsettled claims to a person.

   **Failure sequence:** a source permits several retention periods. An agent invents “retain for 90 days,” with a plausible rationale. The source does not contradict it, but that establishes neither that the team chose it nor that it follows the pre-writing discussion.

   Conversely, interpreting point 9 literally could send every legitimate product choice back to a person merely because an external source cannot settle it.

   **Fix:** distinguish factual claims supported by sources, faithfully recorded product choices, and unresolved choices requiring a question. Confirmation should check each against the appropriate evidence—including prior discussion or answers—without adding a human approval step.

   Resolve the wording conflict between point 2’s absence-of-contradiction test and point 9’s treatment of unsettled claims. Silence is not support.

6. **Major — item fingerprints do not preserve the meaning or reviewed status of dependencies.**

   **Evidence:** V4:38–43 stores referenced-item fingerprints and checks deprecation, but not the referenced document’s confirmation or surrounding semantic context. V15:29–30 permits bundle-wide terms. V3:81 and 86–90 explicitly acknowledged that changed terms are not caught; [RESULTS-v3.md:24](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/RESULTS-v3.md:24) records that outcome.

   **Failure sequences:**

   - A domain changes the definition of “committed response.” A feature using that term remains textually identical and confirmed, although its obligation now means something different.
   - A referenced rule keeps its text and footnote key, but its document changes the source associated with that key. The dependent item’s recorded fingerprint need not change.
   - A dependency loses confirmation without changing its referenced item. A consumer can remain confirmed while relying on draft material, although point 8 forbids building from draft documents.

   **Reproduced:** supplying the v3 approval predicate with an unchanged referenced-item fingerprint returned no rejection for the latter context/status scenarios. The relevant code checks item fingerprints and deprecation, not dependency confirmation: Prototype:137–175.

   **Fix:** decide what dependency evidence confirmation must preserve: text alone, or the reviewed meaning and admissibility of the referenced material. For the latter, include relevant context and review validity. A conservative mechanical invalidation rule is decidable; determining the actual semantic impact belongs to AI review.

   This was an acknowledged v3 limitation. Replacing the approver with AI does not cure it, and v15’s mandatory change review makes it consequential.

7. **Major — confirmation has no defined relationship to changes in external sources.**

   **Evidence:** V4:38–43 fingerprints document content and bundle items, not the material retrieved from cited sources. V15:142–143 retains source URLs; OKF:305–313 allows source resources without a required revision identifier. V4:67 carries forward no `stale_after`.

   **Failure sequence:** a rule accurately reflects a company policy at URL U. The policy changes at U; the specification and all stored fingerprints remain unchanged. Confirmation can hold indefinitely even though the current source contradicts the rule.

   **Fix:** decide whether confirmation is historical—“checked against these identified source revisions”—or promises continuing agreement with current sources. The former requires identifiable reviewed material; the latter requires a source-change invalidation obligation.

   A mandatory expiry timer is **not** implied. Omitting `stale_after` is a preference once the temporal guarantee is explicit; leaving that guarantee undefined is the defect.

8. **Major — excluding Open issues conflicts with the new blocking rule unless review validity is tracked separately.**

   **Evidence:** V4:24–28 excludes Open issues from confirmation. V4:45–47 says a document with an unsettled claim or owner-only conflict stays draft until the answer enters the document. Point 7 does not invalidate confirmation when such a problem is discovered. V15:138–141 requires requirements to exclude unresolved cases or state only behaviour common to every candidate.

   **Failure sequence:** a document is confirmed; an agent then discovers an unresolved reading affecting an existing requirement and adds an Open issues bullet. No covered text or referenced item changes. Point 7 preserves confirmation, while point 9 requires draft.

   Exclusion remains reasonable for deleting a resolved implementation-gap bullet; the v3 simulation specifically demonstrates that case. It does not establish that every new issue is irrelevant to review validity.

   **Fix:** distinguish harmless issue bookkeeping from an AI finding that defeats the attestation. The latter must withdraw confirmation even without a covered-text change. The tool need only process an explicit review outcome, not heuristically interpret issue prose.

   Also resolve V4:62 now: allowing construction from parts of a document awaiting an answer would alter point 8’s document-wide gate and point 9’s draft rule. It is a core exception, not an independent detailed policy.

9. **Major — lifecycle invalidation has regressed in ways the predecessor already addressed.**

   **Evidence:** V4:34 says withdrawn subjects are deprecated, but V4:41–43 says changed documents become draft without preserving deprecation. It explicitly names a referenced document becoming deprecated, not the subject document’s own withdrawal. V3:36–45 required removal of verification on withdrawal, preserved deprecated status during repair, and refused approval of deprecated subjects and dependencies.

   **Failure sequences:** editing a deprecated document can literally trigger point 7’s transition to draft; changing only its status to deprecated leaves no explicit instruction to remove `verified`. The latter still appears machine-confirmed to an OKF tier-only consumer because OKF:403–407 derives that tier from `verified`.

   **Fix:** explicitly preserve deprecation, remove current verification on withdrawal, and disallow confirmation of withdrawn subjects or prohibited dependencies. Removing `verified` remains necessary even now that v4 writes `generated`: OKF’s tier calculation does not consult the timestamps.

10. **Minor — the recommendations and inherited simulation are presented with more evidential reach than they have.**

   **Evidence and assessment:**

   - **Q1:** Quality:20–21 measures unreviewed output; Quality:106–115 states the small sample and audit limitations. It supports needing review, not the measured effectiveness of this confirmation mechanism.
   - **Q2:** the issue quotation in V4:54 identifies OKF’s inability to distinguish self-confirmation from independent confirmation. It does not establish that different models are necessary or sufficient for effective independence. OKF:403–410 directly confirms the tier’s limited meaning.
   - **Q3:** OKF:368–371 explains the provenance field. It does not prescribe the sufficient review scope for an implementation gate.
   - **Inherited simulation:** Prototype:22–23 recognizes UUID-labelled links and HTML-anchor ID lines. V15:107–115 uses plain ID lines and titled references. **Reproduced:** a v15-shaped item returned `items: {}`; its titled reference returned `refs: []`. The existing simulation therefore cannot validate the adapted v15 dependency handling or any new writer/model rules.

   **Fix:** label different-model review as a proposed policy with an explicit rationale, not a result established by issue #60. Describe the simulation as evidence for the old mechanism only. Before claiming validation of v4, exercise the revised format, multiple writers, confirmer edits, review/edit races, identity ambiguity and invalidation scenarios.

   The missing core owner questions are: **what makes confirmation currently valid, what independence it actually guarantees, what review prerequisites authorize building, and which context/source changes defeat it.**

The defects above do **not** require rejecting document-level confirmation, external records, AI-only review, or no move detection. Those are design choices. UUID-only reference normalization can also remain, provided current target/title validation accompanies it; otherwise an excluded path or label edit can leave a fingerprint unchanged while the document becomes invalid.

**Before v4 can be final**, it must define the current-confirmation predicate; make writer provenance and confirmer editing consistent with independence; connect confirmation to v15’s mandatory AI review; distinguish source support from product intent; and complete the invalidation rules for dependencies, discovered problems, sources and withdrawal. The owner can defer commands, triggering UI and commit policy. They cannot defer what the build-authorizing state means.
