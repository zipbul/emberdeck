# Trust-state debate, round 2 (Fable, 2026-11-16)

**Final verdict: a sidecar-only tool with selective invalidation by declared dependency ("F-doc"). Each confirmation binds the document's own text, the content of every document it references, and the bundle's whole term set. `--affected`, K4, K5, B3 and `sync` go.** Codex is right that v14's selective rules are unsound under composition; I concede that. Codex's cure (any Markdown change invalidates every confirmation) costs 16 re-reviews per edit on a 16-document bundle where 1 to 5 suffice, and the hole it closes can be closed without it.

Runs are in `scratchpad/debate-fable/`: `r2sim.py` → `r2-out.txt`, `gitlayout.sh` → `gitlayout-out.txt`. I read Codex's `conservative.py`, `attacks.py` and `attacks.txt`; I reproduced its composition attack and its review-race attack with my own code rather than re-running its files. The repository was not edited.

Designs named below:
- **V14**: the prototype's conditions.
- **S**: Codex's D1-S, every entry binds a digest of all Markdown files.
- **F-item**: entry binds own text (Open issues included), each referenced item's context, the bundle's term set.
- **F-doc**: as F-item, but binds the covered content of each referenced document.

## 1. Where Codex is right

- **Composition breaks V14.** Reproduced (`r2-out.txt`, B): branch A changes the term "working day" and names no affected document; branch B makes `notices.md` use "working days" and confirms it; after the merge V14 says `notices.md buildable = (True, [])`. No review saw that combination.
- **`--affected` is an unverifiable assertion.** The hole above exists because a reviewer on one branch cannot name a use that does not exist yet. I conceded the weakness in round 1 (section 5); the run shows it is a correctness hole, not only a judgement risk.
- **A literal sidecar port of K5 loses invalidations** when the naming entry is replaced. My round-1 "order-free K5" would have needed retained history. Dropped.
- **`--given` over the document's own content is not enough.** Reproduced (A): the referenced rule changed and was re-confirmed during the review; confirming with the old token was `ACCEPTED`, `buildable = (True, [])`.
- **Removing an Open issues bullet should not keep a confirmation silently.** The bullet is review input like any other text. K4's asymmetry goes; Open issues become part of the document's bound text.
- **D2's lifecycle writes are wrong** (`sync` turning `deprecated` into `draft`; `confirm` re-activating a withdrawn document). Not re-run by me; consistent with the prototype's `set_trust`, which overwrites `status` unconditionally.

## 2. Where Codex is wrong

### a. Whole-bundle invalidation is not needed to close the hole, and its cost is real

The composition hole has one cause: **term use is an implicit dependency**. V14 tracks explicit references by fingerprint and terms by a reviewer's list. Bind every entry to the bundle's whole term set and the list is not needed.

Run (B): after the same merge, F-item and F-doc both give `notices.md: entry still matches = False`. The hole is closed. The term document's own entry still matches, correctly: it was reviewed with that definition.

Can selective invalidation be closed completely? Yes, relative to what a confirmation attests. The rule is: **the fingerprint must cover everything the review attests about.** v14 section 2 attests: the document itself; its cited sources as read; and no contradiction with "the documents it references or that reference it"; plus terms.
- Own text: bound.
- Referenced documents: V14 and F-item bind only the referenced *items*. That is narrower than the attestation. F-doc binds the referenced documents' content, which matches it.
- Referring documents: the pair (R references D) is attested by R's review, and R's entry binds D's content. So D's entry need not bind R. *(inference from the fingerprint definition, not a run)*
- Terms: bound as a set, bundle-wide.
- Sources later changing: out of scope by owner decision Q4.

Two documents with no reference path and no term between them are independent by section 2's own scope. A merge of independent changes then cannot produce a combination that a review was supposed to have covered. S protects against more than section 2 claims; that extra is not in the approved attestation.

Cost, counted on a generated bundle of 16 concept documents (1 project, 3 domains, 12 features) plus `index.md` and `log.md`. Number of documents that need a new review after one edit, from a fully confirmed state:

| One edit | V14 | F-item | F-doc | S |
|---|---|---|---|---|
| typo in one feature's requirement | 1 | 1 | 1 | 16 |
| a domain rule changes (2 features reference it) | 3 | 3 | 5 | 16 |
| a domain rule nobody references changes | 1 | 1 | 5 | 16 |
| a project rule changes (12 features reference it) | 13 | 13 | 13 | 16 |
| a term definition changes | 1 | 16 | 16 | 16 |
| an Open issues bullet is added to a feature | 1 | 1 | 1 | 16 |
| a new feature document is added | 1 | 1 | 1 | 17 |
| an entry is appended to `log.md` | 0 | 0 | 0 | 16 |
| `index.md` gets another entry | 0 | 0 | 0 | 16 |
| a domain rule is retitled, reference texts follow | 1 | 1 | 5 | 16 |

A session of edits (rule change, three typos, an Open issue, a new feature, two log entries, a retitle), with and without a term change:

| Session | Reviews, restoring after every edit | Reviews, one round at the end |
|---|---|---|
| F-item, no term change | 9 | 6 |
| F-doc, no term change | 15 | 7 |
| S, no term change | 148 | 17 |
| F-item, with a term change | 25 | 17 |
| F-doc, with a term change | 31 | 17 |
| S, with a term change | 164 | 17 |

What the counts say:
- S demands the whole bundle after every edit, including a `log.md` line. Format v15 rule 12 requires a log entry for every removal, so the format itself triggers full re-review under S.
- If all edits are batched and reviewed once, S costs the bundle size (17) every session; F costs 6–7 unless a term changed. S grows with the bundle; F grows with the change.
- A term change costs the whole bundle in every sound design. That is the price of terms being global.
- *(inference)* Whether full re-review per session pushes agents to rubber-stamp is not measured, by Codex or by me. The counts are measured; the behaviour is not.

