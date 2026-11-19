**I change my recommendation. Choose selective content invalidation, with the complete term set bound to every confirmation. Use one record file per document.**

Call this D1-T. It keeps the sidecar design. It removes `--affected`, K5, and the Open issues removal exception. Ordinary edits invalidate their review dependencies. Every term change invalidates all confirmations.

Fable is right about selective reuse and record layout. Its proposed K5 repair is necessary for its design, but insufficient. My whole-bundle design closes the merge attacks, but charges too much for unrelated edits.

I did not edit the repository. All runs used copies under [round2](/tmp/claude-1000/-home-revil-projects-zipbul/emberdeck/809f6dcb-2e1a-4a30-8c65-e046445a93dd/scratchpad/debate-codex/round2). No Rust changes were made. I did not run `just check`.

**Evidence**

The working-directory link above should use the actual scratch path: [round2 evidence](/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/809f6dcb-2e1a-4a30-8c65-e046445a93dd/scratchpad/debate-codex/round2).

| Run | Result |
|---|---|
| Fable’s copied simulation | Reproduced its 53 document rows and ablation counts. |
| Fable’s Git script, with its original seed and CLI | Reproduced the record conflict and stale frontmatter after a clean merge. |
| My copied round-1 attacks | 37/37 assertions passed, including reproduction of defects. |
| My copied D1-S tests | 40/40 passed. |
| New merge, layout, token, and lifecycle experiments | 31 assertions passed. |
| New 61-document workload | Counted invalidations across 24 edits. |

The new runs are in [round2.py](/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/809f6dcb-2e1a-4a30-8c65-e046445a93dd/scratchpad/debate-codex/round2/round2.py), with [results](/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/809f6dcb-2e1a-4a30-8c65-e046445a93dd/scratchpad/debate-codex/round2/round2-results.txt). These are design experiments. They are not a production implementation or a proof over all histories.

**a. Selective versus whole-bundle invalidation**

The composition attack reproduces with real Git:

1. Both branches start from the same bundle.
2. Branch A changes “working day.” Its reviewer names no affected documents.
3. Branch B adds “within 2 working days” to another document. Its reviewer sees the old definition.
4. Git merges both branches cleanly.
5. The selective evaluator accepts the new consumer.

Both branch reviews can be conscientious. Neither reviewer saw the combined state.

An order-free K5 does not help. No event names the new consumer. There is nothing for it to acknowledge.

D1-S rejects this state. Its consumer confirmation contains the branch-B bundle fingerprint. That fingerprint differs from the merged bundle.

**The hole is closable without hashing every document permanently.** Store the complete term-set fingerprint in every document’s confirmation. After this merge, the consumer’s recorded term set differs from the current set. It fails.

The term fingerprint must include:

- Every definition’s label, owner path, and content.
- Cited footnote definitions.
- Referenced contexts, followed transitively.
- Set membership, so additions, deletions, and moves count.

The experiment verified rejection for the concrete merge. Complete transitive context handling remains an implementation requirement.

This costs a bundle-wide reconfirmation for every term change. It does not cost one for every unrelated typo.

Can Fable retain its finer term selectivity? Yes, but its evidence must become more specific. An “unaffected” assessment must bind to both the assessed term set and the assessed target document’s inputs. An assessment made before the consumer gained a term use cannot authorize that new version.

That requires per-target coverage, including explicit unaffected decisions. New or changed targets need fresh coverage. Missing coverage must block. Replacing a source entry must not erase outstanding obligations. This is substantially more machinery than an affected list.

There is also a limit. No fingerprint scheme discovers every implicit semantic dependency in natural language. Selective reuse needs a declared dependency contract. Whole-bundle invalidation avoids reusing claims across any bundle change. It still does not prove semantic correctness.

For D1-T, I would cover the document’s exact bytes, referenced contexts and their dependencies, and incoming documents covered by the contradiction-review obligation. Missing dependencies fail closed. Unlinked semantic relationships remain a review responsibility.

**Review cost**

I generated a synthetic maintenance workload with:

- One Project document.
- Six Domain documents.
- Fifty-four Feature documents.
- Four features referencing a shared item in each domain.
- Other features with no cross-document references.

The sequence restores every document’s eligibility after each edit. Local edits target isolated features. Each term change affects nine features under Fable’s assessment.

These are plausible workload assumptions, not measured usage.

| Edit class | Events | D1-S | Fable amended | D1-T |
|---|---:|---:|---:|---:|
| Isolated feature typos | 10 | 610 | 10 | 10 |
| Isolated behavior changes | 5 | 305 | 5 | 5 |
| Shared item changes, four referrers | 3 | 183 | 15 | 15 |
| Open issues added | 2 | 122 | 2 | 2 |
| Open issues removed | 2 | 122 | 0 | 2 |
| Term changes, nine affected features | 2 | 122 | 20 | 122 |
| **Renewed review claims** | **24** | **1,464** | **52** | **156** |
| Including 61 initial confirmations | | **1,525** | **113** | **217** |

