# emberdeck v2 trust and confirmation: proposal v5

v5 revises v4 after Codex round 1 (`review-codex-v4.md`). It is complete on its own. Owner decisions it serves:
AI-only process (2026-11-09); mechanical checks 100% decidable; format v15 unchanged; no detailed policy or command is
decided here.

## 1. What "confirmed" means

A concept document (project.md, a Domain doc, a Feature doc) is **confirmed** at a snapshot when all of these hold.
Every condition is decidable from the snapshot and its git history.

| # | Condition |
|---|---|
| P1 | `status` is absent (stable) and `verified` holds one event |
| P2 | the record (section 4) has an entry for the document's path whose confirmer equals the `verified` event |
| P3 | the covered content (section 3) has the fingerprints in the entry: content, each item, and each referenced item's context |
| P4 | no Open issues bullet of the document is missing from the entry's bullet list (bullets added after confirmation defeat it; removed ones do not) |
| P5 | every document holding an item the covered content references is confirmed (computed together for documents that reference each other) and none is deprecated |
| P6 | every Terms definition in the bundle has the fingerprint recorded in the entry, or a term review (section 5) covers its current fingerprint and does not name this document |

A path change, a copy, or a lost record leaves P2 false: the document is confirmed again. `verified` on a document that
fails P2-P6 is stale and is removed; a deprecated document keeps `status: deprecated` and never holds `verified`
(OKF §5.3 derives the tier from `verified` alone).

**Agents build only from confirmed documents**, whole documents only: a document with an open question is not
confirmed, so no part of it is built from.

## 2. What a confirmation attests

An agent that wrote none of the changes since the previous confirmation (section 6) reviewed the document at a named
commit and found:

- every decidable check of format v15 passes;
- the review rules of format v15 hold: 4, 5, 6, 7, 8, 8a, 8b, and for a change, 15 (the items it flags were reviewed);
- **every claim that cites a source is supported by that source**, as read at confirmation (silence is not support);
- **product choices** (decisions, and values a requirement sets) are recorded as format v15 requires (rationale; for a
  decision, alternatives or "not recorded") and contradict no source and no other item of the document or of the
  documents it references or that reference it.

It does not attest that the product owner chose a recorded choice: the writing agent recorded the pre-writing
discussion, and the confirmer checks the record, not the discussion. It does not attest that code conforms, or that
sources still say what they said (section 7).

When the confirmer finds a problem it cannot settle from the sources and the documents, it records it as an Open
issues bullet naming the affected items and asks a person (owner decision, touchpoint 2). The document is then not
confirmed (P4) until the answer is in it.

## 3. Covered content and fingerprints

- **Covered content:** the frontmatter other than `status` and `verified`, and the body without the `# Open issues`
  section (heading included); footnote definitions after that heading are kept. Headings are recognised outside fenced
  code blocks (CommonMark §4.5).
- **Item context fingerprint** (same as code-linkage proposal v5, section 5): the item's kind; its text (lines under
  its heading without the heading, footnote definition lines and surrounding blank lines, references replaced by the
  target ID); the texts of the items it references; the definitions of the footnotes those texts cite. A retitle
  changes nothing; a reference's path or title text changing changes nothing, but format v15's checks still require
  the reference to resolve and its text to equal the target's title (P-check before confirmation, section 2).
- **Term fingerprint:** the definition line, the footnotes it cites, the items it references and their footnotes.

## 4. The record

Committed, outside the documents and outside every fingerprint. One entry per confirmed path:

- the commit reviewed, the confirmer's actor id, the time;
- the writer ids of the window (section 6);
- the content fingerprint, the item context fingerprints, the referenced items' context fingerprints;
- the Open issues bullet fingerprints present at confirmation;
- the fingerprint of every Terms definition at confirmation;
- the sources read: for each cited `sources[].id`, the resource, the retrieval time and the SHA-256 of the bytes read.

**Binding to the reviewed revision.** The fingerprints are computed from the reviewed commit, never from a working
copy. An edit made after that commit changes the covered content, so P3 fails until a new confirmation.

## 5. Term changes

Whether a document uses a term cannot be decided from its characters (format terms are used in inflected forms), so a
changed, added or removed Terms definition makes every document fail P6 until a **term review** records the term's
new fingerprint and names the documents the change affects. Named documents stay unconfirmed until confirmed again;
the others hold again. A term review is done by an agent that did not write the term change.

## 6. Independence

