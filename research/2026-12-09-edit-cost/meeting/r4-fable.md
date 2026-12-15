# Round 4 — Fable (claude-fable-5-2)

Marks: [M] measured in this round, by the script or pilot run that section 7 names; [R] read at file:line; [E]
estimate or my reading. State: my copy at main baf16be, emberdeck 0.5.1, unchanged at the end ([M] `git status`
empty, 15 of 15 documents confirmed and buildable, 66 of 66 files reviewed). Read, as my request said: brief.md,
r4-brief.md, the reports of rounds 1 to 3, codex-position.md, the reproduction's README and its eight transcripts.
Not read: any round 4 file of another participant.

## 0. The answer

**Purpose** (the owner, 2026-12-09 and 2026-12-10): after a change the product demands exactly the actions the
change makes necessary, and the verdict of a confirmation can be relied on.

**Root problem.** emberdeck records *that* a document was reviewed, not *what the review decided*. Its unit of trust
is one verdict per document, made in one session, over judgments that nothing lists, with the whole bundle as
input. Three things follow, and each is measured:

| Consequence | Why it follows | Evidence |
|---|---|---|
| Excess | The tool cannot see which judgments a change touches, so one changed byte voids all of them | [M] 15 of 15 whole reviews on 263 of 263 edits. One changed item touches 352 of the bundle's 62,128 pairs of parts. Files holding a median of 181 code links re-open for an item that has 2 |
| Verdicts that vary | Nothing fixes what a review must look at, and nothing keeps how a doubtful point was settled, so each run samples and decides again | [R repro/README.md] 15 against 12 documents confirmed on identical input. [M] Each confirmer was shown 26 to 63% of the bundle. [R repro/README.md; M pilot] Copy 2 rejected code-review.md for a pattern that it confirmed in confirmation.md, where 8 of 8 pilot judges call it a fault too |
| Misses | A duty that is not listed cannot be shown done | [M] 50 parts hold the word "codex"; none reaches decision de1a6a06 "First agents" through any chain of marks; dropping Codex from it raises 0 flags. [M] Pilot judges, 8 of 8 and 3 of 3, called faults on main that all 15 standing confirmations passed (3.3) |

"15 documents re-open" is the first row seen at the level of documents. A design that only narrows what re-opens,
mine of round 3 included, leaves the other two rows as they are.

**The algorithm.** The judgment becomes the unit, as the build step is the unit of a build system:

1. The tool splits the bundle into parts and derives from the norm the full list of questions, each with a closed
   input, its packet.
2. An answer is recorded under the content of its packet. While the bundle still yields that content, the answer
   stands and is not asked again. The same input has the same verdict because the verdict is read, not made again.
3. After a change the tool asks only the questions whose packets are new: did the meaning change; the changed
   part's own rules; the parts that rest on it; and one scan of the change against every other part, which is
   where a dependence without a mark is looked for.
4. Every new answer comes from several independent judges on the identical packet. A difference between them is
   settled once, and the settlement is recorded.
5. Confirmed and buildable are computed from the answers. No document field and no record is rewritten.

**Its numbers, per one-word Statement edit (263 edits)** [M, sections 3 and 7]:

| | Today | Algorithm, meaning unchanged | Algorithm, meaning changed |
|---|---|---|---|
| Whole reviews | 15 | 0 | 0 |
| Questions, per judge | not listed | 2: same meaning; the part's own rules, with every term definition | median 6, mean 6, max 36: same meaning; own rules; rests-on questions (median 3); one scan |
| Bytes in the packets, per judge | 5,073,015 by the promise | median 10,954, max 19,330 | median 354,171; the scan is 338,929 of them |
| Pairs of parts judged | 119,145 by the promise | 32: the part against each term definition | 352 |
| Field edits / `check` findings | 30 / 30 | 0 / 0 | 0 / 0 |
| Code links reviewed again | median 181, in a median of 8 files | 0 | the changed item's own: median 2, mean 2.5, max 19 |
| Documents not buildable meanwhile | 15, until 15 reviews | 15, until two short answers | 15, until its questions are answered: median 6 |
| Two branches of one edit each, merged | 30 conflicted files, 45 whole reviews [R r1-fable.md:40] | 0 conflicted files; 1 pair to judge | the same, and 1 more question when a third part references both |

The 263 edits insert "Indeed". [M] Five of five judges answered "same meaning" on each of the six such edits put
to them, so the middle column is what this benchmark costs.

**What the pilot adds** [M, 3.3]. Closed packets, Opus 5.5 judges unless said:

- Same meaning: 85 of 85 answers as expected, over 17 edits and 5 judges.
- The two points on which the reproduction's runs differed: rule 8a, fault 8 to 0, with the reading "assume no
  order of checks that no Statement states" written into the packet; the term link of "setting", missing 3 to 0.
