# Codex adversarial review of trust proposal v8 (round 5), verbatim

**A major design defect remains: B4 can admit a consumer of a term whose referenced content lacks independent review. Two major prototype gaps also remain (judgement—inference).**

I made no repository changes and read neither excluded files nor Git history. I ran in-memory probes with `python3 -I -B`, preserving the actual parser, fingerprints, contributor selection and evaluator while substituting synthetic snapshots and history. These do not verify real-Git merge behavior. The supplied [results report 38/38](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/RESULTS-v8-raw.txt:40); I did not rerun that suite.

All classifications, severity assessments, fixes and verdicts below are **judgements (inference)**.

**Round-4 status**

| Finding | Status | Evidence |
|---|---|---|
| 1. Stored baseline facts and review endpoints bypass validation | **Resolved** | Baseline facts are recomputed at the reviewed commit; review validity checks baseline ancestry; B3 compares the current fingerprint with the fingerprint at the review commit. [Implementation](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust8.py:171), [review validation](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust8.py:157), [B3](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust8.py:196). |
| 2. Deleting a review erases permanent withdrawal | **Partly** | The design explicitly retains ancestral reviews. The implementation’s path-filtered Git query can omit a merged branch; finding 3 below. [Design](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v8.md:137), [query](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust8.py:96). |
| 3. Provenance tracing does not justify “never wrote” | **Resolved within the narrowed guarantee** | V8 explicitly excludes other copying routes and names the provenance it actually traces. It adds Removal lineage and one-commit moves. [Boundary](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v8.md:91), [implementation](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust8.py:42). This does not establish arbitrary textual ancestry. |
| 4. Historical versus lifetime independence ambiguous | **Resolved** | Historical independence is explicit; lifetime independence remains Q6. [Decision](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v8.md:109). |
| 5. Reviewer-pool costs, B4 propagation and complexity need qualification | **Resolved as disclosure; B4 introduces a safety regression** | History cost is separated from fixed-point cost, and reviewer-pool exhaustion is acknowledged. B4 now requires only own confirmation. [Costs](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v8.md:56), [reviewer pool](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v8.md:112), [B4](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v8.md:49). See finding 1. |
| Additional observation: source-read evidence absent from prototype | **Resolved as storage** | Confirmation entries now store supplied `sources`. What was actually read remains a trusted attestation, as specified. [Storage](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust8.py:127), [trust boundary](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v8.md:139). |

The incomplete B0 implementation remains explicitly acknowledged, rather than newly discovered: [v8:182](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v8.md:182).

**1. Major — B4 cuts off dependencies inside term definitions. Design defect; reproduced.**

The distinction from C7 matters: C7 puts a reference in a domain rule’s Rationale. My probe puts it **inside the term definition itself**. [C7 fixture](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/test_trust8.py:453).

Sequence:

1. A writes F’s item “Service window,” defining when requests are accepted. F remains unconfirmed.
2. B writes T’s term: `service hours: the interval specified by [Service window](f.md#<UUID>)`.
3. C writes D, requiring notices for requests received during “service hours.”
4. A confirms T and D at that snapshot. A has contributed to neither document’s traced content; A authored F.
5. No other confirmation or term review occurs.

**Reproduced output:**

```text
Validation: []
Document writers: F={A}, T={B}, D={C}

F: own=False, buildable=False
T: own=True,  buildable=False [B2]
D: own=True,  buildable=True
```

The term fingerprint explicitly incorporates F’s item text, so this dependency is mechanically visible. [Fingerprint construction](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/sim/edlink5.py:211).

Nevertheless, B4 checks only T’s own confirmation. D has no explicit reference edge to F, and B3 sees no change from D’s baseline. [Evaluator](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust8.py:196).

Thus D is buildable while F has no independent confirmation; even the agent reviewing T and D is F’s author. All attestations and identities can be truthful. This uses explicit UUID linkage, not an excluded prose-copy route **(inference from reproduced result)**.

**Fix:** retain own confirmation for term-owning documents, but additionally require buildability of documents referenced **by the term definitions**, propagating their ordinary dependencies. This preserves C7’s allowance for unrelated references elsewhere in a term-owning document. Requiring full buildability of every term-owning document is a simpler, more conservative alternative.

**2. Major — term-review independence misses pre-existing authors of referenced content. Prototype gap; reproduced.**

V8 requires independence from every writer of the term fingerprint, explicitly including referenced items and their footnotes. [Requirement](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v8.md:124).

The inherited implementation instead traces changes to the **aggregate term digest**. Before the term exists, that digest is `None`; authorship of an already-existing referenced item is invisible. [Implementation](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust7.py:90).

I reproduced:

1. D has a baseline before the term exists.
2. A writes F’s item.
3. B introduces a term referencing that item.
4. A submits a review of the added term for D’s baseline.

```text
Term writers: ['p/B']
Original referenced-item author A eligible for term review: True
Actual term_review accepted:
  by=p/A, commit=c2, examined={docs/d.md: c0}, affected=[]
```

The last result called the actual `term_review()` function, replacing only storage/history access. Both submission and evaluation use this writer calculation. [Submission](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust8.py:140), [evaluation](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust8.py:162).

**Fix:** collect provenance separately for the definition and its fingerprint constituents. Trace referenced UUIDs and cited footnotes through their histories, including contributions preceding their inclusion in the term. An aggregate digest’s change history is insufficient.

**3. Major — ancestral review collection can lose a merged branch. Prototype gap; evidence-backed inference, not a real-Git reproduction.**

`all_reviews()` executes:

```text
git log --format=%H <rev> -- <record-path>
```

[Exact implementation](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust8.py:99).

Git’s installed manual describes default history simplification:

> “If the commit was a merge, and it was TREESAME to one parent, follow only that parent”

[Local Git manual](/usr/share/man/man1/git-log.1.gz), “History Simplification.”

Counterexample **(inference)**:

1. Start with F confirmed.
2. On a side branch, commit a valid term review naming F.
3. Restore the term’s original text.
4. Merge that branch, retaining the main branch’s record without the review.
5. The review-bearing commit remains an ancestor, but the path-filtered history walk can follow only the parent matching the merge’s record.

The collector then omits the withdrawal. With current fingerprints restored and no other failure, O5 can incorrectly pass **(inference)**. This contradicts the promise to inspect “every ancestral version,” even though the design itself specifies the correct invariant. [Promise](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v8.md:141).

**Fix:** enumerate all reachable commits without path-history simplification and inspect their record versions, deduplicating identical blobs afterward. Add a real-Git regression in which a merge discards a side branch’s review from the resulting record.

**Verdict**

**A major design defect remains within the stated trust boundary:** initial term dependencies can bypass independent review through B4. The prototype also accepts an ineligible term reviewer and does not reliably recover every ancestral withdrawal **(judgement—inference)**.

I found no undecidability blocker. These are dependency-coverage and provenance-retrieval defects, not preferences about model identity, lifetime independence or source-refresh policy.
