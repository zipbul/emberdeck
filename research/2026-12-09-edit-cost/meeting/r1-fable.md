# Round 1 — Fable (claude-fable-5-2): the cost of editing a document

Copy used: `/tmp/claude-1000/s/190232912855/scratchpad/edit-cost/fable` at 114b863, emberdeck 0.5.1. It is restored: `git status --short` prints
nothing, the rebuilt binary is byte-identical to the unpatched one, `status` shows 15/15/15 and 66/66, `check` exits 0.
Nothing was committed. I read no other participant's file.

Marks: **[M]** measured by me in that copy, **[R]** read at the cited file:line (paths relative to the repository),
**[E]** my estimate or inference. Harness, prototype patch and result files are listed in section 6.

## 0. Summary

**Root cause.** One part of one document changes and the product asks for 15 whole reviews, because

1. a confirmation is one record per document that binds the document together with the whole content of every document
   it reaches through links;
2. the links make the 15 documents one cycle, so every document reaches every other one;
3. the term definitions bind every document a second time, independently of the closure;
4. nothing downstream is scoped to what changed: not the confirmer's procedure, not what `status` reports, not the
   `status`/`verified` fields, not the record version.

The design was costed on chain-shaped fixtures; mine had 16 documents and one cycle of two. This bundle has been one
cycle of 15 in every commit of main that holds records.

**What a cycle does to the design.** In a cycle each pair of documents sits in two closures, so the norm assigns the
pair to two reviews. After one document changes, its own review already covers the change "against everything it
depends on", which here is the whole bundle; then each of the other 14 documents is reviewed against it again, by a
reviewer who is told only the changed document's name. Of the 210 document-against-dependency readings one edit
demands (15 reviews of 14 dependencies), 14 are new, 14 repeat those from the other side, and 182 re-read pairs in
which nothing changed.

**Per one-word edit of a Statement (263 edits).** Left column measured. Right column computed from the measured flags
and term contexts, except the last row, which a prototype ran.

| | today | recommended shape |
|---|---|---|
| Documents whose confirmation ends | 15 of 15, always | the edited one, and those holding a flag; the others wait until the edited one is confirmed |
| Documents that need a review, median / mean / p90 / max | 15 / 15 / 15 / 15 | 3 / 5.3 / 11 / 15 |
| Kind of review | 15 whole reviews, each of a document, its 14 dependencies and the terms | 1 review of the change against the closure, and the flagged items of a median of 2 other documents |
| Files rewritten by the re-confirmations of one edit | 30 (15 documents, 15 records) | 2 per document reviewed |
| Two branches with one edit each, merged | 30 conflicted files, 45 confirmations in total | 6 conflicted files, 16 confirmations in total |

**Recommendation.** Keep what 6cc2f9db guarantees and make it hold once per pair of documents instead of twice:
a document keeps its confirmation when the document that changed has a confirmation of its current content that
covered this document's current content (section 3, A). With it: a flag ends a confirmation (B), the term
fingerprint binds what a definition's links reach as the item context reads them, not whole documents (C1),
`status` names the parts of a document that changed since its record (D), the confirmer's procedure names three
reviews instead of one (E), and `status`/`verified` follow the review of the document's own content (F). In a bundle
without cycles A changes nothing.

**The owner's choices** are in section 5.

## 1. Root cause, layer by layer

| # | Layer | Inherent to the guarantee, or artefact |
|---|---|---|
| 1 | A confirmation binds everything the review attests about | inherent |
| 2 | Whole documents, at any depth | a choice with a stated reason; not what saturates |
| 3 | The link graph is one cycle, so every closure is the bundle | artefact: a tree design on a graph the format makes cyclic |
| 4 | A cycle covers each pair twice | artefact |
| 5 | The term fingerprint binds whole documents | artefact |
| 6 | Every re-opened document gets a whole review | artefact of the procedure |
| 7 | `status` names documents, not changes | artefact of what the record holds |
| 8 | `status`/`verified` and the record are rewritten for all 15 | artefact |
| 9 | Nothing is buildable until all 15 are confirmed again; code reviews wait | follows from 3 to 5 |
| 10 | One record version for the binding and the flags' baseline | artefact for documents, inherent for code records |
| 11 | Flags and code re-open through references at any depth | decided on 2026-12-08; measured here, not reopened |
| 12 | What the 15 reviews are in practice | evidence, not a cause |

### 1.1 Why a confirmation binds what it binds (inherent)

- The norm attests four findings; the fourth is that product choices "contradict no source, no item of this document,
  no item of any document it depends on and no term definition of the bundle" [R src/instructions/norm/confirmation.md:14-15].
  Its scope: "A review covers the document against everything it depends on, directly or through links, and the
  bundle's term definitions; it does not cover the documents that depend on it. Each dependent's own review covers it
  against this document, at any depth." [R same file:3-5]
