**Verdict: keep phase 2, but choose a smaller D1 variant. Do not implement D2.**

The reason is precise. Emberdeck needs a reusable, mechanically testable answer to “does a review claim still apply to these inputs?” An instruction cannot supply that answer across sessions unless agents reconstruct it themselves. A sidecar can. Frontmatter synchronization adds no stronger answer.

Choose **D1-S: snapshot-bound confirmations**. Keep `confirm`, mandatory `--given`, read-only `status`, and one sidecar. Bind each document’s confirmation to the entire specification bundle snapshot. Remove `--affected`, selective term invalidation, Open issues exceptions, model-role configuration, and all tool-written document fields.

This deliberately trades selective reuse for a smaller correctness contract. Any bundle Markdown change invalidates all confirmations. That includes harmless changes. It is a proposed revision to v14, not an implementation that preserves every v14 lifecycle outcome.

If “complete support” means that every agent really reviews everything, no agent uses stale knowledge, and every ordinary OKF consumer obeys emberdeck, **none of D0, D1, or D2 qualifies**. Editable files and review claims cannot establish those guarantees. Do not call that problem solved by adding `verified`.

The report is saved as [report.md](/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/809f6dcb-2e1a-4a30-8c65-e046445a93dd/scratchpad/debate-codex/report.md).

**What was examined and executed.**

I read the repository’s AGENTS.md, PLAN.md, v14, its prototype and tests, their Python dependencies, the Feature template, and the vendored OKF specification. The branch is `v2`. The owner’s removal of independence and roles is applied throughout this report.

All executable copies and fixtures are in the requested scratch directory. The repository was not edited. Existing changes to PLAN.md, HANDOFF.md, and v14 were preserved. No Rust change was made; `just check` was not run.

The evidence files are beside this report:

| Execution | Output | What it establishes |
|---|---|---|
| Copied `test_v14.py`, unchanged | `baseline.txt`: **29/29 passed** | The original scenarios reproduce. |
| Copied implementation without role refusal; tests A4/A5 removed | `no_roles.txt`: **27/27 passed** | The surviving approved scenarios reproduce. |
| `attacks.py` | `attacks.txt`: **37/37 adversarial assertions passed** | Includes reproduced defects, literal and durable D1 ports, and a real Git merge. “PASS” can mean a defect was reproduced. |
| `test_conservative.py` | `conservative.txt`: **40/40 passed** | Tests the proposed D1-S model, including its forgery limitation. |
| `extra_cases.py` | `extra.txt`: **8/8 passed** | Two bundles, record loss, deletion recovery, withdrawal, and actual Git conflicts. |
| Exhaustive graph oracle inside `attacks.py` | **4,096 combinations passed** | Every directed graph on three documents, including self-edges, crossed with every local-validity mask. Descending fixed point equals “no reachable invalid document.” |

The model is `conservative.py`. It writes `conservative.json` so it can coexist with the other experiments. The proposed product would write `record.json` only.

These are executable design tests, not a production implementation. Both models reuse the prototype’s partial validator and parsers. They do not establish full phase-1 integration, locking, crash recovery, or agent enforcement. No Claude Code or Codex behavioral experiment was run. Model names in the fixtures are inert strings, not models measured.

The runs are reproducible with Python 3. Run `attacks.py`, `test_conservative.py`, and `extra_cases.py` from this directory. The copied original tests accept an empty scratch-fixture directory as their argument.

**What “every situation” can honestly mean.**

There are infinitely many texts, histories, concurrent schedules, and agent behaviors. No finite list of 29 or 100 examples proves all of them. The comparison below partitions the problem by every input that can affect the decision:

1. Bundle membership, paths, document bytes, and reference graph.
2. Confirmation-record existence, contents, and integrity.
3. Change before review, during review, after confirmation, and after a status query.
4. Reader behavior: asks the tool, reads files directly, uses another OKF consumer, or uses cached content.
5. Review behavior: competent, shallow, skipped, or deliberately falsified.
6. Independent changes, composed changes, rollback, concurrency, and interrupted writes.

