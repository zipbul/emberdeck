# emberdeck v2 trust and confirmation: proposal v7

v7 revises v6 after Codex round 3 (`review-codex-v6.md`); earlier rounds: `review-codex-v4.md`, `review-codex-v5.md`.
It is complete on its own. Principle added in v7: **what can be recomputed from git history is recomputed at every
evaluation**; the record is trusted only for what cannot be (that a review happened, when, and what it named).
Owner decisions it serves: AI-only process (2026-11-09); mechanical checks 100% decidable; format v15 unchanged.
Detailed policies are not decided here. Mechanisms that support a guarantee but are choices, not consequences of the
owner's decisions, are marked **(proposed decision)**.

## 1. Two layers

| Layer | Meaning | Kept as |
|---|---|---|
| **Own confirmation** | an independent agent reviewed this document's covered content at a named commit, and nothing since has defeated that review | `verified` in the document and an entry in the record |
| **Buildable** | the document is own-confirmed, the current snapshot passes the decidable checks, every document it references is buildable, and every term change since its confirmation is reviewed | computed at each evaluation; never stored |

Agents build only from buildable documents, whole documents only. `verified` reflects own confirmation only, so a
change in another document never forces this document to be confirmed again; it only makes it unbuildable until that
other document is settled. This removes v5's contradiction between "remove `verified` on any failure" and "dependants
hold again".

### Own confirmation (O1-O6)

| # | Condition |
|---|---|
| O1 | `status` is absent or `stable`, and `verified` is one event equal to the record entry's confirmer and time |
| O2 | the record has an entry for the document's path |
| O3 | the covered content, each own item's context and each referenced item's context have the entry's fingerprints |
| O4 | since the reviewed commit, no commit added an Open issues bullet that the entry does not list, and no commit set `status: deprecated` (decided from git history; history unavailable means O4 fails) |
| O5 | no valid term review that examined this entry's baseline names this document; such a review withdraws for good, even if the term later returns to its old text |
| O6 | the confirmer is independent of the document's writers **recomputed from history** (section 4), so a hand-edited record that names a writer as confirmer fails |

O1 also requires each trust key (`status`, `verified`) to appear at most once. A document whose own confirmation fails
must not carry `verified`; a check reports one that does. Own confirmation never returns by itself: after O1-O6 fail,
only a new confirmation restores it. O4 makes this hold for bullets added
and then deleted, and for a withdrawal that is undone. Content that returns to exactly the reviewed text satisfies O3
again, because that text is what was reviewed.

### Buildable (B0-B3)

| # | Condition |
|---|---|
| B0 | the snapshot passes format v15's decidable checks (references resolve, reference text equals the target's title, IDs unique, and the rest of the v15 list) |
| B1 | own confirmation holds |
| B2 | every document holding an item the covered content references, anywhere in it (Purpose, Terms, items, use cases), is buildable |
| B3 | every Terms definition whose fingerprint differs from the entry's is covered by a chain of valid term reviews, each of which examined this entry's baseline, from the entry's fingerprint to the current one (section 5) |
| B4 | every document that defines a term is buildable: term use cannot be decided from characters, so every document is taken to depend on every definition |

**Evaluation order:** validate the snapshot (B0); compute O1-O6 and B3 per document; then B2 and B4 as the
**greatest fixed point**: start with every document that passes its local conditions and repeatedly remove those that
reference, or depend through a term on, a removed one. Documents that reference each other are buildable together when each passes locally. No state changes
during evaluation. Cost: O(D + E) with a reverse-edge worklist for D documents and E reference edges.

## 2. What a confirmation attests

An agent that never wrote any part of the document (section 4) reviewed it at a named commit and found:

- the decidable checks pass;
- format v15's review rules hold: 4, 5, 6, 7, 8, 8a, 8b, every product step that should reference a requirement does
  (v15 Checks, "whether a product step is missing a reference"), and for a change, rule 15;
- every claim that cites a source is supported by it as read at confirmation (silence is not support);
- product choices are recorded as v15 requires and contradict no source and no item of this document or of the
  documents it references or that reference it;
- every open reading in Open issues meets rule 8b: the requirements it touches hold under every candidate.

A document with open questions can therefore be confirmed when rule 8b holds, as format v15 intends. When the confirmer
finds a problem the sources and documents cannot settle, it records an Open issues bullet and asks a person (owner
decision, touchpoint 2); the bullet withdraws own confirmation (O4) until a new confirmation.

Not attested: that code conforms; that sources still say the same (section 6); whether a recorded product choice is the
one made in the pre-writing discussion (owner question Q5).

## 3. Covered content and fingerprints

- **Covered content:** frontmatter other than `status` and `verified`; the body without the `# Open issues` section
  (heading included), footnote definitions after it kept; headings recognised outside fenced code blocks (CommonMark
  §4.5). Fingerprints replace each reference with its target ID; **dependencies are extracted from the text before that
  replacement**.
