# emberdeck v2 trust and confirmation: proposal v14

**Approved by the owner on 2026-11-13** ("ok"): owner questions Q1-Q5 as recommended (Q5: the pre-writing discussion's
record is cited as a source, see section 2), and both proposed decisions (`status: draft` on unconfirmed documents;
roles, with the confirming agent not editing covered content).

**Owner decision 2026-11-16:** rule 1 (independence), section 6 (roles) and K2's condition that the model was a
confirmer are removed (`PLAN.md`, "Decided inputs"). `verified` still records which model confirmed (OKF §5.2).

## Scope

This proposal decides **when an AI agent may work from a document**. It covers concept documents (project.md, Domain
and Feature documents) and the record their trust state rests on. It revises v13 after `review-codex-v13.md` and `review-fable-v13.md`
(each finding checked against v13's text); v13 revised v12 after `review-codex-v12.md` and `review-fable-v12.md`.

- Out of scope: version control, commits, CI, merges, how agents commit, code linkage, the machine's commands.
- Unchanged: the format and templates of proposal v15. The tool adds and removes only OKF's own lifecycle fields
  `status` and `verified` (OKF v0.2 §5.2, §5.4); they are not template content.
- Owner decisions served: the whole process is run by AI agents, people only discuss before writing and answer an AI's
  questions; mechanical checks are 100% decidable.
- Everything below is proposed for the owner's approval except what is named as an owner decision; the owner
  questions at the end name the principal choices.

## 1. Three rules

1. **Independence.** A document is confirmed by an AI model other than the models that write documents.
2. **Change.** A confirmation holds only for the content that was reviewed; a change to it ends the confirmation.
3. **Use.** Agents work only from documents that are confirmed and whose foundations are confirmed (*buildable*), whole
   documents only.

OKF supplies the fields: `status: draft` means "not yet reviewed" and `stable` (or no `status`) means "ready for
consumption" (§5.4); `verified` records "who or what has confirmed the content against its sources or `resource`" (§5.2). Because an
absent `status` means `stable`, the tool writes `status: draft` on every document that is not confirmed
**(proposed decision)**, so that any OKF reader sees it as not yet reviewed.

## 2. What a confirmation attests

The confirming agent reviewed the document and found:

- every decidable check of format v15 passes;
- format v15's review rules hold: 4, 5, 6, 7, 8, 8a, 8b, every product step that should reference a requirement does,
  and, for a change, rule 15;
- every claim that cites a source is supported by it, as read at confirmation (silence is not support);
- product choices are recorded as v15 requires and contradict no source and no item of this document or of the
  documents it references or that reference it;
- for any difference between the term definitions the document holds now and those recorded in its previous entry
  (additions, removals, moves and changed definitions; no previous entry means none were recorded): which documents
  of the bundle the difference affects, possibly none. A document whose last definition was removed is still assessed.

Product choices that come from the pre-writing discussion cite the discussion's record as a source (`sources[]` and a
footnote, format v15 rule 9), so the confirming agent checks them against it like any cited claim (Q5, approved).

Not attested: that code conforms; that sources still say the same later.

## 3. Fingerprints

A fingerprint is a SHA-256 of the text described.

- **Covered content of a document:** its frontmatter without `status` and `verified`, and its body without the
  `# Open issues` section (heading and bullets); footnote definition lines are kept wherever they stand. Every reference
  `[text](path#uuid)` counts as `#uuid` only, so its text and path do not count. Item headings are part of the
  document's own content: retitling an item changes its own document.
- **Context of a referenced item:** the lines under the item's heading, **without the heading**, without footnote
  definition lines and surrounding blank lines, references counted as their ID; plus the definitions of the footnotes
  those lines cite. Retitling a referenced item therefore changes nothing in the documents that reference it.
- **Open issues bullet:** the bullet's text, continuation lines included.
- **Term definition:** the line `- **term**: definition`, references counted as their ID, plus the definitions of the
  footnotes it cites and the contexts of the items it references. A term is identified by its label in lower case
  (v15: labels that differ only in capitalisation are the same term).

A document's references are taken from its covered content before references are reduced to IDs: Purpose, Terms,
items and use cases alike.

## 4. The record

Kept by the tool outside the documents. For each document, keyed by its path, the **latest confirmation**:

- the confirming model and the time (both written into `verified`), and that the model was a confirmer when it
  confirmed;
- the fingerprints of the content **the confirming agent was given**: covered content, each referenced item's
  context, each Open issues bullet, each term definition the document holds;
- the documents named as affected by the term-definition differences assessed in section 2, possibly none;
- the sources read: for each source the covered content cites, the resource, the time it was read and a SHA-256 of
  what was read.

