# Codex adversarial review of trust proposal v9 (round 6), verbatim

**No blocker or major design defect remains in the stated rules that I could establish. A major prototype gap remains: removing a term’s reference can make an earlier contributor eligible to review that term’s change.** These classifications and the verdict are judgements **(inference)**.

I made no repository changes and read no excluded files or Git history. The read-only sandbox prevented scratch execution, so I used in-memory probes with `python3 -I -B`. They retained the actual parser, fingerprints, contributor algorithm, `term_review()` and evaluator, substituting snapshot/history/storage access. They do not verify real-Git behavior. The supplied suite reports [41/41 passing](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/RESULTS-v9-raw.txt:43); I did not rerun it.

| Round-5 finding | Status | Evidence |
|---|---|---|
| **1. B4 cuts off dependencies inside term definitions** | **Resolved** | B2 now explicitly includes documents referenced by any term definition. The evaluator adds these dependencies before fixed-point propagation. [Rule](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v9.md:47), [implementation](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust9.py:189), [dependency union](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust9.py:239). Supplied D1 passes. |
| **2. Term-review independence misses earlier authors of referenced content** | **Partly** | D2’s exact case is fixed: currently referenced items are traced individually through their histories. However, constituent selection uses the review snapshot, losing contributors when references disappear; reproduced below. [Implementation](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust9.py:94). |
| **3. Ancestral review collection loses a merged branch** | **Resolved** | `all_reviews()` now enumerates `git rev-list <rev>` without a path filter, then inspects distinct record blobs. The supplied D3 fixture performs the requested `-s ours` merge and asserts O5 fails despite an empty current review list. [Collector](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust9.py:124), [fixture](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/test_trust9.py:506). |

The supplied D1–D3 outcomes appear at [results:39](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/RESULTS-v9-raw.txt:39).

**New finding: Major — disappearing constituents erase term-review contributors. Prototype gap; reproduced.**

The design requires independence from “every writer of the term’s fingerprint up to its commit,” with constituent histories including contributions before the term existed. It also explicitly covers removed definitions. [Requirements](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v9.md:117).

The implementation:

- Selects referenced items and citations only from the term at `end`.
- Returns immediately after tracing the definition line if the term no longer exists.

Consequently, walking each selected constituent’s whole history does not recover constituents absent from that selection. [Exact code](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust9.py:97).

I reproduced two variants of this sequence:

1. A writes F’s “Service window” item.
2. B defines “service hours” by referencing that item.
3. C writes consumer D; B independently confirms D at this baseline.
4. A changes F’s window while the term still references it.
5. B either replaces the reference with a literal definition, or removes the term.
6. C independently confirms the current F and T.
7. A submits the pending term review for D, naming no affected documents.

Both variants produced:

```text
term writers before removal: ['p/A', 'p/B']
term writers after removal: ['p/B']
A eligible: True
actual term_review accepted:
  term=service hours, commit=4, by=p/A,
  examined={docs/d.md: 2}, affected=[]

validation: []
F, T, D: own=True, buildable=True

Control with that review removed:
D: own=True, buildable=False [B3]
```

A contributed to the term fingerprint **while the reference existed**, not merely before its introduction. Nevertheless, submission accepts A and evaluation counts A’s review toward B3. Both use the same incomplete writer calculation. [Submission](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust9.py:173), [validation](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust9.py:193).

This requires no forged identity or attestation. It demonstrates a mechanically invalid independence decision, rather than establishing that the reviewer’s semantic conclusion was wrong **(inference)**.

**Fix (inference):** discover constituents across the term’s reachable history through the review commit, then trace their histories, preserving historical item locations and citation associations. Do not stop at an absent current definition. Add regressions for reference removal, term removal and citation removal. Explicitly stating “historical union of constituents” would clarify the existing design requirement.

**Verdict (inference):** The round-5 dependency defect and review-collection gap are resolved. No undecidability blocker or major design defect remains that I could establish within the stated trust boundary. **The prototype still has a major B3 review-validity gap**, so its implementation does not yet deliver the full proposed guarantee. Its incomplete B0 coverage remains an explicitly disclosed limitation, not a new finding. [Disclosure](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v9.md:183).
