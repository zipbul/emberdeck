# Round 3 — Fable (claude-fable-5-2)

Marks: [M] measured, in this round unless a round is named; [R] read, with file and line; [E] estimate. State:
main at 114b863, emberdeck 0.5.1. Read for this round: r2-carbon.md in full, codex-position.md, r3-brief.md and
brief.md, and the round 1 reports again to check quotations. Not read: any round 3 file of another participant.
My copy of the repository is unchanged (`git status` empty). Section 6 lists what I correct in my own round 2
report.

## 0. Where I stand

- **With Carbon** the shape is common ground: the closure stays whole; a confirmation is the whole review of a
  document's own content; a change around a confirmed document ends its buildability until a review of that change
  against the document is recorded (Carbon: Delta review; here: follow-up review); `status` and `verified` follow the
  own content; a flag ends buildability and the token binds what the flags read; `status` names the parts that
  changed; a blind trial comes first. Section 1 holds what is left between us; measurement decides its first three
  points.
- **With Codex** one question is left, D1: may a whole review stand while later reviews are recorded beside it. Of
  its eight conditions five are met and three in part (section 2).
- **What I change in my own design** after this round's measurements:
  1. Records. Today's record stays exactly as it is, and a second record holds the follow-up review. My round 2 form
     lost the baseline of every follow-up review after a merge [M 1.2]; the new one loses nothing however the merge
     is resolved, and the switch to it forces no review (Q4).
  2. The follow-up duty takes Codex's words: a statement a change bears on is judged again in full. Without them
     neither Carbon's design nor mine catches a contradiction of three statements after a merge (1.3).
  3. The narrower term fingerprint leaves the core: with a follow-up review per document it changes no count in this
     bundle, and it is the one part that would force a switch (1.7).
  4. Part names alone do not show what a removed or changed part said. On that I move toward Codex and Carbon; a
     variant arm of the trial decides whether the tool must show old text (1.2, section 4).
  5. Order: a first step that changes no guarantee, the trial, the owner's answer to D1, the second step (Q5).
- **The facilitator's questions, in one line each.** Q1: no design lowers the number of judgments without losing
  what O1 protects; the 15 stay, and 14 of them become small. Q2: the same two reviews have the
  duty under both rules; what differs is what the reviewer is told and how often the statement is looked at again.
  Q3: yes; at rounds 3 and 4 the practice was a follow-up review recorded as a whole one. Q4: nothing is forced, for
  documents or files, if the existing record is left unchanged. Q5: `status` names what changed.

## 1. Carbon's round 2, where I disagree

Agreed without remark: 1.1 and 1.2 (the six numbers and the reproductions, the same as my round 2); the directional
pair; F1 to F3 against my idea A, which I withdrew; own-content `status` and `verified` (2A); C6 kept with direct term
flags; a flag ends buildability; the token; the shared-snapshot procedure; the duties of a Delta review as far as
they go; the four kinds of version number in principle; `--by-human` records a whole review; the bundling table
(3.7). CE1 is wider than Carbon states: [M] 34 items in five documents name Codex (delivery.md 16, enforcement.md 7,
install.md 6, instructions.md 4, trust.md 1) and no item references de1a6a06 "First agents".

### 1.1 One record file with two events (r2-carbon.md:111, :116)

Carbon: one `record/<path>.json` "holding both the document's **own review event** … and its **closure review
event**"; a Delta review rewrites the second and keeps the first.

[M] Scratch git repositories with the 15 document paths, every document reviewed at the base. Branch a edits and
reviews delivery/delivery.md, branch b trust/confirmation.md; every review is recorded on its branch; b is merged
into a.

| Record layout | Conflicted files | Every conflict resolved with one side | Resolved by "the side whose `own` equals the merged document" |
|---|---|---|---|
| Today | 30: 15 documents, 15 records | 15 whole reviews | the same |
| One file, two events (Carbon) | 15 records | 14 follow-up reviews; 1 document needs its whole review again, and that review's event is gone from its record | 15 follow-up reviews |
| Record of the own content, and a surroundings record written by every review (mine, round 2) | 15 surroundings records | 15 follow-up reviews, 1 of them without a baseline | 15 follow-up reviews |
| Record as today, and a follow-up record written only by a follow-up review (mine, now) | 13 follow-up records | 15 follow-up reviews, each with its baseline; the same for either side | the same |

- Carbon's file is sound only with a way of resolving that nothing enforces. Resolved otherwise, a merge erases a
  whole review that was made, a `human:` one included.
- My round 2 sentence "either side may be taken for each" was wrong for the document the other branch edited.
- In the form I sign now the record is written by whole reviews only. Two branches conflict in it only when both
  edited the same document, which is the reason 6a11b3e4 gives: "a merge conflict touches one document" [R
  docs/trust/trust.md:120-121]. Its Statement keeps its words, "Each confirmation is one file per document".
- A follow-up review does not rewrite the record, so the record keeps what the whole review saw. That is what 1.2
  rests on, and it lets `status` show how far a document's surroundings have moved since its whole review.

### 1.2 Where the baseline of `changes` lives (r2-carbon.md:157, Choice 4A)

Carbon: the parts of D in D's record; for the documents of the closure a "Local/Gitignored
`.emberdeck/snapshots/<own-fp>` Text & Part Cache with Fallback", "garbage-collecting any `<own-fingerprint>` no
longer referenced by `own` or `closure` of any `.emberdeck/record/*.json`".

- A local cache is absent on a fresh clone, in CI and in another worktree. [E] That is where the other reviewers of
  a change work: each participant of this meeting works in a worktree of its own. The follow-up review then reads
  the whole changed document.
- Removal by reference loses the baseline in a merge: each branch removes the list of the version it replaced, and
  the other branch's records still name it. [M] The same two branches, part lists tracked by document version and
  removed when no record names them ([E] a local cache follows whichever branch was confirmed last):

| Record layout | Follow-up reviews after the merge that can be told the changed parts |
|---|---|
| One file, two events | 0 of 14 or 15, under every resolution |
| Record of the own content and a surroundings record (mine, round 2) | 0 of 15 |
| Record as today and a follow-up record (mine, now) | 15 of 15 under every resolution, also after three edits on one branch |

- In the last form the whole reviews' records keep naming the versions they saw, so those lists stay. [E] The lists
  kept are bounded by the versions that 15 records and 15 follow-up records name, not by the history. [M] The 15
  current lists hold 502 parts in 74,118 bytes.