A result is recorded only if the document's covered content still has the fingerprint of what was reviewed. On a
recorded confirmation the tool writes the entry, writes the single matching `verified` event and removes
`status: draft`. When the entry names affected documents (section 2), the tool at once removes their `verified` and
writes `status: draft` on them; K5 covers an entry recorded without that step. An entry stays until a new
confirmation of the same document replaces it, also when the document stops being confirmed.

## 5. Conditions

All read only the current documents and the record.

**Confirmed**

| # | Condition |
|---|---|
| K1 | `status` is absent or `stable`, and `verified` is a single event equal to the entry's model and time |
| K2 | the record has an entry for the document's path, made by a model that was a confirmer (a moved or copied document has none) |
| K3 | the covered content and every referenced item's context have the entry's fingerprints (a referenced item that no longer exists has no context, so K3 fails) |
| K4 | every Open issues bullet now present is in the entry (an added bullet ends the confirmation; removing one, a fixed gap, does not) |
| K5 | no entry made after this entry names this document as affected |

**Buildable**

| # | Condition |
|---|---|
| B0 | the bundle passes format v15's decidable checks |
| B1 | the document is confirmed |
| B2 | every document holding an item that the document references, or that any term definition of the bundle references, is buildable; computed as the greatest fixed point, so documents that reference each other are buildable together when each passes on its own |
| B3 | every document that defines terms, or defined terms in its latest entry, holds exactly the term definitions recorded in that entry (by fingerprint): a term added, changed, removed or moved holds back the bundle until that document is confirmed again; editing other parts of it does not |

A document that fails K1-K5 is not confirmed: the tool removes its `verified` and writes `status: draft`.

## 6. Independence (proposed decision)

The tool's configuration names the models that write documents and the models that confirm them; no model is both.
Whether the confirming model was a confirmer is checked when the confirmation is recorded and kept in the entry, so a
later change of roles does not affect past confirmations. A confirming agent does not edit covered content; it records
problems as Open issues bullets and, when only a person can settle one, asks (owner decision, touchpoint 2).

## 7. Limits

- **Authenticity:** `verified` and the record are taken as written; a forged entry is accepted.
- **Roles:** a confirming model that edits a document against its role is not detected.
- **Observation:** the conditions read the current state only. A change undone before anyone evaluates it (a bullet
  added and removed, a deprecation undone) is not seen; the document is then identical to what was reviewed.
- **Retention:** deleting an entry ends a confirmation (safe); deleting an entry that named affected documents lets
  those documents count as confirmed again (K5) only if their `verified` was not removed when it was recorded.
- **Fidelity:** see Q5.

## 8. Lifecycle

| Event | Confirmed | Buildable |
|---|---|---|
| The document's covered content changes (a retitle of its own item included) | no (K3) | no |
| A referenced item's context changes | no (K3) | no |
| A referenced item is retitled | the referencing document: yes; the item's own document: no (K3, its heading changed) | no until the item's document is confirmed again (B2) and the reference texts equal the new title (B0) |
| A referenced document stops being buildable, its content unchanged | yes | no (B2) |
| A reference's text or path becomes wrong | yes | no (B0) |
| An Open issues bullet is added | no (K4) | no |
| A term definition is added, changed, removed or moved | the defining document: no (K3); documents its next confirmation names: no (their `verified` removed when that entry is recorded) | no, for every document, until the defining document is confirmed again (B3) |
| Withdrawn (`status: deprecated`) | no (K1) | no; documents referencing it fail B2 |
| Moved or copied to another path | no (K2) | no |

## Owner questions

| Question | Recommendation | Basis |
|---|---|---|
| Q1. Agents work only from buildable documents, whole documents only? | Yes | Content-quality study (`../2026-11-08-content-quality/RESULTS.md`, M2): in the unreviewed sim7 bundle, whose validator reported `errors=0 warnings=0` (`../2026-11-07-doc-format/review/sim7/review-codex.md`), 7 of 70 claims about standards were wrong or over- or understated and 8 contradictions were found |
| Q2. Independence by roles in the tool's configuration (section 6)? | Yes | OKF `generated.by` (§5.2) records one actor, the latest producer, not every model that wrote; and it is a frontmatter key outside the approved template |
| Q3. What a confirmation attests (section 2)? | As written | Format v15 makes its review rules a condition of leaving draft (rule 15) |
| Q4. Sources as read at confirmation, or kept current? | As read | Keeping them current requires a re-check policy, which is the owner's |
| Q5. Must the confirmer check choices against the pre-writing discussion? | Owner's call | Possible only if the discussion is recorded where the confirmer can read it |

