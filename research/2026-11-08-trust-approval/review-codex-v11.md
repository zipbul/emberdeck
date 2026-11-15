# Codex adversarial review of trust proposal v11 (round 9), verbatim

**Verdict (inference): v11 is final as a design within the stated trust boundary, assuming Q7’s squash/rebase requirements are mandatory and followed.** Preserving history is sufficient, but it is not the only adequate answer to round 8. Requiring a passing branch gate and confirmation against the integrated commit is an adequate alternative. The prototype still has a confirmation-writing defect.

I made no repository writes and read none of the excluded material or Git history. The read-only sandbox rejected temporary-file creation. I used `python3 -I -B -c` in-memory probes instead; these substituted storage/history access and are not real-Git integration tests. The supplied suite reports [59/59 passing](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/RESULTS-v11-raw.txt:61); I did not independently rerun it.

**Why Q7 answers the blocker (inference).** Q7 requires that “the gate must pass on the branch before integration” and that “documents are confirmed against the integrated commit.” Section 4 explicitly acknowledges that integrated history cannot recover eliminated branch events. This is a workflow requirement, not a preservation mechanism. [Q7](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v11.md:198), [history consequences](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v11.md:121)

My synthetic-history probe reproduced:

| Same final text and old confirmation | Own-confirmed | Buildable |
|---|---:|---:|
| Branch retains withdrawal and undo | No: O4 | No |
| Integrated history omits both | Yes | Yes |

That confirms the historical limitation remains. **It does not demonstrate a bypass under your assumption (inference):** this branch fails the required gate. S2 independently tests that branch-side detection, although it stops before integration. [S2](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/test_trust11.py:659)

For changed content, a branch-only confirmation fails after rewriting; confirmation against the integrated commit must satisfy O6 again. Dependencies must satisfy B2, term changes B3, and term-defining documents B4. Under truthful provenance and truthful review attestations, I found no remaining case in these findings where the required workflow passes yet dependent content lacks the stipulated independent review **(inference)**. [O1–O6](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v11.md:33), [B0–B4](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v11.md:50), [trusted attestations](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v11.md:168)

The round-8 items assess as follows; classifications are **judgments (inference)**.

| Round-8 item | Assessment | Evidence and limit |
|---|---|---|
| **1. Squash/rebase erases withdrawals and reviews** | **Resolved within the assumed workflow** | Section 4 states the loss; Q7 supplies the required pre-integration gate and integrated confirmation. This does **not** make the integrated checker alone able to prove that branch history was checked. [Section 4](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v11.md:121), [Q7](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v11.md:198) |
| **2. Confirmation selected by `seq`** | **Resolved in evaluation; partly resolved across the prototype** | The loader matches path plus exact confirmer/time and requires exactly one match. My probes selected B despite a newer C event; duplicate matches and deletion of B returned no entry. The writing wrapper still uses maximum `seq`; see below. [Loader](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust11.py:84) |
| **2a. Parallel confirmation conflict claim** | **Resolved** | The proposal explicitly distinguishes event-file conflicts from two branches editing the same document’s `verified`. [Record wording](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v11.md:162) |
| **3. Quoted and malformed declarations** | **Resolved** | Reserved syntax includes code fences; malformed lines are not declarations. Probes extracted B from a fenced declaration and only A from valid A plus malformed text. This is a syntactic convention, not quotation recognition. [Rule](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v11.md:109), [regexes](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust11.py:25) |
| **4. Additive attribution, scope and repair** | **Resolved** | Lookup remains a union. Confirmation uses current HEAD’s declaration scope; evaluation uses its selected snapshot. Probes found no attribution before repair, A when looking up the old commit through repaired HEAD, and `{A,C}` when the original declared C. S4 itself confirms the later head, so it does not directly test submission against the original commit. [Union](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust11.py:53), [entry points](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust11.py:163), [S4](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/test_trust11.py:681) |
| **5. Shallow checkout** | **Resolved** | Explicit full-history error remains; it is not presented as restoring discarded ancestry. [Check](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust11.py:35), [history rule](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v11.md:118) |
| **5a. Rebase and merge queues** | **Resolved at design level; integration coverage partial** | Section 4 includes rewrite-based merge queues; Q7 requires integrated confirmation. Q5 tests attribution after rebasing, while S1 tests invalidation after squash—not a complete queue workflow or preservation of existing rebase attestations. [Q5/S1](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/test_trust11.py:626) |
| **5b. Bots, web edits and signatures** | **Resolved within declared-label trust** | Missing provenance fails closed and can be declared later; account identity does not supply a model label. Signatures add no substitute for the required declaration under these rules. [Provenance](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v11.md:109), [bots/web edits](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v11.md:219) |
| **5c. Git replacements** | **Resolved in prototype** | The module sets `GIT_NO_REPLACE_OBJECTS=1`; S5 exercises replacement-based writer concealment. [Implementation](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust11.py:27), [S5](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/test_trust11.py:693) |

**Remaining prototype defect:** `confirm()` calls the inner submission routine, then selects the highest-`seq` event for the path instead of using the event just submitted. [Wrapper](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust11.py:168)

A wrapper-only in-memory reproduction, substituting inner submission and storage, produced:

```text
requested confirmer/commit: vendor/B reviewed-new
wrapper emitted confirmer/commit: vendor/C old
verified names requested confirmer: True
```

An existing high-`seq` event therefore contaminates the newly emitted confirmation. This example fails closed because the emitted event and `verified` disagree **(inference)**. Minimal implementation fix: pass the exact newly created event back from submission and assign its final timestamp directly; remove the maximum-`seq` lookup. This does not require changing the design **(inference)**.

**Final distinction (inference):** no further design mechanism is required under the assumed Q7 workflow. Merge commits remain the simpler preference; preserving all trust history is necessary only if the desired guarantee must be recoverable from integrated history alone. Prototype completion still requires the wrapper fix, workflow integration testing, and the already disclosed remainder of B0 validation. [Prototype limitation](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v11.md:223)