Two further defects in D1-S as specified:
- **Its review token includes the record state** (`conservative.py`, `token`: `'record': record(root)`). Confirming document A changes the token of document B under review. Reviews cannot run in parallel: after any edit, 16 confirmations must be strictly serial, each fetching a fresh token.
- **It hashes `index.md` and `log.md`.** v15 rule 13 says log history is not checked against current targets; S makes it a review input.

### b. The K5 merge defect

- S avoids it: there is no K5.
- F avoids it the same way: no K5, no sequence number. Run (B2): the round-1 situation 27 state gives V14 `buildable = (True, [])`, F-item and F-doc `entry still matches = False`.
- My round-1 fix (order-free K5 with acknowledged entries) is withdrawn. Term-set binding is simpler and needs no history.

### c. Record layout (real git, `gitlayout-out.txt`)

| Layout | Branches confirm | Merge |
|---|---|---|
| one file | adjacent documents (`refund-payment.md`, `refund.md`) | conflict in `record.json` |
| one file | documents far apart in the file | clean |
| one file | the same document | conflict |
| one file per document | different documents | clean |
| one file per document | the same document | conflict in that document's file only |

- Codex's "merged cleanly" was the far-apart case. The adjacent case conflicts.
- Under S the layout hardly matters: after any merge every entry is stale anyway.
- Under F it matters: unaffected confirmations survive a merge, so their records must merge without help. One file per document does that, and a conflict then means exactly "two different reviews of one document", which should stop.

### d. What `--given` must cover

Everything the entry binds, and nothing else: path, own text, each referenced document's covered content, the term set, and the fingerprint algorithm's version. Then any input that changed during the review changes the token (run A: `changed = True`). It must not cover the record, for the reason in 2a.

### e. Explicit `draft` and `deprecated`

Agreed with Codex in full:
- An authored `status: draft` or `status: deprecated` is a veto: not confirmed, and `confirm` refuses.
- The tool never writes or removes either. The author lifts a veto by editing the document, which changes its text and so requires a review anyway.

## 3. Final design

| Part | Decision | What breaks without it |
|---|---|---|
| `emberdeck status [<doc>]`, read-only | keep | agents cannot evaluate rule 2 or rule 3; round 1: 41 unsafe document states for a direct reader |
| `status` output: confirmed, buildable, failed conditions, review token | keep | no token to give to `confirm`; no reason to act on |
| `status` exit status usable by a hook | keep | asking stays an instruction |
| `emberdeck confirm <doc> --given <token>` | keep; `--given` mandatory | no record; without `--given`, an input changed during the review is recorded as reviewed (run A) |
| `--given` covers path, own text, referenced documents' content, term set, algorithm version | keep | run A: a referenced rule changed mid-review and the confirmation was accepted |
| `--affected` | **remove** | nothing: the term set is bound in every entry (run B) |
| `confirm` refuses when `emberdeck check` fails for the bundle, or the document is `draft`/`deprecated` | keep | a confirmation would attest passing checks that fail; a withdrawn document could be confirmed |
| `sync`; tool-written `status`/`verified` | **remove** | nothing for a reader who asks; round 1: wrong in 40 states, 14 after `sync` |
| Record: one file per document under `<bundle>/.emberdeck/record/`, versioned | keep | one file conflicts on adjacent parallel confirmations (run); unversioned, a clone has nothing buildable |
| Entry: own-text fingerprint, Open issues included | keep | a changed document stays confirmed |
| Entry: covered-content fingerprint of each referenced document | keep | a changed foundation stays trusted; with item contexts only, the entry is narrower than what section 2 attests |
| Entry: term-set fingerprint | keep | the composition hole (run B) and situation 27 (run B2) |
| Entry: Open issues list, term table, affected list, `seq`, time, model, sources read | **remove** | nothing reads them once K4, K5, B3 are gone |
| C1 (was K1): authored `status` is absent or `stable` | keep | a withdrawn or author-marked draft document is buildable |
| C2 (was K2): an entry exists at the document's path | keep | new, moved and copied documents inherit confirmation |
| C3 (was K3): every bound fingerprint equals the current one | keep | rule 2 has no mechanism |
| K4, K5, B3 | **remove** | covered by C3's wider binding |
| B0: the bundle passes `emberdeck check` | keep | duplicate IDs or unresolved references under a "buildable" answer |
| B1, B2: the document and every document it references are confirmed (greatest fixed point) | keep | a confirmed document resting on an unconfirmed or withdrawn one is buildable |
| Atomic write of a record file | keep | a torn file after a crash; it must read as "no entry", never as success |
| Roles, model configuration | remove | decided 2026-11-16 |

## 4. What changed my mind since round 1

- **`--affected`, K5, B3:** Codex's composition run, together with my own situation 27. A list written by a reviewer cannot cover a use that appears on another branch. Binding the term set replaces all three.
- **Item contexts → referenced documents:** the argument in 2a that a fingerprint narrower than the attestation leaves a hole. It costs more reviews (5 instead of 3 for a domain rule change) and I accept that for exactness. If the owner narrows section 2 to "the items it references", F-item is the exact design instead.
- **K4:** Codex's point that a deleted warning is unreviewed input.
- **`--given` scope:** Codex's review-race run.

Not changed: no document writes; one record file per document; `confirm` runs the checks; a skipped or shallow review is accepted by every design, S included.

## 5. Not reproduced

- Codex's D2 lifecycle runs and its 4,096-graph check were read, not re-run.
- The session counts depend on my generated bundle and edit list; the per-edit table does not.
- No agent was run: whether broad invalidation causes rubber-stamping is unmeasured.