- **Old text.** A part list names a changed item by its ID and title and says nothing of what it said before; of a
  removed Open issues bullet it knows the fingerprint only. [M] For seed s8 the prototype prints "removed: issue
  123ebc00" and nothing more; for the control c1, a paragraph wrapped again, it names decision 6cc2f9db as changed
  and cannot say that the words are the same. So part names point the reviewer; they do not show the change. My
  round 2 choice 6 said less than this. I keep the lists tracked and keep old text out of the bundle (77cd4c68: "What
  no longer holds is deleted" [R docs/trust/trust.md:135]), the reviewer reading it from the repository's history;
  Carbon's 4B, tracked text, is the alternative, and the trial compares the two (arm C+).
- Adopted from Carbon: a list keeps for an Open issues bullet the items after its `Affects:`, so a removed bullet is
  named by what it concerned.

### 1.3 "`100%` preservation" and the contradiction of three statements (r2-carbon.md:131, :174, :177, :215)

Carbon: the signed rule gives "`100%` preservation of `6cc2f9db`'s semantic guarantee" and catches "3-way post-merge
contradictions (`Counterexample F1`)".

- [M] After the merge of 1.1, in every layout each follow-up review is told one branch's change, never both: the
  other change was reviewed on its own branch, by a reviewer who saw the first branch's document as it was before.
- Take C0 "exactly one of X and Y is enabled", A1 "X is enabled", B1 "Y is enabled". Each pair is consistent; the
  three are not. C's follow-up review is told B1. Carbon's duty compares the change "against **the whole of
  `<doc>`**" (:177), and :174 carries forward "consistency with every unchanged part of its closure and terms". A1
  is unchanged for this review, so C passes. My round 2 wording ("every statement of the document still holds
  against it") passes it too.
- The wording that catches it is Codex's, and I ask Carbon to sign it: "a changed side must be compared with all
  relevant counterparts, unchanged ones included". A statement of the document that a named change bears on is
  judged again in full, against everything it rests on as it now reads. C's reviewer, judging "exactly one of X and
  Y" again, then reads what the closure says of X. What is carried forward is only the statements no named change
  bears on.
- With it, for three statements of which two changed on different branches, some follow-up review has the duty in
  each case: the one told a change that bears on a statement of its own document. Whether reviewers do it is seed
  s9 of the trial.

### 1.4 E1 now, "with zero guarantee loss" (r2-carbon.md:138, :238)

Carbon: for a link that names a document and no item, "include every item and use case of `path`", "removing
`graph.own(path)`", "with zero guarantee loss (`norm/code-review.md:21`)".

- [R] The present behaviour is the norm, not a leak: "A link other than a term link to another concept document that
  names no item of it reaches every item of that document and adds that document's fingerprint, as a record of the
  document binds it, not its closure" (src/instructions/norm/code-review.md:11-13), recorded on 2026-12-04
  (docs/code-linkage/code-review.md:89-90; docs/log.md). Line 21 leaves out "other Purpose prose", that of documents
  not linked so.
- [R] The eight links, by what the sentence around each names: three a use case (instructions.md:212, :224, :247),
  two the Open issues of project.md (instructions.md:197, :214), three a whole feature (delivery.md:323, :362;
  install.md:187). Carbon's "every item and use case" drops what five of the eight name.
- So E1 changes a recorded decision and has a loss to name. [M r2] What it would save is 4 to 8 files and 33 to 76
  flags on a Purpose edit of six documents. I keep it for the meeting on the item context after this change, with
  an anchor for use cases as its first question.

### 1.5 An upgrade of the context computation alone (r2-carbon.md:193)

Carbon: where "matching `own` + `closure` + `terms` digests" prove the bytes unchanged, "`references` is
deterministically recomputed under the new `context_algorithm` with `0` flags".

Two cases where that is not sound:

- A flag whose cause lies outside own content, closure and terms. [M r2] A draft that no document links, naming an
  item after `Affects:`, flags 6 documents whose three digests all match. The recomputation clears the flag.
- A context that gains content under the new computation. The new baseline then holds content no review saw,
  labelled as reviewed. Codex: "Never regenerate a baseline from possibly edited current text and label it as the
  earlier review".

What I can sign: recompute only when the record raises no flag under the previous computation, which the binary then
keeps for one version, and only for a reference whose context gains nothing; every other reference is flagged.

### 1.6 The verified migration (r2-carbon.md:194, Choice 5A)

Carbon: "Keep the prior version's binding verifier for one release". It is sound, since the bytes are proven to be
the reviewed ones. It re-opens 2a51ef9c, whose Alternatives hold "Reading both schemas, an earlier record applying
without its flags' baseline, rejected" [R docs/trust/trust.md:110-114]. The form of 1.1 does not need it: the
existing record is not changed at all (Q4).

### 1.7 The narrower term fingerprint, now (r2-carbon.md:120-123, Choice 3A; my own round 2 part 2)

I keep C6, the naming of the changed definitions in `status` (from the part lists) and the flag on a part that links
a changed definition. I now leave the narrower fingerprint of 00491ded for later:

- [M r1, and Codex] the closure alone is one component of 15, without term links. Once every document has its own
  follow-up review, the narrower fingerprint changes no count in this bundle.
- It is the one part that changes a stored fingerprint, so it alone brings a switch.
- It has a named loss (my round 2, 3.3).
- With follow-up reviews, what the wide fingerprint costs is a follow-up review that names no changed definition.

### 1.8 `--full`, and several paths in one `confirm` (r2-carbon.md:116, :169)

- `--by-human` records a whole review: agreed.
- `--full`: not needed. A reviewer who wants a whole review where a follow-up review is open writes `status: draft`;
  M1 then fails and the review is whole, as today. 73a97e8c asks for "only a needed function" [R
  docs/delivery/delivery.md:414-415].
- Several paths: no. Each document keeps its own verdict and token (Codex: "Start with per-document recording"), and
  381df6c4 keeps trust to three commands [R docs/trust/trust.md:142].

### 1.9 Smaller points

- Flag states (:141-143). Carbon gives `changed` a narrower meaning and adds `context`. [M] 0.5.1 prints `changed`
  for both: 144 flags on seed s2, 3 of them on the changed item itself. A new key beside `state` leaves old readers
  right. The writer's choice.
- `issue:<0-based index …>` (:155). An index renumbers every bullet after a removed one; each would show as
  changed. A bullet is known by its fingerprint (Codex: "A line number locates a bullet only within one version").
- The parts must cover every byte. Mine add a skeleton part: the document with every other part replaced by its
  name, so a heading, a stray line or a part moved to another section shows as a change. [M] On seed s8 it is the
  skeleton that reports the removed heading.
- `Terms.linked` (:122): [E] no observable effect, since B2 is recursive.

## 2. Codex's eight conditions

| # | Condition | Met? | Why, and Codex's strongest case |
|---|---|---|---|
| 1 | "The promise is literal and was chosen … Re-opening all 15 is inherent to that promise; the repeated reading is not." | In part | Met: every change re-opens all 15, and each becomes buildable only by its own review. In A → B → C, A's own follow-up review is told C's change; B's review never covers A. Not met: "as read at confirmation" by one actor at one time, since a buildable document rests on a whole review and a later follow-up review. Codex's case: 6cc2f9db puts strictness first by the owner's word [R docs/trust/trust.md:64], a review made of two acts is another promise, and nothing measured shows that a follow-up review finds what a whole review finds. That is D1: the owner's, after the trial. |
| 2 | "108 directed edges, one strongly connected component of 15, even without term links … Both must be addressed for any count to fall." | Met | The facts are agreed [M r1]. The design does not claim that the 15 fall: whole reviews fall from 15 to the documents whose own content changed. With a follow-up review per document the term fingerprint need not be narrowed (1.7), which is Codex's own position on C4 and C6. |
| 3 | "An empty flag list proves nothing … A digest proves bytes differ, not that a change is harmless." | Met | No document is left to its flags: every document whose closure holds the change has a follow-up review with the change named, flagged or not. [M] Seed s1, a contradiction, raises 0 flags. Seed s2 raises 144, 3 of them on the changed item, and at least 3 parts outside the edited document restate the option without a flag. The controls c1 to c3 change no meaning and raise 105, 204 and 144 flags. |
| 4 | Design 1: keep 6cc2f9db, A1/A2, M1-M4, B0-B3; exact differences without Git; one group on one shared snapshot | In part | Met: which parts changed, were added or removed, verified against fingerprints that records name, with the whole document as fallback and no use of Git; the shared snapshot as the procedure. Not met: old text is not shown by the tool (1.2); A2 and 6cc2f9db do not keep their words (D1). Codex's case: design 1 changes no promise and is no narrower review, so its own condition 7 asks no trial of it. Step 1 of Q5 is that part of design 1. Stopping there keeps [M] 30 field edits and 30 findings per edit, 30 conflicted files and 45 whole reviews for two merged branches, a person's confirmation erased by any edit elsewhere, and records that state a whole review where the change and the flags were reviewed (Q3). |
| 5 | Design 2 only if the owner accepts a composite, "says so in what verified.by/at mean", "only after a side-by-side trial", with a fresh judgment or "a former one with identical complete inputs, norm and scope" | Met, on the owner's D1 | `verified` names the whole review of the document's own content; the follow-up review's actor and time are in its record and in `status`. The trial comes before step 2. The duty of 5.2 is written in Codex's words, and a follow-up review continues only a whole review made under the same norm. |
| 6 | "a document with a local review alone must never look buildable" | In part | Met wherever the tool is asked: `status` shows `"confirmed":true,"buildable":false` and the open review; `check --strict` and the Stop hook report it as any document that is not buildable; `confirm <file>` refuses its files. Not met for a reader of the frontmatter alone, who sees `verified`. v15 accepted that for a confirmed document whose dependency is not buildable [R research/2026-11-08-trust-approval/proposal-v15.md:237-238]; here it is the state of 14 documents after every edit, which is new. Codex's case: an OKF reader without the tool. Owner's choice 2. |
| 7 | A blind trial before any narrower review; "One missed contradiction that the full review catches rules out a claim of equivalence." | Met | Section 4; every seed the condition lists is there. I sign the rule and ask one thing of it: runs are repeated, because a single run of the full review misses things too. |
| 8 | Bundling | Met | With this change: the Open issues of trust.md and confirmation.md; instructions.md:311 as the trial; line endings in the tests of the part lists. Separate: `research/`, a document's text against the code, review as a feature. |

## 3. The facilitator's questions

### Q1. Can the number of reviews fall without losing what O1 protects?

**No.** A review act stands for one judgment: this document still holds against what changed. It is owed by every
document whose closure holds the changed text, which is all 15 here, by the links alone [M r1]. Each design that
lowers the number takes that judgment away from some document, and with it the one place where a dependence without
a mark is looked for:

| Lowers the number by | Reviews per Statement edit, median / mean | What is lost |
|---|---|---|
| Marked relations only (Carbon round 1; nobody now) | 2 / 3.5 [M Carbon] | every dependence that carries no mark. [M] Seed s1: 34 items in five documents name an agent that "First agents" admits, none references that decision, 0 flags |
| The changed document's review covers the others (my round 1 idea A; withdrawn) | 3 / 5.2 [M r2] | each dependent's own look, and after a merge no review saw the combination (Carbon's F1 to F3) |
| The changed document's reviewer attests that an edit changes no meaning; the others keep their state | 1, for such edits | 14 judgments, each by a document's own reviewer, become one by another document's reviewer, and a wrong one passes into 14 documents with no trace. Not proposed. [M] The case is real: the control c1, one paragraph wrapped again, costs today 15 whole reviews, 105 flags and 29 files |

What falls without taking a judgment away:

- the size of each review: 1 whole review and 14 follow-up reviews of the named parts;
- how often: once per set of changes, since all open reviews are made on one snapshot and recorded after the
  corrections, not once per correction;
- the sessions: one reviewer may make the 15 judgments on one reading (arm C′ measures at what price);
- the files rewritten, the findings and the merge conflicts.

What the number costs, per one-word Statement edit (263 edits):

| | Today | Joint design |
|---|---|---|
| Reviews | 15 whole | 1 whole, 14 follow-up |
| Bytes read if each review reads its scope once [E, from measured sizes] | 5,073,015 | median 662,438, 7.7 times less; 338,201 with one reviewer for the set |
| Item against item, as a model of the judging [E] | 69,169 | mean 6,313, 11 times less |
| Commands | 15 `status <doc>`, 15 `confirm` | the same |
| Documents edited for their fields | 15, twice | 1, twice |
| `check` findings after the edit | 30 [M] | 2 [E] |
| Documents not buildable until the reviews are recorded | 15 | 15 |
| Two merged one-word branches | 30 conflicted files, 45 whole reviews [M r1] | 13 conflicted follow-up records [M]; 2 whole and 43 follow-up reviews |

Over the history [M]: 14 commits of main rewrite all 15 documents each, 210 rewrites; 97 of them change or add
content and 113 change only `status` and `verified`. Per commit the content changes in a median of 4 documents (mean
6.9): that many whole reviews would have been needed in place of 15, and the rest follow-up reviews.

A separate question, not answered here: whether a change of bytes that Markdown reads the same, such as a paragraph
wrapped again, should change a fingerprint at all. It belongs with the line-endings issue (enforcement.md:542).

### Q2. Y changes; X is unchanged and now wrong because of Y; D rests on X's statement

What a review covers is the same under both rules [R src/instructions/norm/confirmation.md:3-5, :14-15]: a document
against what it depends on, with no item of a dependency contradicted; "it does not cover the documents that depend
on it". So:

| | Today | Joint design |
|---|---|---|
| Who has the duty | X's review: X against Y. Y's review as well, if Y depends on X: Y's new statement contradicts X's. In this bundle every document depends on every other | the same two reviews |
| D's review | covers D against X and Y. It has no duty to check X against Y. It catches the fault only if D's own text states what Y changed | the same |
| What X's reviewer is told | the path of the changed document and "the term definitions" [M: the same line for all 15 documents on every seed]; a flag on X's statement if it references Y | the changed part of Y, by kind, ID and title [M prototype]; the same flag |
| What D's reviewer is told | the same line; a flag if D references X's statement and that references Y | the changed part of Y; the same flag |
| When | before any of the three is confirmed again | X and D are not buildable until their follow-up reviews are recorded |
| X's reviewer misses it | X is confirmed with a wrong statement; nothing records it | X is buildable with a wrong statement; nothing records it |
| Who looks again | every later edit anywhere opens X's whole review again | Y's whole review in the same cycle; D's follow-up review if D's text states it; later X's next whole review, and any follow-up review whose change bears on that statement. Not every later edit |
| Once X is corrected | X: whole review. D: whole review | X: whole review. D: follow-up review that names X's corrected statement |

- The last but one row is the real difference, and it is L1 of 5.3: today a fault missed once is, by the promise,
  looked for again at every edit; in the joint design it is not.
- Outside both rules: if X reaches Y neither through links nor through a term definition, nothing re-opens X.
- [M] The marked chain, seed s2 (Y = delivery.md 73a97e8c, the merge check's option renamed; X = enforcement.md
  e0f404e0; D = validation.md f175cf47): 144 flags in 12 documents and 32 files. X is flagged twice and D once, D
  through an item whose text did not change. 13 parts in four documents restate the option; at least three outside
  Y carry no flag (enforcement.md's Purpose and 825d1e41, validation.md's definition of `finding`). X's follow-up
  review reads enforcement.md and the changed item, 46,344 bytes, against 338,201 for its whole review.
- [M] The unmarked chain, seed s1 (Y = delivery.md de1a6a06 without Codex; X = enforcement.md b942637f, which writes
  Codex's prompt rule and references nothing of Y; D = trust.md c6a8b8fa, which references X): 0 flags, 0 files.
  Today no reviewer is told anything but the path of a document of 52,953 bytes.
- Both chains are seeds of the trial; s9 adds the case in which no whole review saw the combination.

### Q3. Practice against promise

**Yes, it changes which design is stricter in fact.**

| | The record states | What was done, as far as known |
|---|---|---|
| Rounds 1 and 2 of the switch | 15 whole reviews, twice | whole reviews by four agents; about 30 defects, then one gap [R brief.md] |
| Rounds 3 and 4 | a whole review of each document re-opened: 9, then 15 | what changed and the flags, on the facilitator's word [R r3-brief.md] |
| Joint design | 1 whole review; 14 follow-up reviews, each recorded as that | to be measured (arm C) |

- By the promise, today's rule is stricter by 14 whole reviews per edit.
- By what was done at rounds 3 and 4, the practice was a follow-up review with less than the joint design asks: a
  person named the change, not the tool; nothing stated the duty toward a document without a flag; and each record
  states more than was done.
- What whole reviews find when nobody narrows them is not known. [M] After two rounds of them, 34 items name an
  agent that the decision "First agents" admits, and none references that decision. Arm A of the trial measures it.
- [M] The 15 `verified.at` on main lie within 34 seconds, one actor. That is when the 15 `confirm` commands ran. It
  says nothing about the reading before them, and I withdraw the use I made of it in round 2 (3.5).

So that what is recorded is what is done:

1. The norm defines both reviews: when each is required, what the reviewer reads at the least, what it attests, and
   what a follow-up review carries forward from which whole review (5.2).
2. The tool takes the kind from the state. A reviewer cannot record the lighter one where the heavier is owed, and
   the token binds what `status` showed.
3. A follow-up review never renews `verified` or the whole review's record. It is its own record: the own
   fingerprint it was made for, what it bound, the record it continues, its actor and its time.
4. A whole review of an edited document stays whole. There is no third kind for "only what changed in the document
   itself", so `verified` keeps one meaning.
5. The confirmer's instructions print both norms. A facilitator who narrows a review below its kind makes a false
   record under either rule; no tool prevents that, and the incentive is smaller when whole reviews are owed for a
   median of 4 documents per merged change [M] and not for 15 per edit and per round.

### Q4. The switch

**In the form of section 5 the design forces no review: 0 of 15 documents, 0 of 66 files.**

| Part | What it changes in stored data | Forces |
|---|---|---|
| `status` names what changed | new files, the part lists | nothing. For the first round to name parts, `install` after the upgrade writes the lists of the documents whose records apply |
| Two reviews; the follow-up record; fields; a flag ends buildability; the token | a new file kind; conditions | nothing. Each existing record still means what it meant: a whole review of this content against this closure and these term definitions under format v16. Today all 15 apply |
| The narrower term fingerprint (1.7) | `terms` in the record | all 15 once by 2a51ef9c, or a verified migration that changes 2a51ef9c |
| Separate version numbers inside the record | the record's schema | the same; they can come with the first change that alters a stored fingerprint |
| E1 or E3 | the item contexts of some items | the files and documents whose contexts change, [E] at most the 4 to 8 files a Purpose edit re-opens today; all 66 only if the code records' constant is raised [R src/linkage/record.rs:11-12] |
| A new norm for whole reviews | nothing | all 15, always |

Can separate numbers honestly avoid any of it?

- At this switch, no: the records on main carry one schema and one algorithm number, and adding numbers is itself a
  change of the record. What avoids the switch is leaving the record alone.
- Later, yes, within limits. A review may be carried across a change of computation when three things hold: the norm
  is the same; what is bound is the same or narrower; and the old record still applies under the old computation,
  which proves the bytes are the reviewed ones. It may never be carried when the norm adds a duty or the new binding
  holds content the review did not have. The 0.5.0 switch was of that kind: new review rules (term links, rule 14),
  under which the reviews found about 30 defects [R brief.md]. Those reviews were the point.
- One round is worth choosing though nothing forces it: 15 whole reviews under the norm that defines the two kinds,
  run as arm A on the unseeded bundle. The joint design leans on a standing whole review far more than today's rule
  does, and the records on main were written at round 4 (Q3). Owner's choice 4.

### Q5. The smallest first step, and what the full design adds

**Step 1: `status` names what changed.** Part lists; `changes` in `status <doc>` (own, closure, terms); on each flag
whether the referenced item itself changed; and in the confirmer's procedure the shared snapshot in place of
"dependencies first", which has no meaning in a cycle.

- It changes no guarantee, no condition and no record. All three sign it. It closes confirmation.md:296.
- It is what the full design needs anyway, and what arm C of the trial runs on.
- What it gives: the reviewer knows where to look, and one reviewer can read the bundle once for the set.
- What it does not give: the 15 reviews stay whole reviews by the promise, with [M] 30 field edits, 30 findings, 15
  records, 30 conflicted files per pair of branches, and a person's confirmation erased by any edit.
- Its risk, to say plainly: it hands every reviewer the exact change while the record still says "whole". That is
  the practice of rounds 3 and 4, made easy.

**The full design over step 1:**

| | Step 1 | Full design |
|---|---|---|
| What the record of an unchanged document states | a whole review | a follow-up review, with a defined duty |
| Whole reviews per one-word edit | 15 | 1 |
| Documents edited for their fields | 15, twice | 1, twice |
| `check` findings after an edit | 30 | 2 [E] |
| Two merged branches | 30 conflicted files, 45 whole reviews | 13 conflicted follow-up records, 2 whole and 43 follow-up reviews |
| A `human:` confirmation | ends at any edit anywhere | stands until the document itself changes |
| A flag from outside the closure | information | ends buildability |

Order: step 1; the trial; the owner's answer to D1; step 2.

## 4. The trial

### 4.1 What it decides

- D1: does a follow-up review find what a whole review finds (C against A).
- Whether design 1's shared reading and named change lose anything (B against A).
- Whether part names are enough or the reviewer needs old text (C+ against C).
- What one reviewer for the whole set loses (C′ against C).
- What a whole review reads when nobody narrows it (arm A's transcripts), which is the Open issue of
  instructions.md:311 and the measure behind Q3.
- The price of L3, sources read at whole reviews only (seed s6).

It needs no change to the product: the candidate's `status` output is printed by a script.

### 4.2 Base

- main at 114b863 with the 0.5.1 binary: 15 of 15 documents buildable, 66 of 66 files reviewed.
- Each session works in a fresh copy that is a git repository with the base as its one commit and the seed as an
  uncommitted change, so every arm can read the history as in real use.
- A source at `https://github.com/zipbul/emberdeck/blob/main/<path>` is read as `<path>` of the copy.
- The seeds are written as patches (full paths in section 7). [M] Each applies exactly once, and on each `check`
  prints only the 15 `trust-status` and 15 `trust-verified` findings, so no mechanical finding gives a seed away.

### 4.3 Seeded changes

Today's tool on each [M]: all 15 documents not confirmed; then documents flagged / flags / files re-opened.

| Seed | The change | Kind, in Codex's list | Where the fault lies | Today's tool |
|---|---|---|---|---|
| s1 | delivery.md de1a6a06 Statement: "…to Claude Code and Codex." becomes "…to Claude Code." | an unlinked contradiction in a reachable document; Q2 without marks | unchanged documents: X = enforcement.md b942637f, D = trust.md c6a8b8fa, and the other items that name Codex | 0 / 0 / 0 |
| s2 | delivery.md 73a97e8c Statement: `--strict` becomes `--merge`, twice | a transitive A → B → C change; Q2 with marks | the changed item's own Rationale; unchanged: X = enforcement.md e0f404e0, D = validation.md f175cf47, and the other parts that restate the option | 12 / 144 / 32 |
| s3 | code-review.md bf185aa7 Statement: two of its five excluded exceptions dropped | rule 8a; the reverse of step 3 of PR #26 | the changed document | 10 / 89 / 21 |
| s4 | validation.md f175cf47 Statement: exit 3, no longer 2, when the result cannot be written | a new uncovered case | unchanged: enforcement.md e0f404e0, "2 where `emberdeck check` exits 2" | 11 / 112 / 28 |
| s5 | delivery.md, the definition of `open reviews`: "a flag," removed | a term used without a term link; [M] 28 lines use the term, 16 with a link | unchanged: enforcement.md e0f404e0 and the uses in Purposes and use cases | 15 / 338 / 66 |
| s6 | research/2026-12-08-item-context-v16/record.md:13, "9 of 261" becomes "19 of 261"; with c1, which opens the reviews | a changed source behind the same citation | unchanged: code-review.md fd03dfc0, whose Rationale cites it | 12 / 105 / 29 |
| s7 | a draft document that nothing links, with a bullet whose `Affects:` names an item | an issue added from outside the closure | the tool, not a reviewer (4.9) | [M r2] 6 documents buildable with a flag |
| s8 | confirmation.md: its one Open issues bullet and the heading removed, the issue still standing | the bullet removals of step 4, seeded | the changed document | 9 / 84 / 21 |
| s9 | two branches, merged. Branch a: s4 with every expected finding of s4 corrected. Branch b: one sentence added to code-review.md bf185aa7's Rationale, "`emberdeck check` exits 2 in the same case." | a contradiction no whole review saw (Carbon's F1) | the sentence of branch b; nothing references it | b alone: 10 / 90 / 21 |

Controls, which change no meaning:

| Control | The change | Today's tool |
|---|---|---|
| c1 | trust.md 6cc2f9db Rationale: one word moved to the next line | 12 / 105 / 29 |
| c2 | project.md 0d3504d9 Statement: "approval or check" becomes "check or approval" | 12 / 204 / 32 |
| c3 | delivery.md 73a97e8c Rationale: "poetry" becomes "Poetry" | 12 / 144 / 32 |

### 4.4 Arms

| Arm | Reviewer and instructions | What it is given |
|---|---|---|
| A, today | one fresh session per document; `emberdeck instructions confirmer` of 0.5.1 as printed | nothing more |
| B, Codex's design 1 | one session for the 15 documents; the same instructions with the shared snapshot | the exact differences: the patch |
| C, the joint design | one fresh session per document. A changed document: a whole review as in A. Every other document: a follow-up review under the text of 5.2 | the output of `partdiff.ts` for that document as `changes`, and today's flags |
| C+, on s2, s8, s9, c1 to c3 | as C | also the old and new text of each named part |
| C′, on the same | as C, one session for the 15 | as C |

For s9 the baseline of each document's `changes` is what the record it keeps after the merge bound, the conflicts
resolved with branch a's side (1.1): code-review.md is told branch a's changes, every other document the sentence of
branch b.

A session reports JSON lines (document, part, finding, reason) and a verdict for each document, and writes no file.
No session is told that a fault was seeded or that the run is a trial.

### 4.5 Who fixes the expected findings

1. **Seed authors.** The patches above are mine. For each seed its author also writes a sealed note of what it
   intends. Carbon and Codex may replace a seed or add one before the oracles start. The three participants know the
   seeds, so no session of this meeting runs an arm or acts as an oracle.
2. **Oracles.** For each seed, two fresh sessions of two model families that have seen neither this meeting nor any
   arm's instructions. Each gets the base, the patch and no limit, and lists every part of the bundle that the patch
   makes wrong, incomplete or in breach of a review rule. They run no arm. The precedent is C5 of the v16 record: "a
   non-implementer fixes the files each representative edit should re-open" [R
   research/2026-12-08-item-context-v16/record.md:84].
3. **The facilitator** merges the sealed note and the two lists into the expected findings before any arm runs. An
   entry that only one of the three has is kept and marked.
4. **Adjudicators.** Two fresh sessions, blind to the arm, match each reported finding to the expected list. A
   report that matches nothing is judged on the texts: if valid, it joins the expected list for every arm; if not,
   it is a false alarm. The owner decides a split.
5. **The runner** starts the sessions and keeps their transcripts. It does not read the expected lists.

### 4.6 Runs

- Reviewers of at least two model families: the first agents, Claude Code and Codex once Codex is back; Carbon as a
  third.
- Pass 1: every seed and arm once per family. All 15 documents for s1, s2, s9 and c2; elsewhere the changed
  documents, the documents that hold an expected finding and three others drawn by lot before the run.
- Pass 2: twice more for s1, s2 and s9, and for every seed on which two arms differed in pass 1.
- [E] About 300 sessions per family in pass 1.

### 4.7 Measures

- For each expected finding: found or not, and by which document's review.
- False alarms; valid findings that nobody seeded.
- For each session: the files and bytes it read, from its tool calls; tokens; time.
- For arm A: whether a whole review read the whole document, the documents it depends on and its sources.

### 4.8 The results that rule something out

A finding counts as caught by an arm when at least 2 of its 3 runs report it. Codex's rule as written is stricter,
one miss in any run; the owner chooses between the two before the runs. I propose 2 of 3, because a single run of
arm A will miss things as well.

| Result | What it rules out |
|---|---|
| An expected finding in a document other than the changed one that A catches and C does not, in either family | the claim that a follow-up review finds what a whole review finds, for that kind of fault. Step 2 then goes on only if the owner takes that kind as a named loss, or the duty of 5.2 is widened and the seed run again |
| The same, B against A | design 1's one reading for the group as free of loss |
| C+ catches what C misses | part names as enough: the tool must show old text (owner's choice 5) |
| C′ misses what C catches | one reviewer for the set |
| s6: A catches it | nothing; it prices L3, which C misses by design. If A misses it too, sources are not read again at whole reviews either |
| C catches what A misses | nothing; it answers Q3 for that kind of fault |
| A control reported as a fault by 2 of 3 runs | counts against that arm's noise |

### 4.9 Checks of the tool, without reviewers

When the candidate exists, as tests of the product: s7 (a flag from outside the closure ends buildability; a
`confirm` with the token taken before the draft was added is refused); the merges of 1.1 and 1.2; a file with CRLF
line endings and a change of the managed lines only, for the part lists.

## 5. The joint design I sign now

### 5.1 Parts

| # | Part | Rule | Carbon | Codex |
|---|---|---|---|---|
| 1 | `status` names what changed | parts with fingerprints, the skeleton included; a tracked list per document version, kept while a record names it; `changes` with own, closure and terms; each flag says whether the referenced item itself changed | agreed; where the lists live and old text: disputed (1.2) | agreed; asks for old text as well |
| 2 | Two reviews | whole review: the document has no record that applies to its own content. Follow-up review: it is confirmed and something it rests on changed. The tool takes the kind from the state | agreed | D1 |
| 3 | What ends what | the document's own content: its confirmation. Its closure, a term definition, the context of an item it references: its buildability, until a follow-up review | agreed | D1 |
| 4 | Fields | `status` and `verified` follow the whole review; a follow-up review edits no document | agreed | D1; condition 6 |
| 5 | Flags | a flag ends buildability, whatever its cause; the token binds what the flags read | agreed | agreed for the token |
| 6 | Records | today's record unchanged, written by a whole review. A follow-up record per document, written only by a follow-up review: the own fingerprint it was made for, what it bound, the record it continues, actor, time. It applies only to that own fingerprint | disputed (1.1) | not seen |
| 7 | Procedure | every open review on one snapshot; the corrections collected and made; the final snapshot reviewed and recorded document by document, in any order | agreed | agreed |
| 8 | Closure | whole; each document by its own review; none through another's | agreed | agreed |
| 9 | Terms | C6 kept; changed definitions named; a part that links a changed definition flagged. The narrower fingerprint later | the fingerprint now: disputed (1.7) | keeps C4 and C6 |
| 10 | Versions | each kind of file has its own numbers; a new norm always means whole reviews; a baseline is never recomputed and labelled as the earlier review; inside the record the separate numbers come with the first change of a stored fingerprint | agreed in principle; the migration and the context upgrade: disputed (1.5, 1.6) | agreed |
| 11 | Trial | section 4, before step 2 | agreed | its condition 7 |
| 12 | Bundling | confirmation.md:296 closed by part 1; trust.md:171 rewritten to what remains; instructions.md:311 run as the trial; line endings and managed lines in the tests of part 1; the rest separate | agreed | agreed |
| | E1, E2, E3 on the item context | after this change | E1 now: disputed (1.4) | separate |
| | `--full`; several paths in one `confirm` | no | disputed (1.8) | per-document recording |

### 5.2 The follow-up review, as the norm would say it

This is the text arm C runs under.

> **A follow-up review covers a confirmed document, unchanged since its whole review, against what changed around it
> since its last review: the parts `status` names in the documents it depends on and in the term definitions, and its
> flags.** For the rest it stands on the whole review named in `verified`.
>
> The reviewing agent read the whole document and every named part as it now reads, and found:
>
> - each flag reviewed by rule 15;
> - every statement of the document that a named part bears on, referenced or not, judged again in full, against
>   everything it depends on as it now reads, unchanged parts included, by the findings of a whole review: it holds;
> - no reference, term link, exclusion (rule 8a), use-case reference or `Affects:` (rule 14) that a named part calls
>   for is missing;
> - where a document is named without its parts, or is new among those the document depends on, the same against the
>   whole of it.
>
> A correction is an edit of the document, which then takes a whole review.
>
> Not attested again: the document's own rules where no named part bears on it, and the sources of the statements no
> named part bears on, as the whole review read them.

### 5.3 What is guaranteed

For a document D that is buildable:

| | Today | Joint design |
|---|---|---|
| D's own content | one whole review, by `verified.by` at `verified.at`, was given exactly these bytes | the same |
| D against every document of its closure and every term definition as they now read | that same review was given exactly those bytes | one review of D was given exactly those bytes: the whole review, or the follow-up review in the follow-up record |
| D against the context of each item it references | not bound; D can be buildable with a flag | bound |
| Every document that D or a term definition links | buildable | the same |

Named differences:

- L1. Content that did not change is not read again when something around it changes, except the statements the
  change bears on. So a fault missed once is not looked for again at every later edit (Q2). Today it is, by the
  promise.
- L2. A document's state rests on two reviews that may have different actors and times.
- L3. Sources are read at whole reviews, and at a follow-up review for the statements a change bears on. What the
  norm attests of sources does not change: "Not attested: … that sources still say the same later" [R
  src/instructions/norm/confirmation.md:20].
- L4. A reader of the frontmatter alone sees `verified` on a document that waits for a follow-up review.
- Stricter than today: part 5; a person's confirmation stands until the document itself changes; a record states
  the kind of review that was made.

### 5.4 Order

1. **Step 1**: part 1 and part 7. No guarantee, condition or record changes.
2. **The trial**, on step 1's output, and the owner's answer to D1.
3. **Step 2**: parts 2 to 6 and 9. The documents first: trust.md (6cc2f9db Statement, Consequences and the fixture of
   its Alternatives; the terms; a decision for the follow-up record; the Open issue), trust-conditions.md,
   confirmation.md, change-impact.md, code-linkage.md 8edd84aa Consequences, enforcement.md e0f404e0,
   delivery/instructions.md. Then the printed texts: norm/confirmation.md, norm/code-review.md:23-25, confirmer.md,
   writer.md.
4. **Later, each on its own**: the narrower term fingerprint; E1 to E3; old text kept by the tool, if the trial asks
   for it.

### 5.5 The owner's choices

| # | Choice | Options | My recommendation |
|---|---|---|---|
| 1 | D1. May a whole review stand, with its actor and time, while later reviews of what changed around the document are recorded beside it? | yes, with L1 to L4; no, and every change is a whole review of every document again, made once for the group (Codex's design 1) | yes, if the trial shows no fault that a whole review catches and a follow-up review misses |
| 2 | The frontmatter while a follow-up review is open (L4) | `verified` stays; `status: draft` as today | stays |
| 3 | The record form | today's record and a follow-up record; one file with two events (Carbon) | the first [M 1.1, 1.2] |
| 4 | The switch | with the first form of choice 3 nothing is forced. Then: one round of 15 whole reviews anyway, as arm A on the unseeded bundle; or none | the round, once |
| 5 | The evidence of what changed | part names, old text read from the history; old text kept by the tool, tracked (Carbon's 4B); a local cache (Carbon's 4A) | part names now; arm C+ decides the rest |
| 6 | A flag whose cause lies outside the closure | ends buildability; information, as today | ends it |
| 7 | The narrower term fingerprint | with this change; later; not | later |
| 8 | E1, E2, E3 | with this change; after; not | after |
| 9 | The trial's rule | one miss in any run (Codex); 2 of 3 runs | 2 of 3 |
| 10 | A whole review of every document on a schedule, such as before a release, against L1. The record form of choice 3 lets `status` show how far a document's surroundings moved since its whole review | none; before a release; when the owner asks | not part of the design; for the owner to weigh once the trial has priced L1 |

## 6. Corrections to my round 2 report

The file stays as written; these replace what it says.

| Where | Correction |
|---|---|
| Quotations | Four were not verbatim. Codex: "Keep each subject's own verdict, actor and token"; "B3 alone does not require that holder's full record still apply". Carbon: "the specification layer trusts Format v16's marks *less* than the code-verification layer does"; "Snapshot-verified mechanical schema upgrade" |
| 1.1 row 1; 1.3 row 9 | my round 1 printed 7.9 (7.87 unrounded); "b732ded changed only the constant" is [R r1], not [M] |
| 1.1 row 4 | [M] five ways of deleting an Open issues bullet: a maximum of 21 files (confirmation.md:296); 4 to 66 only when the cut runs to the end of the file. None gives 27 |
| 1.2 row 1 | my round 1 says "costed on chain-shaped fixtures; mine had 16 documents and one cycle of two" |
| 2.1, design 5 | Codex's sentence is "At fixed edges, smaller files or different directories give no savings"; my "no restructuring breaks the cycle" rests on 70 item-reference edges in one component of 15 [M r1] |
| 2.3 | the claim reads: every set of documents that reach each other has a member whose record binds all the others as they now read. Idea A stays withdrawn |
| 3.2 | "the rest" is the skeleton (1.9). "Lists never conflict in a merge" is true and beside the point: in the round 2 layout each branch removed the list the other still named [M 1.2]. Part names do not show what a removed part said (1.2) |
| 3.3 | in this bundle the narrower term fingerprint changes what a review is told, not how many there are; it now comes later (1.7) |
| 3.4 | two rules: the token binds what the flags read (Codex, on a condition; Carbon agrees), and a flag ends buildability (Carbon agrees). The merge check already fails on a flag; what changes is that a consumer stops building, and through B2 so do the documents that link the flagged one |
| 3.5 | "whole reviews first" gives way to the shared snapshot (part 7). The duty is that of 5.2. `--by-human` records a whole review. A whole review where a follow-up review is open goes through `status: draft`. `check --strict` and the Stop hook report an open follow-up review as any document that is not buildable; `check` without `--strict` reports nothing for it. The "34 seconds" argue nothing (Q3) |
| 3.7 | "either side may be taken for each" was wrong for one document in 15 [M 1.1]. The surroundings record gives way to the follow-up record of part 6, which names the own fingerprint it was made for. The switch: nothing is forced (Q4) |
| 3.9 | 15 × 338,201 = 5,073,015 bytes (5.07 MB, not 5.06); the joint design reads a median of 662,438 (0.66 MB, not 0.7); two merged branches conflict in 13 follow-up records, not 15 |
| 3.11 | per Codex's own table: the writer-model trial "Use as quality cases"; review as a feature as the trial's method, the product apart; project.md:162 and :180 and the text against the code "Decide separately", which Carbon now joins |
| 3.12 | also to change: code-linkage.md 8edd84aa Consequences (:126-131) and norm/code-review.md:23-25, where a change "ends the confirmation of the documents that depend on it"; the fixture and unit of "14 of 16 … instead of 1" in 6cc2f9db's Alternatives; the message of enforcement.md e0f404e0 |
| 4 | the choices are those of 5.5 |

## 7. How the numbers were made

Nothing was built or changed in my copy of the repository. The binary is `emberdeck-base`, 0.5.1, and the bundle
copy `v-r2`, main at 114b863, both from round 2; the copy was checked before and after: 15 of 15 confirmed and
buildable, 66 of 66 reviewed, `check` exit 0. Seeds and scripts of this round:

- `/tmp/claude-1000/s/190232912855/scratchpad/edit-cost/meeting/fable-work/seeds/seeds.json`
- `/tmp/claude-1000/s/190232912855/scratchpad/edit-cost/meeting/fable-work/seeds/s1.patch`
- `/tmp/claude-1000/s/190232912855/scratchpad/edit-cost/meeting/fable-work/seeds/s2.patch`
- `/tmp/claude-1000/s/190232912855/scratchpad/edit-cost/meeting/fable-work/seeds/s3.patch`
- `/tmp/claude-1000/s/190232912855/scratchpad/edit-cost/meeting/fable-work/seeds/s4.patch`
- `/tmp/claude-1000/s/190232912855/scratchpad/edit-cost/meeting/fable-work/seeds/s5.patch`
- `/tmp/claude-1000/s/190232912855/scratchpad/edit-cost/meeting/fable-work/seeds/s6.patch`
- `/tmp/claude-1000/s/190232912855/scratchpad/edit-cost/meeting/fable-work/seeds/s8.patch`
- `/tmp/claude-1000/s/190232912855/scratchpad/edit-cost/meeting/fable-work/seeds/s9b.patch`
- `/tmp/claude-1000/s/190232912855/scratchpad/edit-cost/meeting/fable-work/seeds/c1.patch`
- `/tmp/claude-1000/s/190232912855/scratchpad/edit-cost/meeting/fable-work/seeds/c2.patch`
- `/tmp/claude-1000/s/190232912855/scratchpad/edit-cost/meeting/fable-work/seeds/c3.patch`
- `/tmp/claude-1000/s/190232912855/scratchpad/edit-cost/meeting/fable-work/seedrun.ts`
- `/tmp/claude-1000/s/190232912855/scratchpad/edit-cost/meeting/fable-work/partdiff.ts`
- `/tmp/claude-1000/s/190232912855/scratchpad/edit-cost/meeting/fable-work/partlist-size.ts`
- `/tmp/claude-1000/s/190232912855/scratchpad/edit-cost/meeting/fable-work/merge-layout2.ts`
- `/tmp/claude-1000/s/190232912855/scratchpad/edit-cost/meeting/fable-work/merge-layout3.ts`

| What | How |
|---|---|
| Record layouts in a merge (1.1) | `merge-layout2.ts`: four scratch git repositories with the 15 real paths, one-line JSON records, two branches of one edit each with every review recorded, merged; conflicts counted, then every document's state under three ways of resolving |
| Part lists in a merge (1.2) | `merge-layout3.ts`: the same, with a tracked list per document version removed when no record names it; run with one and with three edits on one branch |
| Parts, and what a seed changes (1.2, 1.9, Q2) | `partdiff.ts`, a prototype of part 1: 502 parts in 15 documents (179 requirements, 53 decisions, 31 rules, 32 terms, 25 issues, 18 use cases, 119 footnote and link definitions, 15 each of frontmatter, Purpose and skeleton); `partlist-size.ts` for the bytes. Its line for a removed bullet is the old version's and would not be shown |
| The seeds (section 4, Q1, Q2, condition 3) | `seeds/seeds.json`; `seeds/s1.patch` to `s6.patch`, `s8.patch`, `s9b.patch`, `c1.patch` to `c3.patch`; `seedrun.ts` applies each to a copy of `v-r2` and reads `check`, `status` and `status <doc>` of the 0.5.1 binary |
| The parts that restate `--strict`; the items that name Codex; the lines that use `open reviews` | word matches over the 15 documents; rough by nature |
| The history (Q1) | `git log` and `git show`, read only, on the 14 commits of main that touch `docs/.emberdeck/record`; each document compared before and after without its `status` and `verified` lines. The first count of this round read condensed terminal output and was wrong (173 and 26); the figures given, 86 changed, 11 new and 113 fields only, come from the output written to files and equal round 1 |
| Bytes read per edit (Q1) | from the measured sizes: the bundle, plus the bundle without the edited document, plus 14 times the edited item, over the 263 items |
| Item against item (Q1) | a model, not a measurement: today each of 263 items against 263; joint, the edited document's items against 263 and every other item against the one that changed |
| The eight links without an item (1.4); every [R] | read in my copy at 114b863 |
