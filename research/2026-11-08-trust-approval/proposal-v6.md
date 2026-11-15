# emberdeck v2 trust and confirmation: proposal v6

v6 revises v5 after Codex round 2 (`review-codex-v5.md`); round 1 is `review-codex-v4.md`. It is complete on its own.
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

### Own confirmation (O1-O5)

| # | Condition |
|---|---|
| O1 | `status` is absent or `stable`, and `verified` is one event equal to the record entry's confirmer and time |
| O2 | the record has an entry for the document's path |
| O3 | the covered content, each own item's context and each referenced item's context have the entry's fingerprints |
| O4 | since the reviewed commit, no commit added an Open issues bullet that the entry does not list, and no commit set `status: deprecated` (decided from git history; history unavailable means O4 fails) |
| O5 | no term review that applies to the entry's baseline (section 5) names this document |

A document whose own confirmation fails must not carry `verified`; a check reports one that does. Own confirmation
never returns by itself: after O1-O5 fail, only a new confirmation restores it. O4 makes this hold for bullets added
and then deleted, and for a withdrawal that is undone. Content that returns to exactly the reviewed text satisfies O3
again, because that text is what was reviewed.

### Buildable (B0-B3)

| # | Condition |
|---|---|
| B0 | the snapshot passes format v15's decidable checks (references resolve, reference text equals the target's title, IDs unique, and the rest of the v15 list) |
| B1 | own confirmation holds |
| B2 | every document holding an item the covered content references, anywhere in it (Purpose, Terms, items, use cases), is buildable |
| B3 | every Terms definition whose fingerprint differs from the entry's is covered by a chain of term reviews from the entry's fingerprint to the current one (section 5) |

**Evaluation order:** validate the snapshot (B0); compute O1-O5 and B3 per document; then B2 as the **greatest fixed
point**: start with every document that passes its local conditions and repeatedly remove those that reference a
removed one. Documents that reference each other are buildable together when each passes locally. No state changes
during evaluation. Cost: O(D + E) with a reverse-edge worklist for D documents and E reference edges.

## 2. What a confirmation attests

An agent that wrote none of the changes in its window (section 4) reviewed the document at a named commit and found:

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

- **Provenance invariant (proposed decision):** every commit whose content for a document differs from all of its
  parents declares every agent that contributed to that difference, as `Agent: <producer>/<version>` commit trailers
  (all of them count). A merge whose result equals git's own clean merge of its parents contributes nothing; a conflict
  resolution contributes and must declare its agent. A missing trailer, an id without `/`, a shallow history, or a
  baseline that is no longer an ancestor (rebased away; the window then starts at the document's creation, inclusive)
  makes provenance **unknown**, and unknown fails closed.
- **Window:** commits after the previous confirmation's reviewed commit up to the reviewed commit; with no previous
  confirmation, every commit up to it, the creating commit included.
- **Identity (proposed decision):** the **declared model label** is the part of the id after the last `/`, compared
  exactly after lowercasing. The guarantee is "different declared model labels", not "different models": aliases,
  renames and misdeclarations defeat it. Whether independence should be at model or producer level is Q2.
- **Eligibility:** the confirmer's label is known and differs from every writer's label. A confirmer that edits covered
  content becomes a writer of the next window.
- **Claim of a confirmation:** its confirmer wrote none of the changes since the previous confirmation; content
  unchanged since then was confirmed independently before.

## 5. Term changes (proposed decision)

Term use cannot be decided from characters, so a changed, added or removed Terms definition holds back every document
(B3) until reviewed. A **term review** records the term, the fingerprint it starts from, the fingerprint it ends at,
the commit, the reviewer and the documents it names. A document's B3 for a term holds when reviews form a chain from
its entry's fingerprint to the current one; a review that names the document withdraws its own confirmation (O5).
Reviews are bound to transitions, so a review of one change never covers another. The reviewer must not be a writer of
any commit that changed the term's fingerprint in the reviewed range (including changes to the items and footnotes the
term references), under the provenance invariant.

## 6. Sources

Confirmation is historical: the record identifies each source read by resource, retrieval time and SHA-256 of the
bytes. Keeping the bytes, and re-checking sources, are owner policies.

## 7. The record

Committed, outside the documents and every fingerprint. Per path: reviewed commit, confirmer, time, writers of the
window, fingerprints (content, items, referenced items, Terms), the Open issues bullets at confirmation, sources read.
Plus the list of term reviews.

## 8. Lifecycle

| Event | Own confirmation | Buildable |
|---|---|---|
| Covered content or a referenced item's context changes | fails (O3) | no |
| A reference's path or text becomes wrong | holds | no (B0) |
| An Open issues bullet is added (even if later removed) | fails (O4) | no |
| A referenced document is not buildable | holds | no (B2) |
| A Terms definition changes | holds | no until reviewed (B3); a review naming it fails O5 |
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

`sim/ember_trust6.py` evaluates O1-O5 and B0-B3, records confirmations and term reviews, and computes writers from git
history; `sim/test_trust6.py`: 24/24 pass (`sim/RESULTS-v6-raw.txt`). Beyond v5's sequences it covers Codex round 2's:
a broken reference after confirmation (own holds, not buildable); a squash naming two agents; a clean merge without a
trailer (no writer added) and a hand-resolved conflict without one (unknown); a rewritten baseline (window from
creation); a shallow clone (unknown); a document with an open reading confirmed under rule 8b, and a bullet added then
deleted (O4); a term review not reused for a different transition; a term reviewer who wrote a referenced citation
change; a removed term with an unknown reviewer; a reference only from a use case (B2); a tampered `verified` event
(O1); a withdrawal undone (O4); a retitle (the domain is confirmed again, the feature waits on B2 only and its
`verified` is never stale). B0 implements reference resolution, reference text and duplicate IDs only; the rest of the
v15 list is not in the prototype.

## Response to Codex round 2

| # | Finding | Response |
|---|---|---|
| 1 | no current validation | B0 |
| 2 | provenance through squash, rebase, cherry-pick, merges, shallow clones | Provenance invariant in section 4: all trailers; content-based contribution; clean merges contribute nothing; conflict resolutions declare; rebased baseline widens the window; shallow or missing is unknown and fails closed; creation commit inclusive |
| 3 | identity is a declared label | Section 4 says so; Q2 keeps the level an owner choice |
| 4 | P4 cannot tell settled questions | Rule 8b is the confirmer's judgement (section 2); O4 is the conservative mechanical withdrawal, now from history so deletion does not restore |
| 5 | removal vs restoration | Two layers (section 1); own confirmation never restores itself; withdrawal undone fails O4 |
| 6 | term reviews reusable | Reviews bound to transitions and chained per baseline; reviewer independence over every change to the term's fingerprint |
| 7 | references outside items lost | Dependencies extracted before normalization (section 3); N9 |
| 8 | fixed point unspecified | Greatest fixed point and evaluation order in section 1 |
| 9 | missing-step-reference review; fidelity | Added to section 2; fidelity is Q5 |
| 10 | event matching | O1 compares the structured event; record stores the time |
| Scope | mechanisms presented as consequences | Marked "proposed decision" |
