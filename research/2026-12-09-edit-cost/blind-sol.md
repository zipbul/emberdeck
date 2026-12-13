**Use incremental review of individual judgments, with a mandatory check for new interactions.** Keep the evidence in `.emberdeck/`; add no fields or links to the Markdown.

“Exactly, no more and no less” cannot be guaranteed for unrestricted prose. Determining whether an edit matters already requires semantic judgment. The achievable goal is precise mechanical reuse, conservative semantic review, and an explicit account of uncertainty.

Today, `confirm` records the document’s hash, every document hash in its link closure, a bundle-wide terms hash, referenced-item context hashes, actor and time. It checks `--if-match`, writes the record atomically, and prints the matching `verified` event. All 15 current document records have a 14-document closure, so one changed word invalidates all 15. [Record structure](/home/revil/projects/zipbul/emberdeck/src/trust/record.rs:15), [binding](/home/revil/projects/zipbul/emberdeck/src/trust/graph.rs:86)

The existing parts and flags locate changes, but the confirmer explicitly must repeat the whole review. Narrowing hashes alone would therefore leave the review policy unchanged. [Confirmer procedure](/home/revil/projects/zipbul/emberdeck/src/instructions/confirmer.md:14)

The most useful precedents are:

| Field/tool | Method and lesson for emberdeck |
|---|---|
| **Build systems: Bazel Skyframe** | Record actual dependencies; recompute affected nodes; stop propagation when the recomputed value is unchanged. Correctness requires capturing every input. Adopt dependency traces and this stopping rule. [Primary documentation](https://bazel.build/reference/skyframe) |
| **Formal verification: Boogie/Dafny** | Cache individual verification obligations. Separate a procedure’s contract from its implementation, so implementation changes need not invalidate callers. Adopt review questions and explicit interfaces as the reuse boundary. [Leino & Wüstholz, 2015](https://www.microsoft.com/en-us/research/wp-content/uploads/2016/12/krml245.pdf) |
| **Databases: PostgreSQL predicate locking** | Track queries, including results that a newly inserted row could change. Existing result rows alone are insufficient. Adopt dependencies on sets and absence: “no conflicting requirement exists” depends on potential new members too. [Primary documentation](https://www.postgresql.org/docs/current/transaction-iso.html#XACT-SERIALIZABLE) |
| **AI truth maintenance: ATMS** | Maintain conclusions from recorded assumptions and justifications. The maintenance engine handles supplied reasoning; it does not discover missing domain reasoning. Store reasons for reuse, while keeping impact discovery a separate responsibility. [de Kleer, 1986](https://dekleer.org/Publications/An%20Assumption-Based%20TMS.pdf) |
| **Regression test selection** | Distinguish safety—missing no fault-revealing test—from precision—selecting no unnecessary test. General exact fault-revealing selection is undecidable. Do not equate graph reachability with exact semantic impact. [Rothermel & Harrold, 1997, §4.1](https://www.cs.purdue.edu/homes/xyzhang/spring07/Papers/p173-rothermel.pdf) |

I recommend this procedure:

1. **Establish a reviewed baseline.** Divide confirmation into judgments: a claim has source support; a requirement refines its parent; a use-case branch agrees with requirements; exceptions are consistent; relevant cases are covered. Documents remain the presentation and confirmation unit.

2. **Record each judgment’s evidence automatically.** Store its question, exact input versions, premises, result, and review-policy version in a sidecar. Seed dependencies from existing links and add dependencies the agent discovers. A file the agent opened is only a conservative dependency; identifying smaller sufficient premises needs justification.

3. **Calculate a complete structural delta.** Reuse the existing byte-covering parts: additions, edits, deletions, moves, terms, Purpose, definitions and skeleton. Retain the old text as well as hashes. Missing evidence causes a broader review.

4. **Recheck affected judgments.** Reuse judgments whose inputs and relevant query results are unchanged. For changed inputs, ask the specific old question against the new evidence. A changed rationale may require checking its support without repeating an unchanged use-case review.

5. **Check for newly created interactions.** Examine the delta against the specification for new contradictions, exceptions, missing dependencies and uncovered cases. Include deletions and combinations of changes. Existing links cannot discover a new unlinked conflict. Search and embeddings can prioritize this pass; they cannot safely exclude text without a trustworthy scope boundary.

6. **Propagate changes in what dependents rely on.** If a reviewed edit preserves an exported claim, downstream judgments using that claim can survive. If the claim changes, recheck its consumers. **“Passed before and passed again” is insufficient:** the behavior promised may have changed. Any semantic preservation decision is itself recorded evidence.

7. **Commit one consistent result.** Apply corrections, repeat affected checks until resolved, then confirm against the final snapshot. Preserve `--if-match` and atomic records. A document becomes confirmed when its required judgments and interaction checks are current. The whole-document review instruction and broad buildability gates must change with this policy.

For example, correcting spelling requires reviewing that correction and checking its possible interactions. Changing “may” to “must” changes the obligation and reopens its consumers, even if the edited requirement still passes its own review.

**The guarantee is conditional.** With a complete obligation model, complete dependencies and queries, correct reviewers, and correct preservation checks, cached judgments remain valid and every affected obligation is reconsidered. The tool can enforce version consistency and evidence coverage mechanically. It cannot guarantee that an AI understood the prose, found every dependency, or modeled every multiway interaction. Pairwise contradiction checks alone are insufficient. External source changes also require separate monitoring.

**Expected cost:** one initial review plus evidence construction; thereafter, parsing and hashing proportional to bundle bytes, dependency lookup, and focused review of affected judgments. Storage grows with judgments and dependency edges, without expanding the documents.

For small edits, expect one bundle-wide pass focused on the delta plus a few local reviews, replacing 15 complete document confirmations. Without trustworthy semantic partitions, that discovery pass must potentially inspect the whole bundle. A straightforward comparison of \(d\) changed parts against \(N\) parts costs \(O(dN)\); global interactions may cost more. Widespread changes can still require a full review.

No evidence establishes a universally cheapest configuration. Start with this conservative procedure, then benchmark saved tokens and latency against missed impacts on representative edits before adding more elaborate indexing.

No files changed; `research/` was not read. `emberdeck check` passed. `just check` stopped at Clippy because the filesystem is read-only.