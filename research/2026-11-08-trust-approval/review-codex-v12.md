# Codex review of trust proposal v12 (document scope), verbatim

**Verdict: not final (inference).** v12 largely restores document scope, but its conditions do not yet support all its guarantees. The necessary fixes concern document review and its record; none requires version control, CI, commands, or template changes.

All severity assessments, counterexamples, recommendations, and conclusions below are **(inference)**. Repository contents are cited as evidence. I made no writes and read no excluded files or git history.

**Findings**

1. **Blocker — irreversible withdrawal is promised but not represented.**

   C4 checks only whether current bullets existed at confirmation. Nevertheless, the next paragraph says: “A confirmation never returns by itself: after it fails, only a new confirmation restores it.” The record contains confirmation fingerprints and original bullets, but no persistent withdrawal state. [v12:59–86](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v12.md:59)

   Counterexample: confirm a document; add a problem bullet; remove that bullet without changing anything else. C4 fails in the middle and passes again afterward. The final documents and specified record are identical to those before the problem was discovered. A current-state predicate cannot distinguish the two histories. Deprecating and restoring the document presents the same problem.

   **Minimal fix:** either retain withdrawal against the particular confirmation in the external record, with an explicit observation boundary, or withdraw the “never returns” guarantee and disclose that intermediate changes subsequently undone cannot be detected. Recording observed withdrawal does not detect changes that happen entirely between observations; say that explicitly. No git requirement is needed.

2. **Major — term-review validity and retained evidence are underspecified.**

   B3 requires a review “of this confirmation”; B4 accepts a review that “recorded” the definition. Section 6 lists the term, definition fingerprint, examined confirmations, and affected documents—but omits the reviewer from the recorded fields, despite requiring an eligible confirmer. It also does not explicitly require B3’s review endpoint to equal the **current** definition fingerprint. [v12:81–98](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v12.md:81)

   Two further gaps matter:

   - Section 6 includes removed definitions, but B3’s “every term definition” does not specify comparison over both recorded and current term sets or a representation of absence.
   - B4 deliberately permits using a definition’s earlier review after its containing document changes. Yet “one entry per confirmed document” does not establish whether that evidence survives when the document ceases to be confirmed. [v12:59–61](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v12.md:59)

   **Minimal fix:** define a valid term review by recorded reviewer, exact examined confirmation, normalized term identity, and reviewed endpoint—including absence. B3 must match the current endpoint; C5 must apply an affected verdict to the exact examined confirmation. Retain definition-review evidence independently of whether the containing document remains confirmed. These are record semantics, not a file-layout policy.

3. **Major — fingerprints are not explicitly bound to the material actually reviewed.**

   The record stores fingerprints “at confirmation”; section 3 computes them from documents “as they are.” Neither statement explicitly binds those fingerprints to the inputs the reviewer examined. [v12:30–61](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v12.md:30)

   Counterexample: a reviewer reads A; the document changes to B before confirmation is recorded; the tool fingerprints B. C3 now matches B even though the substantive review concerned A. This is an ordinary intervening edit, not necessarily a forged record. The earlier review raised this same distinction. [review-codex-v4:9–17](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/review-codex-v4.md:9)

   **Minimal fix:** state that confirmation and term-review records identify the exact inputs examined, and that changed inputs cannot acquire that review merely because they are current when its result is recorded. No commit or implementation mechanism needs specifying.

4. **Major — the central explanation contradicts C3 and C5.**

   Section 1 says: “A change in another document never removes this document’s confirmation.” But C3 compares referenced-item fingerprints, and the lifecycle table explicitly says a referenced-item change removes confirmation. A term review can also withdraw a dependent document’s confirmation. [v12:25–26](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v12.md:25), [v12:71–73](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v12.md:71), [v12:109–113](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v12.md:109)

   **Minimal fix:** distinguish an unchanged referenced item whose containing document loses buildability from changed dependency content. The former blocks through B2 without necessarily withdrawing confirmation; the latter can invalidate C3, and an affected term-review verdict invalidates C5.

5. **Major — the description of rule 8b narrows the approved format.**

   v12 says requirements touched by an open reading “hold under every candidate.” Approved v15 expressly permits either that behavior **or exclusion of the open case from the Statement**, accompanied by the required rationale and candidates. [v12:38](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v12.md:38), [v15:138–141](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/review/proposal-v15.md:138)

   Read as an exhaustive attestation requirement, v12 rejects a route v15 permits.

   **Minimal fix:** reproduce both alternatives and their qualifications, or simply require compliance with rule 8b without the incomplete paraphrase.

6. **Minor — the stated inputs and document identity are incomplete.**

   Section 5 claims every condition uses only current documents and the record, but C5 also consults role configuration. Section 4 does not explicitly identify entries by path, although the lifecycle table claims moving or copying a document necessarily fails C2. [v12:59–73](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v12.md:59), [v12:97–98](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v12.md:97), [v12:115](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v12.md:115)

   **Minimal fix:** include declared role configuration among the inputs, or make it part of the record. Define the document key and confirmation identity explicitly. State whether role eligibility is evaluated currently or at review time. This does not require choosing the record’s storage layout.

