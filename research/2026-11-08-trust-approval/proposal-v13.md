# emberdeck v2 trust and confirmation: proposal v13

## Scope

This proposal decides **when an AI agent may work from a document**. It covers concept documents (project.md, Domain
and Feature documents) and the record their trust state rests on. It revises v12 after its reviews
(`review-codex-v12.md`, `review-fable-v12.md`); every defect they reported was checked against v12's text and found.

- Out of scope: version control, commits, CI, merges, how agents commit, code linkage, the machine's commands.
- Unchanged: the format and templates of proposal v15. The tool adds and removes only OKF's own lifecycle fields
  `status` and `verified` (OKF v0.2 §5.2, §5.4); they are not template content.
- Owner decisions served: the whole process is run by AI agents, people only discuss before writing and answer an AI's
  questions; mechanical checks are 100% decidable.
- Marked **(proposed decision)**: choices this proposal makes that the owner has not; listed again at the end.

## 1. Three rules

1. **Independence.** A document is confirmed by an AI model other than the models that write documents.
2. **Change.** A confirmation holds only for the content that was reviewed; a change to it ends the confirmation.
3. **Use.** Agents work only from documents that are confirmed and whose foundations are confirmed (*buildable*), whole
   documents only.

OKF supplies the fields: `status: draft` means "not yet reviewed" and `stable` (or no `status`) means "ready for
consumption" (§5.4); `verified` records "who or what has confirmed the content against its sources" (§5.2). Because an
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
- when the document defines terms whose definitions changed since its previous confirmation: which documents of the
  bundle the change affects (possibly none).

Not attested: that code conforms; that sources still say the same later; that a recorded choice is the one made in the
pre-writing discussion (Q5).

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
- for a term-defining document: the documents it named as affected (section 2);
- the sources read: for each source the covered content cites, the resource, the time it was read and a SHA-256 of
  what was read.

A result is recorded only if the document's covered content still has the fingerprint of what was reviewed. An entry
stays until a new confirmation of the same document replaces it, also when the document stops being confirmed.

## 5. Conditions

All read only the current documents and the record.

**Confirmed**

| # | Condition |
|---|---|
| K1 | `status` is absent or `stable`, and `verified` is a single event equal to the entry's model and time |
| K2 | the record has an entry for the document's path, made by a model that was a confirmer (a moved or copied document has none) |
| K3 | the covered content and every referenced item's context have the entry's fingerprints |
| K4 | every Open issues bullet now present is in the entry (an added bullet ends the confirmation; removing one, a fixed gap, does not) |
| K5 | no entry of a term-defining document made after this entry names this document as affected |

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
- **Retention:** deleting an entry ends a confirmation (safe); deleting a term-defining document's entry that named
  affected documents lets those documents count as confirmed again (K5).
- **Fidelity:** see Q5.

## 8. Lifecycle

| Event | Confirmed | Buildable |
|---|---|---|
| The document's covered content changes (a retitle of its own item included) | no (K3) | no |
| A referenced item's context changes | no (K3) | no |
| A referenced item is retitled | yes | yes |
| A referenced document stops being buildable, its content unchanged | yes | no (B2) |
| A reference's text or path becomes wrong | yes | no (B0) |
| An Open issues bullet is added | no (K4) | no |
| A term definition is added, changed, removed or moved | the defining document: no (K3) | no, for every document, until the defining document is confirmed again (B3); documents it names: no (K5) |
| Withdrawn (`status: deprecated`) | no (K1) | no; documents referencing it fail B2 |
| Moved or copied to another path | no (K2) | no |

## Owner questions

| Question | Recommendation | Basis |
|---|---|---|
| Q1. Agents work only from buildable documents, whole documents only? | Yes | Content-quality study: in unreviewed output that passed every decidable check, 7 of 70 claims about standards were wrong or over- or understated, and 8 contradictions were found |
| Q2. Independence by roles in the tool's configuration (section 6)? | Yes | OKF `generated.by` (§5.2) records one actor, the latest producer, not every model that wrote; and it is a frontmatter key outside the approved template |
| Q3. What a confirmation attests (section 2)? | As written | Format v15 makes its review rules a condition of leaving draft (rule 15) |
| Q4. Sources as read at confirmation, or kept current? | As read | Keeping them current needs a re-check schedule, which is a policy |
| Q5. Must the confirmer check choices against the pre-writing discussion? | Owner's call | Possible only if the discussion is recorded where the confirmer can read it |

Proposed decisions: `status: draft` on unconfirmed documents (section 1); roles and the confirmer's no-edit rule
(section 6).

## Detailed policies (not proposed)

How confirmation is started; the record's storage layout; whether an unbuildable document blocks anything besides
agents working from it; re-checking sources.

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