The graph subproblem was exhaustively executed within the stated finite domain. The remaining tables cover those classes and the owner’s named cases. **E** means a corresponding mechanical behavior was executed. **I** means *(inference)*, not reproduced end to end. An E does not imply that an actual coding agent was tested.

**The strongest attacks.**

First, the review race is larger than the document’s own content. In the prototype I captured a Feature’s fingerprint, changed its referenced rule, reconfirmed the rule, and confirmed the Feature using the old fingerprint. The Feature became buildable. Its review never saw the new rule. Adding an Open issues bullet during review and changing a global term during review also succeeded. The implementation captures current contexts when confirming instead of proving that those contexts were reviewed. E.

Second, D1 cannot just remove D2’s document writes. A term change names Feature F as affected. A later confirmation replaces the term document’s entry without naming F. With a literal sidecar-only port, F becomes confirmed again. The prototype’s defense is the removed `verified` field. A durable invalidation bit in F’s sidecar entry repairs this particular defect. E. But that adds retained history and merge semantics.

Third, D2 does not faithfully preserve lifecycle. `sync` changes `status: deprecated` into `status: draft`. `confirm` can remove deprecation and reactivate the document. Both were reproduced. E. “Keep the fields true” is not an adequate specification of withdrawal.

Fourth, Git can compose two individually reviewed states into an unreviewed meaning. On one branch I changed “working day” and confirmed that no documents were affected. On another I made a previously unrelated document use “working days” and confirmed it. Git merged the documents and sidecar cleanly. The durable D1 port accepted the merged consumer as buildable. E. Neither branch’s review assessed that combination. D1-S rejects it because neither confirmation names the merged bundle snapshot. E.

Fifth, D2’s visible fields do not encode buildability. I made a referenced document unconfirmed and ran `sync`. The dependent remained confirmed, retained `verified`, and was unbuildable. E. An OKF reader cannot recover B2 from that field.

**Lifecycle simulation.**

Here D1 means a v14-style sidecar implementation with K1’s frontmatter-event equality removed. Its precise record semantics are not specified by the proposed command syntax. Where necessary, I distinguish the literal port from a repaired implementation. D2 means the supplied prototype and v14 behavior, with roles removed.

D0 never automatically invalidates anything. Its safety depends on the agent recognizing the event and performing the required review. That is possible. It is not a deterministic tool result.

