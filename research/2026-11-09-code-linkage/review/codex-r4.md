# Codex adversarial review, round 4 (proposal v4), verbatim

**V4 is not final as a design (inference).** The simplification fixes most round-3 findings, but S7 can erase a future removal-review obligation, and the “self-contained” batch still lacks essential evidence.

I wrote nothing and read no excluded files, directories, or Git history. The supplied results report **51/51 passing**; I did not rerun the filesystem suite. I ran memory-only probes against `edlink4.py`.

Evidence abbreviations:

- **P**: [proposal-v4.md](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/proposal-v4.md)
- **E**: [edlink4.py](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/sim/edlink4.py)
- **T**: [test_v4.py](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/sim/test_v4.py)
- **R**: [RESULTS-v4-raw.txt](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/sim/RESULTS-v4-raw.txt)

All statuses, severity assessments, consequences, fixes, and the finality verdict below are **judgements (inference)**. References and reproduced results supply their evidence.

**Round-3 status**

| Item | Status | Evidence and qualification |
|---|---|---|
| F1 / N2: particular gap association | **Resolved** | Each link stores its bullet; S6 checks that association, P:74–75,102. Both two-bullet reproductions pass, R:21–23. |
| F2: term dependency fingerprint | **Partly** | Direct citations now participate, P:87–88; R:29. Citations of referenced items remain omitted—G4 below. |
| F3: transition composition | **Resolved for the reported cases** | Independent destination review, explicit application order, same-bullet requirement, and S7-last precedence are specified, P:110–120. R:26,33,46 covers the reproductions. The replacement invalidation mechanism introduces G1. |
| F4: complete snapshot-bound inputs | **Partly** | A batch contract now exists, P:141–145; deleted-item handling and S2 diffs are demonstrated, R:20,40. Its evidence selection remains incomplete—G2. |
| F5: gate review-state selection | **Partly** | Gate selection is fixed, P:166–167; E:481–488; R:37–38. Audit-state provenance and publication preconditions remain unspecified—G3. |
| F6 / N4 validation component | **Resolved as design** | Whole-response validation precedes mutation, P:113,146–150; E:434. Required `affected`, evidence types, conflicting bullets, and several malformed responses are tested, R:9–14,26,30. Prototype validation still has edge cases noted below. |
| F7 / rebuttal 10: independence assurance | **Resolved** | P:155–159 explicitly limits the assurance to declared identities and a separate process. K1 applies to both gates, P:60–65; R:8. |
| F8: coverage overclaim | **Resolved** | P:28–30 correctly limits passing to declared coverage and leaves R3 advisory. The separate review-state claim at P:25 is undermined by G1. |
| Digest order | **Resolved as design** | Ordering and NUL joining are explicit, P:80–88. Prototype scope serialization differs from the specified whitespace-free JSON, E:120 versus P:53. |
| Open N4: launcher and complete inputs | **Partly** | Launcher exists, E:425; validation is materially improved. G2 remains. |
| Open N5: resolved citations | **Partly** | Item citation fingerprints remain implemented, E:201–207. Term dependency closure and audit delivery remain incomplete—G2/G4. |
| Open N6: audit snapshot and baseline | **Partly** | Current content and S2 diff destinations are pinned, E:358–363. Historical evidence and accumulated-state provenance remain incomplete—G2/G3. |
| Open N8: machine output contract | **Partly** | Summaries and navigation fields are substantially specified, P:168–174. `context` still lacks a precise item/no-link record contract; its implementation is explicitly omitted, P:196. This is a minor interface issue. |
| Previously resolved N1 / N7 | **Remain resolved** | Snapshot selection and lossless paths/classification remain specified, P:48–58; R:3–4,35–36. |
| Previously resolved N3: removal evidence and gap tracking | **Partly under the new scope** | Removal events retain evidence, R:19. Persistent lost-gap tracking is deliberately withdrawn, P:122–123. Separately, G1 can eliminate removal review itself. |

**G1 — Major, design defect: S7 deletion can erase a subsequent S4 obligation**

P:119–120 deletes affected link entries. But S4 exists only when **an entry** has no current link, P:100; E:319–321.

Memory reproduction, using the specified S7 state transition:

```text
Reviewed link L exists.
S7 -> reviewed, affected=[L].
Delete L's review entry; record the new term context.
Before reviewing the resulting S1, remove L's declaration.

remaining suspects: []
```

The probe returned exactly `[]`.

This loses more than an S2 baseline. A previously reviewed implementation can disappear without a final verdict on its disappearance. That contradicts P:25’s claim about “every link that disappeared.” The resulting R1 does not repair the missing review because R1 never blocks, P:125–133.

**Fix:** retain the entry and mark it as requiring a full review. Existing entries must continue generating S4 if their declarations disappear. A single invalidation flag is sufficient; independent gap records need not return. Newly declared links without entries can remain S1.

Losing a diff baseline alone would be an acceptable full-review tradeoff. Losing the removal obligation is not.

**G2 — Major, design defect: the self-contained batch is not sufficient to perform its assigned reviews**

P:141–145 selects file and item contents through suspects, supplies old/new term **definitions**, and supplies current link tuples. That does not supply the context needed to decide which links a term change affects.

The S7-only probe produced:

```text
files: {}
items: {}
links: [one current link]
terms.day.old: "- **day**: See policy[^p]."
terms.day.new: "- **day**: See policy[^p]."
```

The digest changed, but neither resolved policy citation nor item/code context reached the auditor. This follows E:356–358,370–378. The supplied test only establishes that old/new definition strings exist; it does not establish that the changed citation is supplied, T:351–353.

There are additional omissions in the same contract:

