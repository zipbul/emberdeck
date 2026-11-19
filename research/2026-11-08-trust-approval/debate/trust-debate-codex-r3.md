**I change my recommendation to amended D3: agents maintain OKF metadata; the tool validates it against content-bound records.** Draft documents can be reviewed. Deprecated documents cannot. Keep selective invalidation, global term binding, and immutable review inputs.

Claude identifies real errors in my round-2 design. But D3 as written has a circular condition, an inadequate event comparison, and no protection for readers who skip validation.

I made no repository edits. All experiments are in [round3](/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/809f6dcb-2e1a-4a30-8c65-e046445a93dd/scratchpad/debate-codex/round3). No agent models were evaluated. Model names in copied fixtures are strings, not experimental participants.

The evidence consists of:

- [Fable’s copied simulation and output](/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/809f6dcb-2e1a-4a30-8c65-e046445a93dd/scratchpad/debate-codex/round3/fable-rerun.txt). Its review race, composition attack, K5 attack, and 16-document counts reproduced.
- [New experiments](/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/809f6dcb-2e1a-4a30-8c65-e046445a93dd/scratchpad/debate-codex/round3/round3.py) and [results](/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/809f6dcb-2e1a-4a30-8c65-e046445a93dd/scratchpad/debate-codex/round3/results.txt). Sixteen assertions passed. A separate fixed-point comparison passed all 4,096 cases.
- A 24-state metadata enumeration and five lifecycle checkpoints. These are bounded experiments, not coverage of every possible history.

**1.1 — Draft before review: agree. Change my design.**

My round-2 veto forced authors to advertise readiness before review. That was unnecessary. It also conflicts with format v15 rule 15’s instruction to keep unfinished changes in draft.

Use this transition:

1. The agent reviews a pinned snapshot while the document remains `draft`.
2. `confirm` records the review and returns its exact actor and timestamp.
3. The agent writes the matching `verified` event and removes `draft`, or writes `stable`.
4. `status` validates the final projection before reporting confirmation.

A crash between steps 2 and 3 leaves a recorded review with unfinished metadata. It does not produce a buildable document.

`deprecated` remains a veto. The tool must never silently reactivate it.

**1.2 — Unused OKF fields: partly agree. Reject the claimed equivalence.**

My design discarded useful interoperability information. I change that.

But OKF does not equate its advisory trust tier with current emberdeck eligibility. Section 5.2 explicitly permits content changes without reconfirmation. Section 5.3 makes trust advisory and permits consumption without trust frontmatter. Complete OKF support therefore does not, by itself, require `draft ⇔ no current emberdeck confirmation`. That is an additional emberdeck policy. [OKF v0.2 §§5.2–5.4](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/sources/okf-v0.2/SPEC.md:366).

Claude’s equivalence also fails for `deprecated`. A withdrawn document is unconfirmed, but must remain deprecated.

There is a circularity too. If confirmation requires matching metadata, the validator cannot derive the required metadata from confirmation.

Define three separate predicates:

- **Applicable record:** the record exists and all bound review inputs match.
- **Confirmed:** the record applies, the document is not deprecated, and its publication metadata matches.
- **Buildable:** confirmed, format-valid, and its required foundations are buildable.

The projection validator uses the first predicate. It does not use its own result.

**The requested counts**

“Misled” needs a definition. I counted disagreement between the visible metadata and current emberdeck record applicability, including loss of withdrawal status. This is a projection mismatch measure. It is not a finding that the file violates OKF.

Five independent checkpoints gave:

| Checkpoint | My round-2 D1 | D3 before agent repair | Amended D3 after repair | D2 before `sync` | D2 after `sync` |
|---|---:|---:|---:|---:|---:|
| New document | Mismatch | Mismatch | Correct | Mismatch | Correct |
| Successfully reviewed | Mismatch | Correct | Correct | Correct | Correct |
| Own content edited | Mismatch | Mismatch | Correct | Mismatch | Correct |
| Record deleted | Mismatch | Mismatch | Correct | Mismatch | Correct |
| Explicit withdrawal | Correct | Mismatch | Correct | Mismatch | Mismatch |
| **Mismatching checkpoints** | **4/5** | **4/5** | **0/5** | **4/5** | **1/5** |