- The scan: on a harmful seed both judges reported both seeded faults and no other fault. On the reproduced edit
  both found no conflict and no stale part. On the unlinked contradiction, where today nobody is told anything,
  one judge reported 54 parts, and two judges agreed on 48 of 52.
- The price: a scan session took 36 to 577 s. 8 scan sessions, 6 of them on a whole packet, were stopped by my
  harness, whose limit is 10 minutes, before they answered; slices of the same packets were answered.

**What it gives up** (2.8): no single actor has read a whole document at one time; unchanged content is not read
again by accident; `verified` no longer names one event; a wrong "same meaning" answer would carry old judgments
to new text. Each is the owner's to accept or refuse (section 8).

## 1. Necessity

Four rules decide whether an action is necessary to keep what a confirmation guarantees.

- **N1, identity.** A judgment is a function of its packet. A recorded judgment whose packet is unchanged is
  established; asking again is excess.
- **N2, completeness.** Every question the norm asks of the current bundle needs an established answer. A question
  without one is necessary: the own questions of a new or changed part, its pairs with every other part, and any
  combination that no judgment saw, as after a merge.
- **N3, effect.** A judgment whose packet holds a changed part is asked again. Its answer says whether what the
  part obliges changed; only then does the change go on to what rests on that part.
- **N4, nothing else.** An action that is neither a judgment nor the correction of a fault a judgment found is
  never necessary.

Why N2 reaches every other part: rule 2, "An item references every item whose change could make it wrong" [R
src/instructions/norm/format.md:105-106], and the attested finding that product choices contradict "no item of any
document it depends on and no term definition of the bundle" [R src/instructions/norm/confirmation.md:14-15]. Here
every document depends on every other [R r4-brief.md section 2.1].

| Action after one changed Statement | Today [M] | Rule | Verdict |
|---|---|---|---|
| Whole review of the edited document | 1 | N2 | Necessary only for the changed part: same meaning, own rules, rests-on questions: median 5 packets, 15 KB. The other parts of the document have identical inputs |
| Whole review of each other document | 14 | N1 | Excess, except the 352 pairs with the changed part, one scan, and the parts that rest on it, median 2 |
| Reading the bundle | 15 times by the promise, 5.07 MB. Shown in the reproduction: 1.5 and 1.6 bundles over four confirmers | N2 | One reading with the change in view is necessary. It is not what was done: no confirmer saw more than 63% |
| `status: draft`, then three `verified` lines, in 15 documents | 30 findings, 30 edits | N4 | Excess |
| 15 records rewritten | 15 | N4 | Excess; a new judgment adds a file |
| Code review of the re-opened files | median 8 files, 181 code links | N3 | Excess, except the links of parts whose meaning changed: median 2 |
| Flags through references at any depth | median 3 documents, max 13 | N3 | Excess beyond the parts whose own answer says that what they oblige changed |
| Waiting for dependencies first | "about 90 s" for one confirmer [R repro/transcripts/agent-arepro1-c2-delivery-bb67edf84604038a.jsonl:396] | N4 | Excess; no order exists in a cycle |
| A merge of two one-edit branches | 30 conflicted files, 45 whole reviews [R r1-fable.md:40] | N2 | Excess, except the combinations no judgment saw: 1 pair |
| A switch of record or fingerprint version | 15 documents and 66 files [R brief.md:67-68] | N2 | Excess; only the questions of a rule that changed are necessary |
| **Missing:** whether an edit changes meaning | not asked | N1 | Without it N1 cannot hold across a change of bytes |
| **Missing:** the change against every other part, asked as a question, answered on record | 0 flags and nobody told on the unlinked seed | N2 | Today only implied by "whole review" |
| **Missing:** a second judge, a settlement, a record of a dismissed finding | none | reliability | 15 against 12 |
| **Missing:** a mark for each dependence a review finds | 0 of 50 | N2 | Rule 2 asks for it; nothing lists it |

## 2. The algorithm

### 2.1 Units

- **Part.** The smallest unit the format names: an item, a use case, a term definition, an Open issues bullet, a
  Purpose; and per document its frontmatter without the managed lines, each footnote definition and its skeleton,
  the document with every other part replaced by its name. Every byte is in exactly one part. [M] 502 parts; 353
  carry meaning, 295,640 of the bundle's 338,201 bytes.
- **Content of a part.** Its text as Markdown reads it. A paragraph wrapped again, trailing white space and line
  endings do not change it. [M] With white space collapsed, the wrapped paragraph of seed c1 leaves every part
  equal. [E] The product needs a Markdown reading, not a white-space rule.
- **Question.** One thing the norm asks, with the parts it is asked about. The tool derives all of them from the
  bundle. None is left to a reviewer's choice.
- **Packet.** The closed input of a question, written by the tool: the rule's text with its rulings, the parts,
  the answer form. A judge sees the packet and nothing else. What a judge asks for is added to the packet.