- A fingerprint that ends the confirmation must cover everything the review attests about; that was the rule that
  settled the debate [R research/2026-11-08-trust-approval/debate/trust-debate-fable-r2.md:30]. Hence
  `Binding { own, closure, terms }` and a token over all three [R src/trust.rs:90-111].
- Whole documents, not items: "Whole documents need no rule for what part of a document an item depends on"
  [R docs/trust/trust.md:64-65]; the run that decided it was a branch that changes an item the dependent does not
  reference, merged with a branch that changes the dependent: "No review saw the pair"
  [R trust-debate-fable-r3.md:41].
- Any depth: A → B → C, C changes, B's text does not; with direct binding nobody reviews A against what B now rests on
  [R trust-debate-r5-prompt-final.txt:20-24; trust-debate-fable-r5.md:7-8]. Chosen under the owner's principle "The
  method must be strict and keep consistency and reliability; lower cost is a bonus, not a trade"
  [R proposal-v15.md:23].

Verdict: that the record must cover what the review attests about is inherent. Layers 3 to 10 are not.

### 1.2 Why every closure is the whole bundle (artefact)

- A dependency is every link to another concept document, term links and bare document links included
  [R src/trust/graph.rs:28-34; docs/trust/trust.md:40-44]; the closure is transitive [R graph.rs:73-82].
- [M] All 15 records bind 14 documents. That holds in each of the 14 commits of main that touch
  `docs/.emberdeck/record`, from the first, bf746f7 of 2026-11-22, four days after v15 was approved. In each of those
  commits all 15 records and all 15 documents were rewritten; of the 210 document rewrites, 113 changed nothing but
  `status`/`verified` lines.
- [M] No reading of "dependency" breaks the cycle. Strongly connected components of the document graph, by the links
  counted:

  | Links counted | Edges | Components |
  |---|---|---|
  | all (as the product does) | 108 | one of 15 |
  | all but term links | 83 | one of 15 |
  | item references only | 70 | one of 15 |
  | item references outside `Affects:` | 66 | one of 15 |
  | item references written inside items | 57 | one of 14, and project.md |
  | bare document links only | 32 | 11, 2, 1, 1 |
  | term links only | 68 | 7 (the term holders), and 8 single |

  31 of the 105 document pairs link each other directly; 17 do so through item references alone.
- [E] The cycles come from the format, not from this bundle's writing: rule 8a has the general requirement reference
  its exception [R src/instructions/norm/format.md:129-131] while the exception references what it is an exception to
  (rule 2, :105-106); use cases reference requirements of other domains; every user of a term links its holder (:109).
- The design was costed on chains. My round-5 fixture had 16 documents and one cycle of two, where a typo in a member
  of the cycle re-opened 2 documents; the figure that rejected the binding of incoming linkers was "A typo in a feature
  leaves 1 of 16 documents not buildable; binding incoming referrers would have left 14"
  [R trust-debate-fable-r5.md:10-24; proposal-v15.md:264-266].
  The Open issue of trust.md already says that reason does not hold here [R docs/trust/trust.md:171-176].
- [M] The saturation is at document level only. Item-level reach is not saturated: one Statement edit changes the item
  context of a median of 23 of 263 items, flags a median of 3 documents, re-opens a median of 8 of 66 files.

### 1.3 A cycle covers each pair twice (artefact; the centre of the cost)

- In a tree, the pair (D depends on X) is in one closure, D's, and D's review is the only one that covers it. That is
  what the norm's sentence "Each dependent's own review covers it against this document" describes.
- In a cycle D is also in X's closure. When X changes, X's own confirmation covers X "against everything it depends
  on", D included, with both in their current content. The design then ends D's confirmation and asks D's reviewer to
  cover the same pair again.
- So in this bundle the design that was chosen behaves as the one the debate rejected in round 2, "any Markdown change
  invalidates every confirmation", at "16 re-reviews per edit on a 16-document bundle where 1 to 5 suffice"
  [R trust-debate-fable-r2.md:3], whose own proposer called its cost "poor for repeated maintenance"
  [R trust-debate-codex-r2.md:92].
- What the second coverage could add: an independent second reading. What it does add is section 1.8.

### 1.4 The term definitions are a second, independent saturation (artefact)

- The term fingerprint hashes, for every term definition, "the fingerprint of every document its links reach at any
  depth, a fragment-only link reaching its own document" [R docs/trust/trust-conditions.md:126-131;
  src/trust/terms.rs:31-33,53-58]. Format v16 rule 2 obliges each definition to link the terms it uses
  [R format.md:109], so the definitions' links reach every document.