- **Writers of the window:** the agents whose commits changed the document's covered content between the previous
  confirmation's reviewed commit (or the document's first commit, when there is none) and the commit under review.
  Each such commit names its agent in a commit trailer as an OKF §7 actor id. A commit that changed covered content and
  names no agent makes the window's writers **unknown**.
- **Model identity:** the part of the actor id after the last `/`, compared exactly after lowercasing
  (`anthropic/claude-opus-5.5` and `claude-code/claude-opus-5.5` are the same model). An id without `/` is unknown.
- **Eligibility:** the confirmer's model is known and differs from every writer's model; unknown writers make no
  confirmer eligible. A confirmer that edits covered content becomes a writer, so another agent confirms.
- **What this shows:** declared identities only. Aliases, renamed models and misdeclared trailers defeat it; a
  protected runner that supplies identities independently would give more, and is not part of this proposal.
- **Claim of the latest confirmation:** the confirmer wrote none of the changes since the previous confirmation;
  content unchanged since then was confirmed independently before.

## 7. Sources

Confirmation is **historical**: it attests the sources as read, identified in the record by retrieval time and
digest. It does not promise that a source still says the same; re-checking sources is a policy for the owner.

## 8. Lifecycle

| Event | Effect |
|---|---|
| Covered content, an item, or a referenced item's context changes | P3 fails |
| An Open issues bullet is added | P4 fails; removing a bullet (a fixed gap) does not |
| A referenced document stops being confirmed or is deprecated | P5 fails |
| A Terms definition changes | P6 fails for all until the term review |
| The document is withdrawn | `status: deprecated`; `verified` removed; it is never confirmed again, and no document referencing its items can be confirmed |
| Path change, copy, record lost | P2 fails |

## Owner questions (core)

| Question | Recommendation | Basis |
|---|---|---|
| Q1. Agents build only from confirmed documents, whole documents only? | Yes | The content-quality study found 10% of claims about standards wrong and 8 contradictions in unreviewed output while every decidable check passed (`../2026-11-08-content-quality/RESULTS.md`); it shows review is needed, not how effective this review is |
| Q2. Independence at the level of model (section 6), or of producer? | Model | Policy, not a finding: OKF issue #60 shows only that OKF's tier cannot tell self-confirmation from independent confirmation; nothing measured shows which level suffices |
| Q3. What a confirmation attests (section 2) | As written | Format v15 makes its review rules a condition of leaving draft (rule 15); a narrower attestation would confirm documents v15 calls unfinished |
| Q4. Sources: historical or continuing? | Historical (section 7) | Continuing agreement needs re-fetching sources, which change for reasons unrelated to the claims; that is a schedule decision |

## Detailed policies (not proposed; the owner decides)

- Whether an unconfirmed document blocks a commit or a merge.
- How confirmation and term review are started, and by which part of the tool.
- The trailer's name; whether OKF `generated` is also written.
- Whether and when sources are re-checked.

## Prototype

`sim/ember_trust5.py` evaluates P1-P6 and records confirmations on format v15 bundles in git repositories;
`sim/test_trust5.py` covers Codex round 1's sequences: 30/30 pass (`sim/RESULTS-v5.md`). One consequence the run
showed: retitling an item changes its own document's covered content, so that document is confirmed again; documents
that reference the item keep their fingerprints and wait only on P5 until it is.

## Response to Codex round 1

| # | Finding | Response |
|---|---|---|
| 1 | no truth condition bound to the reviewed revision; record loss; moves | Section 1 (P1-P6), section 4 binding |
| 2 | writer set lifecycle; confirmer edits | Section 6: window from git history with agent trailers; unknown is ineligible; a confirmer that edits is a writer; the latest confirmation's claim stated |
| 3 | declared ids are not model identity | Section 6: explicit equivalence; unknown ineligible; trust boundary stated; `generated` not used for eligibility |
| 4 | attestation omits v15's required reviews | Section 2 includes them |
| 5 | silence is not support; product intent | Section 2: cited claims must be supported; product choices checked as records, with the limit stated |
| 6 | dependency meaning and status | Item context fingerprints include footnotes; P5 requires referenced documents confirmed; term changes in section 5 |
| 7 | external sources | Section 7: historical, recorded by digest |
| 8 | new Open issues after confirmation; partial building | P4; whole documents only (Q1) |
| 9 | deprecation lifecycle regressed | Section 8 restores v3's rules |
| 10 | evidence over-claimed; old simulation | Basis column restated; new prototype on v15 |