- **Judgment.** An answer to a packet: a verdict from a closed list; for each fault or relation a quote from the
  packet, which the tool checks, and one sentence; the actor; the time.
- **Key.** What an answer depends on: the rule and its version; the content of the parts the question is asked
  about; and, for each part they rest on, its content and its **effect mark**, the last rests-on judgment that
  found that what the part obliges had changed. A judgment is valid while the tool can derive its key from the
  bundle. The effect mark is what lets a change stop where its effect stops (N3).

### 2.2 The questions

| Kind | The question | Packet | In this bundle [M] |
|---|---|---|---|
| Same meaning | Does the new text oblige, permit, define or state anything the old text did not, or less? | a changed part, before and after | one per changed part |
| Own rules | Do the rules that read a part alone hold: 4, 5, 7, 8, and each cited claim supported by its source | the part, the term definitions it links, the footnotes it uses | 353 |
| Rests on | Does the part hold against everything it rests on: rules 6, 8a, 8b, 14, 15, the requirements of a use case's steps? Does it now oblige something else, though its text did not change? | the part; the parts it references or links; the Open issues bullets that name it; the parts that earlier judgments tied to it | 315 |
| Pair | Does either part bear on the other: a conflict; one case with two outcomes and no exclusion (8a); a restatement gone stale (6); a dependence without a reference (2); a term used without its link (2); a gap that concerns a requirement it does not name (14); an item outside the scope its document states | the two parts. One **scan** answers all pairs of one changed part: the change, then every other part | 62,128 pairs; 352 per part |
| Code link | Does the code at the declaration carry out the requirement? | the file, the requirement, what it rests on | 664 in 66 files |

- The pair question is rule 2 asked of every pair. A dependence found without a reference is a rule 2 finding,
  corrected by adding the reference. So the marks grow toward what the judges found, and the tool flags the next
  change by itself.
- A pair answer that finds a relation is recorded as one: from then on each part is in the other's rests-on
  packet. That is how three statements that fail only together are caught (section 4).
- A bullet is in the rests-on packet of each requirement it names, as it is in today's item context [R
  src/instructions/norm/code-review.md:15-16].
- No question reads a whole document. Where an item lives [R src/instructions/norm/format.md:32-33] is a pair
  question, the item against the Purpose of its document. A whole-document question would be asked again at every
  edit of the document, with nothing in it that the pairs leave out; my first model had one, and it was 23 KB of
  the 39 KB outside the scan (section 7).
- A removed part gets one scan with its old text in the centre: what did it say that nothing says now (rule 15).
- A source outside the repository is the one input the tool cannot close: the packet names it, the judge reads
  it, and the judgment records what was read, as today [R src/instructions/norm/confirmation.md:13].
- Every rule the format calls not decidable [R src/instructions/norm/format.md:165-167] is in this table. A rule I
  filed under the wrong kind changes the counts, not the method.

### 2.3 After a change

The tool does steps 0 and 6 and writes every packet; agents answer.

0. Derive parts and keys. A part whose content is unchanged needs nothing.
1. For each changed part, the same-meaning question. If every judge answers "same", the rests-on, pair and code
   link judgments are carried from the old content to the new, and the record names the same-meaning judgment
   that carried them. The own rules are asked again, with every term definition in the packet, because they read
   the wording and no scan will run. The change ends here.
2. Otherwise, and for a new or removed part, these are open: the part's own rules; rests on, for the part and for
   each part that rests on it; one scan for the change set, its changed parts in the centre and every other part
   read once.
3. The scan packet names the candidates the tool already has: the parts tied to the change by a mark or by an
   earlier judgment, and the parts that hold a word the change adds or drops. The judges read every part all the
   same. The tool cuts a scan into slices, each one sitting; a slice changes no key.
4. Each part a scan reports gets its rests-on question, with the changed part in the packet. A fault is corrected
   by an edit, which is a change like any other, or dismissed by a settlement with its reason on record.
5. A rests-on answer is one of three: it holds and what it obliges is unchanged; it holds and what it obliges
   changed; fault. Only the second sets the part's effect mark, and so passes the change on to the parts that
   rest on that part and to its code links. A change travels as far as its effect, not as far as the links.
6. Code links are open for each part whose meaning changed, by its text or by step 5.

### 2.4 Confirmed and buildable

- A part is **settled** when every question the tool derives for it has a valid judgment that passes.
- A document is **confirmed** when its parts are settled. What ends it: a change to one of its parts, an open
  rests-on question on one of them, a part of it that a scan reported.
- A document is **buildable** when it is confirmed, `check` passes as today (B0), every document it reaches is
  buildable (B2 as today), and no scan is open in a document it reaches. The last clause is what is left of "every
  closure ends": all wait for one scan, not for one review each.
- A confirmation **binds** nothing of its own. Each judgment binds exactly its key. Term definitions are parts
  like any other, so the term fingerprint and B3 go.