- Ordinary item batches omit resolved footnote definitions, E:370–373, although those definitions participate in the item digest, P:82–86.
- S1/full reviews do not generally receive Terms definitions; `terms` contains only S7 entries, E:374–375.
- A deleted-file S4 has no current file bytes, and the batch has no historical-source retrieval step, E:356–363.
- S6 receives current bullets but not the vanished supporting bullet; review entries retain only its hash, P:74–75; E:370–373.

These are design omissions, not merely failures to implement a complete specification: P:141–145 does not require the missing evidence while claiming “The auditor needs nothing else.”

**Fix:** define a mechanically selected evidence closure:

1. Deliver resolved item and term contexts, including citations.
2. For S7, deliver the candidate item contexts needed to select affected links, with snapshot-bound code access where needed.
3. Supply historical source/context and previous gap evidence for removal and gap reviews, or explicitly record their unavailability.
4. When unavailable evidence prevents a verdict, leave the suspect unresolved.

This can be a complete bundle or an immutable read interface. Neither requires language parsing.

**G3 — Major, design underspecification: publication lacks a review-state lineage rule**

The gate correctly reads committed reviews. Audit deliberately reads working-tree reviews, P:138–140; E:422. No rule requires those accumulated reviews to derive from the selected commit’s review state.

Consider this allowed-input sequence:

1. Commit A predates a reviewed link L.
2. Commit B contains L’s review entry but removes its declaration, so B has S4.
3. From A’s checkout, run `audit --snapshot B`.
4. Audit uses A’s review state, which has no entry for L. With L also absent from B’s source, neither S1 nor S4 exists.
5. Publish that result atop B as a `reviews.json`-only commit.

This is an inference from P:97,100,138–154 and E:303–321,422–424—not a reproduced repository sequence. It requires no forged verdict. The accumulated state simply lacks an obligation present in B’s committed state.

Likewise, “commit reviews alone” guarantees unchanged content relative to the publication commit’s parent, **not necessarily relative to the audited commit**. P:153–154 leaves that relationship implicit.

**Fix:** specify that accumulated audit state starts from the selected snapshot’s committed state and advances through identifiable audit outputs. Reject or reconcile unrelated state. Require publication to preserve the audited content snapshot, and retain that binding in subsequent audit passes.

Working-tree accumulation is defensible; unconstrained replacement of its starting baseline is the problem.

**G4 — Major, design defect: a term’s referenced-item citations remain outside its fingerprint**

P:87–88 includes a referenced item’s text but not its resolved citations. E:209–212 implements that boundary.

Memory reproduction:

```markdown
- **day**: Defined by [Policy](#<rule-id>).

## Policy
- ID: <rule-id>
Policy[^p].
[^p]: Source https://example.org/one
```

Changing only that URL produced:

```text
item digest changed = True
term digest changed = False
```

A requirement can use “day” without directly referencing the Policy item; term-use inference is explicitly delegated to S7, P:90–91. In that case this dependency change escapes the intended S7 selection step.

**Fix:** include the resolved citations of directly referenced items in term context, using the same bounded ordering rule as item context. Unrestricted transitive expansion is unnecessary.

**Other simplification boundaries**

- **Dropping `lost`: acceptable scope decision, with a real reduction in assurance.** S4 still requires `retired`, `moved`, or `unresolved`, P:110; it does not immediately become R1. After a final retirement, linkage no longer tracks the missing implementation’s gap; P:122–123 explicitly assigns that to document maintenance. I would not block finality merely to restore `lost`. G1 is different: it can bypass the retirement verdict itself.

- **Targetless `moved`: acceptable, but its description is too narrow.** P:110 says the destination is reviewed “on its own S1.” A move into an existing linked file may instead produce S2. Clarify that destination review follows ordinary suspect rules, and that `moved` records the auditor’s conclusion rather than mechanically proving a destination. This is minor wording, not a reason to restore a target field.

- **Batch size and binary-ish text: an unfinished transport contract.** P:56 admits any otherwise eligible file without a NUL in its first 8,000 bytes; P:141–145 imposes no batch-size limit. The prototype decodes source with replacement, E:358. My invalid-UTF-8 probe returned `False` for byte round-tripping. Define lossless byte delivery and explicit handling of oversized inputs—chunking or refusal that leaves obligations open. The lossy conversion is a prototype defect; the unspecified encoding/capacity behavior is a design gap.

- **Secrets in files: an explicit scope consequence, not grounds for a speculative scanner.** The full-file rule sends included content to the configured auditor, P:141–145; E:425. State this boundary clearly. Exclusions already exist, P:51–57. Secret detection, redaction, or mandatory human approval is not required to finalize this linkage design.

- **K1: adequate for its narrowed claim.** It compares declared suffixes, P:65,155–157. Missing identities are refused by audit, E:419–421, but not generally by gate scanning, E:222–224. Clarify configuration validity separately if identities are mandatory for every operation. Do not describe K1 as actual-model verification.

- **Prototype-only details do not determine finality.** Besides scope JSON whitespace, malformed unhashable `sid`/`verdict` values can raise `TypeError` before a structured refusal, E:389,393. The `check` summary omits the required open-suspect count, E:504–505 versus P:169–170. These warrant implementation fixes, not redesign.

**Verdict**

**Not final, prototype completeness aside (inference).** The minimal design changes are:

1. Preserve removal obligations when S7 invalidates a link.
2. Complete the snapshot-bound evidence contract, including historical evidence, encoding, and capacity failure behavior.
3. Bind accumulated review state and publication to the audited snapshot and its review-state lineage.
4. Include referenced-item citations in term fingerprints.

The remaining wording and output clarifications are minor. None of these changes requires language parsing, mandatory human review, reinstating independent gap records, or mandatory strong mode.
