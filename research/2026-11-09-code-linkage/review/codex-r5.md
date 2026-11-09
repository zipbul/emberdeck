# Codex adversarial review, round 5 (proposal v5), verbatim

**V5 can be called final as a design; I found no remaining blocker or major design defect (inference).** One evidence-delivery defect remains in the prototype, and `context` output remains underspecified.

All statuses, severities, proposed fixes, and the verdict below are **judgements (inference)**.

References: **P** = [proposal-v5.md](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/proposal-v5.md), **E** = [edlink5.py](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/sim/edlink5.py), **T** = [test_v5.py](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/sim/test_v5.py), **R** = [RESULTS-v5-raw.txt](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/sim/RESULTS-v5-raw.txt).

**Status table**

| Item | Status | Evidence and qualification |
|---|---|---|
| G1: preserve removal obligations after S7 | **Resolved** | Entries remain with `full`; subsequent removal opens S4 (P:123–125). My memory probe returned `['S4']`; supplied regression also passes (R:52). |
| G2: complete evidence contract | **Resolved as design; partly implemented** | Current contexts, glossary, historical source/bullets, immutable blob access, lossless encoding, and unavailable-evidence handling are specified (P:149–163). One prototype omission remains below. |
| G3: review-state lineage and publication | **Resolved** | Accumulation uses the same audited snapshot or restarts from its committed state; publication must sit directly atop that snapshot (P:145–148,173–175). Unrelated-state regression passes (R:59). This operates within the explicitly limited trust model (P:176–180). |
| G4: referenced-item citations in term fingerprints | **Resolved** | Required by P:90–92; implemented at E:211–216. My citation-only change produced S7 and changed the term digest. |
| `moved` destination wording | **Resolved** | Destination follows its own S1 or S2; `moved` is explicitly the auditor’s conclusion (P:114). |
| Encoding and capacity | **Resolved as design** | Lossless text/base64, blob-only delivery above the limit, and `unresolved` on unavailable evidence (P:161–163). Supplied byte-round-trip/blob test passes (R:58). |
| Secrets boundary | **Resolved** | Sending included suspect files to the configured auditor and using exclusions are explicit (P:164–165). |
| K1 / missing identities | **Resolved** | K2 blocks the gate; audit requires identities; K1 retains its declared-model assurance (P:65,69,143–144,176–180; R:61). |
| Canonical scope JSON | **Resolved** | Sorted, compact serialization is implemented (E:119–120), matching P:53. |
| Unhashable `sid` / `verdict` | **Resolved** | String checks precede lookup (E:433–436). Both malformed values produced `Refused` in my memory probes. |
| `check` summary | **Resolved** | The contract now assigns open-suspect counts specifically to gate summaries (P:189–192); implementation matches (E:540–541,558–559). |
| `context` item/no-link output contract | **Partly** | P:195 still only says it lists items with declarations; record shape and representation of items without declarations remain unspecified. Implementation is explicitly omitted (P:217). Minor interface issue. |
| Dropping persistent `lost` records | **Resolved as an explicit scope choice** | Retirement still requires a final S4 verdict; subsequent gap maintenance belongs to documents (P:113–128). |

**New finding**

**F1 — Medium, prototype evidence-delivery defect; not a design blocker.**

A term’s referenced-item citation participates in its fingerprint but can still be absent from the auditor’s batch.

I reproduced this entirely in memory:

- Requirement Q says “Deliver in one day,” without directly referencing Policy.
- Term `day` references Policy.
- Policy cites `[^p]`.
- Only `[^p]` changes.

Result:

```text
suspects: ['S7']
term digest changed: True
new citation in batch: False
old citation in batch: False
```

The glossary record contained Policy’s text ending in `Policy[^p].`, but its `footnotes` was `{}`.

The cause is specific: E:215–216 includes referenced-item citations in the digest, while E:218–219 exports only the term’s direct footnotes and referenced-item bodies. E:417 forwards that incomplete representation. The supplied test obtains the citation through another linked item’s context, so it does not exercise this case (T:501–515).

**Fix:** include document-qualified resolved footnotes for every referenced item in the glossary payload, using the same closure as the term digest. Add the reproduction above as a regression. This implements the glossary’s “resolved footnotes and referenced items” contract (P:159–160).

Old resolved contexts are not promised—only old definition strings are (P:159–160). Their absence therefore is not independently a prototype violation. If historical evidence is necessary and unavailable, the specified outcome is `unresolved`, preserving the obligation (P:163).

**Verdict**

**No remaining major design defect or blocker found (inference).** G1–G4 now have adequate design answers. F1 needs an implementation fix; the `context` record contract needs a minor clarification. Neither requires reopening the architecture.

I wrote nothing, read no excluded files or Git history, and used memory-only probes. The supplied results report **61/61 passing** (R:63); I did not rerun that filesystem suite.