| Situation | D0 | D1 | D2 | D1-S; consequence for code generation | Evidence |
|---|---|---|---|---|---|
| New document from template | Instruction must prevent use. | No path entry: unconfirmed. | Unconfirmed; looks stable to OKF until sync writes draft. | No entry: deny. Prevents treating template completion as review. | E |
| Writer changes confirmed content | Agent must notice. | K3 denies. | K3 denies; old visible verification survives until sync. | Every confirmation becomes stale. Prevents reuse of old review for new requirements. | E |
| Own content changes during review | Agent must compare. | A required content fingerprint can reject. | Given fingerprint rejects; omitting it bypasses protection in prototype. | Mandatory snapshot token rejects. | E |
| Referenced context changes during review | Agent must notice external change. | Own-content-only `--given` is insufficient. | Old own-content fingerprint accepts unseen context. | Whole snapshot token rejects. | E |
| Issue, term, inbound link, or lifecycle changes during review | Agent must notice. | Depends on token scope. | Issues and terms can be accepted unseen. | Token changes for all these inputs. | E |
| Referenced item changes after confirmation | Re-review by instruction. | K3 invalidates consumer. | Same, plus eventual frontmatter changes. | All confirmations stale. Prevents old dependent review surviving changed premise. | E |
| Referenced item retitled | Agent must repair labels and assess. | Consumer may remain confirmed; owner K3 and bad label B0 block use. | Same. | All stale, even after fixing labels. More review than v14. | E |
| Reference path or label becomes wrong | Agent/validator must catch it. | B0 blocks despite normalized K3. | Same. | Snapshot changes; B0 also blocks. | E in original label tests; path variant I |
| Referenced item disappears | Validator/agent must catch it. | K3 and B0 deny. | Same. | Snapshot and B0 deny. Prevents implementing an orphaned obligation. | E |
| Referenced document loses confirmation without text changing | Agent must track review state. | B2 blocks dependent. | B2 blocks, but dependent can still look verified. | B2 blocks dependent without discarding its snapshot-matching review. | E |
| Open issues bullet added | Agent must stop and assess. | K4 invalidates. | Same; delayed visible update. | Snapshot changes; all stale. | E |
| Open issues bullet removed | Agent must know why. | K4 permits removal. | Removal preserves confirmation, even when the gap was not fixed. | Invalidates. Deleting a warning is not proof of resolution. | E |
| Existing issue rewritten or duplicated | Agent judges meaning. | New bullet text fails K4; identical duplication can disappear under set comparison. | Same fingerprint/set limitation. | Any byte change invalidates. | I for duplicate case |
| Term added, changed, removed, or moved | Agent must search every possible use. | B3 blocks until assessment; K5 handles named impacts. | Same, with affected frontmatter invalidation. | Entire bundle invalidated. No impact-list completeness assumption. | E |
| Last term removed | Easy to miss by searching only current terms. | Must retain prior term set for B3 and impact assessment. | Prototype retains it. | Snapshot changes; no historical term table needed. | E |
| Non-term edit in a term document | Agent decides scope. | May leave unrelated documents buildable. | Same. | All stale. This is a real precision loss. | E |
| Term definition references an unconfirmed item | Agent must trace indirect premise. | Global term dependencies block under B2. | Same. | Term-holder/dependency closure blocks. | E for v14; D1-S graph inference |
| Withdraw with `deprecated` | Instruction must be honored. | Lifecycle predicate can deny. | Denies until sync destroys the distinction; confirm can reactivate. | Denies; tool preserves bytes and refuses confirmation while withdrawn. | E |
| Set explicit `draft` | Agent must honor it. | Must define whether this is an intentional veto. | K1 denies until confirmation removes it. | Veto. Author must deliberately remove draft before reviewing that snapshot. | E for D1-S |
| Move document | Agent must decide identity. | New path lacks entry. | Same. | Membership/path digest changes; all stale. | E |
| Copy document | Agent may mistake copied verification for new review. | New path lacks entry; copied IDs can fail B0. | Copied frontmatter can appear verified before sync. | New snapshot; no inherited confirmation at new path. | E |
| Delete ordinary document | Agent must assess references. | Consumers fail if links break; unrelated entries can survive. | Same. | Snapshot invalidates all; B0 catches dangling references. | E |
| Delete term-holding document | Agent must assess implicit users. | Retained term entry can leave B3 permanently failing without cleanup semantics. | Reproduced independent document blocked by B3. | No tombstone dependency. Review surviving valid bundle; obsolete entries do not count. | E |
| Mutual references | Agent must reason about the cycle. | Greatest fixed point permits a wholly valid cycle. | Same. | Same closure rule; a bad member blocks the cycle and its consumers. | E; exhaustive three-node graphs |
| Unrelated document has format error | `check` can catch it if called. | Bundle-wide B0 denies. | Same. | Same. Global blocking follows the chosen bundle boundary. | I for full validator integration |

In all rows, a denied buildability result prevents the corresponding stale-input use **only when the consumer obeys it or an external gate enforces it**. The mechanical outcome is not evidence that an LLM will obey. *(inference)*

**Readers, review quality, and record attacks.**