[Workload script](/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/809f6dcb-2e1a-4a30-8c65-e046445a93dd/scratchpad/debate-codex/round2/workload.py) and [output](/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/809f6dcb-2e1a-4a30-8c65-e046445a93dd/scratchpad/debate-codex/round2/workload-results.txt).

D1-S demands 9.4 times as many renewed claims as D1-T here. Fable’s lower count assumes correct impact assessments. Their work is not counted as extra document confirmations.

These numbers do not establish review duration. A renewed review may be a short delta review. They also do not establish rubber-stamping. Neither report measured agent behavior.

D1-S is not necessarily unusable. Batching all edits before review sharply reduces its cost. Reviewing only documents needed now also reduces it. But its cost is poor for repeated maintenance across an otherwise usable bundle. That changes my recommendation.

**b. K5**

Fable correctly identifies the sequence defect.

I reproduced it using actual branches. The consumer branch really retained the old definition. Both confirmations received the same sequence number. The merge was clean. The original selective evaluator accepted the consumer.

There is a weakness in Fable’s original scenario 27: it resets the branch-B record but does not restore the old definition before confirmation. Its comment describes a stronger experiment than its code performs. The new branch run supplies that missing evidence.

An order-free repair works for the named-target case:

- Give each invalidation event a stable identity.
- Store the event identities answered by the target’s review.
- Block while any applicable event remains unanswered.

No sequence comparison is needed. An unseen concurrent event remains unanswered.

But **ordering and retention are separate problems**. If a later source confirmation replaces the only entry containing the event, the obligation disappears. The new experiment reproduced this with an order-free event set. Durable retention or equivalent target-bound evidence is required.

D1-S avoids both problems because it has no K5 history. D1-T also avoids them. Its current term-set comparison rejects the stale consumer directly.

Fable’s reported “zero unsafe D1 tool rows” is not independent evidence of soundness. Its truth column uses the same selective evaluator. Scenario 27 demonstrates why that distinction matters.

**c. Record layout**

Fable’s exact Git fixture reproduced:

- Independent first confirmations: conflict in `.emberdeck/record.json`.
- Git reported an add/add conflict.
- A body edit merged with an older confirmation: clean merge.
- The tool correctly rejected that document through K3.

The stronger claim, “one file conflicts on every parallel confirmation,” is false.

| Storage experiment | Different documents | Same document, different records |
|---|---:|---:|
| One compact JSON file | Conflict | Conflict |
| One formatted JSON file, distant entries | Clean | Conflict |
| Formatted file with identical clock increments | Clean | Conflict |
| One file per document | Clean | Conflict |

All rows used real Git.

A shared clock does not always conflict. Both branches changing `0` to `1` produces identical edits. It also fails to establish global order.

I concede the layout decision. **Use one file per document.** It avoids conflicts caused by unrelated entries sharing a file or insertion point.

This is not a safety mechanism. A clean merge can still combine incompatible reviews. Fingerprints must decide validity. Same-document conflicts still need resolution and validation.

**d. What `--given` must cover**

Making the prototype’s existing content fingerprint mandatory is insufficient.

The copied attacks again showed acceptance after unseen changes to:

- A referenced context.
- Open issues.
- Global terms.

The caller’s own covered-content fingerprint stayed unchanged.

The review token must bind:

1. The target’s bundle-relative path.
2. The complete bundle input snapshot, including paths and file membership.
3. Lifecycle fields, issues, references, terms, and incoming references.
4. Trust-record state used by the review.
5. The schema, extraction rules, and validation policy.
6. Any additional local inputs actually included in the review.

Use the broad snapshot for **in-progress review binding**. Use the narrower dependency fingerprints for **later reuse**. These are different purposes.

The reviewer must receive the token with the snapshot it reads. Fetching a fresh token after reviewing old files defeats the binding.

`confirm` must run `emberdeck check` against that same snapshot. It must compare the supplied token before recording success. It must not validate one read of the files and record another.

“Every edit is always caught” needs qualification:

- A changed current snapshot must reject the old token.
- An edit followed by an exact revert is invisible to state comparison.
- A record lock cannot stop an unrelated editor.
- An edit after confirmation makes the earlier result stale; it cannot retroactively invalidate the fact that those earlier bytes were reviewed.

A strict guarantee needs an immutable review snapshot. Consumption must also use a pinned snapshot or check again at acceptance. Repeated hashing alone is not an atomic filesystem snapshot.

**e. Explicit `draft` and `deprecated`**

Both are unconditional vetoes.

A fresh token must not authorize confirmation while either value remains. `confirm` must leave the field intact. Dependents must fail buildability.

The runs confirmed rejection of both states. The copied round-1 attacks also reproduced the prototype’s silent reactivation of a deprecated document.

The author must deliberately change the lifecycle state before reviewing the resulting snapshot. Absent status or `stable` permits confirmation. Neither creates it.