- [M] Each channel alone ends everything, on all 263 edits:

  | Patched binary | Not confirmed after one edit, median / mean / p90 / max |
  |---|---|
  | closure reduced to direct dependencies, term fingerprint as today | 15 / 15 / 15 / 15 |
  | term fingerprint reduced to the definitions' own text, closure as today | 15 / 15 / 15 / 15 |
  | both | 7 / 7.9 / 13 / 15 |
  | both, and term links not counted as dependencies | 6 / 6.5 / 8 / 11 |

- [M] The term fingerprint changes on 263 of 263 Statement edits. Read as the item context reads a term definition
  (its text and what its links reach, items and definitions), a definition's context changes on 9 of 263. The item
  context already reads a term link that way: it brings in the definition and what the definition's links reach, not
  the holder's document [R docs/code-linkage/code-linkage.md:45-50; src/context.rs:302-306,323-332]. The 2026-12-04 record saw the same 9 edits at
  the code layer [R research/2026-12-04-item-context/record.md:57-58].
- C4 and C6 as decided on 2026-12-08: a changed definition raises no flag at the item that links it
  [R src/context.rs:231-249, only `Reached::Item` yields a flag], and that is accepted because "A document's
  confirmation keeps binding every term definition of the bundle. C4 rests on it: narrowing C6 later reopens C4."
  [R research/2026-12-08-item-context-v16/record.md:80-83]. So the term channel may be made precise without touching
  C6; dropping it needs C4 closed first (section 3, C).
- A real change of a term definition reaches the bundle in any design: [M] it flags a median of 13 of 15 documents and
  re-opens a median of 45 of 66 files. That part is inherent: "the price of terms being global"
  [R trust-debate-fable-r2.md:68].

### 1.5 What the confirmer must review on a re-opened document with no flag, and why (artefact)

- Everything: "Review the whole document, the documents it depends on and the bundle's terms by what a confirmation
  attests below, with format v16's review rules. For a changed document, review each flag …"
  [R src/instructions/confirmer.md:12-14]. Here that is the whole bundle, 338,201 bytes in 15 documents [M], for each
  of the 15.
- Why: a record carries one event for own content, closure and terms together [R src/trust/record.rs:13-27;
  docs/trust/trust.md:116-122], so writing a new record is attesting all four findings again, and no rule carries the
  earlier attestation of unchanged content forward. The use case sends every document whose record no longer applies
  to draft and through "Confirm a document" [R docs/trust/change-impact.md:36-52].
- What can have become false for a document whose own bytes did not change: only its relation to the changed part.
  The tool proves the rest byte-identical, and the previous review attested it. The whole review is therefore not
  required by the guarantee; it is required because the procedure knows one kind of review.
- [E] Nominal reading for one edit: 15 reviews of the bundle, about 5 MB, 1.2 to 1.5 million tokens if each review
  reads once. A review of the change against the closure reads the bundle once.

### 1.6 What the item context and the flags know; what A2 can and cannot tell (artefact)

- Flags know, per document: each item, use case, term definition and Open issues bullet that references an item whose
  context changed since this document's record, or was not named then, or is gone [R src/context.rs:218-263;
  src/lib.rs:508-543, the baseline is the record's `references`]. They are computed even when the record no longer
  applies.
- Flags do not know: a changed term definition at the item that links it (C4); a change no item of the document
  references; what inside the referenced item changed.
- So flags are exactly the marked relations. The closure binding exists for the unmarked ones.
- A2 tells: "changed since the record: `a.md`, `b.md`, the term definitions" [R src/trust.rs:115-133]. It cannot tell
  which part changed, because a record holds one fingerprint per document and nothing of its parts
  [R src/trust/record.rs:13-27]; nor whether the change was already reviewed against this document. This is the Open
  issue of confirmation.md [R docs/trust/confirmation.md:296-299]. Per-part fingerprints were dropped on 2026-12-08
  as "changes neither what re-opens nor what is missed" [R research/2026-12-08-item-context-v16/record.md:123-131];
  that is true for what re-opens, and it is also what keeps every review whole.

### 1.7 The fields, the records, and merges (artefact)

- With an applying record a document must carry exactly the record's actor and time; without one, `status: draft` and
  no `verified` [R docs/trust/trust-conditions.md:58-76; src/trust.rs:463-520]. The writer writes `status: draft` in
  every document `check` names [R src/instructions/writer.md:21-26]; each confirmation prints three lines to write
  back. One changed word therefore edits 15 documents twice and replaces 15 records.