| Situation | D0 | D1 | D2 | D1-S; consequence | Evidence |
|---|---|---|---|---|---|
| Agent asks before working | Must reconstruct review history or review again. | Receives computed eligibility. | Same; frontmatter adds no decision. | Receives snapshot-specific eligibility. This is the intended consumer. | I for agent behavior |
| Agent reads files directly | Instructions alone. | Sidecar is bypassed. | May see draft, but may also see stale verified or confirmed/unbuildable content. | Bypassed. No guarantee against building from stale or unreviewed text. | E for D2 fields; behavior I |
| Another OKF consumer | Default stable does not establish review. | Does not know emberdeck record. | Gains advisory provenance, not B0–B3 eligibility. | No emberdeck guarantee. A dedicated export would be a separate feature. | Source-backed inference |
| Agent caches text, then asks status about newer files | Cannot bind memory to files automatically. | A current status is not proof about cached input. | Same. | Consumer must bind the exact snapshot it reads to the result. | I |
| Files change after successful status | Earlier result becomes obsolete. | Same race. | Same; sync cannot recall prior reads. | Result remains about the old snapshot only. Use a pinned snapshot or recheck at acceptance. | I |
| Record deleted | Whatever evidence agent remembers remains. | No entries: deny. | No entries: deny even if files still say verified. | Deny. Loss causes work, not positive evidence. | E |
| Old record with changed documents | Manual comparison needed. | Usually K3 denies; selective inputs may miss composition. | Same. | Digest mismatch denies all affected snapshot claims. | E |
| Record malformed or conflict-marked | No record contract. | Must report error and deny. | Prototype raises JSONDecodeError. | Model also raises; production must return structured error, never success. | E |
| Forged record matches current files | Git text can also be forged. | Accepted without an independent trust boundary. | Matching record and visible fields accepted. | Accepted. Hashes authenticate bytes, not reviewers. | E |
| Agent writes `verified` alone | May persuade an incautious reader. | Must not grant sidecar confirmation. | Mismatch with record fails K1. | It is just a byte change; existing confirmations go stale. | E |
| Agent writes `status: stable` alone | Same reliance on instruction. | Cannot create absent entry. | Cannot create matching record/event. | Cannot create absent entry. | I; follows predicates |
| Shallow review or skipped review followed by confirm | No quality assurance. | Mechanically indistinguishable from a competent review over the same input. | Same. Prototype accepts empty source evidence. | Same. A matching token proves nothing about whether reading occurred. | E for acceptance; quality I |
| Source changes remotely after review | Agent may or may not revisit it. | v14 explicitly attests sources as read, not current sources. | Same. | Same scope. Bundle hashing does not monitor the web. | I |
| Review discovers error but author deletes the warning | Instruction must distinguish resolution from concealment. | K4 removal exception can preserve confirmation. | Same. | Byte change invalidates, but false reconfirmation remains possible. | E |
| Two independent bundles | Instructions must select scope. | Separate records and roots required. | Same; sync must stay in its bundle. | Separate snapshots. Editing bundle B does not affect A. | E for D1-S |
| Copy complete bundle and record | History may transfer informally. | Matching relative paths and contents can transfer review. | Prototype accepts complete copy. | Intentionally accepts the same snapshot as portable evidence. It is not a deployment authorization. | E for D2; D1-S inference |

D0 is not logically incapable of safety. An agent can perform a complete fresh review before every use and follow the policy perfectly. That avoids reusable confirmation state. It also makes the policy an agent procedure rather than a machine-testable phase-2 contract. No experiment here measures the cost or failure rate of that procedure.

**Git, composition, and failures between operations.**

