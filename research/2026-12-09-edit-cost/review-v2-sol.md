**Verdict: reject as written.** Keep batching as a cheaper baseline to test. The proposal does not establish that its review is equally strict, that it selects exactly the affected work, or that its additional machinery earns its cost.

[C] = checked against files or recomputed. [J] = judgment.

**Verified findings**

- **[C] The main diagnosis is correct, with qualifications.** All 15 records contain the other 14 documents in their closure. Hashing uses raw bytes except the prescribed `status` and `verified` lines. Rewrapping ordinary prose therefore invalidates confirmations. The global terms fingerprint also incorporates documents reached from definitions, so ordinary prose changes can affect it. See [graph.rs](/home/revil/projects/zipbul/emberdeck/src/trust/graph.rs), [terms.rs](/home/revil/projects/zipbul/emberdeck/src/trust/terms.rs), and [hash.rs](/home/revil/projects/zipbul/emberdeck/src/hash.rs).

- **[C] “Each review reads the bundle again” overstates the instructions.** They require full review coverage, but already require reviewing awaiting documents together on one final snapshot. They do not require 15 separate sessions or physically rereading shared material 15 times. Step 1 can be tried while retaining existing per-document receipts. See [confirmer procedure](/home/revil/projects/zipbul/emberdeck/src/instructions/confirmer.md:9) and [existing batching decision](/home/revil/projects/zipbul/emberdeck/docs/trust/confirmation.md:49).

- **[C] “Item context … today used for code only” is false.** Document change-impact flags already use it, through `Pages::references` and `Pages::flags`. See [context.rs](/home/revil/projects/zipbul/emberdeck/src/context.rs:207) and [document-status implementation](/home/revil/projects/zipbul/emberdeck/src/lib.rs:606).

- **[C] The headline counts reproduce.** Independently mapping saved replies back to parts gives **103/118** for W and **106/118** for W plus linked reviews, with **12 remaining misses**. Additions are J2 n2, S7 n2, and U10 n4. Both arms named at least one target in **all 27 cases with scored targets**. These are target-part counts, not 118 independent defects. J1, for example, counts the same erroneous example against two correct requirements. See [measurement results](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/measure-whole/README.md).

- **[C] Naming is weaker than finding the specified fault.** The scorer matches the target part and response category; it does not validate the explanation against the keyed claim. W names **5 decoys**; the combined arm names **8**. W also reports **25 out-of-key parts**, without adjudication. Precision and the resulting repair workload remain unknown. See [scoring logic](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/fable-work/r6/score.ts:223).

- **[C] The cost totals reproduce, but their interpretation needs correction.** W’s 31 runs total **$33.8946**, averaging **135,395 tokens and $1.0934**. Recounting baseline transcripts reproduces **$5.80–11.92 under the cited pricing formula**. Its 15–34 minutes are summed agent time across four sessions, not elapsed latency. The cited linked-packet median costs about **$0.42** under that formula; the mean linked cost paired with W’s builds is **$0.53**. Neither directly supports “$1.40, 30% more.” Pricing also differs: W’s logs charge one-hour cache creation, whereas the baseline formula assumes another cache-write rate. See [cost calculation](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/fable-work/r6/ask-cost/figures.ts).

- **[C] J1’s interpretation is misleading.** Today’s reviewer rejected the bad example and explicitly explained both requirements that contradict it. Confirming those correct requirements does not demonstrate a missed fault. I checked the cited scratch output; the [key itself](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/fable-work/r6/t6/key/KJ.json) confirms that interpretation.

- **[C] The repeat warning is supported:** three changes across 16 claim readings. But “five faults every earlier design missed” is too broad: earlier sizes and repeats already found several. Say “five targets missed by the initial round-six scan.” The cited `r6-fable.md` actually lives under [meeting/](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/r6-fable.md). Measurement reproduction also depends on scratch packets/maps and `measure-a` outputs outside the retained measurement directory.

**Measurement judgment**

**[J] Useful exploratory evidence; insufficient comparative evidence.**