- [M] Two branches from the same commit, each inserting one word into one Statement of a different document
  (confirmation.md, install.md), each brought back to a clean state (today: all 15 confirmed; prototype: the edited
  document and each flagged one), then merged:

  | | today | prototype of A (section 3) |
  |---|---|---|
  | Confirmations on branch a / branch b | 15 / 15 | 10 / 3 |
  | Files changed on branch a / branch b | 30 / 30 | 20 / 6 |
  | Conflicted files at the merge | 30: all 15 documents, all 15 records | 6: three documents flagged on both branches, and their records |
  | Not confirmed after resolving, both edits kept | 15 | the 2 edited documents |
  | Confirmations to be clean again | 15 | 3 |

  Records are one line of JSON and `verified.at` is one line, so any two branches that each change a document
  conflict in every document and every record. "A merge conflict touches one document" was the reason for one record
  per document [R docs/trust/trust.md:120-121]; it does not hold in a cycle.
- [M] The 15 records at HEAD were written between 10:58:31Z and 10:59:05Z on 2026-12-09, by one actor.

### 1.8 What follows for buildability and code (follows from 1.2 to 1.4)

- In a cycle nothing is buildable until every member is confirmed again (B2, a greatest fixed point
  [R src/trust/graph.rs:112-133]); B3 adds the term holders [R src/trust.rs:309,333-341].
- `emberdeck confirm <file>` refuses a file that declares a requirement of a document that is not buildable
  [R src/lib.rs:551-598; src/instructions/norm/code-review.md:23-25]. So after any edit no code review can be recorded
  until all 15 documents are confirmed again.

### 1.9 The record version (artefact for documents, inherent for code records)

- A record of another schema or algorithm is read as no record [R src/storage.rs:108-119; docs/trust/trust.md:109-114].
- [R] The move to algorithm 3 in b732ded changed, in the document binding, the constant and nothing else: own,
  closure and term fingerprints were computed as before (`git show b732ded -- src/trust.rs src/trust/terms.rs src/trust/graph.rs src/hash.rs`).
  What changed was the item context (src/context.rs), whose fingerprints a document record holds only as the flags'
  baseline. The 15 whole document reviews of the switch came from one version number for the binding and the
  baseline.
- For a code record the item context is the binding, so a context whose content changes does end it. That part is
  inherent.
- [E] The version is also too narrow: a record does not say which format version or norm the review followed. The
  defects that PR #26 found (general requirements that did not exclude their exceptions, claims without their source)
  were found because the version change forced whole reviews under the v16 rules, not because any condition asked for
  them.

### 1.10 Flags and code files re-open through references at any depth (decided; measured here)

Per Statement edit [M; the left cell of the last row is from my own grep for declarations, which also counts files
the scan leaves out]:

| | direct | as the product reaches |
|---|---|---|
| Items that reference the edited item / items whose context changes | median 2, mean 2.1 | median 23, mean 20.2, max 77 |
| Documents holding a referrer / documents flagged | median 1, mean 1.3 | median 3, mean 4.9, max 13 |
| Files that declare the edited item (my grep) / files re-opened | median 2, mean 2.5 | median 8, mean 11.9, max 46 |

74% of the (edit, flagged document) pairs hold no direct referrer of the edited item. This is the cost that remains
after the document layer is fixed, and it was decided with the owner's criteria on 2026-12-08. I report it and do not
propose to reopen it here (section 3, M).

### 1.11 What the 15 reviews are in practice (evidence)

- [M] 15 confirmations recorded within 34 seconds (1.7).
- The brief's step 4: after two bullets were removed, "confirmers reviewed 56 flags on four delivery documents, 15 on
  trust documents, 2 on declarations.md". That is a review of flags, not of 15 documents against 14 each.
- "Review volume. Whether many re-reviews lead to rubber-stamping is unmeasured." [R proposal-v15.md:239]; "Not run:
  whether an agent that follows the confirmer's instructions reads a document and checks its claims before it confirms
  it." [R docs/delivery/instructions.md, Open issues].
- [E] So the repetition that the cycle adds is, as far as the evidence goes, recorded more than performed. The norm
  says more than is done; a narrower rule that is done is the stricter one.

## 2. The guarantee

**What the tool guarantees today** [R proposal-v15.md:221-223; docs/trust/trust-conditions.md:48-134]. For a document
D with `"confirmed":true`: one `emberdeck confirm` call, under the recorded actor claim and time, with a matching
token, while no blocking finding stood, was given exactly

- D's current bytes outside its `status`/`verified` lines (A1);
- the current set of documents in D's closure and the current bytes of each (A2);
- the current term definitions and the current bytes of every document their links reach (A2);