| Situation | D0 | D1 | D2 | D1-S | Evidence |
|---|---|---|---|---|---|
| Branch checkout with matching documents and record | Agent interprets history. | Recomputes state in checkout. | Same; visible fields can come from another state if checkout is partial. | Matching complete snapshot remains eligible. Branch name is irrelevant. | I |
| Independent branch changes merged | Review merged semantics manually. | Selective fingerprints can accept a combination never reviewed together. | Frontmatter does not repair this semantic gap. | Merged digest differs from both reviewed snapshots; deny. | E for Git/D1 and D1-S composition; D2 inference |
| Same document or entry changed on both branches | Resolve conflict then review. | Must reject unresolved record/document conflicts. | Same, across more mutable representations. | Reject malformed state; a resolved new snapshot needs confirmation. | E for actual Git conflict |
| Resolve record conflict by keeping both entries | Agent might trust both reviews. | Can lose impact ordering or accept incompatible assumptions. | Matching frontmatter is not proof of merged review. | Entries still have old bundle digests. No acceptance for a new combined snapshot. | E |
| Revert content exactly before any sync | Agent chooses whether old review applies. | Current-state predicates can restore confirmation. | Prototype restores it. | Exact snapshot restoration intentionally restores applicability. | E |
| Revert body after D2 sync | Depends on instructions. | No mirrored document history to reconcile. | Stays unconfirmed because event was removed. Full-file restoration can resurrect it. | No sync-dependent distinction. | E |
| Revert only record | May restore misleading history. | Can restore revoked entries if document hashes still match. | Frontmatter may prevent it, unless restored too. | Old record fails on new bytes; matching old claims can return on identical snapshot. | E |
| Revert complete bundle and record | No memory outside Git. | Cannot distinguish from the former valid state. | Same. | Same. Permanent revocation needs external, non-rolled-back authority. | I; indistinguishability argument |
| Two confirmations write concurrently | No record race, but reviews may use different contexts. | Lost updates unless serialized. | Also has multi-document writes and ordering problems. | Serialize sidecar read/check/write; revalidate token under lock. | I; not stress-tested |
| Crash during write | Agent may see partial content. | Torn sidecar unless atomic replacement. | Record/frontmatter can disagree after partial operation. | Atomic sidecar replacement; malformed state denies. | I; crash injection not run |
| Unknown affected path | Agent may miss typo. | Must reject; silently ignoring loses invalidation. | Prototype accepts it. | No affected list exists. | E |
| Unknown schema, duplicate JSON keys, path escape, symlink escape, unreadable file | Agent may improvise. | Needs strict error handling and root confinement. | Same, with document-write risk. | Reject ambiguous/unreadable state; never report it buildable. | I; not implemented/tested here |
| Equal sequence numbers after branching | No sequence semantics. | Latest-entry K5 cannot order concurrent events reliably. | Frontmatter can preserve some local invalidations, not establish causal merge order. | No sequence or timestamp ordering is used. | I |

A valid old record and a maliciously restored identical record are identical inputs. A deterministic evaluator cannot distinguish them. Likewise, a conscientious review and a skipped review can submit identical commands. These are information limits, not missing lifecycle commands.

**The exact minimum I would implement.**

D1-S has two different hashes. Do not confuse them.

- The **bundle fingerprint** hashes a versioned, unambiguous encoding of relative Markdown paths and exact file bytes. Additions, deletions, renames, and metadata changes count. Include the bundle’s Markdown files, including reserved Markdown files. This is conservative and avoids semantic normalization bugs. Exclude the sidecar itself.
- The **review token**, supplied through `--given`, binds the selected document path, bundle fingerprint, record state, and algorithm/schema version. It is an opaque comparison token, not a signature. Changing a different confirmation during review can conservatively require a refreshed review decision. Identical idempotent record writes need not change it.

A confirmation entry stores the document path and reviewed bundle fingerprint. It does not store the whole record fingerprint as its permanent validity condition. Otherwise confirming document B would invalidate document A merely by updating the record.

`status` evaluates one consistent snapshot. It reports each document’s confirmed/buildable state, failed predicates, bundle fingerprint, and review token. It does not edit anything. Its output must distinguish a valid false result from an evaluation error. A wrapper can gate a selected document using the machine-readable result; another command is unnecessary.

`confirm <doc> --given <token>` rejects missing documents, stale tokens, invalid bundles, and documents explicitly marked draft or deprecated. It records the review claim only. The author removes an explicit draft or deprecated state deliberately before reviewing the new snapshot. The tool never silently promotes lifecycle.

Buildability requires valid format, the document’s matching confirmation, and matching confirmations throughout its explicit dependency closure and global term foundations. Include term-defining documents as foundations, and follow their item dependencies. Compute the greatest fixed point. This is more conservative than v14 for non-term edits in term holders.

