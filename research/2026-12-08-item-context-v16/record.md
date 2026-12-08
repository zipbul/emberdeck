# Item contexts from marked relations: format v16

The meeting of 2026-12-07 and 2026-12-08 on the root fix of the item context of `docs/code-linkage/code-review.md`
`fd03dfc0-4dc0-4302-a694-a8a51bf85259` "Fingerprint the item context", after
`research/2026-12-04-item-context/record.md`. Participants: Codex (gpt-6.2-astra, effort high), Gemini 4 Carbon (high)
through `agy`, and Claude Fable; Claude Code passed the materials and the answers between them and decided nothing. 22
rounds; Codex took part up to round 19, when its usage limit stopped it, and rounds 20 to 22 went on without it at the
owner's word. This record is the source of the choices below; the owner's words are quoted as written.

## Problem

After the decision of 2026-12-04, one word added to the Statement of an item re-opens a median of 8 and a mean of 13.9
of the 66 declaring files, and 9 of 261 such edits re-open all 66 (`research/2026-12-04-item-context/record.md`,
Measurements). The causes the meeting found:

1. Every item context holds every term definition with what its links reach (2026-12-04 decision 3), because "whether
   a text uses a term is not decidable". Nothing in a text says which term it uses.
2. An Open issues bullet is held when any of its links, in its text or its footnotes, names a reached item. Its
   `Affects:` list is found by a string search for the last `Affects:` (`src/context.rs` `rfind`), and the format
   check, the issue's attribution and the context walk each read the bullet their own way.
3. When an item that a bullet names after `Affects:` changes, nothing flags the bullet: flags cover items, use cases
   and term definitions only.
4. Format v15 rule 2 ("an item references every item whose change could make it wrong") is what the item context
   rests on, and the confirmer's review list does not hold it (format v15, Checks).
5. The role instructions print three working records under `research/` unchanged, so the code reviewer reads the
   item context of the phase 3 plan, not the current one (`docs/delivery/instructions.md`, Open issues).

A known gap names only a decision: `docs/delivery/delivery.md`, the bullet on the generated workflow, names
`190fcfbf-7b9c-4d06-8544-840f9817fe91` "Prebuilt release binaries" and not `f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988` "Write
the workflow", the requirement the workflow code declares.

## The owner's criteria

- "재오픈 비용이 뭔데 소비자들이 뭘 원하겠냐? 비용이 얼마나 큰데?" The meeting read it as: every re-review that is
  needed, and none that is not.
- "컨센선스 가져와라 … 니멋대로 정하지말고": the choices below are the participants' consensus.
- "가장 정확하고 심플한거냐 아니면 계속 덧붙이는거냐": rounds 13 and 14 cut the consensus to the set below.
- "해" (2026-12-08): write the documents from it.

## Decision

1. Every Open issues bullet ends with `Affects: <references>` or `Affects: none`; any other ending is a format
   finding.
2. The format check, the issue's attribution and the item context read one parsed `Affects` field; the string search
   goes.
3. An item context holds an Open issues bullet only when its `Affects` names a reached requirement. A known gap with
   the product names, after `Affects:`, the requirements the gap concerns (format rule 14); the bullet on the
   generated workflow adds `f8a3d31a-5e02-40a1-8ec7-ce0fb8db1988`.
4. A use of a term is marked with a link `[text](<path>#term:<key>)`, `#term:<key>` in the same document; `<key>` is the
   term's label in lower case, percent-encoded (a space is `%20`) and decoded once on reading. The term bullets stay as
   they are: no ID, no HTML anchor, no `Terms:` field. A term link whose term is not defined is a format finding. An
   item context holds only the term definitions that its texts link, with what their own links reach.
5. When an item that a bullet names after `Affects:` changes, the bullet is flagged and reviewed by format rule 15.
6. The confirmer's review covers rule 2, a missing term link, and a known gap that leaves out a requirement it
   concerns.
7. The role instructions print one current norm, not working records.
8. Format v16 holds these changes; records written under the earlier item context carry another fingerprint version.
   The reversal of 2026-12-04 decision 3 is recorded with its risk: a missing term link is caught only by review.