- A person's review is a judgment by `human:<id>`. It stands until its own packet changes; today any edit
  anywhere erases it.
- The three commands stay [R docs/trust/trust.md:142]: `status` lists the open questions and prints a packet;
  `confirm` records an answer to one; `check` gains what a program can decide.

### 2.5 Verdicts that can be relied on

1. **A fixed input.** The tool writes the packet; every judge of a question gets the same bytes; nobody narrows or
   widens it by a message. In the reproduction the input of a review was whatever the agent chose to open.
2. **A listed duty.** A question is asked or it stands; nothing is sampled. The tool checks the answer's form: the
   verdict is one of the list, each quote is in the packet, and a scan answers every part by its handle, "none"
   included, so a part left out is seen. [M] 127 of 128 quotes in the pilot's scans were found in their part.
3. **Several independent judges** for every new answer, in separate sessions, best of different producers. It
   passes when all pass. A fault claimed by any judge, or any difference, goes to a settlement: a further judge
   sees the packet and the answers, or the person when the point is a product choice [R
   src/instructions/confirmer.md:14]. The tool cannot prove that two answers came from separate sessions; today
   it cannot prove that a review happened.
4. **The record is the precedent.** A key is judged once. A judgment is re-opened only by a challenge with a
   reason, which is settled and recorded like a difference. A finding that was dismissed stays dismissed, with its
   reason, and is not found again by the next reviewer.
5. **Rulings.** When a difference turns on how a rule reads, the settlement is a ruling on the rule, printed in
   every later packet of that rule. A ruling that adds a duty re-opens that rule's judgments; one that settles a
   reading does not. The pilot shows the first one needed (3.3).
6. **Decidable first.** What a program can decide moves to `check`. From the pilot: a defined term's label written
   without its link, such as "token" in 23831160, can be listed by the tool; a shortened form, such as "setting",
   needs a judge.
7. **How it is checked.** The tool keeps every judge's first answer, so agreement per rule is a figure, and a rule
   whose judges differ often is a rule to rewrite. Packets with a known answer are mixed into the work, and a
   judge that fails one has its batch asked again. A sample of standing judgments is asked again of fresh judges
   at a rate the owner sets. That sample replaces today's second look, which comes by accident with every edit,
   covers an unknown part and varies.

### 2.6 Records, fields, merges

- One file per judgment under `.emberdeck/`, named by its key and its judge, written only by the tool, never
  rewritten. A merge adds files. [M] Two branches of one edit each, merged in git: 0 conflicted files. Two
  judgments of one key that differ are a difference the tool reports, not a merge conflict.
- After a merge the tool derives the keys of the merged bundle. Those without a judgment are the work. [M] When a
  third statement references both edited ones: that statement's rests-on question and the pair of the two edited
  parts; its 3 code links too in the model, and in the design only if the answer says that what it obliges
  changed. When none does: the pair alone.
- Documents carry no managed field. `status` shows who judged what and when. Today each edit costs 30 findings and
  30 field edits, and a person's confirmation.
- A judgment whose key the bundle no longer yields is removed by the tool, as 77cd4c68 asks of what no longer
  holds [R docs/trust/trust.md:135]. A revert brings it back with its commit.

### 2.7 Version switches and adoption

- A judgment names the rule it answered, and the method of its key. When the method of a key or the form of a
  record changes, the tool derives the old key from the current text, and where it matches writes the new one for
  the same judgment. No review. Step 5 of PR #26 cost 15 whole reviews and 66 file reviews for that cause [R
  brief.md:67-68].
- When a rule changes, its questions are open and no others. A rule that reads a part alone: one pass, 353 short
  questions, the bundle read once per judge. A rule over pairs of requirements: 15,931 pairs, read as 120 pairs of
  documents, 5.07 MB once per judge [E from M sizes]. That equals one round of today's promise, and leaves a
  record of every pair.
- Adoption forces nothing: the 15 standing records can be read as answers to every question at the content they
  bind. They carry what those reviews missed (3.3). The alternative is one first pass of the pair questions.
  Owner's choice 7.

### 2.8 What is guaranteed, and what is given up

For a buildable document D:

| | Today | The algorithm |
|---|---|---|
| Each part of D against the rules that read it alone | One review by one actor was given the document's bytes. What it looked at is not recorded | Each listed question was answered on exactly this content by judges who agreed, or by a recorded settlement |
| D against every part of every document it reaches | The same review was given all those bytes. [M] A confirmer was shown 26 to 63% of them | Every pair of a part of D and another part was answered in a scan that held both as they now read, or by a record read as that answer at adoption |
| Three or more statements that fail only together | Not attested: the norm lists pairs [R src/instructions/norm/confirmation.md:14-15] | A part is judged with every part on record as bearing on it. A longer chain is not guaranteed; a part whose effect changed without its text is not scanned again |
| A dependence without a mark | Looked for if the reviewer happens to read both sides | Looked for at every change of meaning, against every part. What is found becomes a mark |
| The same input, another run | May differ [R repro/README.md] | The same, by the record. A new answer needs a challenge |
| Sources | As read at the review, not later [R src/instructions/norm/confirmation.md:13, :20] | The same |
| Code | Each re-opened file against all its links [R src/instructions/norm/code-review.md:3-4] | Each link whose requirement changed in meaning |