D1 starts without projected verification. D3’s before-repair column starts with the same metadata as D2. The D2 columns execute the actual prototype. The D3 repair column models the amended projection rule.

The withdrawal result is concrete. D2’s `sync` overwrites `deprecated` with `draft`. A separate run reproduced `confirm` silently reactivating a deprecated document.

The exhaustive *metadata* enumeration uses:

- Applicable record: yes/no.
- Status: absent/stable/draft/deprecated.
- Verification: absent/matching event/other event.

That gives 24 checkpoints. Seventeen have a readiness or verification-presence mismatch. Given identical raw metadata, any direct reader sees those same 17 mismatches under D1, D3, or D2.

Amended D3 accepts five checkpoints without repair. None has that mismatch. It rejects the other 19, including wrong-event cases that still display the right trust tier. All 24 can be projected consistently after repair.

These results do **not** mean D3 keeps arbitrary working files accurate. A read-only validator changes nothing. A generic reader can still encounter stale metadata before the agent repairs it. D2 has the same exposure before `sync`.

**1.3 — Model provenance: agree. My removal was wrong.**

The owner’s 2026-11-16 note explicitly retains the confirming model in `verified`. Removing roles did not remove provenance. Restore actor and timestamp in the record and projection. [Proposal v14, owner decision](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v14.md:6).

Reject Claude’s “latest event at or after the entry” test. A later timestamp does not establish identity.

Run M5 supplies a later event attributed to an invented human. Claude’s timestamp inequality accepts it. Exact actor-and-time matching rejects it.

Parse both OKF event representations. Support lists in the format reader. The managed emberdeck projection uses the single matching event specified by v14. Treat that as an application policy, not as an OKF syntax restriction.

**D3 and lying agents**

D3 checks consistency, not whether review happened.

The enumeration also constructs 24 synthetic payload variants with forged matching records and matching metadata. All 24 satisfy the equality predicates without any review. Deprecated variants require an explicit lifecycle edit first.

That is not a measured attack success rate. It demonstrates the absence of authentication.

The costs are:

| Design | What an agent must do to fabricate a mechanically consistent claim |
|---|---|
| D1 | Write a matching record, or invoke confirmation without reviewing |
| D3 | Do that, then write the matching metadata |
| D2 | Invoke confirmation without reviewing; the tool writes the metadata |

D3 adds clerical work for an attacker. It adds no substantive review assurance.

Its benefit is narrower: it detects accidental disagreement while preserving OKF provenance. The KEP and Spec Kit analogies do not prove more than that. I did not reproduce those workflows.

**2.1 — What `--given` binds: change my design.**

Fable and Claude are right about record state.

A review attests content and its declared context. It need not attest the current confirmation records of other documents. Those records determine buildability when consumed.

Remove record state from the review token. Remove unrelated `index.md` and `log.md` content too.

The new token binds:

- Canonical target path.
- Own content, excluding the two managed projection fields.
- The complete declared review-input set described below.
- Global terms, including owner paths and contextual inputs.
- Extraction, schema, and attestation-policy versions.
- Withdrawal state.
- Any additional inputs explicitly included in the review.

Record writes no longer invalidate concurrent reviews. The token and stored applicability fingerprints describe the same review scope.

The token probes reproduce both unnecessary failures in my old design: an unrelated confirmation and a log append each invalidate the broad token.

**2.2 — Incoming references: disagree with both Fable and Claude.**

Fable’s argument can support a different contract: the newest valid review of either endpoint supplies the pairwise consistency claim.

It does not preserve v14’s stated per-document attestation. That attestation includes documents referencing the target.

Run R1 edits the referrer. Fable’s target fingerprint remains unchanged. Thus the target retains a claim over incoming content it never saw.