- **Item context fingerprint** and **term fingerprint**: as code-linkage proposal v5, section 5 (kind, text, referenced
  items' texts, cited footnote definitions; a term adds the footnotes of the items it references).

## 4. Writers and independence

- **Writers of a document (proposed decision):** every agent that ever contributed to its covered text at its path, or
  to the text of any item it now holds, traced by the item's UUID across moves and copies. Recomputed from git history
  at confirmation and at every evaluation (O6).
- **Contribution:** a commit contributes when its content differs from every parent's. A two-parent merge contributes
  unless its content equals git's own clean merge of the parents; resolving a conflict by choosing one side counts. Any
  other merge contributes.
- **Provenance invariant (proposed decision):** every contributing commit declares every agent that contributed, as
  `Agent: <producer>/<version>` commit trailers (all of them count). A missing trailer, an id without `/`, or a shallow
  history makes provenance **unknown**, and unknown fails closed.
- **Identity (proposed decision):** the **declared model label** is the part of the id after the last `/`, compared
  exactly after lowercasing. The guarantee is "different declared model labels", not "different models": aliases,
  renames and misdeclared trailers defeat it. Whether independence should be at model or producer level is Q2.
- **Eligibility and claim:** the confirmer's label is known and differs from every writer's label: **the confirmer
  never wrote any part of the document**. v6's narrower window (writers since the previous confirmation) is dropped:
  it needed the predecessor confirmation to be trusted from the record, which a hand edit could change. Cost: a model
  that once edited a document can never confirm it; a third model does.

## 5. Term changes (proposed decision)

A changed, added or removed Terms definition holds back every document (B3) until reviewed. A **term review** records
the term, the fingerprint it starts from, the fingerprint it ends at, the commit, the reviewer, the **baselines it
examined** (for each pending document, the commit of its record entry) and the documents it names.

- A review applies to a document only for the baseline it examined; a document confirmed again later needs a new
  review for any later change, even a repeat of the same transition.
- A review is **valid** when its commit is an ancestor of the snapshot and its reviewer is independent of every writer
  of the term's fingerprint (definition, cited footnotes, referenced items and their footnotes), recomputed from
  history.
- A valid review that names a document withdraws that document's own confirmation for the examined baseline (O5),
  whatever the term later becomes.

## 6. Sources

Confirmation is historical: the record identifies each source read by resource, retrieval time and SHA-256 of the
bytes. Keeping the bytes, and re-checking sources, are owner policies.

## 7. The record

Committed, outside the documents and every fingerprint. Per path: reviewed commit, confirmer, time, fingerprints
(content, items, referenced items, Terms), the Open issues bullets at confirmation, sources read. Plus the term reviews.
Writers are not stored; they are recomputed. Trusted from the record: that a confirmation or a review took place,
its time, and what a review named.

## 8. Lifecycle

| Event | Own confirmation | Buildable |
|---|---|---|
| Covered content or a referenced item's context changes | fails (O3) | no |
| A reference's path or text becomes wrong | holds | no (B0) |
| An Open issues bullet is added (even if later removed) | fails (O4) | no |
| A referenced document is not buildable | holds | no (B2) |
| A Terms definition changes | holds | no until reviewed for its baseline (B3); a review naming it fails O5 for good |
| A term-defining document is not buildable | holds | no (B4) |
| The record is edited to name a writer as confirmer | fails (O6) | no |
| Withdrawn (`status: deprecated`) | fails (O1, and O4 after the withdrawal is undone) | no; documents referencing it fail B2 |
| Path change, copy, record lost | fails (O2) | no |

## Owner questions (core)

| Question | Recommendation | Basis |
|---|---|---|
| Q1. Agents build only from buildable documents, whole documents only? | Yes | The content-quality study found 10% of claims about standards wrong and 8 contradictions in unreviewed output while every decidable check passed; it shows review is needed, not how effective this review is |
| Q2. Independence by declared model label or by producer? | Model label | A policy: nothing measured shows which level suffices; OKF issue #60 shows only that OKF's tier cannot tell self-confirmation from independent confirmation |
| Q3. What a confirmation attests (section 2) | As written | Format v15 makes its review rules a condition of leaving draft (rule 15) |
| Q4. Sources historical or continuing? | Historical | Continuing agreement needs a re-fetch schedule, which is a policy |
| Q5. Must the confirmer check product choices against the pre-writing discussion? | Owner's call | It would need the discussion to be recorded where the confirmer can read it; without it, a plausible invented choice passes (Codex round 1, finding 5) |

## Detailed policies (not proposed; the owner decides)

Whether an unbuildable document blocks a commit or a merge; how confirmation and term review are started; the trailer's
name; whether OKF `generated` is written; keeping source bytes; re-checking sources.

## Prototype

`sim/ember_trust7.py` evaluates O1-O6 and B0-B4, records confirmations and term reviews, and recomputes writers and
review validity from git history; `sim/test_trust7.py`: 31/31 pass (`sim/RESULTS-v7-raw.txt`). Beyond v6's sequences
(all kept) it covers Codex round 3's: a repeated A->B transition after the feature was confirmed again (B3); a naming
review followed by a revert of the term (O5 holds); a hand-edited record naming the writer as confirmer (O6); a feature
using a term from a draft domain (B4); a conflict resolved by taking one side without a trailer (unknown); a second
`verified` key (O1); a moved document whose item's original writer tries to confirm it (refused, traced by UUID).
B0 implements reference resolution, reference text and duplicate IDs only.

## Response to Codex round 3

| # | Finding | Response |
|---|---|---|
| 1 | term reviews not bound to document baselines | Section 5: reviews record the baselines they examined and apply only to them; R1 |
| 2 | a revert erases a naming review | O5 is durable for the examined baseline; R2 |
| 3 | hand-edited record bypasses independence | O6 recomputes writers from history at every evaluation; the window is dropped; R3 |
| 4 | initial term dependencies unreviewed | B4; R4 |
| 5 | parent-equal conflict resolution escapes | Contribution rule in section 4; R5 |
| 6 | one event not enforced | O1 requires each trust key once; R6 |
| — | moves lose earlier writers (found while fixing 3) | Writers traced by item UUID; R7 |
