# emberdeck v2 trust and confirmation: proposal v12 (document scope)

## Scope

This proposal decides one thing: **when an AI agent may work from a document.** It covers the trust state of concept
documents (project.md, Domain and Feature documents) and the record that state rests on.

- In scope: what a confirmation attests; when a document is confirmed; when an agent may build from it; what makes
  that stop.
- Out of scope: version control, commits, CI, merge methods and how agents commit (v5-v11 brought these in as a means;
  they are removed); code linkage (item 5); the machine's commands (not yet discussed); detailed policies (listed for
  the owner at the end).
- Fixed and unchanged: the document format and templates of proposal v15 (approved 2026-11-09). Documents carry only
  OKF's own trust fields `status` and `verified` (OKF v0.2 §5.2, §5.4), as in proposal v3.
- Owner decisions served: the whole process is run by AI agents, people only discuss before writing and answer an
  AI's questions (2026-11-09); mechanical checks are 100% decidable.

## 1. Two states

| State | Meaning | Where it lives |
|---|---|---|
| **Confirmed** | an AI agent other than the writers reviewed this document's content, and the content has not changed since | `verified` in the document; an entry in the record |
| **Buildable** | the document is confirmed, the bundle passes the decidable checks, and everything the document rests on is confirmed too | computed whenever asked; never stored |

Agents build only from buildable documents, whole documents only. A change in another document never removes this
document's confirmation; it only makes it unbuildable until that document is settled.

## 2. What a confirmation attests

The confirming agent reviewed the document and found:

- every decidable check of format v15 passes;
- format v15's review rules hold: 4, 5, 6, 7, 8, 8a, 8b, every product step that should reference a requirement does,
  and, for a change, rule 15;
- every claim that cites a source is supported by it, as read at confirmation (silence is not support);
- product choices are recorded as v15 requires and contradict no source and no item of this document or of the
  documents it references or that reference it;
- every open reading in Open issues meets rule 8b (the requirements it touches hold under every candidate).

Not attested: that code conforms; that sources still say the same later; that a recorded choice is the one made in the
pre-writing discussion (Q5).

The confirming agent does not edit the document. It records a problem as an Open issues bullet and, when only a
person can settle it, asks (owner decision, touchpoint 2).

## 3. Fingerprints

- **Covered content:** frontmatter other than `status` and `verified`; the body without the `# Open issues` section,
  footnote definitions kept. References count as their target ID, so a retitle changes nothing here.
- **Item context:** the item's kind and text, the texts of the items it references, and the footnote definitions those
  texts cite.
- **Term definition context:** the definition line, the footnotes it cites, the items it references and their
  footnotes.

All are computed from the documents as they are; nothing else is read.

## 4. The record

Kept by the tool outside the documents. One entry per confirmed document: the confirming model and the time (equal to
`verified`), the fingerprints of section 3 at confirmation (covered content, own items, referenced items, every term
definition of the bundle), the Open issues bullets present, the sources read. Plus term reviews (section 6).

## 5. Conditions (all decidable from the current documents and the record)

**Confirmed (C1-C5)**

| # | Condition |
|---|---|
| C1 | `status` is absent or `stable`; `verified` is one event, equal to the entry's model and time |
| C2 | the record has an entry for the document |
| C3 | the covered content, the own items and the referenced items have the fingerprints in the entry |
| C4 | every Open issues bullet now present was present at confirmation (an added bullet withdraws; a removed one, a fixed gap, does not) |
| C5 | the confirming model is a confirmer, not a writer (section 7), and no term review naming this document applies to this confirmation (section 6) |

**Buildable (B0-B4)**

| # | Condition |
|---|---|
| B0 | the bundle passes format v15's decidable checks now |
| B1 | the document is confirmed |
| B2 | every document holding an item it references, and every document holding an item a term definition references, is buildable (greatest fixed point: documents that reference each other are buildable together when each passes on its own) |
| B3 | every term definition whose fingerprint differs from the entry's is covered by a term review of this confirmation |
| B4 | every term definition, as it stands, was reviewed: its fingerprint equals the one recorded when its own document was confirmed, or a term review recorded it (per definition, so editing another part of a term-defining document does not block the bundle) |

A document that fails C1-C5 must not carry `verified`; the check reports one that does. A confirmation never returns
by itself: after it fails, only a new confirmation restores it.

## 6. Term changes

Whether a document uses a term cannot be decided from its characters ("working days" uses "working day"), so a
changed, added or removed term definition holds back every document (B3) until a **term review** covers it. A term
review records the term, the definition fingerprint it reviewed, the confirmations it examined and the documents it
names as affected. A named document's confirmation is withdrawn (C5). The reviewer is a confirmer, not a writer.

## 7. Independence (proposed decision)

- **Roles:** the tool's configuration names the writing models and the confirming models; a model is never both. A
  confirmation or term review by a model that is not a confirmer fails C5.
- **Why roles and not authorship traces:** independence is the purpose (OKF issue #60: a self-recorded `verified`
  reaches the same tier as an independent one); tracing who wrote each line needed machinery outside the documents
  and failed on real platforms (Fable review of v11, M3).
- **Limit, stated plainly:** the guarantee holds when agents keep their roles and the record is truthful. It does not
  detect a confirming model that edited a document against its role, and it does not resist a forged record entry.

## 8. Lifecycle

| Event | Confirmed | Buildable |
|---|---|---|
| Covered content, an own item or a referenced item changes | no (C3) | no |
| A reference's path or text becomes wrong | yes | no (B0) |
| An Open issues bullet is added | no (C4) | no |
| A referenced document is not buildable | yes | no (B2) |
| A term definition changes | yes | no until reviewed (B3, B4); a review naming it withdraws it (C5) |
| Withdrawn (`status: deprecated`) | no (C1) | no; documents referencing it fail B2 |
| Moved or copied to another path | no (C2) | no |

## Owner questions

| Question | Recommendation | Basis |
|---|---|---|
| Q1. Agents build only from buildable documents, whole documents only? | Yes | Content-quality study: in unreviewed output that passed every decidable check, 10% of claims about standards were wrong and 8 contradictions were found |
| Q2. Independence by roles in configuration (section 7)? | Yes | It needs nothing outside the documents and the tool; declaring the writer per document would need a frontmatter field the approved template does not have |
| Q3. What a confirmation attests (section 2)? | As written | Format v15 makes its review rules a condition of leaving draft (rule 15) |
| Q4. Sources: as read at confirmation, or kept current? | As read | Keeping them current needs a re-check schedule, which is a policy |
| Q5. Must the confirmer check choices against the pre-writing discussion? | Owner's call | Only possible if the discussion is recorded where the confirmer can read it |

## Detailed policies (not proposed)

How confirmation and term review are started; whether an unbuildable document blocks anything; the record's file
layout; re-checking sources.

## Relation to earlier versions

v12 keeps the conditions that the nine Codex rounds and the Fable review settled and that read only documents and the
record: two states, fingerprints of content, items, references and terms, added bullets withdraw, term reviews,
greatest fixed point, per-definition B4 (Fable M1). It drops everything that read version-control history (writers
from commit trailers, reviewed commits, history-based withdrawal, merge handling); with it go Fable's M2-M4 and the
squash, shallow-clone and record-conflict cases. Not re-simulated: the prototypes of v5-v11 read git history.
