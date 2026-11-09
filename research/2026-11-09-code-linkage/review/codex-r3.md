# Codex adversarial review, round 3 (proposal v3), verbatim

**V3 is not final as a design (inference).** It fixes most isolated round-2 failures, but gap ownership, term dependencies, transition composition, and the audit input contract still need changes.

I wrote no repository files and read no excluded files, directories, or Git history. The supplied results report **42/42** passing; I did not rerun that filesystem-based suite. I ran additional function-level probes entirely in memory, replacing filesystem writes, Git responses, and auditor execution.

Evidence keys:

- **P**: [proposal-v3.md](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/proposal-v3.md)
- **E**: [edlink3.py](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/sim/edlink3.py)
- **T**: [test_v3.py](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/sim/test_v3.py)
- **R**: [RESULTS-v3-raw.txt](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/sim/RESULTS-v3-raw.txt)
- **V**: [format proposal-v15.md](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/review/proposal-v15.md)

All statuses, severity assessments, consequences, and proposed fixes below are **judgements (inference)**. File references and reproduced outputs supply their evidence.

**Round-2 disposition**

| Item | Status | Evidence and qualification |
|---|---|---|
| N1: mixed staged inputs | **Resolved** | P:47–53 requires configuration, documents, and source from one snapshot. E:104–119,172–179 implements that selection. R:28–29 records both regressions passing. Full document validation remains an explicitly disclosed prototype gap, P:173. |
| N2: gap associated only with item | **Partly** | Particular bullet identity, owning document, and `Affects:` are now checked, P:74,109–110; E:304–308,381–385. But links still have no association with their particular gap records; closing one gap exposes this remaining defect—finding F1. |
| N3: removal loses evidence and gap tracking | **Resolved** | Events retain the issued suspect and evidence, E:394–410; `lost` creates an independent gap record before the old link is deleted, E:413–414. R:17–19 records the relevant regressions. |
| N4: absent launcher and insufficient validation | **Partly** | Actual command execution and response validation now exist, E:358–388. Required-field validation and complete review inputs remain deficient—F4 and F6. |
| N5: context omits resolved citations | **Partly** | Item and direct-reference citations enter the digest, E:196–205; R:24 records the original regression passing. Moving Terms outside this digest creates an equivalent citation blind spot—F2. |
| N6: review snapshot and diff destination | **Partly** | Commit-based source/configuration/document inputs resolve the original dirty-tree mismatch, P:47–49; R:30–33. Review-state selection and the auditor’s snapshot-bound reading contract remain incomplete—F4–F5. |
| N7: counts and path encoding | **Resolved** | P:54–57 defines categories and lossless paths; E:49–51,219–234 implements them. R:3–4 records the corresponding tests. |
| N8: output, gate, R3 | **Partly** | Gate, exit statuses, and R3 baseline behavior are specified, P:120,146–152. But the output contract still omits required snapshot/completeness fields per operation; `context` is explicitly unimplemented, P:173. F8 addresses the remaining design issue. |
| Rebuttal 3: one bundle | **Resolved** | One bundle remains explicit, P:50. The original concession stands. Document validation beyond D1 is a disclosed implementation gap, not a reason to reopen multi-bundle support. |
| Rebuttal 10: independence and optional strong mode | **Partly** | The cooperative-evidence disclaimer and optional protected runner are appropriate, P:28–29,138–140,169. “Prevents accidental self-review” still exceeds what comparing configured identity strings establishes—F7. |

**New findings**

**F1 — Major; design defect: closing one gap can leave its links supported by an unrelated gap.**

P:72–74 stores no link-to-gap association. The second S6 form triggers only when a `gap` link’s item has **no gap record left**, P:96. E:299–300 implements precisely that condition.

Reproduced:

```text
Two links for one item, both verdict=gap.
Gap A's bullet disappears; gap B's bullet remains.
Auditor closes gap A.
remaining suspects: []
link verdicts: ['gap', 'gap']
```

The first S6 form correctly detects A’s missing bullet. The problem appears **after its final verdict**: B now suppresses reopening both links, although no record identifies B as their outstanding gap.

The same missing association prevents `renewed` from explicitly rebinding the links supported by that gap. P:110 and E:408–412 update the gap record, not its dependants.