A production implementation must serialize record updates and atomically replace the sidecar. It must inspect a stable document snapshot or detect concurrent mutation and refuse. An advisory record lock cannot stop an unrelated editor changing Markdown. Phase 4 must bind consumption to a pinned snapshot if it needs a race-free work interval. A status result alone is only a statement about the evaluated snapshot.

| Part | Decision | What breaks without it |
|---|---|---|
| `confirm` | Keep. | No explicit machine-readable transition from unreviewed to reviewed snapshot. Automatic confirmation would invent review. |
| `<doc>` argument | Keep, bundle-relative and root-confined. | Cannot distinguish which document the agent attests to reviewing. |
| Mandatory `--given` | Keep, covering the full review snapshot. | Reproduced race: current inputs can be recorded as if old inputs were reviewed. |
| `--affected` | Remove. | Nothing in D1-S. All bundle changes already invalidate every old entry. Retaining it would add an unnecessary semantic assertion. |
| `status` | Keep, read-only. | Consumers must duplicate graph evaluation, fingerprinting, and diagnostics. Phase 4 lacks a reusable decision interface. |
| Failed conditions and current fingerprints | Keep in status output. | A consumer cannot bind its input or determine why to stop. |
| `sync` | Remove. | Nothing in sidecar-based eligibility. Removes duplicate truth and multi-file mutation. |
| K1: lifecycle and matching `verified` | Split. Keep explicit draft/deprecated veto. Remove verified equality. | Without lifecycle veto, a withdrawn document could be freshly confirmed. Without verified equality, nothing breaks because the sidecar is authoritative. |
| K2: entry at document path | Keep. Remove role condition. | New or copied documents could inherit confirmation without review. Model identity does not repair this. |
| K3: covered content and referenced contexts | Replace with whole-bundle fingerprint equality. | Without equality, reviewed content can silently change. Separate context hashes are redundant under this stronger comparison. |
| K4: current issues are a subset of reviewed issues | Remove separate condition; include issues in bytes. | Nothing breaks. Issue removal now invalidates rather than being assumed to mean repair. |
| K5: later affected entry | Remove. | Nothing breaks. There is no selective affected history to retain or order. |
| B0: complete decidable validation | Keep; reuse phase 1. | A matching review claim could authorize malformed IDs, unresolved references, or invalid format. |
| B1: document confirmed | Keep. | An unreviewed document with reviewed dependencies could be used. |
| B2: confirmed foundations | Keep with term holders included. | A reviewed dependent could use an unreviewed or withdrawn foundation. Hash matching alone does not establish that each foundation was reviewed. |
| B3: term-set comparison against latest entries | Remove as a separate rule. | Nothing breaks. Every term edit changes the bundle digest; term foundations must themselves be confirmed. Deleted holders do not require permanent tombstones. |
| `<bundle>/.emberdeck/record.json` | Keep as the only durable tool-written file. | Review claims disappear across sessions, unless reimplemented in another store. |
| Temporary replacement file and lock | Use as transaction machinery; no second authority. | Concurrent or interrupted writes can lose entries or leave torn JSON. |
| Document writes to `status`/`verified` | Remove. | Only generic OKF presentation loses the mirrored advisory label. Emberdeck eligibility loses nothing. |
| Model-role config | Remove. | Nothing after the owner’s decision. |
| Model/time/source-read metadata in trust record | Remove from the minimum eligibility mechanism. | Audit detail is lost, but no retained predicate can use it to prove review quality. Source review remains part of the agent’s attestation. An audit product would need a separately justified requirement. |
| Permanent revocation history, signatures, remote service | Do not add to this scope. | These would be needed for a hostile-editor or irreversible-revocation contract. The proposed tool does not promise either. |

This is complete support for **snapshot applicability and dependency eligibility**, subject to a cooperative review claim. It is not complete support for every feature in v14. The precision exceptions are intentionally removed, not left half implemented.

**Attack the verdict too.**