Bind the identities and content of direct incoming referrers. A new or removed incoming edge must also change the target’s review inputs.

This costs reviews. It preserves the stated claim.

Alternatively, explicitly rewrite §2 around pairwise coverage. Do not silently substitute that interpretation.

**2.3 — Transitive context: disagree with Claude’s conclusion; accept its conditional argument.**

Run R2 uses A → B → C, with no terms to mask the dependency.

C changes. Fable invalidates B. A retains its fingerprint.

Claude is right that an honest B review must inspect A under the incoming-reference obligation. It may catch the inconsistency. The run does not establish that a buildable contradiction survives an honest review.

But that does not make A’s original review cover C’s new meaning. It replaces A’s missing review with B’s later review. That is the same change in attestation ownership as 2.2.

Keep transitive context binding.

My precise scope is:

1. Start with the target, its direct referenced documents, and its direct incoming referrers.
2. Follow outgoing references transitively from that set.
3. Bind whole document content for the resulting set.
4. Do not recursively expand incoming references.

This covers referenced meaning without automatically taking the entire undirected connected component. Cycles terminate through set membership.

Run R6 catches the transitive change. R8 preserves reuse after an unrelated edit. R9 catches a new incoming edge.

**2.4 — Own-text fingerprint: change my design; reject Claude’s mixed proposal.**

Whole-file hashing and agent-maintained projection fields cannot coexist without invalidating the review during publication.

Exclude only `status` and `verified`. Retain exact bytes elsewhere, including Open issues, headings, link labels, and link paths.

Do not collapse whitespace. Do not reduce references to UUIDs in this design. That optimization needs its own specified equivalence and tests.

The production extractor must preserve bytes outside the excluded YAML fields and reject ambiguous metadata. My experiment’s fixture helper is not that production extractor.

There is another Fable omission: its referenced-document fingerprint uses v14 covered content, which excludes Open issues. Run R5 adds an issue to a foundation. The consumer fingerprint survives. My design includes those issues.

**2.5 — Update lock: change my design. Claude is right within a narrower contract.**

Remove the mandatory update lock.

Each record is a complete replacement. There is no shared sequence counter or cross-record read-modify-write transaction. The latest complete same-document claim may win.

Run W1 interleaves two replacements. The result is one complete record. Neither is torn.

Keep unique temporary files, atomic replacement, and strict parsing. Specify crash durability separately where required.

Atomic replacement does not create a content snapshot. A record lock would not solve that either.

**2.6 — Record path: retain my round-2 layout.**

Use:

`<bundle>/.emberdeck/records/<encoded-path>.json`

Store the canonical document path inside and verify it.

Mirroring the path is acceptable with a fully specified, collision-free mapping. It is not an improvement that justifies changing the current choice. Encoding still needs confinement and filesystem collision checks.

The per-document layout is the important decision. I did not rerun Git layout experiments this round. Both round-2 reports already support it.

**2.7 — B2 term foundations: agree with Claude’s precise reading.**

Use v14’s stated set: documents holding items referenced by any term definition, plus their buildable foundations.

Do not require every term-holding document to be buildable merely because it holds a definition. My phrase “global term foundations” was too broad.

Separately, every confirmation binds the whole term set. That includes:

- Labels and definitions.
- Owner paths.
- Set membership.
- Source attribution used by definitions.
- Referenced context, followed transitively.

Fable’s implementation omits the owner path from its term digest. Run R4 moves an identical definition between documents. An isolated consumer keeps its token.

That contradicts the claimed handling of term moves. It is an implementation omission, not evidence against term-set binding.

**2.8 — Snapshot acquisition and consumption: retain. Claude’s omission matters.**

A final run reads two files across an interleaved update. It obtains `(0,1)`, although the actual states were `(0,0)`, `(1,0)`, and `(1,1)`.

Sequential hashing can describe a state that never existed.

The reviewer must receive a pinned input set with its token. Validation and recording must use that same input set. The consumer must use the snapshot whose eligibility was evaluated.

