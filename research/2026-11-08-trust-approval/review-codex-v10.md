# Codex adversarial review of trust proposal v10 (round 8), verbatim

**Verdict: v10 is not yet final as a design within the stated trust boundary (inference).** The remaining design blocker is history preservation: a non-shallow repository can still have lost the withdrawal history that v10 promises never to forget. Separately, the prototype selects confirmation events contrary to the design.

I made no repository writes and read none of the excluded material or Git history. The sandbox prevented temporary-file creation, so I used `python3 -I -B -c` for in-memory probes. These exercised the actual parser, fingerprints, contributor algorithm, event loader and evaluator, with Git/history/storage access substituted. They are not real-Git integration tests. The supplied results report **50/50**; I did not independently rerun that suite. [Recorded results](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/RESULTS-v10-raw.txt:45)

1. **Design blocker: full reachable history does not mean preserved history (inference).**

   O4 makes a withdrawal irreversible without new confirmation, including when the withdrawal is undone. The implementation checks commits reachable between the reviewed commit and the snapshot. [Design](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v10.md:33), [implementation](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust9.py:221)

   My probe constructed this history:

   - A writes the document; independent B confirms it.
   - A sets `status: deprecated` and removes `verified`.
   - A reverts that withdrawal, restoring the old confirmation.
   - Compare the original history with a squash-shaped history retaining the final document and original confirmation, but omitting the withdrawal commits.

   Both histories were modeled as non-shallow, with correct writer declarations.

   | Reproduced evaluation | Own-confirmed | Buildable |
   |---|---:|---:|
   | Withdrawal and revert remain reachable | No: O4 | No |
   | Squash-shaped history omits both | **Yes** | **Yes** |

   GitHub documents that squash merging does not preserve the intermediate commits on the base branch. Thus this is a platform behavior relevant to v10’s expressly supported squash workflow, without falsified agent labels **(inference)**. [GitHub merge documentation](https://docs.github.com/en/pull-requests/reference/pull-request-merges)

   The same structural limitation applies to collecting deleted term-review events: scanning every reachable commit cannot recover a review whose containing commits were eliminated by squash **(inference)**. The design’s protection explicitly depends on reachability. [Event-history rule](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v10.md:156)

   **Minimal design change (inference):** require preservation of trust-relevant committed history, including during integration. A simple concrete rule is:

   > Integrating a branch containing trust-relevant changes must retain its source head as an ancestor of the resulting snapshot. Trust-relevant history must not subsequently be rewritten away.

   Ordinary merges satisfy that requirement; squash/rebase workflows would need a separately specified preservation mechanism. Merely fetching more history or preserving `Agent:` messages cannot establish the existing “for good” guarantee **(inference)**.

2. **Prototype gap: confirmation selection uses `seq`, not `verified` (inference).**

   The design says the current confirmation is the event named by `verified`. The loader instead sorts confirmations by `seq` and overwrites the entry for each path. [Design](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v10.md:149), [loader](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust10.py:81)

   **Reproduced:** two valid events for one document, B first and C second; the document’s `verified` names B. The loader selected C and evaluation failed O1. Removing the unselected C event restored B’s confirmation without changing the document.

   **Minimal implementation correction (inference):** resolve by document path and the exact `(confirmer, time)` named by `verified`. Require one unambiguous matching event; never select the greatest timestamp or `seq`. The existing design already supplies the intended rule.

   The directory removes the shared-record conflict for **different documents**, which is exactly what Q4 tests. Concurrent confirmations of the **same document** still update the same `verified` field and may require merge resolution; “branches … merge without conflict” is too broad **(inference)**. [Q4](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/test_trust10.py:610)

   Deleting the selected confirmation should fail O2; deleting a term-review file cannot erase its historical effect while its containing commit remains reachable **(inference)**. The current evaluator and historical review collector support those respective behaviors. [O2 evaluation](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust9.py:210), [review collection](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust10.py:108)

3. **`Agent:` anywhere is mechanically clear, but quoted examples become declarations.**

   The exact parser produced:

   | Message content | Extracted agents |
   |---|---|
   | Fenced example containing a bare `Agent: vendor/B` line | B |
   | `> Agent: vendor/B` | None |
   | `Mentions Agent: vendor/B` | None |
   | A’s declaration followed by a pasted original message containing B’s declaration | A and B |
   | Valid A declaration plus `Agent: malformed` | A and `malformed` |

   These are reproduced results from the [actual regex](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust10.py:23).

   If all actual contributors remain declared, accidentally adding B conservatively excludes B from review; it does not remove A or enable A’s self-confirmation **(inference)**. But a quoted malformed declaration poisons provenance: the contributor algorithm rejects any extracted identity without a valid model label. [Contributor validation](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust7.py:64)

   A revert does not turn copied declarations into negative attribution; the parser simply unions them **(inference)**. If the reverting agent is omitted and only an original writer’s copied declaration remains, provenance is incomplete—outside the explicit “every agent that contributed” invariant. [Invariant and identity boundary](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v10.md:106)

   **Clarification, not a new independence mechanism (inference):** reserve exact standalone `Agent:` and `Agent-Of:` lines everywhere in messages, including code fences. Examples must be escaped or prefixed. Semantically distinguishing quotations would require a different declared syntax.

4. **`Agent-Of` permits lying, but does not override an existing writer.**

   **Reproduced:** an original `Agent: vendor/A` plus a reachable declaration attributing that commit to B yielded `{A, B}`. With the declaration outside the selected ancestry, the result remained `{A}`. The implementation uses a union and searches only ancestors of its chosen snapshot. [Declaration discovery and union](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust10.py:37)

   Consequently, conflicting declarations add exclusions rather than replace existing attribution; a declaration on another branch matters once it becomes reachable **(inference)**.

   **Also reproduced:** an unattributed commit later declared as B produced `{B}`, making A mechanically independent. If A actually wrote it, this enables self-confirmation—but only by making a false attribution. That is within the already excluded misdeclaration attack, not a newly demonstrated bypass under truthful provenance **(inference)**. [Declared-label limitation](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v10.md:114)

   Two narrower gaps remain:

   - **Prototype scope mismatch (inference):** `confirm()` searches declarations through the reviewed commit, while evaluation searches through the evaluated snapshot. A later repair cannot help submission against the original reviewed commit; a later additional writer can also be missed at submission and caught at evaluation. I reproduced the differing writer sets through those two scopes. Use separate `reviewed_commit` and `evaluation_snapshot` parameters. [Entry points](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust10.py:150)
   - **Repair wording gap (inference):** a malformed original `Agent:` plus a valid `Agent-Of` remains unknown. My probe returned `['malformed', 'vendor/B']`; the original invalid label survives the union. Thus “unknown … until declared” needs qualification or an explicit malformed-declaration repair rule. Missing declarations are repairable; malformed ones currently are not. [Design wording](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v10.md:108)

5. **Other platform cases do not all reduce to fetch depth.**

   | Case | Assessment |
   |---|---|
   | **`actions/checkout`** | The explicit shallow error correctly addresses its documented single-commit default. `fetch-depth: 0` fetches history; it cannot restore eliminated ancestry **(inference)**. [Checkout documentation](https://github.com/actions/checkout) |
   | **GitHub rebase-merge** | GitHub always creates new commit SHAs. Existing confirmation commits, term-review baselines and `Agent-Of` targets can therefore become stale **(inference)**. My rewritten-history probe retained the old event and object but failed O4 because its baseline was no longer ancestral. Q5 confirms only *after* rebasing, so it does not test preservation of existing attestations. [GitHub behavior](https://docs.github.com/en/pull-requests/how-tos/merge-and-close-pull-requests/merging-a-pull-request), [Q5](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/test_trust10.py:626) |
   | **Merge queue** | GitHub uses temporary merge groups, requires the `merge_group` workflow trigger, and supports merge/rebase/squash integration. The checker must assess the relevant combined snapshot, and rewrite-based integration still needs the preservation rule above **(inference)**. [Merge-queue documentation](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/configuring-pull-request-merges/managing-a-merge-queue) |
   | **Dependabot/bots** | Dependabot documents commit-message conventions, not emberdeck model declarations. A commit that changes no tracked content needs no writer attribution; a contributing commit without a valid declaration fails closed **(inference)**. Do not infer a model from the bot account. [Dependabot documentation](https://docs.github.com/en/code-security/tutorials/secure-your-dependencies/customizing-dependabot-prs), [contribution algorithm](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust7.py:45) |
   | **Web edits and signatures** | GitHub’s editor accepts a user-supplied message, and GitHub signs web commits. Neither establishes an emberdeck model label or independent review **(inference)**. A contributing web edit still needs provenance. [Web editing](https://docs.github.com/en/repositories/working-with-files/managing-files/editing-files), [signature documentation](https://docs.github.com/en/authentication/managing-commit-signature-verification/about-commit-signature-verification) |

   One further implementation hardening point: Git replacement refs affect object reads by default. Therefore `--is-shallow-repository=false` alone does not establish that the checker is reading the original DAG **(inference)**. Disable replacements for trust evaluation; this is not a common GitHub-default failure or evidence of a remote exploit. [Git replacement documentation](https://git-scm.com/docs/git-replace)

**Required before “final” (inference):** add the history-preservation constraint, fix event selection, and align declaration lookup with the evaluation snapshot. Explicitly reserve declaration syntax and qualify malformed-declaration recovery. Cryptographic model identity, producer-level independence, and replacing timestamps with opaque event IDs remain optional policy/design choices; none is needed to fix the reproduced blocker.