The largest mismatch is that W is a **change-impact scan**, not the proposed full confirmation. Its builder selects semantic parts, excludes frontmatter, definitions and skeleton, and asks what the change makes wrong elsewhere. It does not perform the complete format, source-support and product-choice attestation required by [today’s confirmation checklist](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/confirmation.md). Consequently, **$1.09 is not a measured price for step 1 as described**. See [packet builder](/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/fable-work/r6/build-scan.ts).

The combined arm is an offline union with earlier linked runs. Those packets use direct relations, whole-part text and size splitting—not the proposed transitive item-context selection and Statement cutoff. Extra review effort is also confounded with method: another whole review might recover the same three targets.

One bundle, synthetic cases, one reading per build, omitted source changes, no W harmless controls, and no completed repair loop limit generalization. The proposal correctly acknowledges that equal strictness remains unestablished. It should also acknowledge that **minimum cost and production cost remain unestablished**.

**Design judgment**

1. **[J] Mandatory whole-bundle review defeats the stated selection goal.** It may be cheaper than today’s execution, but still reviews unaffected material after every substantive change. Step 2 adds work without reducing that mandatory scope.

2. **[J] Statement-only binding lacks a valid contract.** Today, reasons, alternatives, consequences, examples and source references can carry relevant facts. No existing rule makes them opaque to dependents. Define permitted reliance first; otherwise the cutoff hides legitimate invalidation.

3. **[J] The format skip is promising but unfinished.** Define equality using emberdeck’s actual parser, extensions, resolved references and format constraints. Preserve literals and meaningful whitespace, run validation, and fail conservatively. Generic “CommonMark and YAML structure” is insufficiently specified.

4. **[J] The trust model remains incomplete.** Specify the reviewed baseline and final snapshot, coverage, policy versions, stale-review rejection, additions/removals, merged-base changes, metadata and buildability. Clarify whether review is required before building or only before merging.

5. **[J] The affected-document list is incomplete.** Code-linkage contracts, delivery instructions/enforcement, and installed review norms also change. Replacing document receipts is unnecessary for testing batching.

6. **[J] Closing findings before the current merge is correct.** Keep that requirement. Adding discovered references improves future selection; it does not establish completeness of the current review.

**Better options identified**

These improve particular dimensions; none universally dominates.

| Method | Why better | Cost |
|---|---|---|
| Batch full confirmation with existing receipts | Removes repeated work while preserving today’s attestation; simplest baseline | Still reads the bundle; little tool change |
| Cache individual review obligations | Separates source support, consistency, exceptions and completeness; reopens only affected evidence | Generated sidecar records and explicit coverage rules |
| Field-level dependencies with defined contracts | Makes cutoffs defensible; avoids treating every link as equal dependence | Contract design and migration |
| Conservative normalization using the existing parser | Avoids AI review for demonstrably irrelevant formatting edits | Parser/version handling and adversarial validation |
| Mechanical checks for expressible relationships | Reproducible checking without repeated model judgment | Implement each relationship; prose remains |
| Recorded reads plus declared dependencies | Captures discovered dependencies without trusting historical reading alone | Provenance; query and collection-membership invalidation |
| Dependency-aware packets with overlap | Focuses attention and scales beyond one context window | More calls; cross-packet interactions need coverage |
| Retrieval and co-change candidates | Cheaply directs attention toward unlinked relationships without document fields | False positives; cannot justify skipping alone |
| Content-addressed evidence and shared source/context caches | Reuses unchanged evidence and previously reviewed snapshots | Storage, provenance and invalidation |
| Targeted repeat reviews for high-risk changes | Direct comparator for step 2’s claimed marginal benefit | Additional model cost; still probabilistic |

**[J] Next experiment:** compare current full confirmation, batched full confirmation, W, W+linked, and W+repeat under matched budgets and pricing. Use held-out cases, harmless controls, source changes and merge interactions. Adjudicate explanations and false positives; measure completed repairs, unsafe confirmations, total cost and latency.

**[C] Repository checks:** normal and strict emberdeck checks passed; status reports 15 buildable documents and 69 reviewed files. `just check` stopped at Clippy because Cargo’s build lock cannot be opened on the read-only filesystem. No files changed.