A later live edit makes the old result inapplicable. It does not alter the earlier snapshot.

Production snapshot acquisition remains an implementation requirement. None of these Python experiments implements a complete transactional workspace.

**3 — Outstanding challenges between reviewers**

**The circular zero-unsafe count:** my objection stands. An evaluator cannot independently validate itself by supplying both the predicted result and the truth column.

This round’s 4,096-case check instead compares fixed-point elimination with a separate reachability oracle. They agree for all three-node directed graphs and all initial eligibility sets.

That supports the B2 graph algorithm. It does not prove fingerprint completeness or review quality.

**Scenario 27:** Fable’s round-2 code fixes the weakness in its round-1 fixture. Branch B now starts with the old definition. I reran it. V14 accepts the merged consumer; term-bound designs reject it.

**Lost K5 obligations:** agreement stands. Remove K5 rather than retain an incomplete event-history mechanism.

**Serial confirmations and log edits:** conceded. My round-2 token was unnecessarily broad. Reviews could run concurrently, but successful confirmations invalidated other outstanding tokens. Removing records and unrelated files fixes that obstruction.

Fable overstates rule 13 slightly. It exempts historical log links from current-target validation. It does not itself forbid hashing a log, and it says nothing about `index.md`. The stronger argument is that unrelated history is outside the review claim.

**Cost, now using the same fixture**

I applied both fingerprints to Fable’s 16-document bundle:

| Single edit | Fable F-doc | My amended scope |
|---|---:|---:|
| Feature typo | 1 | 3 |
| Referenced domain rule changes | 5 | 6 |
| Unreferenced rule in a referenced domain changes | 5 | 6 |
| Project rule changes | 13 | 16 |
| Term definition changes | 16 | 16 |
| Feature Open issue added | 1 | 3 |
| Log append | 0 | 0 |
| Index append | 0 | 0 |
| Domain retitle and matching reference edits | 5 | 6 |

These count invalidated review claims. They do not measure review duration.

My design is more expensive. Incoming obligations account for part of that cost. If that cost is unwanted, narrow the attestation explicitly.

**Review volume and rubber-stamping:** I found no direct 2025–2026 primary experiment establishing that more required specification reviews cause agents to rubber-stamp.