Out of scope: re-confirming all 15 documents after one edit (`6cc2f9db-2afe-4226-b360-42d1e9d58ad5` "Whole documents and
their closure"), the file as the unit of a code review, the fingerprint of footnotes, the tracking of embedded assets.
A separate bug fix, made before the record version changes: the code records of the 7 deleted files (`emberdeck status
src/gate.rs` exits 2 under a binary with a new record version; Codex and Gemini ran it in round 3, Fable in round
4).

## Choices settled in rounds 15 to 18

The minimal set left these open; the participants settled them on the plan
(`research/2026-12-08-item-context-v16/plan.md`).

- C1. The instructions print a current norm kept in `src/instructions/` and amended in place, one section per role
  (writer, confirmer, code reviewer); the records under `research/` stay as history. The same norm is not kept in two
  places.
- C2. A flagged Open issues bullet appears in `status <doc>` with `kind` `issue` and `title` `line <N>`, its first
  line; the referenced item's ID stays in `reference`.
- C3. A term link is required, at least once per term used, in items, Open issues bullets, term definitions and the
  BCP 14 declaration; repeats are allowed. The Purpose and use cases may carry term links; footnote definitions are
  not required to, since rule 9 fixes their text to the source's title and URL. A term link's target is checked
  wherever it appears.
- C4. A change to a term definition flags nothing new: the code that uses the term re-opens through its item context,
  and a document's confirmation ends through the term definitions it binds (C6).
- C6. A document's confirmation keeps binding every term definition of the bundle. C4 rests on it: narrowing C6 later
  reopens C4.
- C5. Before the records switch, a non-implementer fixes the files each representative edit should re-open, before any
  run; the implementer runs the edits on a copy with the new binary, `check` first, and compares misses and excess
  separately; then every item (261), term (31) and Open issues bullet (28) is edited once and the distribution
  recorded.
- C7. One pull request, before the release, holds the norm, the documents with their term links, and the code: the
  documents are confirmed with 0.4.1 first, then the code is written, C5 is run, and the reviews 0.4.1 re-opens are
  resolved before the merge. By reading the code, 0.4.1 re-opens all 66 files whatever the term links, since the change
  edits a term definition (Fable and Gemini, round 18); run by Fable in round 22, after the documents were edited: 0.4.1
  re-opened all 66 declaring files. The bundle's records switch to the new version only after the release, since the
  merge check runs the released 0.4.1 (`.github/workflows/emberdeck.yml`); that switch re-reviews every file and
  document once more. Withdrawn by Fable in round 18: writing the term links after the release (round 17), which saves
  no review and confirms v16 documents without the marks v16 requires.

## Choices settled in rounds 21 and 22, without Codex

Fable and Gemini reviewed the norm and the documents as written, and settled what the record had left open.

- The form of `Affects:`. A bullet's own last paragraph, outside any nested list or quote and footnote definitions
  aside, ends with `Affects:`, spelled so, at the paragraph's start or after white space, then white space and `none`
  or references separated by commas, nothing after them; an `Affects:` anywhere else, or in a code span or a link, is
  text. All 28 bullets of the bundle had this form already. An element that is not a reference is reported by the new
  `Affects` check; a reference that names nothing or has a wrong title is left to the broken-reference check, so one
  defect gives one finding (Fable, round 22, Gemini's additions on nested blocks and links).
- A term link names a term only in the document that defines it, as a reference names an item only in the document at
  its path; it is checked as references are, a document that is not kept being left undecided, and a link that starts at
  the bundle's root is reported for both (Gemini, round 22). The check covers the term links of every kept document, as
  the reference check covers its references (Gemini, round 23).
- In the item context, a term link reaches only the term definition it names: a link to another document that names
  no item reaches every item of that document only when it is not a term link (Gemini, rounds 21 and 22). The footnote
  and link reference definitions held are those all the held texts use, term definitions and the BCP 14 declaration
  included, as the code already reads them.
- The norm is the current text: what a confirmation attests waits for no record, metadata or code finding, as
  `105b6ba6-c1a5-4b66-960e-1988006cdc9d` already says; rule 15 keeps the changed documents in draft, not every flagged
  one; a removed code link is cleared only by a review (Fable and Gemini, round 21).
- Term links were written on the first use of each term in each item, Open issues bullet, term definition and the BCP
  14 declaration, a use in another sense left out (56 uses, such as the record of a discussion or a model's tokens);
  Gemini found 36 uses through another form of the label, such as "the block" for the instruction block, which were
  linked too (round 22).

## Removed during the meeting, and why

- `Gap`/`Open` prefixes, a format finding for a `Gap` bullet that names no requirement, and a review of
  misclassified bullets (rounds 6 to 8). The same files re-open with or without them; whether a bullet is a gap is not
  decidable, so a gap written as `Open` reaches review either way, and the prefix catches only a bullet marked `Gap`
  that names no requirement. All three accepted the removal; Codex and Gemini preferred it; Fable preferred one field,
  `Gap affects:` or `Open affects:`, and did not block (rounds 13 and 14).
- Fingerprints per part of the context and a display of what changed (rounds 9 to 12). All three found that it changes
  neither what re-opens nor what is missed (round 13).

## Alternatives the meeting rejected

- Walking the links after `Affects:`: a median of 46 files (2026-12-04).
- Leaving the term definitions and the bullets as they are and measuring later (Fable, round 13): withdrawn in round 14,
  since it leaves the needless re-reviews the criteria name.
- For the term mark: a UUID per term, which makes 31 terms items; an HTML anchor, which the documents hold none of;
  a `Terms:` field, which bullets and term definitions cannot carry; `[text](<path>#terms "term:<label>")` (Codex, round
  9), dropped in round 10: the link title is not parsed, and a link without it reads as the whole document; a key with
  spaces as `-`, dropped in round 11: `code link` and `code-link` would share it.
- A check that reports a term's label written without a link (rounds 5 to 8): none; a label also occurs as a common
  word.

## Measurements and estimates

- Word matches of the 31 labels: 653 pairs of item and term (Fable, items only) and 727 (Gemini, items, term
  definitions and bullets). Common words such as "record" count in both, so neither bounds the links to write.
- Gemini's model of the re-opens with marked terms, from word matches: no edit of the 261 re-opens all 66 files, a
  median of 7 and a maximum of 42; an edit of the term "owned" re-opens 4 files instead of 66.

- C5, the check Codex proposed in round 14, run with the new binary on a copy of the bundle whose 15 documents and 66
  declaring files were confirmed and reviewed under it. Before any run, Fable, who did not read the implementation,
  derived from the norm, `fd03dfc0-4dc0-4302-a694-a8a51bf85259` and the declarations the files ten representative edits
  should re-open: a requirement's Statement, a decision, two term definitions, an Open issues bullet that names items and
  one that names none, a Purpose, a use case, the BCP 14 declaration and a source title. `check` reported no format
  finding. For all ten the re-opened files were those expected, none missed and none in excess.
- Each of the 263 items, 32 term definitions and 28 Open issues bullets edited once, alone: an item re-opens a median of
  7 files and at most 42, none all 66; a term definition a median of 45, all 66 for 12 terms such as "bundle", "agent"
  and "finding", 4 for "owned"; a bullet a median of 7.5 and at most 21. Eight of the edits re-open none, since no
  declared requirement's context holds their text.

Not verified: how GitHub renders a `#term:` link.
