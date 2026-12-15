# Round 2 — Fable (claude-fable-5-2)

Copy: `/tmp/claude-1000/s/190232912855/scratchpad/edit-cost/fable` at 114b863, emberdeck 0.5.1. Not changed this
round: every run was in copies under
`/tmp/claude-1000/s/190232912855/scratchpad/edit-cost/meeting/fable-work/`, made with `git archive` or copied from
a round 1 copy. Nothing was committed.
Read in full: r1-codex.md, r1-carbon.md and my own r1-fable.md. Not read: any round 2 file of another participant.

Marks: **[M]** measured by me, this round unless "r1" is added; **[R]** read at file:line (paths relative to the
repository); **[E]** my estimate or inference. Section 5 lists the scripts and result files.

## 0. Where I stand after reading the others

1. **Facts.** Every measured fact of Codex reproduces in my copy. Carbon's measurements reproduce too. Five statements
   of Carbon about them do not hold as written, and one number of Codex I cannot reproduce (1.1, 1.3, 2.2 A).
2. **I withdraw idea A of my round 1** (a changed pair is covered once, by the changed document's confirmation) as
   part of this change. Two findings of this round:
   - As I stated and prototyped it, it is not exact. [M] In a state that three branches can produce, my prototype
     shows 15 confirmed and 15 buildable while no record binds the three changed documents together (2.3).
   - What it would still remove, once section 3 is in place, is not repetition. Under the norm the changed document's
     review "does not cover the documents that depend on it" [R src/instructions/norm/confirmation.md:3-5]; the
     dependent's review is the only one that asks whether the dependent is still right and complete against the
     change. In round 1 (sections 0 and 1.3) I counted those 14 readings as repeats. They repeat only the search for
     a contradiction.
3. **The design I would sign is section 3.** It is Carbon's Package 1 in substance, without E1 and the depth change of E2, with the provenance Codex asks
   for (a second event beside the first, never a renewed one), and details that come from my measurements. Of the 210
   readings of one document against another that one edit demands today, it keeps 28: the 14 of the changed
   document's whole review, and one per other document, told what changed.
4. **Two points stay disputed**, as far as round 1 shows. D1: whether a whole review may stand while later reviews
   are recorded beside it (Carbon and I: yes; Codex: the owner's decision, after a trial). D2: what makes an
   unchanged document buildable again (Codex: its own review; Carbon: marked relations, its own review as the
   fallback; I: its own review, changed from round 1).
5. **I do not sign Carbon's Package 2** (2.2, D).

## 1. The others' root causes and measured facts

### 1.1 Numbers that differed, re-measured

| # | What | Theirs | Mine | Which is right, and why |
|---|---|---|---|---|
| 1 | Documents re-opened per edit when a record binds only direct dependencies (term fingerprint without reached documents), mean | Carbon 8.2; Codex 7.87 | r1 7.87 | Both. [M] 8.2 is the plain mean over the 15 documents of 1 + the documents that link it (min 3, median 7, max 15). 7.87 is the mean over the 263 Statement edits, where a document with 42 items counts 42 times. Per edit is the figure that compares with every other row. Without term links: per document min 3, median 6, mean 6.53, max 11; per edit median 6, mean 6.51, p90 8, max 11. |
| 2 | Which document falls out of the cycle when only item references written inside items count | Carbon: "only `trust/change-impact.md` has no incoming item reference from the other 14" | r1: project.md | [M] 57 edges, one component of 14, and project.md. No item of project.md references an item of another document; 7 documents reference its items. change-impact.md is referenced from confirmation.md:89 (a2cfcf1b to 1f2949e8) and :207 (7f401cac to 0af42338). Carbon's figures (14 / 14 / 14.1 / 15) are right and are mine (mean 14.07); the sentence names the wrong document and the wrong direction. |
| 3 | Statement edits that change the term input once a definition binds what its links reach instead of whole documents | Carbon 4 of 263 (Candidate A); Codex 9 | r1 9 | 9. [M] Definitions link 4 items directly (88c25be8, d616d956, 6e60ffba, ca20ed71); 5 more are reached through those (fdc80f0b, 9399da5b, 19bf9f7c, 81eb4aa0, ed5b76ec). Carbon's own V1 row says 9: my run with direct dependencies and no term-link edges, with those 9 edits set to 15, gives 6 / 6.77 / 8 / 15 (theirs 6 / 6.8 / 8 / 15); with 4 it gives 6.63. Binding only the 4 is "the term definitions without what their links reach", rejected on 2026-12-04 [R docs/code-linkage/code-linkage.md:120-121]. |
| 4 | Delete one Open issues bullet: files re-opened, maximum | Codex 27; Carbon 21 | 21 | 21. [M] 25 deletions, each bullet with its continuation lines: flagged documents 3 / 3.28 / max 9; flags 39 / 42.3 / p90 76 / max 84; files 7 / 6.2 / max 21 (confirmation.md:296-299, the same bullet that gives the maximum of the one-word edit). Over the 24 deletions that leave `check` clean: flags 39 / 44.0, files 7.5 / 6.46 / 21, which is Carbon's row. One deletion fails B0 when a sole bullet goes with its heading (validation.md:227, the decision whose alternatives are `not recorded`), as Codex says; four fail if the heading is left. I cannot produce 27. |
| 5 | Edit a term definition: flags, median | Carbon 210 | 204 | The same data. [M] 32 values; the two middle ones are 198 and 210. Mean 230.88, p90 353, max 550, files 45 / 44.69 / 66 agree; `owned` re-opens 4 files, as Carbon says. |

### 1.2 Codex: nine causes and the facts under them

| # | Codex's point | Verdict, and how I would sign it |
|---|---|---|
| 1 | The owner chose the scope deliberately; "1 versus 14" was unbuildable documents after a leaf typo in a synthetic 16-document graph, never a bound on confirmations in a cyclic bundle | Agree. Signed as: the closure binding was decided for strictness and costed on a chain-shaped fixture; no document states what it costs where the documents all reach each other. |
| 2 | Trust follows links, not the directory tree: 108 edges, one component of 15; the same without term links, and with item links alone (70) | Agree [M r1 and this round: 108, 83, 70, each one component of 15]. |
| 3 | The term fingerprint includes every document a second time: 28 of 32 definitions hold a link, each route alone re-opens 15, the fingerprint changes on 263 of 263 Statement edits while no definition changed | Agree [M 28 of 32; 54 links in the definitions, 50 term links and 4 item references; r1: each route alone 15 / 15 / 15 / 15]. |
| 4 | Buildability is lost independently of confirmation, through B2 | Agree [M r1: with only the edited document confirmed again, 14 not confirmed and 15 not buildable]. |
| 5 | An empty flag list does not change the confirmer's assignment; whether a change is harmless to the rest is a judgment no fingerprint makes; waves, re-reading identical material and a coarse location are avoidable | Agree. Signed as: one judgment for each document that binds the changed part is inherent; everything else the 15 whole reviews contain is avoidable. |
| 6 | Flags answer another question than A2: their baseline is the referrer's last confirmation; a removed referrer, a Purpose edit, a bare link and a term use raise none | Agree [R src/context.rs:218-263]. |
| 7 | Item contexts spare code reviews because the document review stands behind them | Agree [R src/instructions/norm/code-review.md:23-25]. It is my main reason against narrowing the document layer to marks (2.2, D). |
| 8 | The version switch is a cause of its own: a2b8fe5 read by 0.5.1 gives 15 A1 failures, 15 flagged documents, 0 of 66 files reviewed | Agree [M reproduced; `check` there: 15 `trust-record`, 15 `trust-status`, 15 `trust-verified`, 66 `code-record`]. |
| 9 | The mechanics multiply it: 337,136 bytes of documents, read 15 times | Agree [M 338,201 bytes with the `status`/`verified` lines]. |

Codex's other facts, all [M] reproduced on the 263 Statement edits: 3,945 confirmations ended (15 on every edit);
1,288 flagged (edit, document) pairs carrying 14,264 flags (per edit median 65, mean 54.2, max 204); the edited
document itself flagged on 185 edits; 41 edits with no flag; 2,579 pairs where the document's own bytes are unchanged
and it has no flag; own-changed-or-flagged documents 3 / 5.19 / p90 11 / 1 to 13. By class: Purpose 0 flagged
documents at the median and 0 files; bullet word 3 and 7 (max 21); the BCP 14 declaration 15 documents, 550 flags, 66
files. "B3 alone does not require that the holder's record still apply": agree [R src/trust/terms.rs:68-78].

His two cases:

- **An unlinked contradiction.** The Decision "First agents" [R docs/delivery/delivery.md:289-298] is referenced by
  nothing in the bundle [M 0 links to de1a6a06]; a Statement edit there raises 0 flags and re-opens 0 files [M], yet
  the Purpose of install.md (:40-43) and of project.md (:45-46) rest on it. Agree: any design that re-opens only what
  is flagged leaves install.md's confirmation standing on a decision it was never reviewed against.
- **An issue from outside the closure.** [M reproduced, and wider than reported] I added a valid draft
  `docs/trust/remote.md` that nothing links, with one Open issues bullet naming "Require a checked bundle" after
  `Affects:`. `check` prints nothing. `status docs/trust/trust-conditions.md` keeps `"confirmed":true`,
  `"buildable":true` and the same token, with one flag. In the bundle 6 confirmed and buildable documents carry a
  flag (delivery.md, enforcement.md, install.md, instructions.md, project.md, trust-conditions.md) and 10 files are
  re-opened. Agree: the token does not bind what the flags read.

### 1.3 Carbon: nine layers and the facts under them

| # | Carbon's point | Verdict |
|---|---|---|
| 1 | History of the binding; whole documents and all terms are "an artefact of pre-v16 unmarked relations" | The history: agree. The verdict: half. For terms, agree (3.3). For whole documents, no: v16 marks what a writer knew to mark, and the whole-document binding exists for what nobody marked. The "First agents" case above has no mark at all. |
| 2 | Five ways an edge arises; rule 8a writes cycles | Agree. [M] The examples hold: validation.md:194 (f175cf47) and enforcement.md:201 (e0f404e0) reference each other from their Statements; confirmation.md and code-review.md, trust.md and delivery.md reference each other. 31 of the 105 document pairs link each other, 17 through item references alone [M r1]. Row 2 of 1.1 corrects one sentence. |
| 3 | `Terms::new` walks whole documents; a 16th document that nothing links would still lose A2, B2 and B3 on every edit | Agree [R src/trust/terms.rs:31-33,53-58; src/trust/graph.rs:98-109]. "Spec/code discrepancy" between e09dea22 and terms.rs:33: there is no observable one. B2 is recursive [R docs/trust/trust-conditions.md:108-110; graph.rs:112-133], so requiring the documents a definition links, or all they reach, gives the same buildable set; the fingerprint's requirement says "at any depth" as the code does (:131). |
| 4 | A changed definition flags its referrers' referrers but not the item that links it ("550-flag inversion") | The facts: agree [M term edit: 13 documents at the median, 204 flags, 45 files]. It is C4 as decided, resting on C6 [R research/2026-12-08-item-context-v16/record.md:80-83]. Fix in 3.3. |
| 5.1 | Eight bare document links inside items bring whole documents into item contexts; a Purpose edit of six documents raises 33 to 76 flags and re-opens 4 to 8 files | The facts: agree [M the same 8 links; flags 76, 71, 67, 66, 65, 33; files 8, 8, 8, 8, 8, 4; 0 for the other nine documents]. "Directly violating" the principle: no. The norm says it: a bare link "reaches every item of that document and adds that document's fingerprint", and what stays out is "other Purpose prose" [R norm/code-review.md:11-13,21]. All 8 sit in a Rationale (7) or Consequences (1) and name a use case, the Open issues or a whole feature of another document, for which the format has no anchor. So it is not a repair; it needs a format change or a loss. |
| 5.2 | Flags follow item contexts at any depth: 4.9 flagged documents where 1.3 hold a direct referrer | The facts: agree [M r1 the same figures]. "Artefact": no. The requirement says "an item whose item context differs" [R docs/trust/change-impact.md:89-93], decided 2026-12-08. |
| 5.3 | Links inside Alternatives and Consequences are walked: Decisions re-open 18.0 files on average, Requirements 9.7 | The facts: agree [M 53 Decisions 21 / 18.04 / max 42; 179 Requirements 7 / 9.74 / max 41]. Decided: a context is "the exact bytes of the requirement and of every item reached" [R norm/code-review.md:9-10]. |
| 6 | What can have become false for an unchanged, unflagged document (G1 to G4) | Agree. It is the content of the follow-up review of 3.5. |
| 7 | A2 names documents, not parts; "the term definitions" is named on every edit; a cycle has no dependencies-first order | Agree. |
| 8 | 30 findings and 30 field edits per word; any two branches conflict in all documents and records; a person's confirmation is erased by an edit elsewhere | Agree [M one Statement edit: 15 `trust-status` and 15 `trust-verified` findings; r1: 30 conflicted files; R docs/trust/trust-conditions.md:68-76 for the last]. |
| 9 | One number for the binding and the flags' baseline; an encoding change need not end a review | Agree with both [M r1: b732ded changed only the constant in the document binding]. The 0.5.0 switch also changed the review rules (v16), so its whole reviews were inherent, as Carbon's second fact says. |

Carbon's table of six patched binaries: not rebuilt. Where it overlaps mine it agrees: V1 is my 6 / 6.77 with the 9
edits (1.1 row 3), V2a is Codex's 6 / 7.27, and the `docsOpen` row of V5a is the own-changed-or-flagged count,
3 / 5.19 [M]. Carbon's 52 edits of an Alternatives field (21 / 17.6 / 42 files) equal the Statement edits of the same
Decisions, since the item's bytes are one unit [E from M].

### 1.4 Facts new this round [M]

- The three-branch state of 2.3.
- The unlinked draft of 1.2, measured across the bundle.
- Individual flags per edit: Statement 65 / 54.2 / max 204; term definition 204 / 230.9 / max 550; bullet word
  40 / 43.6 / max 86; bullet deleted 39 / 42.3 / max 84; Purpose 0 / 25.2 / max 76; declaration 550. Every flag in
  every run has the state `changed`.
- The parts a change report would name: 487 in the 15 documents (263 items, 32 term definitions, 18 use cases, 25
  Open issues bullets, 119 footnote and link definitions, 15 Purposes, 15 frontmatters).

## 2. The others' designs

### 2.1 Codex

**1. Exact differences, and one review of a shared snapshot (his first choice).**

- Exact differences: agree; it is part 1 of section 3. On the form I differ. He validates old bytes offered from
  outside against the record, and may keep the reviewed inputs by fingerprint. I would keep the fingerprints of each
  version's parts, and no old text in the bundle:
  - old copies are text an agent can find and build from, and the owner's rule is that what no longer holds is
    deleted [R docs/trust/trust.md:132-137];
  - part fingerprints name the changed, added and removed parts with no history and no Git. They name the part, not
    the words that changed inside it;
  - old bytes offered from outside and verified by hash, as he describes, can be added later. Like his cache, a
    missing part list changes nothing in trust.
- One review of the shared snapshot, then 15 records, each with "its own verdict, actor and token". As written,
  every one-word edit is a whole review of all 15 subjects: the reading is shared ([E] the bundle once, 0.34 MB,
  instead of 5.06 MB), every rule and every source of every subject is not. If the reviewer instead checks only what
  changed and still renews 15 `verified` events, the events say more than was done, which is his own objection to
  his design 2. So design 1 is what I would sign if the owner answers D1 with no. It is not where I would stop: "One
  correction after that still invalidates exactly what it does today" keeps step 3 of PR #26.

**2. Incremental review with the same scope.** Agree with the scope; it is part 4 of section 3. His conditions, and
how the design meets them:

- "It cannot honestly report that the current actor personally performed a fresh whole review": so the event is not
  renewed. `verified` keeps the actor and time of the last whole review; the later review is a second event in a
  second file.
- "To say 'as read at this confirmation,' the present reviewer must verify a current source observation": so that
  sentence stays tied to the whole review, and the design names it as a difference from today's nominal practice
  (3.8, L3).
- "No partition into pairwise comparisons by itself establishes completeness": agree, and 2.3 measures it. So the
  later review is not pairwise: each document's review binds all its surroundings as they now read, and the rule-15
  duty for "any case the change creates that no item covers yet" stays with the whole review of the changed document.

**3. A local review and a compatibility review.** Agree with the split, at the grain of one document: two files per
document, and no record shared by a component, which would be the "shared merge/conflict point" he names. His
condition is "until measured evidence shows persistence is the dominant problem". [M r1] Two one-word branches
conflict in 30 files, and 113 of the 210 document rewrites in main's history changed nothing but `status` and
`verified` lines.

**4. Smaller dependencies.** Agree with all three rejections: direct dependencies give up A → B → C; own content
plus flags misses "First agents"; a renewal that attaches an actor or a time to work nobody did is out under O1. His
sentence "A change reviewer could explicitly review all such obligations on their behalf, leading back to design 2 or
3" describes my idea A; 2.3 says why I no longer propose it.

**5. Structure and versions.** Agree: no restructuring breaks the cycle [M r1]. His rule I sign word for word: "Never
regenerate a baseline from possibly edited current text and label it as the earlier review."

### 2.2 Carbon

**A. Part fingerprints, a delta review, a term fingerprint over what definitions reach.** Agree with all three; they
are parts 1, 4 and 2 of section 3. Corrections:

- "100.0% identical to today": identical in what every record binds. Not identical in what is reviewed: unchanged
  content is no longer read again, sources are read at whole reviews only, and one document's state comes from two
  events. 3.8 names them so the owner decides; Codex's design 2 names the same.
- 9 edits, not 4 (1.1 row 3).
- Where the part fingerprints live. In each record, for every bound document: [E] about 54 KB a record (487 parts),
  0.8 MB for the 15 against 59,662 bytes today, rewritten at every review. I propose one list per document version
  (3.2).

**B. `verified` follows the document's own content; the closure is a matter of `buildable`.** Agree; it was F in my
round 1. I would put the two events in two files (3.7).

**C. Direct dependencies with flags at any depth.** Do not sign. It gives up what round 5 closed: A → B → C where C
changes outside what A's items reference and B's text stays. It still re-opens 6 / 6.8 (Carbon's V1; mine 6.77).

**D. Marked relations only (Package 2, Carbon's recommendation).** Do not sign.

- What it loses is the case whole documents were chosen for. "First agents" (1.2): [M] 0 flags, so only delivery.md
  is reviewed, and its reviewer is told to check it against what it links. install.md and project.md keep
  confirmations that no review compared with the changed decision. Carbon states this loss; I weigh it differently.
- "The specification layer trusts the marks less than the code layer does": by design. The code layer may be narrow
  because "Changes outside the item context reach the code through the document review" [R
  src/instructions/norm/code-review.md:23-25; docs/code-linkage/code-linkage.md:126-131]. Narrow both and nothing
  stands behind either.
- It needs format v17: term links through every Purpose and use case, a new kind of link for use cases, and with them
  a whole review of all 15 documents under new rules.
- The numbers: 2 / 3.5 documents per Statement edit, against 1 whole review and 14 follow-up reviews in section 3.
  The difference is 14 short reviews. Under O1 that is a guarantee traded for cost.
- If the owner wants it, the norm sentence must be narrowed first (norm/confirmation.md:14-15), as Carbon says, and
  E2 cannot go with it: flags would decide who reviews, and must then reach at any depth.

**E1. Bare links in items.** 1.3 row 5.1: it needs an anchor for use cases, so a format change. Not in this change.

**E2. Flags only for direct references.** Do not sign the change of depth. In section 3 every document is reviewed
anyway and a flag only points; even so a direct flag would stop pointing at A when C changes under an unchanged B. I
sign Carbon's other form: a flag says whether the referenced item itself changed or only something it reaches (3.2).

**E3. Alternatives out of the item context.** It changes what a code link is reviewed against, decided on
2026-12-08. Its effect on Statement edits is 11.9 to 10.8 files (Carbon's row); on edits of an Alternatives field it
is large. A question for the owner after this change.

**F. Versions.** Agree that one number must not govern both the binding and the flags' baseline, and that a record
should say which norm its review followed (my r1, 1.9). For the "snapshot-verified upgrade" two conditions are
missing:

- the proof that the working tree is the reviewed snapshot needs the previous algorithm run on the current content,
  so the new binary must keep it;
- for the flags' baseline it is not enough that own content, closure and terms are equal: a context also reads Open
  issues bullets of documents outside the closure (the unlinked draft of 1.2). The condition is that the record
  raises no flag under the previous context algorithm.

### 2.3 My own idea A, corrected

**The state** [M]. Three one-word Statement edits, in trust/confirmation.md (09f76dd0), delivery/install.md
(f677cf74) and validation/format-checks.md (a6b58798). Records as three integration branches leave them: on the
branch that merged the first two edits, confirmation.md was confirmed; on the branch that merged the first and the
third, format-checks.md; on the branch that merged the second and the third, install.md; then the three branches are
merged. Each of the three records binds one of the other two documents as it now reads and the other as it was. The
other 12 records bind all three as they were.

| | Count |
|---|---|
| Prototype of A (r1): documents confirmed / buildable | 15 / 15 |
| Records that bind all three changed documents as they now read | 0 |
| Records that bind their whole closure as it now reads | 0 |
| Today's rule, by A2 [E]: documents confirmed (every record holds at least one document as it was) | 0 |

So what I called L3 in round 1 was understated. A defect that needs the three documents together has been in front
of no review, and the prototype reports the bundle clean.

**What an exact form needs.**

1. Coverage must be well-founded: a document is covered through another's record only when that other document's own
   state is established first, starting from records that bind their whole closure as it now reads. [E, computed on
   the 15 records of that state] 0 of 15 are then covered; after any one of the three is confirmed again, all 15
   are, in four steps (1, 1, 1, 12). With it, every set of documents has a member whose record binds all the others
   as they now read.
2. A base per covered document: after two confirmations of X in a row, D's record holds X as it was two steps ago; X's
   record must carry, for D, the content of X since which its confirmations were made against D as D now reads, or
   the chain cannot be checked.
3. The norm must hand the dependents' direction to the reviewer of the change (section 0, item 2).

Points 1 and 2 make one document's state depend on other documents' records; today a token "leaves the records out"
[R docs/trust/confirmation.md:212-214].

**What it would still buy after section 3** [M r1, prototype, fields as today]: two merged one-word branches conflict
in 6 files and need 16 confirmations in all, against 30 and 45; per edit, 1 whole review and a follow-up review of
each flagged document (median 2, mean 4.2 others) instead of 14.

**Position.** An option under D2 with these three conditions. I would bring it back when follow-up reviews repeated
after merges are measured as the main cost.

## 3. The joint design I would sign

Eight parts. For each: the rule, what it changes, and who agrees as far as round 1 shows. The names of new terms,
fields and conditions are proposals; the writer chooses.

### 3.1 The shape

- A confirmation is the whole review of one document's own content. It ends when that content changes.
- What a document rests on, its closure, the term definitions and the contexts of the items it references, is called
  its surroundings here. A change there does not end the confirmation; it ends buildability until a follow-up review
  of that change against the document is recorded.
- `status` names the parts that changed, so a follow-up review reads the change and the document, not 14 documents.
- A consumer still builds only from a buildable document, and buildable still means that this document was reviewed
  as it now reads against every document of its closure and every term definition as they now read.

### 3.2 Part 1: `status` names what changed (agreed by all three; the form is mine)

- **Parts.** A document's parts are its frontmatter outside the exact `status` and `verified` lines; its Purpose;
  each use case; each term definition; each item; each Open issues bullet; each footnote or link reference
  definition; and the rest (headings and text outside those). Each has a fingerprint. A part is named by its kind and
  the use case's title, the term's key, the item's ID or the definition's label. An Open issues bullet has no name
  and is known by its fingerprint; its line is shown only for a bullet of the current text (Codex: "A line number
  locates a bullet only within one version").
- **Part list.** On `confirm` the product writes, for the confirmed document and for each document its surroundings
  record names, the list of that version's part fingerprints at `.emberdeck/part/<document fingerprint>.json` when
  it is absent, and removes the lists no record names. A missing list changes no condition: `status` then names the
  document without its parts. [E] One edit adds one list, and lists never conflict in a merge, since the name fixes
  the content.
- **`status <doc>` gains `changes`:**
  - `own`: the parts of the document changed, added or removed since its record; null when no list exists;
  - `closure`: for each document that differs from the surroundings record or joined or left the closure, its path,
    which of the three it is, and its parts changed, added or removed, or null;
  - `terms`: each term definition whose fingerprint differs, was added or was removed, with its key and document.
- **Each flag gains** `item` (`changed` or `same`: whether the referenced item's own text differs; Carbon's label)
  and `through` (the changed parts its context now holds; empty when a part left the context). [M] It matters for
  removals: one deleted bullet raises a median of 39 flags, all with one cause.
- Changes: confirmation.md a2cfcf1b, 99c5f7dc; change-impact.md 0af42338 (the surroundings record also keeps each
  referenced item's own fingerprint), 1f2949e8. Closes the Open issue of confirmation.md:296.

### 3.3 Part 2: one fingerprint per term definition, over what it reaches (Carbon and I; Codex measured this form and keeps C4 and C6, as it does)

- 00491ded: a definition's fingerprint is computed from its label, its document's path, its list item, the footnote
  and link definitions it uses, and what its links reach as an item context reads links [R
  src/instructions/norm/code-review.md:9-19], instead of "the fingerprint of every document its links reach".
- Every surroundings record holds the fingerprint of every definition of the bundle. C6 stays: a changed definition
  opens a follow-up review of every document, and `status` names the definition.
- B3 (27b5134e) reads the same, per definition.
- A part that links a term whose definition changed is listed among the flags. That closes C4 as a display; the
  binding is still C6.
- Effect [M]: the term input changes on 9 of 263 Statement edits instead of 263, and "the term definitions" is no
  longer named on every edit.
- Lost, named: an edit elsewhere in a holder's document that changes what a term means without touching the
  definition or anything it links no longer opens a review of a document that does not reach that holder through
  links. In this bundle every document reaches every holder. The code layer has read definitions this way since
  2026-12-08.

### 3.4 Part 3: the token binds what the flags read; a flag ends buildability (I; Codex names it as the condition for a token that "fixes every displayed flag"; Carbon counts a flagged document as open)

- f849631c: the token is also computed from the ID and context fingerprint of each reference the surroundings record
  keeps.
- The surroundings record applies only when each of those contexts equals the current one.
- Effect [M]: in the unlinked-draft case, the 6 documents that are buildable with a flag today are not buildable
  until reviewed. This is stricter than today.

### 3.5 Part 4: two reviews and two events (D1: Carbon and I; Codex leaves it to the owner, after a trial)

**Whole review.** Required when the document has no record that applies to its own content: it is new, its own
content changed, or its record is unreadable or of another version. It attests the four findings as today [R
src/instructions/norm/confirmation.md:7-15], for the whole document against everything it depends on and the term
definitions; for a document that had a record, also rule 15 for the parts `changes.own` names and for each flag.

**Follow-up review.** Required when the document is confirmed and its surroundings record does not apply. For each
entry of `changes.closure` and `changes.terms` and for each flag it attests:

- every statement of the document still holds against it, and no item of the document contradicts it;
- the document misses no reference, term link, exclusion (rule 8a) or `Affects:` (rule 14) that the change calls for;
- for each flag, rule 15.

Where an entry has no parts, the review covers the document against that whole document. It does not attest again
what the whole review found where nothing changed: the document's own rules on its own content, and its sources as
read then. This is Carbon's G1 to G4, stated as a duty.

**Conditions.**

| | Today | Joint design |
|---|---|---|
| A1 | the record is read without finding | the same |
| A2 | every fingerprint the record binds equals the current one: own, closure, terms | the document's own fingerprint equals the record's |
| M1 to M4 | the fields agree with an applying record, or say draft without one | the same words; "applying" means A1 and A2 |
| confirmed | A1, A2, M1 to M4 | the same list |
| S1 (new) | | the surroundings record is read without finding |
| S2 (new) | part of A2 | the closure is the same set with the same fingerprints |
| S3 (new) | part of A2, as one fingerprint | each term definition's fingerprint is the same |
| S4 (new) | none: a flag is information | each referenced item's context is the same, so no flag |
| B0, B1, B2 | | the same |
| B3 | every holder's record saw the current term fingerprint | every holder's surroundings record holds each definition's current fingerprint |
| buildable | B0 to B3 | B0, B1, S1 to S4, B2, B3 |

**What ends what.**

| Event | Today | Joint design |
|---|---|---|
| The document's own content changes | the confirmation ends; whole review | the same |
| A document of its closure changes, joins or leaves | the confirmation ends; whole review; `status: draft` | the confirmation stays; not buildable until a follow-up review |
| A term definition changes, or what it reaches | the confirmation ends, and so it does on any change of any document a definition reaches | not buildable until a follow-up review that names the definition |
| The context of an item it references changes | nothing ends | not buildable until a follow-up review |
| The record is of another version | no record; whole review | by the number that changed (3.7) |

**The two events and the fields.**

- What each binds: the record, the document's own fingerprint; the surroundings record, the set and the fingerprints
  of the closure, each term definition's fingerprint and each referenced item's context. One token is computed over
  all of it (3.4).
- A whole review writes the record and the surroundings record with the same actor and time, and prints the three
  `verified` lines as today.
- A follow-up review writes only the surroundings record, with its own actor and time, and prints one JSON line; the
  document is not edited. `verified` keeps naming the last whole review.
- 703bf2a0 and cf4dcd10 keep their words. After an edit `check` names the edited document only: [E] 2 findings
  instead of [M] 30.
- `confirm` takes the kind from the state, with one token as today: not confirmed, a whole review; confirmed with a
  follow-up review open, a follow-up review; confirmed with nothing open, a whole review, as a second confirmation
  is today. Whether `--by-human` always records a whole review is a question the writer puts to the owner.

**Terms as I would write them.** `confirmed`: its words stay; "applies" now reads on the document's own content.
`record`: "the file … that holds one confirmation, the whole review of the document's own content". New,
`surroundings record`: "the file … that holds the last review of a document against its closure, the term definitions
and the items it references". `buildable`: adds "its surroundings record applies" and reads B3 on surroundings
records. `token`, `closure`, `dependency`: unchanged.

**What `status` shows.** The bundle's first line adds the count of open reviews of each kind; each listed document's
line adds `review`, `whole` or `follow-up`. `status <doc>` adds `review`, the S conditions it fails with what they
fail on (99c5f7dc), and `changes` (3.2).

**The confirmer's procedure** (confirmer.md:9-19).

1. `status`: the open reviews and their kind. Whole reviews first: a correction made during one opens again the
   follow-up reviews that bound the corrected document. In a cycle there is no "dependencies first".
2. `status <doc>`: the token, the kind, `changes` and the flags.
3. The review of that kind, as above.
4. `confirm`; the three lines are written only after a whole review.

**The writer's procedure** (writer.md:21-26) and the use case "Change a confirmed document" (change-impact.md:36-52):
`status: draft` only in the documents whose own content changed; step 6 runs Confirm a document for each draft and
for each document with an open follow-up review.

**Strongest case for.** The bytes of what did not change are proven equal and a recorded review attested them; none
of the four findings is given up; `verified` says exactly what was done and by whom; a person's confirmation is no
longer erased by an edit elsewhere; and the whole reviews it replaces are, on the evidence, 15 records written within
34 seconds by one actor [M r1].

**Strongest case against** (Codex). "No proof or measured reviewer quality establishes equivalence for unrestricted
prose today." A rule such as "no uncovered case" can make an unchanged passage wrong when behaviour is added
elsewhere; the present reviewer does not read the sources again; no single actor answers for the whole. His order:
design 1 now, this after a trial and the owner's decision.

**My answer.** The follow-up review is where an unchanged passage made wrong by an addition elsewhere is looked for,
in every document, with the addition named. Whether reviewers find it there as often as in a whole review is what
part 7 measures. I would write the documents after it.

### 3.6 Part 5: the closure stays whole, and each document's own review binds it (D2)

Rule: S2 as stated. Every document of the closure, as it now reads, in the document's own surroundings record. No
document is covered through another's record, and none is left to its marks.

| Option | Who | Per Statement edit | Strongest case for | Strongest case against |
|---|---|---|---|---|
| Its own follow-up review | Codex, as whole reviews; Carbon's Package 1; I, now | 1 whole, 14 follow-up | every record binds the whole current state, so no combination of branches gives a clean bundle nobody saw (2.3); the rule reads one document's files; each judgment stays with the document it is about; nothing is lost | 14 confirmations for one word; two branches conflict in all 15 surroundings records, and after a merge up to 15 follow-up reviews are made again, [E] 13 of them against bytes the other branch already reviewed |
| Covered by the changed document's confirmation (my r1 A, in the exact form of 2.3) | nobody now | 1 whole, 2 / 4.2 follow-up | one review and one record per change; composes across branches [M r1: 6 conflicted files and 16 confirmations, against 30 and 45] | the dependents' direction moves to one reviewer; the second search for a contradiction goes; exactness needs two rules that read other documents' records |
| Marked relations only (Carbon's Package 2) | Carbon | 2 / 3.5 documents in all | the fewest reviews; one model for documents and code | "First agents": install.md is never reviewed against the changed decision; format v17 |

### 3.7 Part 6: records and versions (separate numbers: all three; two files and the switch: mine, not yet seen by the others)

- **Two files per document.** The record, `.emberdeck/record/<path>.json`: path, own fingerprint, actor, time, and
  the numbers `schema`, `binding` (how content is fingerprinted) and `norm` (which format and confirmation norm the
  review followed). The surroundings record, in a directory of its own: the closure's fingerprints, each term
  definition's fingerprint, each reference's context and item fingerprint, actor, time, and `schema`, `binding` and
  `context` (how an item context is computed).
- **Merges.** [E] Two branches conflict in a record only when both reviewed the same document's own content, so the
  reason of 6a11b3e4, "a merge conflict touches one document", holds again for the record. They conflict in every
  surroundings record; either side may be taken for each, and the follow-up reviews then name the other branch's
  change. Carbon's form, one file with two actor and time pairs, is the alternative; it conflicts as a whole.
- **Each number ends only what the file that holds it attests.** `context` changes: the surroundings records and the
  code records, and no whole review. `norm` changes: whole reviews, which is inherent, and `status` names that
  reason. `schema` alone: the files are read, and written in the new form at the next review.
- **Never a recomputed baseline** labelled as the earlier review (Codex).
- **The switch to this design** changes `schema` and the term fingerprint. Two ways, for the owner: 15 whole reviews
  once, as 2a51ef9c says; or read schema 2 once, keeping the previous term fingerprint in the binary to verify each
  old record against the current content before its content is carried into the two files. [E] The code records are
  touched in neither, since the item context does not change.
- Changes: trust.md 2a51ef9c, 6a11b3e4, the term `record`; change-impact.md 28bbbee1; confirmation.md 7f401cac,
  74ad1f2b.

### 3.8 What is guaranteed, before and after

For a document D with `"buildable":true`:

| | Today | Joint design |
|---|---|---|
| D's own content | one whole review, by `verified.by` at `verified.at`, was given exactly these bytes | the same |
| D against every document of its closure and every term definition, as they now read | that same review was given exactly those bytes | one review of D was given exactly those bytes: the whole review, or a later follow-up review named in the surroundings record |
| D against the context of each item it references | not bound: D can be buildable with a flag | bound |
| Every document D or a term definition links to | buildable | the same |

Named differences, for the owner:

- L1. Content that did not change is not read again when something around it changes. Today it nominally is, in 14
  documents for every word.
- L2. A document's state rests on two events that may have different actors and times. `verified` names the first;
  the second is in the surroundings record and in `status`.
- L3. Sources are read at whole reviews. Today each re-confirmation nominally reads them again. What the norm
  attests about sources is unchanged: "Not attested: … that sources still say the same later" [R
  src/instructions/norm/confirmation.md:20].
- L4. An OKF reader sees `verified` on a document that waits for a follow-up review. v15 accepts the same for a
  confirmed document that is not buildable [R research/2026-11-08-trust-approval/proposal-v15.md:237-238].
- L5. The term loss of 3.3.
- Stricter than today: part 3; and a `human:` confirmation stands until the document itself changes.

### 3.9 Effect on the measured numbers

Per one-word Statement edit, 263 edits. Left [M]. Right: by the rules above from the measured flags; [E] where marked.

| | Today | Joint design |
|---|---|---|
| Confirmations ended | 15 | 1 |
| Whole reviews | 15 | 1 |
| Follow-up reviews | 0 | 14: with a flag, median 2 and mean 4.2 of them; the others with the changed parts named and no flag |
| Documents not buildable until the reviews are recorded | 15 | 15 |
| `check` findings after the edit | 30 | 2 [E] |
| Documents edited for their fields | 15, twice | 1, twice |
| Readings of one document against another | 210 | 28 |
| Bytes read if every review reads its scope once [E] | 5.06 MB | about 0.7 MB: the bundle for the whole review, and each other document once more |
| Files re-opened for code review | 8 / 11.9 | the same |

A term definition edit: 1 whole review and 14 follow-up reviews that name the definition, instead of 15 whole
reviews. Two merged one-word branches: today 30 conflicted files and 45 whole reviews [M r1]; then [E] 15 conflicted
surroundings records, 2 whole reviews and up to 43 follow-up reviews. What this design keeps of the cost is the last
15 of those, and the 14 per edit.

### 3.10 Part 7: a trial before the documents are written (all three ask for one)

- Copies of the bundle, each with one seeded change, the expected findings fixed beforehand by someone who runs no
  arm (Codex): the "First agents" contradiction; a change that makes a referencing item wrong; a new exception that
  needs an exclusion elsewhere (rule 8a, step 3 of PR #26); the removal of two resolved bullets (step 4); a
  definition changed under an unmarked use in a Purpose; an issue added from outside the closure; harmless controls.
- Arms: today's instructions with one confirmer per document; today's instructions with one confirmer for all 15
  (Codex's design 1); a whole review and follow-up reviews with the change named by hand (this design).
- Measures: seeded defects found, false alarms, bytes read, confirmations.
- Rule for adoption, Codex's, which I sign: "A missed formerly covered contradiction rules out a strict-equivalence
  claim."
- It is also the check that the Open issue of instructions.md:311 says was not run.

### 3.11 Part 8: Open issues and to-dos

| Item | With this change? | Agreement |
|---|---|---|
| confirmation.md:296, `status` names documents and not what changed | closed by part 1 | all three |
| trust.md:171, the reason against binding incoming linkers does not hold in a cycle | rewritten to what remains: in such a bundle every change opens a follow-up review of every document, and two branches repeat them after a merge | all three treat it as this topic; the wording is mine |
| instructions.md:311, not run: whether a confirmer reads and checks | run as part 7 | all three |
| To-do: Neon and Carbon as writers on one change | this change's documents are that change; each model can also run part 7's arms as confirmer | Carbon and I; Codex does not say |
| To-do: review as a feature | after; a second reviewer of a change belongs there. M4 keeps one event | all three keep it separate |
| project.md:162 and :180; to-do: nothing checks a document's text against the code | Carbon: with a format v17. I: not now; the `norm` number of part 6 is what lets a later rule ask for whole reviews on purpose | disputed, minor |
| enforcement.md:542, line endings | separate; with part 4 a converted file ends one confirmation, not 15 | all three |
| code-review.md:192, a file and a directory at one record path | separate; the surroundings records get a directory of their own and the part lists hexadecimal names, so they add no new kind of collision | mine |
| The other Open issues and to-dos | no | all three |

### 3.12 What changes

- Documents: trust.md (the terms of 3.5; 6cc2f9db Statement and Consequences; 2a51ef9c; 6a11b3e4; the Open issue);
  trust-conditions.md (4313997c, 27b5134e, 00491ded, new requirements for S1 to S4, the use case); confirmation.md
  (a2cfcf1b, 99c5f7dc, f849631c, 7f401cac, 25cfc8a3, 74ad1f2b, the use case, the Open issue); change-impact.md (the
  use case, 0af42338, 1f2949e8, 28bbbee1); delivery/instructions.md (f7d20c73, d6bad2e4).
- Printed texts: norm/confirmation.md, confirmer.md, writer.md.
- Code: src/trust.rs, src/trust/record.rs, src/trust/terms.rs, src/context.rs, src/lib.rs, src/storage.rs.
- 6cc2f9db as I would write its Statement: "A review covers a whole document, every document of its closure and the
  bundle's term definitions. A change to the document's own content, other than its `status` and `verified`, ends
  its confirmation; a change to the rest ends its buildability until a follow-up review of that change is recorded."

## 4. What only the owner can decide

| # | Choice | Options | My recommendation |
|---|---|---|---|
| 1 | D1. May a whole review stand, with its actor and time, while later reviews of what changed around the document are recorded beside it? | (a) Yes: part 4, with L1 to L4. (b) No: every change is a whole review of every document again, made once for the group (Codex's design 1), with parts 1 to 3 and 6 | (a), written after the trial shows no seeded defect missed |
| 2 | D2. What makes an unchanged document buildable again? | (a) its own follow-up review; (b) the changed document's confirmation, in the exact form of 2.3; (c) marked relations only | (a) |
| 3 | Term definitions | (a) part 2, C6 kept; (b) only term links bind (C6 dropped; needs term links in every Purpose and use case); (c) as today | (a) |
| 4 | The switch, and 2a51ef9c | (a) 15 whole reviews once; (b) read schema 2 once, verified with the previous term fingerprint | (a) if no bundle outside this repository holds records, which is 2a51ef9c's own reason; they can be an arm of the trial. From then on the numbers of part 6 apply |
| 5 | The files | (a) a record and a surroundings record per document (changes the Statement of 6a11b3e4, keeps its reason); (b) one file with two events | (a) |
| 6 | Evidence of what changed | (a) part fingerprints per document version; (b) old text kept in the bundle; (c) old bytes offered from outside and verified | (a); (c) later if wanted |
| 7 | The trial | before the documents are written; after; none | before |
| 8 | Carbon's questions on the item context: bare links and an anchor for use cases (E1), the depth of flags (E2), Alternatives (E3), term links in Purpose and use cases | in this change; in a meeting of their own after it; not at all | after it, with Carbon's measurements as the input |

## 5. How the numbers were made

Directory `/tmp/claude-1000/s/190232912855/scratchpad/edit-cost/meeting/fable-work/`.

- `measure2.ts` and `m2-flags.json`: 361 edits with the unpatched binary in the copy `v-r2` (263 Statements, 32 term
  definitions, 25 bullets edited, 25 bullets deleted, 15 Purposes, the declaration); for each, `status` for the
  bundle and `status <doc>` for every flagged document. The copy ends at 15 / 15 / 15 and 66 / 66.
- The unlinked draft, the 30 findings and the three deletions of a sole bullet with its heading: the same copy,
  restored after each.
- `v-a2b8fe5`: `git archive a2b8fe5`, read by the 0.5.1 binary.
- `v-cycle`: the three-branch state, built with the round 1 prototype (`emberdeck-exp`, `ED_EXP=either,termstext`).
  Each of the three records was written in a state that holds two of the three edits; then the three edits and the
  three records were put together. The well-founded rule is evaluated by a script over those 15 records and the
  current fingerprints, not by the binary.
- Graph figures: my extraction of 1,314 links, as in round 1 (676 term links, 594 item references, 44 bare links).
- Round 1 files, unchanged: `m-base.json`, `m-kinds.json`, `m-direct-termstext.json`,
  `m-direct-termstext-noterm.json`, `merge.ts`.

Not re-measured: Carbon's binaries V2b, V5a and V5b; Codex's "narrower walk" rows and his compressed size.
