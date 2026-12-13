The root cause is the **scope of confirmation**, not the hashing algorithm.

For step 1, I checked the trust specification, its implementation, change-impact tracking, item contexts and review instructions:

- Each confirmation binds the whole document, every document reachable through its links, and the global terms fingerprint. Links therefore serve as both navigation and review dependencies. This is [specified explicitly](/home/revil/projects/zipbul/emberdeck/docs/trust/trust.md:58) and implemented in [the document graph](/home/revil/projects/zipbul/emberdeck/src/trust/graph.rs:17).
- The terms fingerprint also incorporates whole documents reached from definitions. Consequently, editing ordinary prose can change the global fingerprint without changing a definition. See [Terms::new](/home/revil/projects/zipbul/emberdeck/src/trust/terms.rs:24).
- I inspected the current records: **all 15 documents bind the other 14**. Thus one changed word invalidating everything is expected behavior.
- Smaller parts and item contexts already exist, but changed parts explicitly **do not narrow document review**. See [the confirmer procedure](/home/revil/projects/zipbul/emberdeck/src/instructions/confirmer.md:12).

My independent recommendation is **incremental validation of review obligations**: separately track checks such as source support, consistency, exception handling and completeness; reuse unaffected evidence; and review each change for newly created obligations or relationships. Keep generated evidence in sidecar records, without adding document fields.

The useful precedents are incremental build systems and safe regression-test selection: dependency tracking supports reuse, but safety depends on the dependency model and stated assumptions. Neither establishes perfect semantic selection for prose. See [Build Systems à la Carte](https://www.microsoft.com/en-us/research/wp-content/uploads/2018/03/build-systems-final.pdf) and [Rothermel–Harrold](https://www.cs.purdue.edu/homes/xyzhang/fall07/Papers/p173-rothermel.pdf).

For step 2, my judgment is that the proposal provides a useful cache mechanism, but leaves its safety contract incomplete.

1. **Reading is not dependence.** Incidental reading causes unnecessary invalidation; unread material can become relevant after an edit. Keeping today’s whole-bundle context in every packet preserves today’s invalidation. Smaller packets require an explicit change to what each review attests.

2. **Old reads do not cover new obligations.** Suppose a reviewed retention policy permits keeping profiles for 30 days. Another feature later introduces deletion of all personal data within seven days. A contradiction can arise without changing anything the retention review previously read. New documents, new cases and missing requirements likewise need review even though no old record covers them.

3. **Search tracking needs precise semantics.** Record and re-evaluate the query, scope and complete observable result—including empty results and collection membership. Watching only previously returned passages misses newly matching material. This resembles database [phantom reads](https://www.postgresql.org/docs/15/transaction-iso.html). Search-result stability still does not establish that the AI searched for every relevant concept.

4. **Recording findings improves future coverage, not first-time coverage.** A merge audit can discover missing relationships and strengthen later invalidation. It cannot establish that all undiscovered relationships are harmless. Its findings must trigger corrections and renewed review **before the current merge**, not merely become records for next time.

5. **The merge gate needs a concrete attestation.** Bind it to the actual combined merge snapshot; invalidate it after corrections or a changed base; require resolution of affected document and code reviews. Record review-policy and tool versions, and capture supporting reads outside emberdeck commands too. Equal strictness requires every existing obligation to be either validly reused or reviewed again.

The four claims fare as follows:

| Claim | Assessment |
|---|---|
| Exact selection is proven impossible | **Not established as stated.** Rice’s theorem concerns semantic properties of programs, not an undefined natural-language review problem. Exact selection against a recorded finite dependency model is computable; proving that model semantically complete is a separate problem. [Theorem scope](https://ocw.tudelft.nl/course-lectures/4-c-rices-theorem-reductions-via-computation-histories/). |
| Whitespace-only edits cost nothing | **False generally.** Whitespace can change Markdown structure, YAML nesting or literal examples. Only a defined, semantics-preserving class can avoid AI review; parsing and validation still cost something. [CommonMark](https://spec.commonmark.org/0.31.2/#indented-code-blocks). |
| Real edits cost about 50k tokens plus one bundle review | **Unverified.** There is no workload, tokenizer, measurement or retry accounting supplied. Reopened scope can range from local to global; repairs and code reviews add cost. |
| Main remains equally strict | **Conditional, not demonstrated.** A comprehensive bundle review could discharge the required obligations. A narrower “what broke elsewhere?” audit does not automatically replace today’s full attestation, which includes source support and format review. [Current attestation](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/confirmation.md:1). |

For step 3, these are the materially better alternatives or improvements I can identify. Their advantages are conditional; none universally dominates.

| Method | Why better | Cost or limitation |
|---|---|---|
| One shared review of the final bundle snapshot | Simplest comparison baseline; avoids repeatedly loading and checking overlapping material. The [current procedure already requires one snapshot](/home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md:49). | Still reviews the whole bundle; per-document receipts remain. |
| Review obligations smaller than documents | Reopens the particular consistency, support or completeness check affected. | More generated records; must cover document-wide and cross-document obligations too. |
| Existing item/term relations plus recorded reads | Combines declared intent with observed evidence; avoids relying entirely on historical reading. | Missing links still require discovery review; real cycles remain broad. |
| Query and collection dependencies | Correctly handles additions, removals and formerly empty searches. | Query replay or index maintenance; complete results may be large. |
| Conservative normalization | Avoids AI work for transformations demonstrably irrelevant to review. | Must preserve meaningful whitespace, literals, links and metadata semantics. |
| Verified contracts and early cutoff | Stops propagation when the information downstream checks consume is unchanged. | Requires trustworthy contracts; an unchanged `PASS` verdict or AI summary is insufficient. |
| Formal checks for suitable subsets | Gives stronger, reproducible assurance for relationships expressible mechanically. | Formalization and translation validation; prose judgment remains. |
| Change-focused dependency discovery after each substantive edit | Finds new relationships before agents build from an incompletely reviewed specification. | Additional review work; uncertain scope must expand conservatively. |
| Shared evidence and context reuse | Reduces repeated source fetching and reasoning without dropping obligations. | Cache storage and provenance; savings require measurement. |

Embeddings, lexical search, another model and periodic sampling may help find problems or prioritize work. I would not use them alone to justify skipping review.

**Verdict: agree with changes.** Keep recorded reads and the required merge audit, but make the unit a review obligation, require review of changed/new content and dependency discovery, and define complete query invalidation and snapshot-bound coverage. Withdraw the exactness and fixed-cost claims until supported. Benchmark this against one shared whole-bundle review before building the more complex machinery.

Checked operationally: `emberdeck check` and `emberdeck check --strict` passed; status reports 15 buildable documents and 69 reviewed files. `just check` stopped at Clippy because Cargo could not open its build lock on the read-only filesystem. I changed no files and did not read `research/`.