Given up, and why:

- **G1.** No single actor has read a whole document at one time. A confirmation is the sum of judgments by several
  actors at several times. Necessary: one actor at one time is what makes every review start from nothing, so it
  cannot be kept together with N1. This is Codex's D1, and here it is the design itself.
- **G2.** Unchanged content is not read again because something else changed. Necessary for the same reason. The
  sampled audit of 2.5 replaces it, at a stated rate.
- **G3.** `verified.by` and `verified.at` no longer name one event. It follows from G1.
- **G4.** A wrong "same" answer carries every relation of the old text to the new. This risk is new, and not
  necessary: the owner can refuse it at the price of one scan per changed byte (choice 3). It is bounded by
  several judges, by the instruction "when in doubt, changed", and by the audit. [M] Pilot: 0 wrong of 85.

Stricter than today: every duty is listed and its answer recorded; a difference between judges shows at once; an
open question ends buildability; a dependence without a mark is searched for in the whole bundle at every change
of meaning.

## 3. Its numbers

### 3.1 The 263 Statement edits [M model-final.ts, today.ts, codelayer.ts]

Today, re-measured at baf16be: 15 whole reviews always; documents flagged median 3, mean 4.9, p90 11, max 13; files
re-opened median 8, mean 11.9, p90 28, max 46; 30 `check` findings always.

| The algorithm | median | mean | p90 | max |
|---|---|---|---|---|
| Meaning unchanged: bytes of the two packets | 10,954 | 11,451 | 13,574 | 19,330 |
| Meaning changed: rests-on questions | 3 | 3.0 | 5 | 33 |
| Meaning changed: questions with the scan | 6 | 6.0 | 8 | 36 |
| Meaning changed: bytes of all packets but the scan | 15,232 | 21,388 | 45,188 | 164,862 |
| Meaning changed: bytes of all packets, one judge | 354,171 | 360,467 | 384,535 | 505,283 |
| Code links of the changed item / files that declare it | 2 / 2 | 2.5 / 2.5 | 5 / 5 | 19 / 19 |
| Upper bound, if every rests-on answer says "what it obliges changed": parts / documents / files | 5 / 2 / 5 | 24.2 / 4.3 / 13.0 | 67 / 11 / 34 | 152 / 14 / 46 |

- Against the promise, one judge reads 14 times less, two judges 7.2 times, three 4.8 times.
- Against the practice of the reproduction the reading is not less: its four confirmers were shown 1.5 and 1.6
  bundles between them [M coverage.ts]; two scan judges read 2. What differs is that every part is read for a
  stated question, twice, and the answer is kept.
- 55 of 263 items are referenced by no other part; 84 have no code link.
- The last row is where the cost can reach today's flags, and in files pass them: mean 13.0 against 11.9, because
  a bullet ties the requirements it names to each other. How often an answer says "changed" needs judges and was
  not measured.

### 3.2 The reproduced case: bf185aa7 gains two exclusions

| | Today [R repro/README.md; M] | The algorithm |
|---|---|---|
| Reviews | 15 whole, 10 documents flagged, 30 findings | 0 whole. [M cases-final.ts] own rules 1; rests on 4: the item, the use case "Review a declaring file", 552a6ebb, bf70ea66; one scan of 352 pairs. The packets other than the scan: 36,316 bytes |
| Code | 21 files re-opened | 3 code links in 3 files; 9 more in 4 files only if 552a6ebb or bf70ea66 comes to oblige something else |
| Fields | 30 edits | 0 |
| Work | 416 and 394 tool calls; 6,997,548 and 9,643,367 cache-read tokens; 84,793 and 95,936 output tokens; 152 to 309 s per confirmer | [M pilot] the scan by two judges, five slices each: 10 sessions, 430,127 cache-read tokens, 416,474 written to the cache, 3,880 output tokens; one script per session, which wrote the answer file; 112 to 577 s per session |
| Verdict | 15 confirmed in one copy, 12 in the other | [M pilot] both judges: 0 conflict, 0 stale, so the change harms nothing; and the same 5 exceptions that bf185aa7 still leaves out |