**Fix:** store explicit gap IDs on link verdicts. Closing or renewing a gap must update or reopen its associated links according to a defined rule. Preserve independent gaps for `lost` implementations that have no current link. An unrelated gap for the same item must not satisfy the association.

**F2 — Major; design defect: Terms fingerprinting repeats the citation omission fixed for items.**

P:75 hashes a term’s **definition line**. P:80–85 includes resolved citations only for item text and referenced-item text. E:191,207 follows that division.

The approved format allows claims to cite sources through footnotes, V:142–143. Consider:

```markdown
- **day**: As defined in policy[^p].
```

Changing only `[^p]`’s source URL produced:

```text
term source changed:
terms equal True
item digest equal True
```

Thus neither S7 nor S3 detects a changed source that supplies the term’s meaning.

**Fix:** define a term-context fingerprint containing the definition plus its resolved citation dependencies. Also explicitly decide how referenced-item changes in term definitions participate. Use the resulting change to raise S7; semantic selection of affected links can remain the auditor’s job.

Moving term-use detection to AI is a defensible choice. Hashing only the visible definition line is the defect.

**F3 — Major; design ambiguity with prototype failures: transition composition is not settled.**

Three rules interact:

- `moved` closes old S4 and new S1, P:158.
- An unanswered suspect stays open, P:132.
- A present link updates only after all its suspects receive final verdicts, P:111.

The proposal does not define whether `moved` supplies an implicit destination verdict, what that verdict is, or how it interacts with destination S2/S3/S5/S6.

Reproduced:

```text
S4(old) -> moved(to=new)
S1(new) unanswered
remaining: ['S1']
```

E:413–427 deletes the old link but requires separate answers for the destination. The supplied rename test does not isolate this contradiction: T:387–390 sets an S4 override, while the fake auditor’s default answers other suspects `conforms` ([fake_auditor.py](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/sim/fake_auditor.py:17)).

S7 introduces another composition boundary:

```text
S7 -> reviewed, affected=[new link]
S1(new link) unanswered
KeyError
```

Validation accepts a current declaration as an affected link, E:375–378, but stale-marking assumes an existing review entry, E:428–431.

One interaction does work: final S3 plus S7 affecting that same link leaves S3 open afterward. My probe confirmed that stale-marking wins over the earlier link update.

**Fix:** specify transition precedence and atomic application:

- Prefer making `moved` resolve only S4, with an independently reviewed destination; revise P:158 accordingly.
- Alternatively, define an explicit destination verdict and prohibit it from overriding unresolved destination suspects.
- Represent term invalidation independently of an existing link entry.
- Define how multiple final link verdicts combine. The prototype’s “any `gap` wins,” E:426, is reasonable but currently unstated.
- Define whether associated gap mutations are committed when the link itself remains unresolved.

The S7 `KeyError` is a prototype bug; the missing composition rules are a design issue.

**F4 — Major; design underspecification: the auditor has no defined complete, snapshot-bound evidence interface.**

P:128–129 promises a batch containing the snapshot, suspects, items, and current links. It does not specify delivery or retrieval of source bytes, resolved context, old term definitions, missing bullets, or removed-item context.

The prototype batch contains item bodies only for item/link suspects, E:354–357. For an S7-only batch, my probe found:

```text
batch items: {}
batch keys: ['schema', 'snapshot', 'suspects', 'items', 'links']
```

It supplies neither old nor new term definitions. S7 itself contains only label and change category, E:309–313. The command runs in the repository’s working directory, E:358; merely receiving a commit ID does not establish which bytes a model subsequently reads.

There is also a concrete removal failure:

```text
Item deleted; old declaration removed; S4 remains.
audit -> KeyError for the deleted item ID
```

E:355 indexes current items using the old link’s ID. This prevents the legitimate post-reassignment lifecycle promised by P:162.

**Fix:** define either a self-contained evidence bundle or an explicit read interface pinned to the audited snapshot and identified baselines. Include:

- current code and item/context evidence;
- old/new term context for S7;
- prior bullet and associated links for S6;
- removal/log/prior-item context for S4.

Retain enough baseline identity to retrieve these inputs, with a defined fallback when unavailable. Semantic reasoning still belongs to AI; evidence selection can remain mechanical.

**F5 — Major; prototype defect and design clarification: gate review state is read from the working tree.**