and D's fields name that event (M1 to M4). `"buildable":true` adds: no blocking finding now (B0), every document D
or any term definition links to is buildable (B2), every term holder's record saw the current term fingerprint (B3).

**What the norm attests, unverifiable** [R norm/confirmation.md:7-15]: `check` passes; the review rules hold;
each cited claim is supported as read then; product choices contradict no source, no item of D, no item of any
document D depends on, no term definition. Not attested: that the review was done, authenticity, dependence without a
link, later changes of sources, code conformance, anything about D's dependents [R proposal-v15.md:225-239;
norm/confirmation.md:20-21].

**What an agent building from a buildable document relies on** [R src/instructions/consumer.md:5-8;
docs/trust/trust-conditions.md:22-44]. It builds "from the whole document and the documents it links to". So it
relies on three things:

- P1: each statement of D was reviewed as it now reads;
- P2: for every document X that D reaches, at any depth, D and X were reviewed together as both now read;
- P3: every document it is sent to is itself buildable, so P1 and P2 hold there too.

**Two observations** [E].

- The attested findings are about D alone or about a pair: D against a source, D against one item of one document, D
  against one definition. Today's records add something the norm does not state: one review saw D and its whole
  closure at once.
- Today P2 is met for a pair in a cycle by two reviews. P2 as stated needs one.

## 3. Ideas

For each: what it guarantees against section 2, the measured effect, risks, and what it changes.

### A. Cover each changed pair once (changes how 6cc2f9db reads a cycle) — recommended

**Rule.** A document D whose own content its record still matches stays covered for a changed closure document X
when X has a record that matches X's current content and binds D's current content. D's own review is needed only
where no such record exists. A document that left the closure needs nothing.

**Guarantee.** P1 unchanged. P2 becomes: for every X in D's closure, a recorded review of D or of X was given the
current bytes of both. P3 unchanged. Why nothing attested is lost, given the norm sentence below: D's last review
attested the four findings for D
against the then closure; since then only X changed; every finding that involves only unchanged bytes still stands,
and the tool proves the bytes; the findings that involve X are attested again by X's review, which had D and the new
X in front of it and covers X "against everything it depends on", D being in X's closure.

What does change, named:

- L1. In a cycle the second coverage of a pair, from the unchanged side, is gone. In a bundle without cycles X's
  record never binds D, so every dependent is re-opened exactly as today.
- L2. D's attestation is assembled from several reviews, by possibly different actors at different times. D's
  `verified` names the reviewer of D's content; the review that covers the pair with X is in X's record.
- L3. The unstated extra of section 2, one review that saw D and its whole closure at once, holds for the review of
  the latest change, which sees everything current, and no longer for every document. After a merge the two documents
  changed on different branches are both re-opened, since no review saw that pair; combinations of those two and a
  third, unchanged document are covered pair by pair.
- One sentence of the norm has to move with it: the review of a change also answers, for the documents the changed one
  depends on, whether an item there is made wrong by the change, restates it or makes an exception to it without
  referencing it (rules 2, 6, 8a read from the changed part outward). Today that is found, if at all, by the whole
  review of the dependent.

