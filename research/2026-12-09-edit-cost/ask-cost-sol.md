**[J] Use cached judgments about explicit review questions, including joint questions, and pay for one broad discovery pass per merge.** This reduces repeated review; it cannot guarantee that arbitrary prose contains no undiscovered dependence. The saved trials establish that limit.

[M] = observed or recomputed from saved data. [J] = proposed design, estimate, or interpretation. No new LLM sessions or file changes.

**1. What one edit costs**

[M] In the measured 0.5.1 emberdeck bundle, **263/263 one-item edits reopen all 15 documents**. Reopening is separate from flagging: the mean flagged count is only 4.9. Source: [baseline-measure.json](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/baseline-measure.json).

Actual saved review attempts:

| Edit | Documents covered | Reported tokens | Cache-read tokens, separately |
|---|---:|---:|---:|
| Harmless wording, `b1_c1` | 15 | **430,697 [M]** | 7,345,505 [M] |
| One Feature requirement, `b1_m1` | 15 | **342,948 [M]** | 3,910,723 [M] |
| Project policy, `b1_u1` | 15 | **387,991 [M]** | 5,315,586 [M] |
| Domain decision, `U06` | 15, across four sessions | **632,892 [M]**, including cache under this harness | Not comparable separately |

The first three use [Neon’s counter, §3](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/r6-neon.md:102); the last uses [Fable’s different counter, §2.6](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/r6-fable.md:102). There is no comparable saved isolated Domain-rule price. These are review attempts, sometimes ending in refusal—not edit, repair, and eventual acceptance totals.

For the proposed designs, **complete session-token costs were not measured**. The following is a reproducible input-budget estimate:

- [M] Replay the saved **353 semantic parts, 295,287 bytes**.
- [J] “Links” preserves the saved transitive item-context approximation, including document links.
- [J] Batch reopened parts and their contexts; supply each distinct part once.
- [J] Estimate tokens as bytes ÷ 4. Instructions, sources, omitted document structure, old text, reasoning, output, and retries are additional.
- Document counts mean **documents supplying fragments**, not necessarily full documents.

| Design | Harmless `b1_c1` | Feature `b1_m1` | Project `b1_u1` | Domain rule `U01` |
|---|---:|---:|---:|---:|
| Parts + links only | 9 docs [M]; **15.9k tokens [J]** | 15; **64.8k [J]** | 15; **65.6k [J]** | 15; **57.5k [J]** |
| + narrowed scope edges¹ | 9; **15.9k [J]** | 15; **64.8k [J]** | 15; **73.8k [J]** | 15; **61.9k [J]** |
| + separate whole-bundle look per change | Local cost **+ W**; 15 docs | Same | Same | Same |
| + one whole-bundle look per merge of *n* edits | Local cost **+ W/n**, amortized [J]; 15 docs once per merge | Same | Same | Same |

¹ [J] Trigger scope only when a Project/Domain rule or decision **Statement** changes; exclude terms and rationale-only changes. Preserve explicit dependents outside the scope.

[M] The selected semantic-text sizes behind the first row are **63,512 / 259,202 / 262,534 / 230,022 bytes**; narrowed scope changes the last two to **295,287 / 247,626**. Sources: [saved parts](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/fable-work/r6/t6/base/parts.json), [scope replay](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/fable-work/r6/review-final/scope.ts), [saved results](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/fable-work/r6/review-final/scope.json).

**W has two useful meanings:**

- **Context budget:** approximately **73.8k tokens [J]** for the semantic text, or **84.6k [J]** for Neon’s complete 338,201-byte concept documents.
- **Observed session spend:** Neon’s single whole-packet control scan cost **166,631 tokens [M]**, calculated as 203,907 − 37,276; two Project-policy scans together cost **549,505 [M]**. These are exemplars, not a measured merge price. [Source](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/r6-neon.md:46)

[J] Separate local and broad passes cost approximately `Σ local + nW` versus `Σ local + W` per merge. Shared reading can reduce duplication; a larger merge diff can increase W. No saved merge experiment measures that balance.

Two corrections matter:

- [M] **AST-equivalent formatting can require zero LLM tokens** under structural reuse. Harmless paraphrases change the AST and receive no such exemption.
- [M] The advertised **8× saving** uses an LLM `contract_changed=False` cutoff. The complete measured control pipeline saved about **1.9×**; substantive pipelines cost **1.26–2.66×** today’s review in Neon’s non-cache token counter. [Cost table](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/r6-neon.md:143)