D1-S has a substantial operational cost. Correcting a typo, retitling an item, editing an unrelated feature, or appending a bundle log entry invalidates every confirmation. Agents must finish writing a bundle snapshot before confirming documents for implementation. If review work is interleaved with constant edits, this design can be painful.

That can encourage rubber-stamping. *(inference)* No benchmark here quantifies that cost. The recommendation minimizes state-machine complexity, not review time. If actual use establishes that broad invalidation is unacceptable, selective reuse becomes a justified feature. Then implement it completely: durable per-target invalidation, explicit empty impact assessment, merge-aware review bases, and race-safe capture of every review input. Do not treat the current 27 tests as that implementation’s completion criterion.

D1-S also cannot stop an agent from requesting a fresh token without reading the documents. It cannot prevent direct file use. It cannot prove that a source supports a claim. It cannot detect a forged matching record. It cannot keep already-generated code synchronized. Those limitations also apply to D2.

D0 remains a legitimate smaller choice if the owner drops reusable, mechanically checkable confirmation and requires a fresh semantic review before every use. Under the stated three uses of trust, however, dropping the predicate means delegating the state machine to each agent. Keeping one deterministic implementation is justified. *(inference)*

**Why D2 is not “complete support.”**

The vendored OKF specification makes `verified` advisory. Absent status means stable; absent verification means unverified. These are separate facts. Its trust tier does not mean emberdeck buildability. Its fields cannot express the whole dependency closure. [OKF v0.2, §§5.2–5.4](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/sources/okf-v0.2/SPEC.md:366)

If generic OKF publication becomes a requirement, D2 still lacks:

- A defined mapping for confirmed-but-unbuildable documents.
- Correct preservation of deprecation and intentional draft state.
- Atomic publication of documents and their matching trust projection.
- Coverage of external edits, checkout, merge, copy, and reads between edit and sync.
- A way to identify which snapshot the consumer actually read.
- A consumer contract that gives the projection its intended meaning.

Even a watcher cannot withdraw bytes already read. *(inference)* An immutable exported snapshot with a defined consumer policy is a defensible separate feature. Continuously rewriting working files is not equivalent. There is no present requirement that justifies adding that exporter to the minimum.

**Primary evidence and its limits.**

| Source | Date | Models measured | What it supports |
|---|---|---|---|
| Repository AGENTS.md and PLAN.md | Read 2026-11-16; PLAN records decisions through that date | None | Product scope, completed phase 1, intended agent delivery. |
| [Trust proposal v14](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v14.md) and copied Python prototype | Approved 2026-11-13; roles removed 2026-11-16 | None | The actual transition rules and executable counterexamples. |
| Vendored OKF v0.2 specification | Publication date not stated in the inspected specification; read 2026-11-16 | None | Advisory trust fields and lifecycle semantics. Do not mistake example timestamps for publication dates. |
| [OpenAI: Custom instructions with AGENTS.md](https://learn.chatgpt.com/docs/agent-configuration/agents-md) | Undated living documentation; accessed 2026-11-16 | None | Codex loads an instruction chain, subject to precedence and a size limit. This describes delivery, not guaranteed compliance. |
| [Anthropic: Automate actions with hooks](https://code.claude.com/docs/en/hooks-guide) | Undated living documentation; accessed 2026-11-16 | None | Hooks can run deterministic checks at lifecycle events. PostToolUse cannot undo an action already executed. This does not establish coverage of arbitrary filesystem access. |
| [Anthropic: Effective harnesses for long-running agents](https://www.anthropic.com/research/effective-harnesses-for-long-running-agents) | 2025-11-26 | Discusses Opus 4.5 in Claude Agent SDK experiments; no emberdeck comparison | Reports cross-session failures and benefits from persistent artifacts. It does not measure D0 versus D1, or same-model versus different-model review. |

I used the OpenAI Docs skill for the Codex documentation check. No evidence here establishes that a different model reviews better than a second pass by the same model. No such requirement is retained. Nor does any cited evidence prove that sidecar tooling improves semantic review quality. The case for the sidecar is the executable stale-state and composition behavior, plus the explicitly limited contract it can enforce.