**Measured** with a patched binary (the rule above in `Binding::differences`, and a term fingerprint over the
definitions' own text; flags do not end a confirmation in it, and it has no change report):

| After one Statement edit and the confirmation of the edited document only | today | prototype |
|---|---|---|
| Documents not confirmed, all 263 edits | 14 | 0 |
| Documents not buildable | 15 | 0 |
| Other documents holding a flag, median / mean / p90 / max | 2 / 4.2 / 10 / 12 | the same |
| Files re-opened | 8 / 11.9 / 28 / 46 | the same |

The merge run is in 1.7: after the merge the prototype re-opened exactly the two edited documents, the pair no review
had seen, and one confirmation settled both.

**Why it is the v15 design and not a new one** [E]. Collapse every cycle of documents to one node and no cycle is
left, the shape v15 was costed on. A does that through the records alone: inside a cycle every member's
record binds every other member, so the changed member's review covers them; outside, the dependent's review does, as
decided in round 5.

**Risks.** One careless review of a change now keeps 14 confirmations where today 15 careless confirmations are
needed; see 1.11 for what that repetition is worth, and N for a better way to buy a second reading. The order matters:
changed documents are confirmed first, and until then the others wait.

**Changes.** docs/trust/trust.md 6cc2f9db (Statement, Consequences; its Open issue goes), the term "confirmed";
docs/trust/trust-conditions.md 4313997c; docs/trust/confirmation.md 99c5f7dc; docs/trust/change-impact.md, the use
case "Change a confirmed document"; norm/confirmation.md:3-5; confirmer.md:9-14. Code: src/trust.rs
(`differences`, `document`), about 30 lines in the prototype.

### B. A flag ends a confirmation — needed with A

Today a flag is information on a document that A2 has already re-opened in every case this bundle produces. With A,
a document could be covered for the pair and still hold an item whose referenced context changed. Rule: a document
with a flag is not confirmed (or not buildable). Marked dependence stays the dependent's to review, by rule 15;
unmarked dependence is covered by the change's review. Guarantee: stricter than today in one case [E]: an Open issues
bullet enters the context of the requirement it names from any document [R src/context.rs:155-173,341-349], so a flag
can stand on a document whose record still applies, and that document is buildable today
[R docs/trust/change-impact.md:45-48, "a confirmed document included"]. Effect: the documents that need a review are
the edited one and the flagged ones. Changes: trust-conditions.md 4313997c or a new condition; src/trust.rs.

### C. The term definitions

- **C1, bind what a definition means, not whole documents — recommended.** The term fingerprint is computed over each
  definition's text and what its links reach as the item context reads them. Guarantee: unchanged; C6 stays, every
  document still binds every definition, and a change of a definition's meaning still re-opens every document.
  Effect [M]: the term channel fires on 9 of 263 Statement edits instead of 263, and on every term edit. With the
  per-definition fingerprints in the record, A2 can name the definitions that changed. Changes: trust-conditions.md
  00491ded; src/trust/terms.rs.
- **C2, drop the bundle-wide term binding.** A term link becomes a marked dependence like a reference: a changed
  definition flags every part that links it (this closes C4), the holder is in the closure through the link, and
  B3 and the term fingerprint go. Simpler: one mechanism instead of two. Lost: a document that uses a term without a
  term link and has no link path to the holder is not re-opened when the definition changes; v15 accepts the same for
  items, "Dependence without a link" [R proposal-v15.md:228]. A check that reports a label written without a link was
  dropped on 2026-12-08, "a label also occurs as a common word" [R 2026-12-08 record.md:142-143], so nothing mechanical
  backs the term links. In this bundle C1 and C2 re-open nearly the same documents (below).

### D. `status` names what changed — recommended (closes the Open issue of confirmation.md)

The record gains the fingerprints of the document's own parts: items by ID, term definitions, use cases, Open issues
bullets, Purpose, the remaining frontmatter, footnote definitions. `status <document>` then lists the parts changed,
added or removed since the record, and for each changed closure document whether a confirmation covers it or it waits
for one. Guarantee: none changed. Without A it does less: to tell D's reviewer what changed in X since D's record, D's
record would have to hold the parts of every closure document. Changes: confirmation.md a2cfcf1b, 99c5f7dc, 7f401cac;
src/trust/record.rs; src/lib.rs.

### E. The confirmer's procedure names three reviews — recommended

- First review, or no readable record: the whole document against its closure, as today.
- Review of a change: the parts `status` lists, against the rest of the document and against every document of the
  closure, in both directions, with rule 15.
- Review of flags: each flagged part, by rule 15.

Guarantee: with A, as stated under A. Changes: confirmer.md:9-14; norm/confirmation.md; docs/delivery/instructions.md
f7d20c73.

### F. `status` and `verified` follow the review of the document's own content — recommended

"Confirmed" means the document's own content is what a review recorded, and the fields say exactly that; everything
about the closure becomes a condition of "buildable". The consumer reads only "buildable", so nothing it relies on
moves. Lost: an OKF reader sees `verified` on a document one of whose dependencies changed and is not yet covered;
v15 already accepts that such a reader sees it on a confirmed document that is not buildable
[R proposal-v15.md:237-238]. Effect: an edit rewrites the fields of the documents that are reviewed, not of all 15;
without F, A still makes `check` ask for `status: draft` in 14 documents between the edit and the first
confirmation. Changes: trust.md, the terms "confirmed" and "buildable"; trust-conditions.md 703bf2a0, cf4dcd10;
writer.md:21-26; src/trust.rs `metadata`.

### G. Records of the previous version

Every idea above that adds to the record changes its schema, and by 2a51ef9c that ends all 15 confirmations once
more. Two ways: pay one round of 15 whole document reviews at the switch ([E] the code records are not touched by
this package, since the item context and its fingerprint stay, so no file is re-reviewed); or replace part of 2a51ef9c: a record of the previous version applies when the
product recomputes that version's binding for the current content and finds it equal, which proves the reviewed bytes
are the current bytes, so what the old record lacks is taken from the current content. The second keeps the previous
binding code for one version. Its rejected form was "an earlier record applying without its flags' baseline"
[R docs/trust/trust.md:114]; the baseline can be rebuilt because the bytes are proven equal.

### H. Keep 6cc2f9db as it reads, and only scope the reviews (the conservative alternative to A)

All 15 still end on every edit; each other document gets a short review, the changed parts of X against it.
Guarantee: exactly today's, including the single review per document. Effect [E]: the reading falls to about one pass
of the bundle in total, but 15 confirmations, 30 rewritten files and the 30-file merge conflict stay [M], and each
record must then hold the parts of every closure document, the heavier form of idea D. I would choose it only if L2 or
L3 is not acceptable.

### I. Direct dependencies only — not recommended

[M] median 7 documents (6 without term-link edges), and only with the term channel fixed. It gives up what round 5
closed (A → B → C) and still re-opens more than A.

### J. Item-level binding, as Doorstop does — not recommended

A document record binds only its own content and the contexts of the items it references; a changed parent makes the
link suspect and a review clears it [R research/2026-11-09-code-linkage/sources/doorstop-item.md:175-228;
doorstop-validation.md:79-115]. [E from M] It re-opens the same documents as A with B for a Statement edit, median 3,
mean 5.2. It loses all coverage of dependence without a reference, the case that decided whole documents
(trust-debate-fable-r3.md:41), where A keeps it.

### K. A bundle without cycles — rejected by measurement

1.2: item references alone make one component of 15, and rule 8a writes cycles.

### L. One record for the bundle, or for each cycle — not recommended

A gives the same coverage with the existing one record per document, keeps per-document buildability for a document
nothing links yet, and has no unit whose identity moves when a link is added.

### M. Stop a flag at a referrer that was reviewed and did not change — a question for later, not this change

Build systems call it early cutoff: when a rebuilt dependency's result is unchanged, its dependents are not rebuilt
(the theory the 2026-12-04 record cites, record.md:82-86). Under rule 2 an item's direct references are complete, so a
flag could pass one level at a time. [E from M] It would bound the fan-out of 1.10 near the "direct" column. It gives up the
cover for incomplete references and for code that carries out a requirement it does not declare, and it reopens a
decision one day old.

### N. Measure the reviews, and buy a second reading on purpose

- A trial with seeded defects answers what v15 left unmeasured and what the Open issue of instructions.md says was not
  run. Copies of the bundle, each with one seeded edit: a contradiction with an item the edit does not reference, one
  that makes a referencing item wrong, one that needs a new exclusion under rule 8a, and harmless controls. Arms:
  today's instructions with one confirmer per re-opened document; today's instructions with one confirmer for all; the
  review of a change (E). Measures: defects found, false alarms, bytes read.
- If the owner wants two readings of a change, a second actor reviewing the same change is worth more than 14 reviews
  that are not told the change. That is the to-do on review as a feature.
- A whole review on purpose, when the format or the norm changes, is what found PR #26's defects. No condition asks
  for it today (1.9).

### Effect on the measured numbers

Documents that need a review after one edit, with the edited document confirmed first. Today: [M]. A with B and C1 or
C2: [E], computed from the measured flags and from the term contexts dumped by the patched binary; 15 whenever a term
definition's context changes under C1.

| Edit | n | today | A, B, C1: median / mean / max | A, B, C2: median / mean / max |
|---|---|---|---|---|
| a Statement | 263 | 15 | 3 / 5.3 / 15 | 3 / 5.2 / 13 |
| a term definition | 32 | 15 | 15 / 15 / 15 | 13 / 12.4 / 15 |
| an Open issues bullet | 25 | 15 | 3 / 3.5 / 9 | the same |
| a use-case step | 18 | 15 | 2 / 2.8 / 6 | the same |
| a Purpose | 15 | 15 | 1 / 2.7 / 6 | the same |
| a description | 15 | 15 | 1 / 2.7 / 6 | the same |
| the first footnote definition | 15 | 15 | 12 / 11.8 / 15 | 12 / 11.2 / 15 |
| the BCP 14 declaration | 1 | 15 | 15 | 15 |

Files re-opened are the same in every variant: the code layer does not depend on the document binding, only on
waiting for it (1.8).

Limits of these numbers: one inserted word per edit; one bundle, which is a single cycle; a change that touches most
documents, as PR #26 did (12 of 15), costs nearly the same in every design. The gain is in small edits and in the
rounds of a pull request: the brief's step 3, one Statement edit that re-opened 9 confirmed documents, and step 4.

## 4. Bundling

| Item | With this change? | Why |
|---|---|---|
| confirmation.md Open issue: `status` names documents, not what changed | belongs | it is D; E cannot be written without it |
| trust.md Open issue: the reason against incoming binding does not hold in a cycle | belongs | it is this problem; A removes it |
| trust.md 2a51ef9c, one record schema | best decided with it | the package changes the record; G is the price otherwise |
| instructions.md Open issue: not run, whether a confirmer reads and checks before it confirms | best done with it | E rewrites that procedure; the trial of N runs it and decides between H and A on evidence |
| To-do: Neon and Carbon as writers on one document change | can ride along | the item-context change it named is done; this change's documents are a settled change to give both, in worktrees that are thrown away |
| To-do: review as an official feature | after, not with | A makes the change the thing a review covers; a second reviewer of a change (N) belongs there |
| project.md Open issue: statements that depend on an outside event; to-do: nothing checks text against code | after | both need a whole review asked for on purpose (N), which this change only names |
| To-do: Open issues and to-dos as a feature; to-do: `research/` and the discussion record; project.md Open issue on a place for decision records | no | unrelated; this meeting's record is one more file the documents will cite |
| enforcement.md Open issue: line endings change bytes | no | same family, bytes against content, but the owner already named `.gitattributes`; A only shrinks what one converted file ends |
| The other Open issues of delivery.md, enforcement.md, install.md, instructions.md, code-review.md, validation.md, project.md | no | unrelated to what a confirmation binds |

## 5. Recommendation, and what the owner decides

The owner's criterion of 2026-12-08, as that meeting read it: "every re-review that is needed, and none that is not"
[R research/2026-12-08-item-context-v16/record.md:34-35]. A is that criterion at the document layer: the review that
is needed after a change is the one of the changed part against what it touches, once.

**Recommended change**, in the order the documents would be written:

1. A: a changed pair is covered once, by the confirmation of the document that changed or by the dependent's.
2. B: a flag ends a confirmation.
3. C1: the term fingerprint binds what a definition's links reach, not whole documents. C6 stays.
4. D: `status` names the parts that changed.
5. E: the procedure names the first review, the review of a change and the review of flags.
6. F: "confirmed" and the fields follow the document's own content; the closure is a condition of "buildable".

A alone leaves the term channel ending everything (1.4), so A needs C1; A needs B to stay strict; E needs D; F is what
removes the rewriting of 15 documents. It is one change with six parts, not six features.

**The owner decides:**

1. Whether a pair in a cycle is reviewed once (A) or stays reviewed from both sides (H). What A gives up is L1 to L3
   of section 3, nothing of the four attested findings.
2. Terms: C1, the bundle-wide binding kept and made precise, or C2, dropped in favour of flags on term links.
3. Whether `verified` may stand on a document that waits for a dependency's review (F).
4. The switch: one more round of 15 whole document reviews, or reading the previous record version (G, changes
   2a51ef9c).
5. Whether to run the seeded-defect trial (N) before the documents are written, and whether a second reviewer of a
   change is wanted.
6. Whether the depth of flags and code re-opens (1.10, M) is to be looked at after this, or stays as decided.

**What I have not verified, for round 2.**

- A on a bundle that is partly cyclic: argued from the rule, not run.
- The exact norm sentence for the change's review, and what "open reviews" lists while documents wait for another's
  confirmation.
- C1's wording for which changed definitions A2 names, and whether a changed definition may be covered by the
  changed document's confirmation like any other pair, or always re-opens every document as today.
- The numbers for A with B and C1 are computed from measurements, not run as one binary.

## 6. How the numbers were made

Directory: `/tmp/claude-1000/s/190232912855/scratchpad/edit-cost/meeting/fable-work`

- `harness.ts`: for each edit, insert one word, run `status`, restore; `--mode confirm` also confirms the edited
  document and writes its three lines before reading the state. With the unpatched binary it reproduces all 263 rows
  of the facilitator's baseline, no row differing.
- `emberdeck-base` is the unpatched 0.5.1; `emberdeck-exp` is the patched build, `exp.patch` its diff. Variants are
  chosen with `ED_EXP`: `direct` (closure of direct dependencies), `noterm` (term links not dependencies),
  `termstext` (term fingerprint without reached documents), `either` (rule A). `ED_DUMP=1` prints every item
  and term context. Each variant ran in its own copy made with `git archive`, every document confirmed again under
  `process:exp` first.
- Results: `m-base.json`, `m-direct.json`, `m-termstext.json`, `m-direct-termstext.json`, `m-direct-termstext-noterm.json`, `m-either-termstext.json`, `m-base-confirm.json`, `m-kinds.json`
  (384 edits of eight kinds, with the contexts each changes).
- `merge.ts`: the two-branch run of 1.7, in a repository of its own made from an archive.
- Links, components and referrers: my own extraction from the 15 documents, 1,314 links; it finds the same 263 items
  as the product.