Choices beyond the questions that are also proposed: `status: draft` on unconfirmed documents (section 1); roles and
the confirmer's no-edit rule (section 6).

## Detailed policies (not proposed)

How confirmation is started; the record's storage layout; whether an unbuildable document blocks anything besides
agents working from it; re-checking sources.

## Prototype

`sim/v14.py` implements this text and reads only the documents, the record and the role configuration (no version
control); `sim/test_v14.py`: 29/29 pass (`sim/RESULTS-v14-raw.txt`). It covers every lifecycle row and every case the
v12-v14 reviews raised: a template document without `status` (OKF reads it as stable; `status: draft` written for it);
a writer model refused and a later role change not retroactive; own and referenced changes (K3); a referenced item
retitled (referencing document stays confirmed, its owner does not, B0 until the reference text follows, buildable
again once the owner is confirmed); a referenced document unconfirmed with its content unchanged (B2 only); a bullet
added (K4) and removed; a term changed, removed, moved; first confirmation of a term-defining document; affected
documents named and withdrawn at once, also when the defining document is confirmed again later (Fable F1); a non-term
edit of the defining document not blocking the bundle; withdrawal; a copy at another path; mutual references; a term
definition resting on an unconfirmed item; content changed after it was given to the confirming agent; a referenced
item that no longer exists; a forged `verified`. B0 implements reference resolution, reference text and duplicate IDs
only.

## Changes from v13 (`review-codex-v13.md`, each finding checked against v13's text)

| Finding | Check | Change |
|---|---|---|
| N1 impact assessment triggered only by changed definitions, not removals of the last one | v13 line 38 | Section 2 covers every difference of the term set, removals included |
| N2 retitle row said buildable | v13 line 126 against sections 3 and 5 | Row corrected |
| N3 successful confirmation did not remove `status: draft` | v13 line 101 covered failure only | Section 4 states the success transition |
| N4 "passed every decidable check" unsupported by RESULTS.md | RESULTS.md has no such result; the sim7 validator's `errors=0 warnings=0` is in `sim7/review-codex.md` line 9 | Q1 now cites that source (the claim stays, with its source) |
| N5 "listed again at the end" incomplete | v13 lines 14, 144 | Scope line and closing list reworded |
| "re-check schedule" | design judgement | "re-check policy, which is the owner's" |
| Fable F1: a later entry of the term-defining document replaced the one that named affected documents, so K5 lost it | v13 lines 65, 76, 90: the record keeps the latest entry per document | Naming an affected document removes its `verified` at once when the entry is recorded (section 4) |
| Fable F2, F3 | same as N2, N1 | already covered above |
| Fable F4: K3 silent on a referenced item that no longer exists | v13 line 88 | K3 states it fails |
| OKF §5.2 quoted without "or `resource`" | OKF SPEC lines 368-370 | Full quotation |
| Fable v14 wording: Retention overstated after the immediate removal; K5 excluded an entry of a document whose last definition was removed | v14 lines 121-122, 95 | Both reworded (`review-fable-v14.md`) |
| Codex v14: the record kept affected documents only "for a term-defining document", so a document whose last definition was removed could not record them; Retention stale; K5 | v14 lines 73, 121-122, 95 | Line 73 replaced with Codex's text; Retention and K5 already reworded as above, to the same effect (`review-codex-v14.md`) |

## Changes from v12

| Reviewed defect (verified against v12) | Change |
|---|---|
| Section 1 said a change elsewhere never ends a confirmation, against C3 | Lifecycle distinguishes a changed referenced item (ends it) from a referenced document that only stops being buildable (does not) |
| "A confirmation never returns by itself" is false: the conditions read the current state only | Sentence removed; the case is stated under Limits (observation) |
| Rule 8b paraphrased as one of its two routes | Section 2 cites rule 8b without paraphrase |
| Section 5 claimed "documents and record only" while C5 read the configuration | The role is checked at recording and kept in the entry (K2) |
| Fingerprints undefined; retitle unclear | Section 3 defines them; a referenced item's heading is excluded |
| Term review had no reviewer and unclear end points | Separate term reviews removed: the term-defining document's own confirmation names affected documents (section 2, K5); B3 compares its term definitions as a set, so additions, removals and moves count |
| Fingerprints not bound to what was reviewed | Section 4: the entry holds the fingerprints of what the confirming agent was given, recorded only if still current |
| Minor: who writes `verified`; document identity; "sources read"; Q2's basis; lifecycle row for terms; no-edit rule stated as fact | Sections 1, 4, 6, 8 and Q2 |