7. **Minor — fingerprint wording does not settle retitle behavior.**

   Section 3 normalizes references to target IDs and says “a retitle changes nothing here,” but item context includes the item’s “text.” An item’s heading is its title in v15. It is unclear whether changing that heading changes the referenced-item fingerprint and therefore C3. [v12:48–53](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v12.md:48), [v15:48–69](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/review/proposal-v15.md:48)

   **Minimal fix:** distinguish normalizing reference labels from including or excluding the target’s heading. Define which text enters each fingerprint. Also specify that dependency extraction uses resolved references before normalization; v11 stated that explicitly. [v11:88–91](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v11.md:88)

8. **Wording — two operational statements contradict their qualifications.**

   - “The confirming agent does not edit the document” immediately precedes its instruction to add an Open issues bullet. Say it does not edit **covered content**. [v12:43–44](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v12.md:43)
   - “Whether an unbuildable document blocks anything” is deferred, although agents are already prohibited from building from it. Defer only consequences **beyond use of the document as a specification**. [v12:25](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v12.md:25), [v12:127–130](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v12.md:127)

**Condition-by-condition assessment (inference)**

| Condition | Assessment |
|---|---|
| C1 | Decidable from parsed fields and the matching entry; OKF supports absent status meaning stable and a single verification event. |
| C2 | Decidable once the document key is defined; presently insufficient to derive the stated move/copy outcome. |
| C3 | Comparisons are decidable once fingerprint boundaries are fixed; they establish equality to recorded inputs, not that those inputs were reviewed. |
| C4 | Decides current bullet-set inclusion; does not decide whether a withdrawal occurred and was undone. |
| C5 | Requires configuration as an additional input and precise term-review validity. It checks declared role eligibility, not actual authorship. |
| B0 | Delegates to v15’s enumerated decidable validator checks. It cannot mechanically establish v15’s separately identified semantic review obligations. |
| B1 | Decidable once C1–C5 are settled. |
| B2 | Greatest-fixed-point evaluation is coherent for a finite document graph; define whether “references” excludes Open issues and confirm that term dependencies range over the bundle. |
| B3 | Not uniquely specified for removals or reviews of an earlier endpoint. |
| B4 | Per-definition comparison is coherent, but requires retained, eligible review evidence. |

Sources: [v12 conditions](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v12.md:63), [v15 Checks](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/review/proposal-v15.md:162), [OKF verification and lifecycle](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/sources/okf-v0.2/SPEC.md:388).

**Scope and fixed-format assessment (inference)**

I found no operative requirement governing commits, CI, merge methods, agent tooling, or code. The historical references explain removals rather than impose those mechanisms. Role configuration and an external review record concern this tool’s document-trust behavior and fit the declared scope. [v12:5–16](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v12.md:5), [v12:95–103](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v12.md:95)

No command is invented. No new document section, item field, or template asset is proposed. `verified` and `status` reference the correct OKF sections; they are optional existing frontmatter, not new syntax. The substantive format conflict is finding 5. [templates README:3–16](/home/revil/projects/zipbul/emberdeck/templates/README.md:3), [OKF:366–422](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/sources/okf-v0.2/SPEC.md:366)

The unconditional reviewer-edit restriction should be presented consistently as part of the proposed independence decision. Beyond that, I found no additional detailed operating policy imposed outside the document-trust rules themselves. The owner questions remain proposals, not evidence of approval. [v12:117–130](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v12.md:117)

**What dropping history actually loses (inference)**

| Concrete guarantee lost | Disclosed in §7? | Needed within document scope? |
|---|---|---|
| Detect that a designated confirmer actually contributed document content, despite its declared role | Yes: role violations are expressly undetected. | Actual authorship reconstruction need not return if role compliance is an accepted assumption. |
| Detect an added issue or deprecation subsequently undone | No; v12 still promises irreversible withdrawal. | Persistent withdrawal evidence is needed if that promise stays. |
| Recover an affected term-review verdict after its record disappears | Not specifically. “Truthful record” does not clearly require completeness and retention. | Yes, if affected confirmations must remain withdrawn. |
| Recompute the reviewed content independently of stored fingerprint assertions | Only broadly through the truthful-record assumption. | An authenticated history is unnecessary, but exact reviewed-input binding remains necessary. |
| Prove review/confirmation ordering against a particular repository revision | No longer applicable as a repository guarantee. | The document-level equivalent—what exact inputs were reviewed—still matters. |

The former design explicitly reconstructed withdrawals and term-review effects from history and recomputed reviewed fingerprints. [v11:33–44](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v11.md:33), [v11:160–172](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v11.md:160) Section 7 should distinguish assumptions of **authenticity, completeness, retention, and observation** rather than treating them all as “truthful.”

**Purpose and minimal completion (inference)**

The two states, substantive AI review, existing trust fields, and per-definition B4 are proportionate to the goal. They introduce no mandatory human approval step; questions remain for matters only a person can settle. The quality study supports substantive review—7 of 70 standards claims were incorrect or overstated/understated, with eight contradictions—but does not demonstrate v12’s review effectiveness or establish that different models suffice for independence. [v12:18–44](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v12.md:18), [study:44–53](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-content-quality/RESULTS.md:44)

Q5 also leaves a deliberate assurance limit: reviewed specifications may be internally consistent and source-supported without faithfully representing the owner’s earlier choices. That limitation is already disclosed; it should remain explicit in any claim of “reliably reviewed.” [v12:40–41](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v12.md:40)

To make v12 final: resolve withdrawal semantics; bind reviews to exact inputs; complete term-review identity, validity, and evidence retention; reconcile the dependency explanation; restore v15’s full 8b alternatives; and make the small input/fingerprint/wording corrections above. **Keep the approved templates and the version-control exclusion unchanged.**
