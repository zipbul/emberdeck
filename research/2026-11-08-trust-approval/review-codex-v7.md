# Codex adversarial review of trust proposal v7 (round 4), verbatim

**Major design defects remain; v7 is not ready to finalize (judgement—inference).** The original counterexamples are addressed, but permanent withdrawal and the “never wrote any part” guarantee still have gaps. The prototype also accepts mechanically inconsistent records.

I made no repository changes and read neither excluded files nor Git history. The read-only sandbox prevented scratch execution. I used `python3 -I -B` with in-memory snapshots and synthetic history, retaining the actual parser, fingerprints, contributor selection, and evaluator. These results do **not** establish real-Git merge behavior. The supplied [results](research/2026-11-08-trust-approval/sim/RESULTS-v7-raw.txt) report 31/31; I did not independently rerun that suite.

References:

- **V7:** [proposal-v7.md](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v7.md)
- **T7:** [ember_trust7.py](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust7.py)
- **Tests:** [test_trust7.py](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/test_trust7.py)
- **F15:** [format v15](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/review/proposal-v15.md)

All statuses, severity assessments, classifications, and proposed fixes below are **judgements (inference)**.

**Round-3 status**

| Finding | Status | Evidence |
|---|---|---|
| 1. Term reviews lack baseline applicability | **Partly** | V7:103–111 binds reviews to examined baselines and requires ancestry. T7:195–196 enforces baseline equality; Tests:279–301 covers F2. However, review endpoints are not checked against their claimed historical snapshots; finding 1 below. |
| 2. Term revert erases O5 withdrawal | **Partly** | V7:30 and T7:187–189 check naming reviews independently of the current term fingerprint. Tests:303–313 covers the revert. Removing the review from the current record still restores confirmation; finding 2. |
| 3. Hand-edited records bypass independence | **Partly** | T7:190 recomputes writers, rejecting the exact openly self-confirmed record in Tests:315–324. Forged fingerprints paired with an older commit still bypass it; finding 1. |
| 4. Initial term definitions lack independent evidence | **Resolved** | B4 expressly requires every term-owning document to be buildable (V7:47; T7:157,204–214). Tests:326–333 covers the draft domain. The resulting global coupling is a substantial tradeoff, discussed below. |
| 5. Choosing a merge parent escapes provenance | **Resolved for the reported case** | V7:87–89 expressly counts choosing a side. T7:56 skips only equality with **all** parents, then checks clean-merge equivalence at 60–63. Tests:335–347 exercises the reported conflict case. Real-Git verification here remains supplied evidence. |
| 6. Duplicate trust keys accepted | **Resolved for supported frontmatter syntax** | V7:33 requires uniqueness; T7:98–100 and 169–170 enforce it. Tests:349–353 covers duplicate `verified`. |

The older B0 coverage gap remains explicitly acknowledged: the prototype implements reference resolution, reference text, and duplicate IDs only (V7:164). Product-choice fidelity remains an explicit owner question, not a concealed guarantee (V7:70–71,149).

**1. Major — historical facts remain trusted from the record. Prototype defect; incomplete design invariants.**

V7:4–5 promises recomputation of everything recoverable from history. However:

- T7:176 compares current fingerprints with **stored** fingerprints, without recomputing the latter at `e["commit"]`.
- T7:183 trusts the stored baseline bullet set.
- T7:192–201 trusts stored baseline Terms fingerprints and review `from`/`to` endpoints.
- `review_valid()` checks ancestry and reviewer independence only (T7:160–162). It does not establish that the destination fingerprint existed at the review commit, or that the examined baseline preceded that review.

Two **reproduced results**:

| Probe | Result |
|---|---|
| A wrote F; B confirmed it. B then edits F. Keep the original reviewed commit and verified event, but replace the record’s content/item/reference fingerprints with the new ones. | F returns `own: (True, [])`, `buildable: (True, [])`. |
| Term changes A→B. Supply a review whose endpoints say A→B but whose commit is the earlier snapshot containing only A. Reviewer is independent; examined baseline matches. | F returns `own: (True, [])`, `buildable: (True, [])`. |

The first result requires no identity alias: B’s later contribution is outside the historical snapshot used by O6. The second accepts a mechanically impossible destination binding.

**Fix:** explicitly derive baseline content, item contexts, referenced contexts, bullets, and Terms from the reviewed commit. Reject inconsistent stored caches. Bind each review endpoint to historical evidence, require examined-baseline ancestry relative to the review, and validate chain compatibility. This supplements the general recomputation principle with enforceable invariants.

**2. Major — O5 survives term reversion, but not deletion of its evidence. Lifecycle design omission and prototype defect.**

V7:30 says a naming review “withdraws for good”; V7:34–35 requires a new confirmation to restore it. Yet evaluation loads only the current record (T7:155) and searches only its current review array (T7:187–189).

**Reproduced:**

1. Confirm F under term A.
2. Record an independent A→B review naming F.
3. Return the term to A.
4. Evaluate: O5 fails, as intended.
5. Remove that review from the record, preserving F’s original confirmation.
6. Evaluate: `own: (True, [])`, `buildable: (True, [])`.