- The 5 are 04f31dd6 and d03ea936 (a person's actor form), b02c1cfd (`--version`), 1bcfefe0 (`--help`) and
  24ebae04 (a usage error): requirements that give `confirm <file>` another outcome and that neither side
  excludes. They are faults by the letter of rule 8a, of the same class as the exit codes of 3.3 (choice 5).
- The pilot's row is the scan alone. The same-meaning, own-rules and rests-on packets of this edit were not put to
  judges; packets of those kinds cost 38,000 to 62,000 tokens a session for 3 to 17 questions (3.3).
- Elapsed time is not better than the reproduction's.

### 3.3 The pilot [M score.ts; data in fable-work/r4/data]

Every judge got the packet as its whole prompt and answered in JSON. Same-meaning, rule 8a and rule 2 sessions made
0 tool calls. [M] In the 31 scan sessions that answered, the only tool calls were the script that wrote the
answer file and, in 5, a read of that file.

| Question | Judges | Result |
|---|---|---|
| Same meaning, 17 edits: 6 "Indeed", 3 other harmless, 8 that change meaning | 3 Opus 5.5, 1 Sonnet 5.5, 1 Fable 5.2 | 85 of 85 as expected; all 17 unanimous |
| Rule 8a, 6 pairs | 5 Opus, 2 Sonnet, 1 Fable | 47 of 48 with the majority; 5 pairs unanimous, both controls among them |
| 23831160 with cef27c49, and with dd46ac72: the pairs on which the reproduction's two runs differed | the same 8 | fault, 8 to 0, each |
| 105b6ba6 with 552a6ebb: the same pattern in confirmation.md, which every run confirmed | the same 8 | fault, 8 to 0 |
| 105b6ba6 with bf70ea66 | the same 8 | fault 7, same outcome 1: they differ on what `<doc>` ranges over |
| Rule 2, 3 items against the 32 term definitions | 3 Opus | "setting" in 1cffc6ad is the term "recommended settings" without its link: 3 to 0 (the reproduction: 1 run of 2). A link removed by hand: found 3 to 0. "token" in 23831160, unlinked on main: found 3 to 0. One judge alone added "code declaration" |
| Scan, seed s3: bf185aa7 loses its exclusions of 552a6ebb and bf70ea66 | 2 Opus, whole packet | Both report exactly those two as exceptions and no other fault; one adds a dependence |
| Scan, the reproduced edit | 2 Opus, 5 slices each | Faults: 5 by both, 0 by one only. Dependences: 2 by both, 2 by one only |
| Scan, seed s1: Codex dropped from "First agents" | judge 1 on all 11 slices; judge 2 on the 8 delivery slices | 3.4 |

- The rule 8a packet tells the judge not to assume an order of checks that no Statement states. With that ruling
  stated, the verdict was the same for 8 judges. Whether such an order may be assumed is what the two
  reproduction runs decided differently, one of them from the code. The norm does not say. Owner's choice 5.
- The two whole-packet judges of s3 did not report the 5 standing exceptions that both sliced judges of the
  reproduced edit reported for the same requirement. Whether that comes from the size of one sitting or from how
  each read "leaves standing" is not known. It is the kind of difference the trial must price (section 5).
- The scan judges answered with almost no recorded reasoning: 342 thinking tokens over the 10 sessions of the
  reproduced edit.
- Limits: few judges, one bundle, packets written by the designer, one producer's models. The scan packet asked
  for the related parts and the last part read, not for an answer per part as 2.5 does. 8 scan sessions were
  stopped by my harness, whose limit is 10 minutes (seen in my session; no data file holds it): one of three s3
  judges, the whole-packet scans of the reproduced edit and of s1, two large slices. Those scans were then run in
  smaller slices.
- Cost of an Opus session: same meaning, 17 edits, 43,496 to 49,299 tokens and 79 to 125 s; rule 8a, 6 pairs,
  43,889 to 62,277 tokens and 116 to 281 s; rule 2, 3 items, 37,982 to 43,934 tokens and 103 to 152 s; a
  whole-packet scan, 330 KB, 194,279 and 215,137 tokens over its two requests, 289 and 466 s.

### 3.4 The unlinked contradiction, seed s1 [M cases-final.ts, codexcount.ts, score.ts]

| | Told to the reviewer |
|---|---|
| Today | Nothing: 15 whole reviews, 0 flags, 0 files |
| Marks | 0 parts: no part references de1a6a06, and none reaches it |
| The dropped word, listed by the tool | 50 parts in 6 documents hold "codex" in any letter case; 43 with a capital |
| One scan judge | 54 parts: 41 of the 50, and 13 that do not hold the word, such as "both agents" and the files Codex reads |
| Two scan judges, the 8 delivery slices, 48 of the 50 | 52 parts by either, 48 by both. Of faults alone: 46 by either, 44 by both |

- Both judges left out the same 8 word-holders: seven rules that state what Codex does, by its documentation, and
  one decision whose Rationale cites a loop that Codex showed. [E] The change makes none of them false.
- Each judge missed one further part that the other reported: 07a2dce8 and dd7e6d6a, both in install.md.
- Cost of judge 1: 720,858 tokens over 11 sessions; the slowest slice 497 s.

## 4. Failure cases

| Case | Today [M] | The algorithm |
|---|---|---|
| Unlinked contradiction, de1a6a06 | 15 whole reviews with nothing named; 0 flags | 3.4. Left over: a part made wrong that holds no dropped word, has no mark, and that every judge misses |
| Three statements that conflict only together after a merge | 30 conflicted files, 45 whole reviews; whether one of them reads the three together is not recorded [R r1-fable.md:40] | [M merge.ts] If the third rests on both, by a mark or by an earlier judgment: the tool asks its rests-on question with both new texts, and the pair. If nothing ties it to either: the pair alone, and the third is not in the packet. That needs two earlier scans to have missed the tie |
| An Open issues bullet added in a draft that nothing links | The draft is unconfirmed; 6 documents are flagged and stay buildable; 11 files re-open | [M cases-final.ts] Own rules of the 2 new parts; 2 rests-on questions, the bullet's and that of the requirement it names; one scan with both new parts in the centre, 707 pairs; the 3 code links of that requirement. The requirement's document is not confirmed until its rests-on question is answered: the mark carries it, not a closure |
| A paragraph wrapped again | 15 whole reviews, 12 documents flagged, 29 files | [M] No action |
| Two words swapped; a capital letter | 15 whole reviews, 12 flagged, 32 files | [M pilot] "same", 5 of 5: the own rules again, nothing else |
| An Open issues bullet removed while its issue stands | 15 whole reviews, 9 flagged, 21 files | [M cases-final.ts] The rests-on questions of the 2 requirements it named, and their 11 code links in 9 files. [E] One scan with the removed text in the centre |
| A source changed behind the same citation | Not attested; seen only if a re-opened review reads the source again | [M seed s6] Not seen either: 0 questions. Sources kept in the repository could be bound by content: owner's choice 9 |
| The verdict variance of the reproduction | 12 against 15, on faults older than the edit | Those questions are not asked again by this edit. When first asked they go to several judges, and a difference is settled on record. [M] On both disputed points the pilot's judges did not differ |
| New with this design: a wrong "same meaning" | — | G4 |
| New with this design: every judge of a scan misses the same part | — | The answer per part, the word and mark candidates, the sampled audit; the trial prices it |

## 5. How to show it is right

**The trial.**

- Snapshots: the bundle as it is, and one per seed. Harmful: s1, s2 (a marked chain), s3, s4 (a new uncovered
  case), s5 (a term definition changed under uses without a link), s6 (a changed source), s8, the three-statement
  merge, the bullet from outside. Harmless: c1, c2, c3. The seeds are on disk (section 7).
- Arms, three runs each, fresh sessions: A, today's whole reviews with no narrowing message; A2, today's with the
  message of PR #26; B, this algorithm with two judges of different producers; B1, with one judge.
- Reference: the seeds, and every fault that any run of any arm reports, settled by reviewers who ran no arm. One
  whole review is not a reference [R r4-brief.md section 2.3].
- Measures: faults found per run; false faults; agreement between runs on identical input, by document for A and
  by question for B; tokens, sessions, tool calls, elapsed time; for B the share of quotes found and of parts
  answered; and the same scan whole against in slices.

**It is refuted if** any of these holds:

1. A fault that A finds in 2 of 3 runs is missed by B in 2 of 3.
2. B's runs differ on identical packets as often as A's runs differ on documents. Today's mark: 3 of 15 documents.
   The pilot's: 1 of 48 pair answers, 2 of 46 fault reports on s1, 0 on s3 and on the reproduced edit.
3. Any "same" answer on an edit that changes meaning.
4. A merge after which the tool asks nothing, and a fault exists that A's reviews find.

Before it, with no reviewer: tests of the tool on keys, the carry of step 1, the merges of 2.6, removal, and line
endings (the Open issue at docs/delivery/enforcement.md:545).

## 6. Against the earlier rounds

| Earlier point | Now |
|---|---|
| My round 3: one whole review and 14 follow-up reviews per edit | Withdrawn. It kept 15 acts per edit that each ask "does the change bear on my document"; one scan answers that for all 353 parts with a record. It did nothing for verdicts that vary |
| My round 1: item-level binding "loses all coverage of dependence without a reference" | The scan is that coverage. Without it this design would be what I rejected |
| Kept from round 3 | Buildability reaches as far as today; an open question ends it; a later review never rewrites an earlier record; adoption forces no review; a trial first |
| Carbon's F1, three statements after a merge | 2.6 and section 4 [M] |
| Carbon's F2, a record that covers another document while it no longer applies | No judgment covers another; each key holds its own inputs |
| Carbon's F3, one review audits 14 documents with no receipt | The scan's receipt is per part, each quote checked, from several judges |
| Codex 1, in A -> B -> C a review of B after C changes does not show that A still agrees with C | The scan puts the change of C before every part of A. A is judged against C itself, not through B |
| Codex 3, an empty flag list proves nothing | The scan runs whatever the flags say |
| Codex 5, "a fresh judgment or a former one with identical complete inputs, norm and scope"; a changed side compared with all counterparts, unchanged ones included | That is N1, and the scan. This design is Codex's design 2 taken down to the judgment, recorded as the composite it is |
| Codex 1 and 6, the promise is literal; nothing may look buildable on a local review | The literal promise goes (G1): owner's choice 1. No local-only state exists |
| Codex 7, a blind trial | Section 5 |

## 7. How the numbers were made

Scripts: `meeting/fable-work/r4/`. Data: `meeting/fable-work/r4/data/`. Seeds of round 3:
`meeting/fable-work/seeds/`.

| Figure | Script |
|---|---|
| Parts, marks, pairs | `inventory.ts` over `parts.ts` |
| Today per edit, at baf16be | `today.ts`: inserts "Indeed" in each of 263 Statements, runs `status` and `check` of 0.5.1, restores |
| The questions a change opens, their packets' bytes | `model-final.ts`: keys from content, a base store, each edit's new keys |
| Named cases, with 0.5.1 run on each | `cases-final.ts` |
| Merged branches, in the model and in git | `merge.ts`, on the first model |
| Code links today against the changed item's | `codelayer.ts` |
| What each confirmer of the reproduction was shown | `coverage.ts`: lines of the 15 documents found in the results of the session's top-level calls |
| Parts that hold "codex" | `codexcount.ts`, `lex.ts` |
| The pilot's packets | `packets.ts`; the slices were cut from the whole scan packets at part headings |
| The pilot's scores and costs | `score.ts` over `data/pilot-*.json` and `data/scan-out/` |

- Who ran what. I ran the first deterministic scripts and started the judges. After the owner's instruction
  during the round, every run went to Opus sub-agents: they re-ran `inventory.ts`, `model.ts` and `merge.ts` with
  identical output, wrote `codelayer.ts`, `coverage.ts`, `codexcount.ts` and `score.ts`, scored the pilot, and
  re-computed every figure of this report from the data. Three Sonnet and two Fable judge sessions predate the
  instruction; every scan judge is Opus 5.5.
- Three models. `model.ts`, the first, had a whole-document question, left the bullets that name a part out of
  its rests-on packet, and failed to find footnote definitions. `model-inbound.ts` adds the bullets;
  `model-final.ts` also finds the footnotes, a median of 164 bytes per edit. The report uses the last, without
  the document question. With that question the first model gave: packets but the scan median 39,127 bytes, all
  packets median 378,711, upper bound mean 11.1 and max 82 parts.
- The model has no "effect" answers, so its counts stop at the direct relations; the upper bound of 3.1 follows
  marks at any depth. Its scan is counted as the whole bundle, 338,201 bytes, and the changed part.
- "Shown" in `coverage.ts` means present in what the model received, not read with care.
- Tokens are the harness's totals per session; a session that hands in a file makes two requests, so its packet
  is counted about twice.
- Nothing was built or patched. Nothing was committed.

## 8. The choices only the owner can make

| # | Choice | Options | My recommendation |
|---|---|---|---|
| 1 | The unit of trust | The judgment: a confirmation is the sum of recorded answers by several actors at several times (G1 to G3). Or the whole review by one actor, as today, with the common material read once for the group, as Codex's design 1 | The judgment, if the trial does not refute it |
| 2 | How many judges, and who | Two of different producers; three of one; one with the audit | Two of different producers, and the person for a product choice |
| 3 | What a "same meaning" answer may carry (G4) | Every relation of the old text; nothing, so that every changed byte takes the scan | Every relation |
| 4 | The audit that replaces the accidental second look (G2) | None; a share of standing judgments at each merge; all before a release | A share at each merge, the rate set after the trial |
| 5 | Rulings on the norm, and the first one | Under rule 8a, may an order of checks that no Statement states be assumed? If not, main holds the faults of 3.2 and 3.3 and they are corrected. If so, the order is written down once | The owner rules. I would not assume an unstated order |
| 6 | `status` and `verified` in the documents | Gone, shown by `status`; or written by the tool at a release for readers without it | Gone |
| 7 | Adoption | Read the 15 standing records as answers, 0 reviews, their misses included; or one first pass of the pair questions, the size of one round of today's promise | The first pass, once, as arm B of the trial on the bundle as it is |
| 8 | How far a scan reads | The whole bundle; or the documents that reach the change or are reached by it, as closures do today | The whole bundle |
| 9 | Sources kept in the repository | Bound by content, so that a changed source opens the questions that cite it; or as today | Bound |
| 10 | Order | The trial first, then the build; or the parts that change no guarantee first: content as Markdown reads it, parts, the candidates by mark and by word in `status` | The trial first; nothing in the first step needs it |