A related primary study, published **2026-06-26**, evaluates GPT-4o, Claude-4.5-sonnet, Gemini-2.0-flash, Llama-3.1-8B, and Mistral-Small-3.1-24B. It studies prompt-dependent conformance judgments, not increasing review workload. Its results cannot establish the proposed volume effect. I did not reproduce it. [Jin and Chen, *Are LLMs reliable code reviewers?*](https://link.springer.com/article/10.1007/s10515-026-00638-5)

Rubber-stamping from repeated re-review remains *(inference)*. Neither side should use it as measured evidence.

**4 — Remaining open points**

**D0 still standing?**

Yes, as an instructions-only policy with weaker mechanical guarantees.

The strongest argument for a tool is an information argument:

Two identical current documents can have different review histories. A reader given only those documents cannot distinguish them. Some retained evidence must bind a review claim to content.

Git history can carry that evidence. It still needs a defined claim format and a reader that checks applicability. That recreates part of the proposed tool.

The simulations add concrete counterexamples: stale metadata after edits, composition across branches, and unseen changes during review. They do not prove that agents obeying tool instructions outperform agents obeying D0 instructions.

Choose tooling to provide deterministic applicability checks. Do not claim it proves that review occurred or improved the specification.

**Replacement Phase 2 acceptance set**

Replace “27 of 29 pass” with explicit retained, changed, and new requirements. The present experiments are evidence and fixture sources. They are not passing production acceptance tests.

| Existing scenario | Replacement expectation |
|---|---|
| A1 | New document has no applicable record. Missing draft metadata produces a projection finding. |
| A2 | Agent repairs projection; read-only evaluation verifies it. Remove `sync` expectation. |
| A3 | Review a draft, record it, publish matching metadata, then obtain buildability. |
| A0 | No `--affected` requirement. First term definitions enter every review’s term binding. |
| A4–A5 | Remove role tests. Add actor-provenance tests without role eligibility. |
| B1–B2 | Own and referenced-document changes invalidate applicable records. |
| C1–C2 | Retitles and reference-text edits require renewed claims under exact content binding. |
| D1 | Delete a foundation’s record without changing content. The dependent loses buildability. |
| E1–E2 | Both issue addition and removal invalidate review inputs. |
| F1–F4 | Term changes invalidate all old term-bound claims. Reconfirming the holder alone does not release consumers. |
| G1–G2 | Removing the last definition still changes the global term set. |
| H1 | Replacing a holder’s record cannot release stale consumers. No retained K5 event is needed. |
| I1 | Non-term holder edits affect only declared review scopes and actual foundations. |
| J1 | Moving a definition changes owner identity in the term set. |
| K1 | Preserve withdrawal. Refuse confirmation while deprecated. |
| L1 | Moves and copies cannot inherit a path-bound record. |
| M1 | Valid cycles survive greatest-fixed-point evaluation. |
| N1 | Unavailable term-reference foundations block dependents. |
| O1 | Changes to any bound input reject the old review token. |
| P1 | Missing reference targets fail validation and applicability. |
| Q1 | Wrong actor or timestamp fails projection equality. |

Add these regressions:

- Fable’s reproduced composition and equal-sequence merge attacks.
- R1–R9: incoming edges, transitive context, term ownership, dependency issues, unrelated edits.
- M1–M5: projection states, pending publication, forgery limits, exact event matching.
- D2a–D2d: stale fields and withdrawal corruption.
- W1: complete per-document replacement.
- The 4,096-case independent B2 oracle.
- Record-independent tokens and unrelated log changes.
- Mixed-read rejection and consumer snapshot binding.

Also require production tests for malformed records, unsupported versions, merge conflicts, path confinement, cross-bundle isolation, interrupted writes, and immutable snapshot acquisition. Those requirements are **not fully reproduced by this round’s scripts**.

**F-doc versus F-item**

Agree with Fable on the minimum scope.

Section 2 says:

> “no item of this document or of the documents it references or that reference it”

That is document scope. F-item is narrower. My round-2 wording was insufficiently precise. [Approved attestation](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v14.md:40).

But Fable’s F-doc still omits incoming document content and referenced-document issues. It also stops before transitive meaning. My final scope addresses those omissions.

**Final design table**

“Changed” means changed or materially clarified since my round-2 recommendation. These are proposed revisions to the approved design.

| Command, flag, condition, or file | Keep or remove | Changed since R2; why | What breaks without it |
|---|---|---|---|
| `emberdeck check` | Keep format validation on a pinned snapshot | No | Invalid bundles can receive review records |
| `emberdeck status [<doc>]` | Keep, read-only | **Yes:** distinguish applicable record, confirmed, buildable, and projection findings | Publication state becomes circular or ambiguous |
| Machine-readable results and exit codes | Keep; distinguish eligible, ineligible, evaluation error | No | Automation can mistake failure for success |
| Status review token and snapshot identity | Keep | **Yes:** token covers declared review scope | Reviews cannot bind to their actual inputs |
| `emberdeck confirm <doc> --given <token>` | Keep | **Yes:** accepts draft; records review before metadata publication | Draft cannot complete review safely |
| `--given` | Mandatory | **Yes:** remove unrelated records and bundle files | Unseen relevant changes can be accepted |
| `--by <actor>` | Add explicit claimed model identity | **Yes:** restore owner-required provenance | Record and `verified` cannot identify the confirming model |
| `--affected` | Remove | No | Nothing; global term binding replaces impact lists |
| `sync` | Remove | No | Nothing; agents maintain checked metadata |
| Canonical target identity | Keep bundle-relative path, confinement, and record-path verification | No | Copies, moves, or ambiguous paths inherit claims |
| Applicable-record condition | Keep record existence, supported policy, and matching review inputs | **Yes:** separate from metadata | D3 cannot compute its required projection independently |
| Draft handling | Allow review; block confirmed/buildable until publication completes | **Yes:** fixes premature readiness | Review requires falsely advertising readiness |
| Deprecated handling | Preserve; refuse confirmation; block use | No | Withdrawn content can be reactivated silently |
| Projection agreement | Keep as a trust condition | **Yes:** agents write; validator checks | Generic OKF metadata drifts without a finding |
| `verified` comparison | Exact recorded actor and timestamp | **Yes:** restore provenance; reject timestamp inequality | Wrong actors or invented later events can pass |
| OKF event parsing | Accept mapping and list syntax | **Yes:** explicit interoperability requirement | Legal OKF representations are rejected |
| Own-content fingerprint | Exact bytes except managed `status` and `verified`; include issues | **Yes:** projection writes must not invalidate review | Changed content survives, or publication invalidates itself |
| Direct referenced documents | Bind full content under that same exclusion | **Yes:** replace ambiguous item-context wording | Confirmation is narrower than §2 |
| Direct incoming referrers | Bind membership and full content | No; now precise | Incoming obligations change without invalidating the claim |
| Transitive context | Follow outgoing references from the review-input set | No; now precise | Referenced meaning changes without a new claim |
| Global term set | Bind labels, owners, membership, definitions, attribution, contextual closure | No | Composition and term-move gaps survive |
| Permanent whole-bundle equality | Remove | No | Nothing under the declared dependency contract |
| Unrelated `index.md` and `log.md` token binding | Remove | **Yes:** avoid unrelated review rejection | Nothing; current applicable format checks remain |
| Additional explicitly reviewed inputs | Bind when part of the claim | No | A review can silently outlive an input it relied on |
| K4 issue-subset rule | Remove | No | Nothing; additions and removals are content changes |
| K5 ordering and retained affected events | Remove | No | Nothing; no impact-event obligations remain |
| B0 format validity | Keep | No | Matching records can authorize invalid bundles |
| B1 target confirmation | Keep | No | Reviewed foundations authorize an unpublished target |
| B2 foundation eligibility | Keep greatest fixed point; use v14’s precise term-reference foundation set | **Yes:** narrow “global term foundations” | Unavailable foundations remain usable |
| Original B3 | Remove; replace with term-set equality | No | Nothing; holder reconfirmation cannot release stale consumers |
| `.emberdeck/records/<encoded-path>.json` | Keep one versioned record per document | No | Review claims disappear; shared storage adds unrelated conflicts |
| Record contents | Path, schema/policy versions, input fingerprints, actor, timestamp | **Yes:** restore actor/time | Applicability or provenance cannot be checked |
| `.emberdeck/record.json` | Remove after explicit migration | No | Nothing; accepting both creates competing authorities |
| Shared clock, sequence, timestamp ordering | Remove | No | Nothing; these do not establish merge causality |
| Stored issue lists, affected lists, historical term tables | Remove from minimum record | No | Nothing once fingerprints replace K4/K5/B3 |
| Model roles and role configuration | Remove | No | Nothing under the owner’s decision |
| Claimed source-read receipts | Remove from minimum eligibility | No | Audit detail is lost; actual source review remains required |
| Unique temporary replacement file | Keep; transient, not versioned | No | Interrupted writes can expose partial records |
| Mandatory update-lock file | Remove | **Yes:** complete independent replacements need no shared transaction | Nothing under the stated last-complete-record policy |
| Strict record parsing and conflict rejection | Keep | No | Damaged records can produce positive results |
| Immutable review snapshot acquisition | Keep as a required integration contract | No | Token, checks, and record can describe different inputs |
| Consumer snapshot binding | Keep | No | Correct eligibility is applied to different bytes |
| Tool-written document metadata | Remove | No | Automatic projection is lost; agent repair is explicitly required |
| Agent publication procedure | Keep review → record → metadata → status verification | **Yes:** closes the draft transition and restores OKF signals | Recorded reviews remain unpublished or misleading |