**2. The algorithm—and its boundary**

[J] Make **review obligations**, rather than documents, the cached unit:

1. **Parse and fingerprint.** Use emberdeck’s versioned parser; include resolved definitions, relevant frontmatter, sources, and rule versions. Equal interpreted structure reuses existing answers.
2. **Key each obligation by all its inputs.** Include question/version, input identities and fingerprints, relevant scope, membership-query results—including empty results—and old/new inputs for change questions.
3. **Select deterministically.** Compare obligation keys before and after the edit. Schedule exactly those with no reusable accepted answer. Handle additions, deletions, moves, incoming `Affects:`, sources, and interpretation inputs.
4. **Propagate transitively.** Evaluate cycles as components. Unchanged dependent prose is insufficient for cutoff: its reviewed context may have changed. Batch overlapping inputs to avoid repeated reading.
5. **Represent joint checks explicitly.** A question may depend on several unchanged parts plus the changed example. It is not reducible to independent per-part answers.
6. **Discover missing obligations separately.** Retrieval and focused review may add dependencies immediately. One broad pass at merge examines the cumulative delta against the final combined bundle and records discoveries. Bind that pass to the exact merge inputs; subsequent changes invalidate it.

[J] Narrow scope is a conservative fallback, not proof of relevance. [M] Its Statement-only variant retains **48/50** claims added by broad scope while reducing harmless controls triggering scope from **5/9 to 1/9**. It recovers **0/5** of Fable’s unmarked misses. [Review measurements](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/review-final-fable.md:30)

For **J1**, [M] the saved key supplies the missing joint obligation:

`example total = frontmatter findings + missing-bundle-file findings`

The two unchanged requirements imply **15 + 3 = 18**, contradicting the edited total of 15. [J] Record that three-input obligation; future edits to any input reopen only that check and its context. Neither separate pair checks nor scope inheritance guarantees discovering it initially. [J1 key](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/fable-work/r6/t6/key/KJ.json:15)

The precedents verify the machinery, with bounded guarantees:

| Verified precedent | What carries over [J] |
|---|---|
| [Build Systems à la Carte, §4.2](https://www.microsoft.com/en-us/research/wp-content/uploads/2018/03/build-systems-final.pdf), [Salsa](https://salsa-rs.github.io/salsa/reference/algorithm.html) | Dependency traces and cutoff after equal recomputed results. |
| [Bazel Skyframe](https://bazel.build/reference/skyframe) | Dynamic dependency recording; explicitly warns that unregistered reads can produce incorrect incremental builds. |
| [Horwitz–Reps–Binkley, dependence graphs](https://www.cs.odu.edu/~cmo/classes/old/cs791sp05/readings/HorwitzRepsBinkley90.pdf) | Impact selection follows transitive, context-sensitive dependencies, not merely direct references. |
| [Rothermel–Harrold, regression test selection](https://www.cs.purdue.edu/homes/xyzhang/spring07/Papers/p173-rothermel.pdf) | Safe selection is relative to an existing test suite and stated assumptions; it does not discover every missing test. |
| [Incremental view maintenance](https://wiki.postgresql.org/wiki/Incremental_View_Maintenance) | A changed input can be joined with multiple unchanged inputs; cache the joint query and its membership. |

**[J] “Exactly required” is achievable relative to recorded obligations, not unrestricted prose semantics.** An unseen part may contain a decisive unrecorded premise. Deterministic retrieval cannot establish otherwise; a whole-bundle LLM read also offers no completeness guarantee.

The measured size of that gap:

- **46/121 [M]** keyed dependents remain closed under the original direct-links-plus-scope proposal; the scan named **41** of those. Use the matching Fable/Sol replay, not Neon’s differing 39/121 count.
- **5/23 [M]** unmarked claims asked of both judges were missed by both; **3/5** involve joint context.
- One claim was missed in **11/11 readings [M]**; repeated judgments changed **3/16 [M]**.

These are constructed-case results, **not production defect rates**. [Coverage replay](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/review-final-fable.md:48), [round 6 results](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/r6-fable.md:23).

[J] Per-merge discovery therefore buys lower repeated cost with delayed, imperfect discovery of unknown dependencies. That is the explicit tradeoff; deterministic caching does not remove it.