The synthetic document history was unchanged by step 5; no new confirmation was introduced.

Trusting **what an attested review named** does not establish that a later record may erase the historical occurrence of that attestation. V7:124–125 does not specify that distinction.

**Fix:** recover applicable withdrawal evidence from ancestral record history, or specify an append-only event invariant whose violation fails closed. Define how a new confirmation supersedes a withdrawal. Current-array membership cannot implement “for good.”

**3. Major against the stated guarantee — UUID continuity does not cover derived text or all document moves. Design defect; prototype follows the narrower rule.**

V7:84–85 traces the destination path and the UUIDs of items it currently holds. V7:96–99 then claims the confirmer “never wrote any part of the document.”

Those are different guarantees.

**Reproduced:** A authored an item; B moved its text into a fresh document path with a fresh UUID. `doc_writers()` then considered A eligible to confirm the destination.

A simple identity reset is not, by itself, a format-valid escape: F15:107–111 requires an existing item to retain its ID through edits. But the same rule explicitly requires **new IDs for split or merged Statements**. Consequently, a legitimate split or merge performed outside the original path can lose predecessor authorship under the specified tracing algorithm **(inference)**. T7:80–86 follows current UUIDs only; it does not consume replacement lineage.

There are two related boundaries:

- A writer of Purpose, Terms, or use-case prose can disappear after a path move when that writer contributed no surviving item. Those sections lack the item UUID continuity used by T7:80–86 **(inference; V7:75–80,84–85)**.
- Removed-item writers remain attached to the old path, but need not follow a replacement document holding only new or remaining UUIDs **(inference; T7:77–86)**.

**Fix:** either narrow the claim to “no declared contributor found through this path and these UUIDs,” explicitly accepting its limits, or add mechanically checkable predecessor lineage outside the unchanged document format. Cover document moves and split/merge replacements. F15:149–153 already records removals and replacements in prose, but T7 does not use that information.

Do not present arbitrary prose-copy detection as a solved mechanical check; the present path/UUID mechanism does not provide it **(inference)**.

**4. Moderate — the temporal meaning of “never wrote” is unresolved. Design ambiguity and prototype mismatch.**

V7:84 says “every agent that ever contributed,” recomputed at every evaluation. T7:190 instead computes writers only through the **reviewed commit**.

**Reproduced:** B independently confirms A’s document; B later edits it; A restores the original text. The old confirmation becomes buildable again. Computing writers through the current snapshot includes both A and B.

This is compatible with historical review of the original bytes and V7:36–37’s explicit restoration allowance. It conflicts with an unqualified current-time claim that B “never wrote any part.”

**Fix:** choose the invariant explicitly:

- Historical independence: B had not contributed **as of the reviewed snapshot**.
- Lifetime independence: later contributions invalidate B’s old confirmation even after reversion.

The former can be defensible; the latter is stricter. This is a product choice, not an undecidability problem **(inference)**.

**5. Significant operational tradeoffs — lifetime exclusion and B4 need accurate cost statements. Preferences, not independently demonstrated safety defects.**

The lifetime rule permanently excludes an author even after its contribution is removed at that path (V7:84–99; T7:77). “A third model does” is not a general availability guarantee: after three models contribute, the same rule requires a fourth eligible label **(inference)**. Reserving review-only models is one possible operational response, not an owner decision already made.

B4 deliberately makes an unrelated draft term document block every document. Moreover, if a term-owning document references an unbuildable feature, B2 makes the term document unbuildable and B4 propagates that failure globally **(inference; V7:45–51)**. That is the price of the conservative dependency rule, not evidence that B4 fails its intended safety condition.

The complexity statement also needs qualification:

- V7:52 claims O(D + E), defining E as reference edges.
- Explicit B4 expansion adds up to D×T dependencies for T term-owning documents; T7:204 materializes them.
- History recomputation adds separate work: T7:51 traverses history, T7:77–83 repeats contributor analysis for paths and current items, and evaluation invokes it for confirmations and term reviews.

**Fix:** scope O(D + E) to fixed-point propagation with an implicit aggregate term dependency; account separately for history and parsing. Use immutable-history caching without trusting mutable record caches. Document the global blocking consequence and finite reviewer-pool exhaustion as proposed tradeoffs.

**What remains trusted**

V7:124–125 explicitly trusts that review occurred, its time, and what it named. The reviewer identity and examined scope are also attestations unless independently authenticated; history can establish their mechanical consistency, not that the semantic review actually happened **(inference)**. Declared-label aliases and misdeclarations remain expressly outside the guarantee (V7:93–95).

Source retrieval time, resource, and byte hash are required by V7:117–118, but T7:124–125 stores no source-read evidence: another prototype gap. Repository history alone cannot establish what external bytes an agent actually read **(inference)**.

**Verdict:** no demonstrated undecidability blocker remains. **Major design defects remain** in durable withdrawal evidence and the mismatch between path/UUID provenance and the broad never-wrote claim. Major prototype defects also remain in historical baseline and term-review validation. The six supplied regressions are useful, but they do not establish v7’s broader recomputation guarantee **(judgement—inference)**.