P:47–49 says CI reads a commit, and P:70 says `reviews.json` is committed. Yet E:261–264 reads it directly from disk; `gate` reaches that loader through `suspects`, E:439–442.

In a memory probe, the same scanned commit returned:

```text
empty external review state: gate exit 1
populated external review state: gate exit 0
```

This is a snapshot-consistency issue even without deliberate forgery.

**Fix:** explicitly distinguish the committed review-state input used by `gate` from the state being accumulated by `audit`. Load gate evidence from the selected commit. Define the audit publication workflow so a later commit carries reviews of unchanged content without pretending the audit reviewed its own output.

Excluding review data from content digests is sensible; excluding it from snapshot selection is not the same thing.

**F6 — Major; prototype gap plus incomplete validation list: missing required fields can become successful verdicts.**

P:106 requires `reviewed` **with `affected`**, possibly an explicit empty list. P:130–132’s refusal list does not expressly require schema validation.

Reproduced:

```text
S7 -> {"verdict":"reviewed","evidence":"reviewed"}
accepted
remaining suspects: []
```

E:377 and E:430 substitute `[]` when `affected` is absent. This makes an omitted result indistinguishable from an explicit judgement that no links are affected.

E:373 also checks evidence after converting it with `str(...)`, rather than requiring an evidence string.

**Fix:** validate the complete response schema before mutation: required fields, types, link tuple shape, evidence text, and verdict-specific payloads. Preserve the distinction between an explicit empty affected set and a missing answer. Schema failures should refuse the response without changing state.

**F7 — Major; assurance wording defect: default mode verifies claimed identity, not the launched model.**

P:135 compares model suffixes. E:350 performs that comparison, then E:358 executes an arbitrary configured command. The recorded auditor identity comes from configuration, E:390.

No adapter contract or execution observation ties that command to the claimed model. An accidentally misconfigured command can therefore run the writer’s model under a different declared ID without maliciously editing the launcher.

Separately, my probe found that changing the configuration to equal writer/auditor IDs after an earlier review still allowed `gate` to return 0. Only `audit` performs that refusal, E:347–351.

**Fix:** either:

- narrow P:136 to “launches a separate process and rejects equal declared model IDs,” or
- define a trusted launcher/adapter contract that selects and reports the actual model and establishes fresh-context behavior.

Keep strong authentication optional. A fresh process alone is not a specified fresh model context.

The **scope digest itself is appropriate for scope**, P:52. It need not include every auditor setting. But configuration validity and any review-policy freshness rules must be separate, explicit checks; they cannot be inferred from S5.

**F8 — Minor; design wording/interface defect: “every change was reviewed” exceeds the gate’s coverage.**

P:27 says:

> “A passing gate says every change was reviewed.”

But R3 is explicitly nonblocking, P:114–120, and files without declarations can change without creating a blocking linkage suspect. R1/R2 likewise permit undeclared implementations, P:122–123.

**Fix:** say that passing means no mechanical errors or unresolved suspects remain **within the declared coverage and review-state rules**. Explicitly preserve R3’s advisory status.

For N8, also finish the machine contract: required snapshot identity, scope/completeness fields, and operation-specific required fields. P:148 lists record types but does not finish those requirements. E:444’s gate summary, for example, has counts but no snapshot identity.

**Boundaries I would retain**

These are preferences or accepted limits, not additional defects:

- Direct referenced-item text rather than unrestricted transitive expansion is defensible given V:116’s requirement to reference every item whose change could invalidate an item.
- Title normalization, file-level S2, canonical scope hashing, advisory R3, one bundle, and optional strong mode remain defensible.
- P:80–85 should still specify canonical ordering and serialization for the context digest; E:197–205 makes implementation choices that the design currently leaves implicit.
- Full document validation and `context` remain disclosed prototype omissions, P:173.

**Verdict: not final, prototype completeness aside (inference).**

The minimum design changes are:

1. Bind link verdicts to particular gap records and define closure/renewal effects.
2. Include resolved dependencies in term fingerprints.
3. Specify atomic transition composition, especially `moved`, partial batches, and S7 invalidation.
4. Define complete snapshot-bound auditor inputs and review-state selection.
5. Require verdict schemas, narrow default-mode assurance, and correct the gate’s coverage claim.
6. Finish deterministic fingerprint and output contracts.

None requires language parsing, mandatory human review, multi-bundle support, or mandatory strong mode.