I also reject two Fable amendments:

- **Blind whitespace collapsing.** The experiment found identical collapsed strings for a paragraph-plus-code-block and a plain paragraph. Markdown whitespace can carry meaning. Keep exact bytes unless a separately specified normalization is proven safe.
- **Issue removal preserves confirmation.** Deletion does not prove resolution. Include the full issues section in the document fingerprint. Removal then requires a new review claim.

What changed my mind was concrete: the term-set comparison rejected the composition attack without permanent whole-bundle binding; the workload exposed D1-S’s routine cost; and Git showed that per-document storage reduces unrelated conflicts.

**Final design**

This table specifies D1-T. It does not claim that the experimental scripts implement every requirement.

| Command, flag, condition, or file | Decision | What breaks without it |
|---|---|---|
| `emberdeck check` | Keep. Run during confirmation against the reviewed snapshot. | A confirmation can attest checks that never passed. |
| `emberdeck status [<doc>]` | Keep, read-only. Report confirmation, buildability, failed conditions, and fingerprints. | Consumers must reconstruct the trust decision. |
| Machine-readable status output and defined exit codes | Keep. Distinguish eligible, ineligible, and evaluation error. | Automation can confuse failure with success. |
| `emberdeck confirm <doc>` | Keep. Record an explicit review claim. | No durable reviewed-state transition exists. |
| `<doc>` identity | Keep canonical bundle-relative path; enforce root confinement. | Copies, moves, and ambiguous paths can inherit the wrong record. |
| `--given <token>` | Mandatory. Bind the complete review snapshot and policy. | Unseen edits can be recorded as reviewed. |
| `--affected` | Remove. | Nothing in D1-T. All term changes invalidate every confirmation. |
| `sync` | Remove. | Nothing. There is no frontmatter projection to synchronize. |
| K1: explicit lifecycle veto | Keep `draft` and `deprecated` rejection. | Confirmation can silently reactivate intentionally unavailable material. |
| K1: `verified` equals record | Remove. | Nothing. Frontmatter is not the trust authority. |
| K2: record exists for target path | Keep. Remove model-role qualification. | New documents can appear reviewed without an entry. |
| K3: document content | Keep exact bytes, including Open issues and lifecycle metadata. | Changed text can retain an old claim. |
| K3: review dependencies | Keep referenced contexts, transitive context inputs, and incoming review inputs required by the attestation. | Relevant context can change while the claim survives. |
| Complete term-set fingerprint in **every** entry | Add. Include membership, owner paths, definitions, and contextual inputs. | The clean-merge composition attack survives. |
| Permanent whole-bundle equality | Remove. Retain broad hashing for `--given`. | No required D1-T guarantee breaks. Arbitrary unrelated edits stop invalidating every completed review. |
| K4: added-issues subset test | Remove as a separate rule. Issues are exact content. | Nothing. Additions and removals both invalidate. |
| K5: affected-event ordering or acknowledgements | Remove. | Nothing. There are no selective term-impact events to order or retain. |
| B0: current bundle validation | Keep. | Matching records can authorize invalid documents or references. |
| B1: target confirmed | Keep. | Reviewed dependencies can authorize an unreviewed target. |
| B2: buildable foundations | Keep greatest-fixed-point evaluation. Include referenced foundations and global term foundations. | An unavailable foundation can remain usable through a dependent. |
| Original B3: term holders match latest entries | Replace with per-confirmation term-set equality and foundation eligibility. | The original rule alone lets a holder’s new confirmation release stale consumers. |
| `<bundle>/.emberdeck/records/<encoded-path>.json` | Keep one versioned record per document. Store and verify the actual path. | Claims disappear across sessions; a shared file adds unrelated merge conflicts. |
| `.emberdeck/record.json` | Remove from the final layout. | Nothing after an explicit migration. Do not silently accept two authorities. |
| Entry schema and fingerprint-policy version | Keep. Reject unsupported versions. | Changed extraction rules can reinterpret old claims silently. |
| `seq`, shared `clock`, confirmation timestamp | Remove from eligibility. | Nothing. They cannot establish merge causality. |
| Model-role configuration and eligibility metadata | Remove. | Nothing under the decision to remove roles. |
| Claimed source-read metadata | Remove from minimum eligibility. Preserve source references in documents. | Audit detail is lost; mechanical applicability is not. |
| Temporary replacement file and update lock | Keep as transaction machinery. | Interrupted or concurrent writes can lose or tear records. |
| Stable snapshot acquisition | Keep. Production must define the guarantee. | Tokens, checks, and recorded fingerprints can describe different inputs. |
| Strict record parsing and conflict handling | Keep. Reject malformed or ambiguous records. | A damaged merge can yield an unjustified positive result. |
| Tool-written `status` and `verified` | Remove. | Generic readers lose advisory mirrors. Emberdeck eligibility loses nothing. |
| Build consumer’s snapshot binding | Keep as an integration requirement. | A correct status result can be applied to different bytes. |
