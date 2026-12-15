# Round 5: Fable

Marks: **[M]** measured (script or data named; under `fable-work/r5/` unless said), **[R file:line]** read,
**[E]** estimated or argued. Files named without a folder are in the meeting folder. `format.md`, `code-review.md`
and `confirmation.md` are the files of `src/instructions/norm/` in my copy at baf16be; `AGENTS.md` and the paths
under `docs/` are those of that copy; `repro/README.md` lies beside the meeting folder.

## 0. In short

**Purpose.** After a change, the product demands exactly the work the change makes necessary, gives the verdict
that the same input always gets, and leaves the agents no more work than that. "15 documents re-open" is the
symptom. The root, stated alike by all four: the product keeps one verdict per document over everything the
document reaches, and no record of the single judgments and of what each rested on [R r4-codex.md:1;
r4-neon.md:12; r4-carbon.md:18; r4-fable.md:20].

**Results of this round.**

1. The four round 4 designs are one design in 12 points (section 1).
2. The three disagreements are narrower than they read, and measurement settles most of them (section 2):
   - **a.** Two different stops were treated as one. "Same meaning" (mine): **I withdraw it.** [M] On the bundle's
     real history it would have ended 2 of 476 part changes (0.4%; at most 3.9%). Only equal structure ends a
     change without a question, as Codex says. "What the part demands is unchanged" (Neon, mine): keep it for
     documents, where the scan still reads every part; for code it is the owner's choice between three measured
     levels: mean 2.5, 5.0 or 8.3 files per edit, against 11.9 today.
   - **b.** Neither as written. One question per change over the whole bundle, not 15 verdicts drawn again; but
     recorded as Codex demands: the whole bundle as its premise, the answers per part as accepted lemmas, rules
     about a set as obligations over the set. [M] Marks lead to 3 of the 68 parts that judges reported, so every
     design needs the search. [M] One packet with all 15 documents named 16 to 48 of the 50 parts that hold a
     dropped word, per run; slices and shards 41 to 50. What a judge is handed is not what it reads.
   - **c.** The machine can decide which questions exist and which answers still stand, for everything: over 99%
     of the standing answers per edit [M]. It can decide the answers only where the format gives structure. A
     typed frame would cover rule 8a among the 64 of 179 requirements that name a command; 115 name none [M].
     No lever ends the search for an unmarked dependence: that search is rule 2 itself.
3. A correction to round 4's yardstick [M]: no real commit is a one-word edit. The 16 commits that touch the
   bundle since 2026-11-08 changed a median of 5.5 and up to 253 parts each; 5 of 481 part changes were white
   space only. The trial must replay real change sets (section 3).
4. Changed since my round 4 report: the "same meaning" stop and give-up G4 are gone; code starts at level B, not
   A; I take Codex's bookkeeping of premises, his selection premise and his set-level obligations, Neon's pinned
   candidates and Carbon's check on the siblings of an exclusion list; for `verified` I join the other three.
5. The owner's choices (section 4), kept only where the evidence cannot settle them and they change what the
   product guarantees or costs: what "confirmed" attests; the bar for the trial; one agent or two producers;
   whether a judged "unchanged" may spare a code review; whether unchanged text is read again; the status when
   two failures of one command meet. For the last, a new measurement [M]: the installed tool follows no order
   of statuses. With a wrong token, exit 2 wins against an invalid configuration and an unreadable scan, exit 1
   against a symbolic link at the record directory or the lock.

## 1. The joint design

Where all four round 4 reports agree.

1. **Root.** One verdict per document over its whole closure; the single judgments and their inputs are not
   represented [R r4-codex.md:1; r4-neon.md:12; r4-carbon.md:18; r4-fable.md:20].
2. **Unit.** The bundle is cut into parts that cover every byte. From the norm the tool derives typed questions
   about parts; the whole review of a document is no longer the unit [R r4-codex.md:74,78; r4-neon.md:21,23;
   r4-carbon.md:110-133; r4-fable.md:133-137]. Carbon keeps one question per document for the closure
   [R r4-carbon.md:135-141]; see point 6.
3. **Reuse on identical input.** An answer stands while its rule, scope and inputs are the same. Nothing is asked
   again because something else changed [R r4-codex.md:94; r4-neon.md:210,267; r4-carbon.md:50;
   r4-fable.md:92-93].
4. **Machine first.** A re-wrap or a CRLF that leaves the parsed structure equal opens nothing. The tool lists
   the candidates for term uses, for exit statuses that overlap on one command and for use-case steps. Sources
   kept in the repository are bound by content [R r4-codex.md:98,137,163; r4-neon.md:143-145,162-176;
   r4-carbon.md:35-37,78-79; r4-fable.md:168,475].
5. **Closed packets.** The tool builds each packet: exact old and new text and the parts the question needs; no
   Git, no exploring [R r4-codex.md:72,100; r4-neon.md:255; r4-carbon.md:53; r4-fable.md:133-137].
6. **The whole prose, read once per change.** A change is put against every part of the bundle, marked or not;
   an empty flag list proves nothing. The prose is read once for the change, not once per document
   [R r4-codex.md:102,112,126; r4-neon.md:227-240; r4-carbon.md:169; r4-fable.md:34,136]. How the result is
   recorded differs: 2b.
7. **Removals and incoming issues.** Removed text is kept and judged against what remains. A bullet whose
   `Affects:` newly names a part opens that part's judgment [R r4-codex.md:90,141-142; r4-neon.md:323;
   r4-carbon.md:129-133,153; r4-fable.md:150].
8. **States and settlement.** Besides pass and fail there is a disputed or undecided state. A dispute is settled
   once, on record, and the ruling is reused, not drawn again [R r4-codex.md:60,104; r4-neon.md:162,168;
   r4-carbon.md:407; r4-fable.md:471].
9. **Computed states, composite provenance.** Confirmed and buildable are computed from the answers. A
   confirmation becomes the sum of answers by several actors at several times; the owner must accept that
   [R r4-codex.md:64,110,184; r4-neon.md:368; r4-carbon.md:261,279-280; r4-fable.md:467].
10. **Evidence store.** Immutable, named by content, merged by union, checked jointly on the merged state;
    a version per rule and per format; a migration is a checked transformation [R r4-codex.md:153,157;
    r4-neon.md:239,374; r4-carbon.md:402-404].
11. **No accidental second look.** Without repeated whole reviews, a fault missed in unchanged text is not
    looked for again by chance [R r4-codex.md:161; r4-neon.md:302; r4-carbon.md:261; r4-fable.md:267]. Codex,
    Neon and I put a deliberate audit in its place [R r4-codex.md:190; r4-neon.md:302; r4-fable.md:470]; Carbon
    names the loss only.
12. **Before adoption.** Settle the reproduction's two disputes as recorded decisions (the order of exit
    statuses under rule 8a; "setting"). Run a blind trial with seeded faults and repeated runs. Say plainly that
    for free prose no design proves exact necessity [R r4-codex.md:120,167-171,185; r4-neon.md:268,373,376;
    r4-carbon.md:269,288-290,309; r4-fable.md:471,476].

## 2. The disagreements

### 2a. May a model's answer stop further re-checking?

**As written.**

- Codex: only a specified transformation with checked preconditions; never a free-form model classification.
  An agent's bare "unaffected" does not shrink the premises; it may propose "a narrower lemma whose adequacy
  must itself be accepted or checked" [R r4-codex.md:92,94,98]. For code, clearing all 21 files "because an
  agent said 'harmless'" is too coarse [R r4-codex.md:149].
- Fable: a "same meaning" answer ends the change [R r4-fable.md:133,164]; an answer on a part that rests on the
  change says whether the change goes on [R r4-fable.md:80-81,125-127]; the risk is give-up G4
  [R r4-fable.md:270-271].
- Neon: `contract_changed`, true by default; false needs two unanimous passes and a witness
  [R r4-neon.md:217-223]; the risk for code is named [R r4-neon.md:306].
- Carbon: no model stop; equal parsed structure opens nothing [R r4-carbon.md:78-79]. Its narrower digest
  without `Alternatives:` was withdrawn [R r4-carbon.md:70,152].

These are three stops with different stakes.

| Stop | Asked about | What it ends |
|---|---|---|
| Equal structure | Nothing: computed | The change |
| "Same meaning" (Fable r4) | The changed part, before and after | The change: no rests-on question, no scan, no code |
| "Demand unchanged" (Neon, Fable) | An unchanged part that rests on the change | The spread beyond that part: further parts and their code |

**"Same meaning": what it lets through** [M t2.ts, score5.json]. 25 single edits on real parts, three Opus 5.5
judges each, the packet head of round 4. 16 change the meaning in a small way: a quantifier, "and" for "or" in a
condition, "only" removed, the target of a term link, a unit, an order, an actor, one member of a list, an exit
status, "before" for "after", a plural, "at least" for "at most", a footnote, one letter in a code span, a code
span's backticks, and one edit of blank lines and indentation alone that moves the end of a Statement out of
its item. 9 change wording only. 75 of 75 answers as expected. With round 4's packet [M r4-fable.md:329]: 24
meaning-changing edits, 88 answers, none "same"; 18 wording-only edits, 72 answers, none "changed". [E] 0 of 24
bounds the rate at which every judge passes a real change at 11.7% (95%; 1 - 0.05^(1/24)). A probe of this
size cannot show less.

**"Same meaning": what it saves** [M census.json a5; t3.ts, t4.ts; score5.json, score6.json]. The bundle's
history holds 481 changed parts (rule 15, decision 69, requirement 328, term 33, use case 25, Purpose 11), all
in the 16 commits since 2026-11-08.

| Difference between before and after | Parts | Judged | "Same" |
|---|---|---|---|
| White space only | 5 | 5, two judges | 5 |
| Case or punctuation only; word order only | 0; 0 | | |
| Up to 3 word tokens | 57 | 57, two judges | 2 |
| 4 to 10 word tokens | 182 | 80: 20 by two judges, 60 by one | 0 |
| More | 237 | 70: 10 by two judges, 60 by one | 0 |

- The two "same" answers are one edit made in two parts: "the command" becomes `emberdeck instructions`.
- Where two judges answered, they agreed on 92 of 92 cases. The judges do say "same" when it is so: 27 of 27 on
  the wording-only edits above.
- [E from M] A model's "same meaning" would have ended 2 of the 476 changes that are more than white space: 0.4%;
  at most 18.6 parts, 3.9%, at 95% (exact bounds 3.7% and 4.2% for the two sampled classes). The 5 white-space
  changes need no model.
- So Codex's rule costs the full path for about 2 part changes in 476: a median of 354,171 bytes per judge in
  place of 10,954 [M r4-fable.md:287,291].

**"Demand unchanged": what it gates** [M census2.json b1; r4-fable.md:288,293].

| Per changed item, 263 items | median | mean | p90 | max |
|---|---|---|---|---|
| Code files: the item's own links | 2 | 2.5 | 5 | 19 |
| and those of the items that link it directly | 4 | 5.0 | 10 | 23 |
| and one step more | 4 | 6.5 | 15 | 30 |
| and those of every item that reaches it by item links | 4 | 8.3 | 21 | 39 |
| Today's tool | 8 | 11.9 | 28 | 46 |
| Rests-on questions, with the stop | 3 | 3.0 | 5 | 33 |
| Parts reached by marks of every kind, without it | 5 | 24.2 | 67 | 152 |

Unlike the first stop, this one carries the saving on the code side. Without it the code work is today's.

**"Demand unchanged": what it lets through** [M je.ts, score7.json]. 16 cases on real pairs: part X is edited so
that its meaning changes; part Q links X and is untouched; the question is whether what Q demands changes. The
classes were fixed before any answer was read. Two Opus 5.5 judges; they agreed on 16 of 16. A third session did
not end inside my harness's time limit and was not repeated.

- 8 cases where Q's demand depends on what changed: a term's scope, a value or a procedure that Q takes from X,
  the scope of an exception (one of the 8 arguable). "Changed" in 16 of 16 answers.
- 8 cases where it does not: only X's Rationale changed; a detail Q does not use; X linked as background (one
  arguable); X's own exit status where Q only yields to X. "Unchanged" by both judges in 6. In the 2 of the last
  kind both said "changed": an excess question, not a miss.
- No false "unchanged". [E] 0 of 8 bounds the rate at 31% (95%). That is weak.
- Neon's runs [R r4-neon.md:317,522]: 25 of 25 equal answers on referrers that pass; in s2 the answer "changed"
  carried the change to the second step in 2 of 2 runs.

**Position.**

| Stop | Position | Why |
|---|---|---|
| Equal structure | Keep. All four have it | [M] 5 of 481 real changes. It needs its own specification and test (T3): the white-space edit above must come out "different" by computation and never reach a model as "white space" |
| "Same meaning" | **Withdrawn**, and G4 with it | Right in every probe, but it would have applied to 0.4% of real changes. The owner's rule is that lower cost is a bonus, not a trade; here there is almost no cost to trade |
| "Demand unchanged", documents | Keep | A wrong "unchanged" at Q hides no part beyond Q: the scan puts every part against the change whatever the marks say (2b). It spares only the second, closer question for parts no scan judge reported. Neon says the same [R r4-neon.md:306] |
| "Demand unchanged", code | The owner's choice of a level (4.4). I recommend B now, A after the trial | No second reader exists for code; a wrong "unchanged" leaves code unreviewed, which is Codex's objection, and 8 cases cannot dismiss it |

- The three levels for code, in mean files per edit: **A** the answer decides from the first step, 2.5; **B** the
  code of the direct referrers is always reviewed again and the answer decides beyond, 5.0; **C** no stop, 8.3
  by item links and 11.9 as today. The reproduced edit: 21 files today, 7 under B, 3 under A
  [M r4-fable.md:309].
- In every case the answer is evidence, not a label: its own record and key (X before and after, Q, the rule's
  version), every judge agreeing for "unchanged", "changed" on any doubt, shown as attested in `status`
  [R r4-codex.md:62], first in the audit's sample. That is the accepted lemma of Codex's own text
  [R r4-codex.md:92]; what he rules out is the bare label.

### 2b. The search for an unmarked dependence

**As written.**

- Codex: an opaque judgment without justified narrower dependencies has the full subject, the full closure, the
  terms and the sources as premises; "This can still cause broad review. It is the honest fallback"
  [R r4-codex.md:92]. The selection of premises is itself a premise [R r4-codex.md:90]. A joint invariant is one
  obligation over the set; pairs cannot replace it [R r4-codex.md:96,126]. One session may serve several
  conclusions [R r4-codex.md:102].
- Fable: one scan per change, the changed parts against every other part, an answer per pair
  [R r4-fable.md:136,166-171]; three or more statements that fail only together are not guaranteed
  [R r4-fable.md:256].
- Neon: the change against four shards that hold all prose, the likely parts pinned on top
  [R r4-neon.md:227-240].
- Carbon: one obligation per document over its closure, answered in one packet with all 15 documents
  [R r4-carbon.md:135-141,169].

**Measured.**

1. **Every design needs the search** [M census.json a4]. Of the parts that round 4's scan judges reported as
   bearing on a change, marks lead to, directly or by a chain: seed s3, 2 of 3; the reproduced edit, 1 of 9,
   over four links; seed s1, 0 of 56. In all 3 of 68.
2. **Bytes do not separate the designs** [M r4-fable.md:46; R r4-carbon.md:169; r4-neon.md:341]. Read once per
   judge: the scan 338,929 bytes; Carbon's packet 383 to 527 KB; Neon's shards 252.6 KB. The closure as premise
   costs 5,073,015 bytes only if each document's judgment is asked by itself, which Codex does not require
   [R r4-codex.md:102].
3. **What separates them is how many verdicts are drawn again.** With the closure as premise, any change
   uncovers every judgment that has it: on this bundle all 15 documents on 263 of 263 edits
   [M r4-fable.md:20]. The scan draws one answer per pair of the change and a part, 352, and leaves the rest
   standing. Drawing again is what made the reproduction's verdicts differ: 15 against 12 documents confirmed
   on identical input, the 3 rejections for text the edit did not touch [R repro/README.md:21,27-31], and
   copy 2 rejected in one document what it confirmed in another [R r4-carbon.md:15]. [E] 3 such rejections in
   30 whole reviews is 10% per review; at 15 reviews per edit, 79% of edits would meet at least one
   (1 - 0.9^15). Codex's own rule is that an accepted judgment "is not re-litigated during an unrelated
   change" [R r4-codex.md:104]; with the closure as premise no change is unrelated.
4. **What each misses, per part**, on seed s1: 50 parts hold the word "Codex" and no mark leads to any
   [M data/carbon-s1-score.json, over Carbon's saved runs; r4-fable.md:337,363-366; R r4-carbon.md:361;
   r4-neon.md:430].

   | Packet | Judge | Of the 50 parts, named |
   |---|---|---|
   | All 15 documents in one, 526,548 bytes | Opus 5.5, 2 runs | 16; 16 |
   | The same | Gemini 4 Carbon, 3 runs | 37; 48; 34. By all five runs 14, by any 48 |
   | 11 slices | Opus 5.5, 1 judge | 41. A second judge on 8 of the slices missed the same 8 |
   | 4 shards, likely parts pinned | Gemini 4 Neon | 49 in run 1; 50 in runs 2 and 3 |

   Every run of every row gave the verdict "fail". [E] Judges and prompts differ between the rows, so this is
   not a clean comparison. All rows say the same two things: the verdict about the change is stable; the list
   of touched parts is not, and it is shortest when everything sits in one packet. "The whole closure was the
   premise" says what the judge was handed, not what it read: a confirmer of the reproduction was shown 26 to
   63% of the bundle [M r4-fable.md:255].
5. **By construction** the scan does not see a fault that needs the change and two other parts in different
   slices [R r4-codex.md:126], a part whose demand changed without its text and that no judge reported
   [R r4-fable.md:256], or a fault older than the change (left to the audit, point 11). The closure premise
   misses nothing by construction and, in practice, what the first row shows.

**Position: neither as written; the two fit together.**

- **From Codex, the bookkeeping.** The scan is an obligation, "the change agrees with every other part", and
  its recorded premise is the whole bundle: every part's content, the term definitions, the rule's version.
  Every key holds the result of the query that chose its packet, so a new part or bullet that matches changes
  the key [R r4-codex.md:90]. A rule that speaks about a set gets one obligation over the set, not pairs:
  use-case coverage, "any case the change creates that no item covers yet" [R format.md:148-153], an
  at-most-one rule. Rule 8a and the confirmation's own wording speak of pairs [R format.md:129-131;
  confirmation.md:14-15].
- **From Fable, Neon and Carbon, the question.** One question per change about its effect on each part, not 15
  verdicts drawn again. Its answers per part are the lemmas of [R r4-codex.md:92], accepted as every opaque
  judgment of his design is: attested, with its provenance, open to dispute [R r4-codex.md:104].
- **From the measurements, three rules.** Packets are cut small and the tool pins the candidates it has (marks,
  shared words, commands, exit statuses); the trial sets the size. "Touched" counts when any judge says it,
  "untouched" only when all do. The loop closes: each reported part is corrected or ruled on, each correction
  is a change and is scanned, and a change is confirmed when a scan of the final state reports nothing new.
- **What no design removes:** a dependence that no mark, no word and no judge finds. Handing over the whole
  closure does not find it either: 16 of 50.

### 2c. How far can the machine's share grow, and at what loss?

Two things can become the machine's: which questions exist and which answers still stand; and the answers.

| Lever | What the machine then decides | What is lost, or left |
|---|---|---|
| 1. Keys on the inputs: the joint design, no change to the format | Per one-part edit, every standing answer the change does not touch: 61,776 of 62,128 pair answers (99.4%), 352 of 353 own-rules answers, all but a median of 3 of 315 rests-on answers and of 2 of 664 code links [M r4-fable.md:20,45,133-137] | One actor and one time per document (4.1) |
| 2. Equal structure | 5 of 481 real part changes [M a5] | Nothing, if "structure" is the tool's own reading (T3) |
| 3. Candidates for term uses, rule 2 | 320 parts by 32 terms, 10,208 pairs: 674 linked and 8,814 without the label or its head word, so 9,488 decided (92.9%). Left: 97 with the label unlinked, in 88 parts, and 623 with the head word only [M a3]. Carbon counts the same 97 [R r4-carbon.md:31-34] | The answer for the 720 stays a judgment, once per part and definition. Recall hangs on the matching rule: the reproduction's "setting" in 1cffc6ad is in neither class when only plural endings are tried [M a3]; Neon's alias rule finds it at 115 candidates [R r4-neon.md:22,167] |
| 4. Candidates for rule 8a | Of 15,931 pairs of requirements: 1,473 (9.2%) name commands and share none; 543 (3.4%) share one, 41 of them with different exit statuses, 33 with no reference either way. Per command: confirm 21, install 9, status 3, check 1, instructions 1, which is Neon's 35 [M a1; R r4-neon.md:373] | 13,915 pairs (87.3%) have a side that names no command. Of the pilot's 4 judged faults [M r4-fable.md:329-333] the list holds 3; 23831160 with dd46ac72 is outside, since "Fail on an unreadable scan" names no command. Carbon's check on the siblings of two exclusion lists holds all 4, because there a mark exists [R r4-carbon.md:27-29]. A list says where to look: the other 30 of the 33 have not been judged |
| 5. Required marks; a finding turned into a mark | Rule 2 already demands the mark [R format.md:105-106] and the tool cannot check it [R format.md:165]. A relation that a scan finds and the settlement accepts becomes a reference or a ruling; from then on the tool derives that question itself. Unmarked today: 65 of the 68 reported relations [M a4]. Exactly 3 decisions are named by no part, de1a6a06 among them, Neon's same 3 [M census2.json b2; R r4-neon.md:80]; 53 requirements are named by no other part | The search does not end: it is rule 2, asked for the pairs with a changed side, and a missing mark is the very fault it looks for. Work for authors: s1 alone needs about 50 references to one decision, or one scope mark on the decision [R r4-neon.md:172] that makes the tool ask every part of four documents; 48 of the 50 are there: 22, 8, 14 and 4 [M data/factcheck-figures.json] |
| 6. A typed frame and a recorded precedence for operational requirements | 175 of 179 Statements hold exactly one BCP 14 keyword [M a2], so "actor MUST outcome on trigger unless exceptions" fits. With command, condition and outcome typed and one recorded order of failures (4.6): the 1,473 pairs and the 41 exit conflicts are decided, the 33 exclusions need not be written pair by pair, exclusion lists are checked for symmetry | 115 of 179 requirements (64%) name no command: each needs a declared domain or stays outside. Conditions inside one command stay prose: the other 502 of the 543 pairs. The order ranks failures, not their messages or files. The frame must agree with the prose: one more own-rules question per requirement [R r4-codex.md:94] |
| 7. Code reviewed against Statements only | 43 of 412 real item changes (10.4%) left the Statement as it was [M a5]: they would re-open no code, with no model | A change to the norm [R code-review.md:9-11]. A duty written into a Rationale is invisible to code review until the own-rules review moves it |
| 8. A restricted language | Rule 8a and the completeness of cases, for typed requirements, by a finite checker [R r4-codex.md:82] | The 84 rules and decisions state sources and choices, not cases. Rules 2, 4 to 7, 8b and 14 and the support by sources stay judgments. The documents stop being the prose that people and agents read [R AGENTS.md:36-39] |

**Position.**

- Take 1 to 4, and "a finding becomes a mark" of 5, now. They change no guarantee and lose nothing.
- The order of failures that meet is the owner's (4.6); it removes the reproduction's dispute at its root. Scope
  marks on the 3 decisions that nothing names: take them (4.7).
- Put the typed frame (6) and the Statements-only code review (7) into the trial as arms; adopt neither before.
- Do not restrict the language (8).
- What grows is not the number of questions the machine answers per edit: a one-part edit still asks its own
  rules, what rests on it, the scan and its code. What grows is the number of answers that are the same every
  time. Of the format's own list of what review must decide [R format.md:165-167], structure takes over only
  the step references (146 of 146 steps decided [R r4-carbon.md:89]), rule 8a among typed requirements, and
  the candidates of rule 2.

## 3. What a trial must show, and what refutes the design

No build is needed: packets by script, judges by hand, as in the pilots. Arm A: whole reviews as 0.5.1 instructs.
Arm B: the joint design. A blind key held by a third party; judges of two producers.

| # | The trial must show | The design is refuted if |
|---|---|---|
| T1 Same input, same verdict | Each arm three times on identical snapshots, PR #26 step 3 among them. B's confirmed parts and its findings after settlement are equal in all runs | They differ, or B varies as much as A |
| T2 Recall, blind | On the 12 seeds and controls of rounds 3 and 4 and on new unlinked seeds: no state that B confirms holds a seeded fault; per part, the union of B's judges finds what A finds | One seeded fault in a confirmed state; or A finds a part that B's union misses |
| T3 The stops | (i) Equal structure: random re-wraps, CRLF, indentation and blank-line edits of every part; "equal" by the comparison implies an equal reading by the tool's parser and by a Markdown renderer. (ii) "Demand unchanged": at least 60 seeded cases with code, of the kinds of 2a; no "unchanged" by every judge where the demand changed (0 of 60 bounds the rate at 4.9%) | (i) One counterexample. (ii) One such answer: then level B or C for code |
| T4 Slice size and judges | Recall per part against packet size (one packet, 4 shards, 8 to 11 slices, one document) on at least 10 unlinked seeds, with and without pinned candidates, by two producers on identical packets; a size at which the union of two judges names every seeded part | No size does. Then "untouched" cannot rest on a scan, and Codex's broad fallback stands |
| T5 The loop | After the author corrects what the first scan of s1 reported, the next scan reports the parts the first missed (in round 4 the same 8 for both judges), or the settlement rules them untouched | A fault of the blind key survives two rounds |
| T6 Joint cases | Seeds where three statements fail only together, placed in different slices, and a merge of two valid branches: caught by an obligation over the set or by the scan of the merge | One is confirmed |
| T7 Necessity | Per case, the actions each arm demands, marked necessary or not by the key | B demands a review of a judgment whose inputs did not change; or more unnecessary actions than A |
| T8 Real change sets | The plan replayed over the 16 commits since 2026-11-08: a median of 5.5, a mean of 30.1 and up to 253 changed parts per commit, 333 parts added in all; one commit changed exactly one part [M a5]. Questions and bytes per commit, both arms | B costs more than A on real commits; or the settlement sends people more questions than they can rule on in the time A takes |
| T9 Cost, measured | Sessions, tokens and time per case, both arms, with one, two and three judges | Nothing; it informs 4.2 to 4.5 |
| T10 The first pass | Arm B on the bundle as it is, the pairs in both forms of 4.5: bytes, sessions, and the faults found that the 15 standing records passed | Nothing; it sets the rate of 4.5 |

T2 holds both gates; which one decides is the owner's (4.2).

What the pilots of rounds 4 and 5 are not: few judges, almost all of one producer; packets written to the
designer's specification; 25 and 16 constructed cases; one bundle; a history of one month.

## 4. The owner's choices

Kept here: a choice that the evidence cannot settle and that changes what the product guarantees or costs. For
each: why the evidence stops short, the options with what each gains and loses, and my recommendation. The
choices of the four round 4 reports that the evidence settles or that change nothing are in 4.7, with the reason.

### 4.1 What "confirmed" attests

Listed by Codex 2, Neon 1, Carbon 1, Fable 1.

- **Today**, by the owner's decision of 2026-11-17: a review covers a whole document, its closure and the term
  definitions, and a change to any of them ends the confirmation [R docs/trust/trust.md:60-65].
- **Why the evidence stops short.** A trial can show whether the recorded answers find what whole reviews find
  (T1, T2, T7). It cannot show whether the owner accepts a confirmation that no single actor made at one time.

| Option | Gains | Loses |
|---|---|---|
| A. Keep: one actor's fresh whole review of each document whenever anything it reaches changes | No rule about what a part depends on [R docs/trust/trust.md:64-65]. `verified` names one event. Every edit reads everything again: in one of two runs that brought up 3 older points [R repro/README.md:27-31], which judges call faults once the reading is stated [M r4-fable.md:331-334] | [M] 15 of 15 documents re-open on 263 of 263 one-item edits; 5,073,015 bytes per judge by the promise; 30 findings and 30 field edits [r4-fable.md:20,46,48]. The same input ended with 15 and with 12 documents confirmed [R repro/README.md:21]. The whole reading is nominal: a confirmer was shown 26 to 63% of the bytes [M r4-fable.md:255] |
| A2. The same 15 reviews in one sitting on one shared packet (Codex's design 1, Carbon's 1B) | Keeps one actor and one time. Carbon measured 10 to 26 times fewer prompt tokens than the reproduction, and the expected verdict in 27 of 27 and 8 of 8 runs [R r4-carbon.md:397-398] | Every edit still draws every verdict again. One packet with everything is where judges named the fewest parts: 16 to 48 of 50 (2b). The 30 field edits stay |
| B. The sum of recorded answers, each standing while its own inputs are the same (section 1) | [M] Per one-part edit over 99% of the standing answers stay, by computation (2c, row 1). Asked: the part's own rules, a median of 3 rests-on questions, one scan of 338,929 bytes, code in a median of 2 files [r4-fable.md:46,288,292]. A verdict is not drawn again, so the same input keeps it | No actor has read a whole document at one time, and `verified.by` and `verified.at` name no single event [R r4-fable.md:264-269]: `verified` then names the review of the document's own content [R r4-neon.md:282; r4-carbon.md:400]. Another actor's answer does not renew a person's confirmation [R r4-codex.md:161]. Unchanged text is not read again by chance (4.5). "Untouched" rests on a judge's reading of many parts at once: 41 to 50 of 50 named in slices or shards (2b). Three statements that fail only together, in different slices, are not seen by construction [R r4-codex.md:126] |

**Recommendation: B**, adopted only when the trial meets the bar of 4.2. Decision 6cc2f9db is then replaced, and
the losses of B are written into the documents as what a confirmation does not attest.

### 4.2 The bar for the trial, and what the product then states

Listed by Codex 1, Neon 9.

- **Why the evidence stops short.** No trial shows "no miss" for a judgment by a model. It gives a bound: [E] no
  miss in N cases bounds the rate at 1 - 0.05^(1/N), 4.9% at 60 cases and 1.0% at 300. Which bound is enough, and
  whether "no worse than today" is enough, is not a measurement. It is fixed before the trial, so that the result
  cannot move it.

| Option | Gains | Loses |
|---|---|---|
| A. Absolute gate: B is refused if it confirms one seeded fault, at a size N the owner sets | The product states a bound with its guarantee | A fault that today's method also passes would refuse B and keep the method that passes it. Today's method does not meet this bar: all 15 standing confirmations passed 3 pairs that 8 of 8 judges call faults once the reading is stated [M r4-fable.md:22,331-332] |
| B. Relative gate: on the same blind seeds B finds every part that A finds, and B repeats its own verdict. Neon's gate [R r4-neon.md:376] | The owner's rule as it reads: consistency and reliability kept, lower cost a bonus | What both arms miss stays unseen and unsaid |
| C. B as the gate, and the miss rate of both arms measured on N cases of each kind and written into the documents as the limit of the method | The gate of B; the limit is known and stated, as Codex asks [R r4-codex.md:62,183] | The larger trial. [E from M, section 5] About 7,100 tokens per case and judge for an effect question and 1,700 for a question on one part: 300 effect cases with two judges come to about 4.3 million tokens, 300 one-part cases to about 1 million. For scale, on another counter: one confirmation of the reproduced edit today read 7.0 and 9.6 million cache-read tokens [M r4-fable.md:311] |

**Recommendation: C with N = 60 for each kind of answer**, and a larger N where a miss costs most: the answers
that spare a code review (4.4). Section 3 states the strictest form, both gates; T2 changes with this choice.

### 4.3 Who must give an answer: any one agent, or two producers

Listed by Neon 4, Carbon 4, Fable 2.

- **Today**, by the owner's decision of 2026-11-16: any agent may confirm any document, the one it wrote
  included, because "Nothing measured shows that a second model finds more than a second review by the same
  model, and the rule would make every user run several models" [R docs/trust/trust.md:150-153].
- **Measured since.**
  - Closed questions (same meaning; does the demand change): judges of one producer gave the same answer in 133
    of 133 cases [M score5.json, score7.json]. No closed question went to two producers in my runs.
  - The verdict on a change: "fail" in 5 of 5 runs of two producers on one packet [M data/carbon-s1-score.json].
  - The list of touched parts, on that same packet: Opus 5.5 named 16 and 16 of the 50, 18 by either run;
    Gemini 4 Carbon 37, 48 and 34, 48 by any run [M data/carbon-s1-score.json]. A second run of the first model
    added 2 parts; each run of the other model at least 16.
  - Against it: with small packets and pinned candidates one model named 49 of the 50 in its first run and all 50
    in the two others [R r4-neon.md:430].
- **Why the evidence stops short.** One seed; the 50 are a word list, not a list of faults; and the price falls
  on every user, which no measurement weighs.

| Option | Gains | Loses |
|---|---|---|
| A. One judge for each new answer, any agent: the decision carried over | One agent is enough to use the product. The least work | What that model does not report in the scan, nobody looks at |
| B. Two judges of one producer for the answers that end work: "untouched", "unchanged" | A session that went wrong is caught | Twice the scan, 338,929 bytes per judge [M r4-fable.md:46], and twice the stops. Nothing measured speaks for it: 133 of 133, and 2 parts of 50 |
| C. As B, the two of different producers | The union where the lists differed most: 18 against 48 on the one packet measured | The work of B. Every user needs two producers. The tool cannot prove that two answers came from separate sessions [R r4-fable.md:203-204]: the actor is what `--by` names [R docs/trust/confirmation.md:167-168] |
| D. C for every new answer | The strictest | Twice everything. Nothing measured yet shows a second producer changing a closed answer |

**Recommendation: C for the scan**, on one condition: T4 repeats the difference on at least 10 unlinked seeds,
both producers on identical packets, with and without pinned candidates. If pinned packets close the gap for one
model, as Neon's runs suggest, A. In both cases the record names the producer of every answer, so that the rule
can change later without judging again.

### 4.4 Code: may a judged "demand unchanged" spare a code review

Listed by Neon 2.

- **Why the evidence stops short.** [M score7.json] No wrong "unchanged" in 8 cases, one of them arguable, by two
  judges: a bound of 31% only. Neon's runs gave 25 of 25 equal answers on referrers that pass
  [R r4-neon.md:522]. A trial of 60 cases can bound it at 4.9% (T3). Beyond that, two of the owner's own rules
  pull apart: strictness asks for C, "no action that is not necessary" for A.

| Option | Files to review per changed item: median, mean, p90, max [M census2.json b1] | Gains | Loses |
|---|---|---|---|
| C. Never: every file whose requirement reaches the changed item | 4, 8.3, 21, 39 by item links; 8, 11.9, 28, 46 as the tool counts today | No answer of a model stands between a change and a code review: today's guarantee | The reproduced edit re-opened 21 files, of which 3 hold a link to the changed item [M r4-fable.md:309] |
| B. Beyond the direct referrers | 4, 5.0, 10, 23 | The code of the changed item and of every item that names it is reviewed whatever a judge says. 7 files in the reproduced edit | A wrong "unchanged" by every judge leaves code two or more links away unreviewed |
| A. From the first step | 2, 2.5, 5, 19 | 3 files in the reproduced edit | The same wrong answer leaves the referrer's own code unreviewed |

- [M score7.json] 2 of the 8 cases whose demand did not change, one of them arguable, were answered "changed":
  that costs files, not safety.

**Recommendation: B now. A when T3 shows no wrong "unchanged" in the N cases the owner sets under 4.2.**

### 4.5 Text that no change touches: is it read again

Listed by Codex 4, 6, 8; Fable 4, 7.

- **Why the evidence stops short.** A second look finds faults: [M] 3 pairs on main that all 15 standing
  confirmations passed and that 8 of 8 judges call faults once the reading is stated, and "token" without its
  link, 3 of 3 [r4-fable.md:22,331-334]; one of the reproduction's two runs came upon two of these pairs by
  chance [R repro/README.md:27-31]. How often to look again is a level of risk. And the owner's rule is that the
  product demands no action that is not necessary: only the owner can say whether a second look is such an
  action or a guarantee [R r4-codex.md:190].

| Option | Gains | Loses |
|---|---|---|
| A. Never. The 15 standing records are read as the first answers; an answer stands until an input changes | No work that a change did not cause. Adoption costs no review | A miss stays until someone edits its text. The start holds the faults above. A source outside the repository is read again only when a part that cites it changes [R confirmation.md:13,20] |
| B. One full pass at adoption, then never | The start is as strict as the method | Nobody measured a full pass: 353 own-rules, 315 rests-on and 664 code-link questions and 62,128 pairs [M r4-fable.md:134-137]. [E] For the pairs, per judge: 5,073,015 bytes if each document is read with its closure as today, the form in which judges named the fewest parts (2b); 120 MB if each of the 353 parts is once the centre of a scan of 338,929 bytes [M r4-fable.md:46] |
| C. A sample of standing answers asked again at each merge, at a rate the owner sets; first the answers that ended a spread | An old fault is found at a known rate, not by chance. The product measures its own miss rate | Recurring work in proportion to the rate. A finding in text nobody edited: work that no change caused |
| D. A full pass at each release | The strongest | The cost of B at every release |

**Recommendation: B once, as arm B of the trial on the bundle as it is**, so that its cost and its yield are
measured (T10); **then C**, the rate set from that yield. Sources outside the repository are read again there
and nowhere else.

### 4.6 The status when two failures of one command meet

Listed by Codex 3, Neon 6, Carbon 5, Fable 5.

- **The gap.** Rule 8a allows no two Statements that oblige contradicting outcomes for the same case
  [R format.md:129-131]. `emberdeck confirm <path>` for a file must exit 1 when the token differs
  [R docs/code-linkage/code-review.md:123-125] and 2 while the configuration is invalid
  [R docs/code-linkage/declarations.md:157-158]; neither Statement names the other. The reproduction's two runs
  read that differently, one of them from the code [R repro/README.md:27-31; r4-fable.md:340-341]; told to assume
  no order, 8 of 8 judges call it a fault [M r4-fable.md:331,339-340]. Candidates of that shape: 33 pairs by
  shared command, 30 of them not judged [M a1]; 8 among the siblings of two exclusion lists
  [R r4-carbon.md:27-29].
- **Measured this round** [M order.sh, data/order.json]: the installed 0.5.1, a wrong token together with a
  second failure, each case in a fresh copy and run twice.

  | The second failure | Exit status of each alone | Both |
  |---|---|---|
  | An invalid configuration; a file | 1; 2 | 2 |
  | An unreadable file or directory of the scan; a file; 3 variants | 1; 2 | 2 |
  | A symbolic link at `.emberdeck` or at a directory of the record; a document; 3 variants | 1; 2 | 1 |
  | A symbolic link at the lock; a file | 1; 2 | 1 |

  The tool follows no order of statuses. It follows the order of its steps: what it reads, then the request,
  then where it writes. In each case it breaks one of the two Statements as written. A path that is neither a
  document nor a declaring file has no token and exits 2 whatever token is given: 105b6ba6 with bf70ea66, the
  pair on which the judges split 7 to 1 [M r4-fable.md:333], is no overlap in the tool.
- **Why the evidence stops short.** Which status a caller gets is the product's behaviour. The tool shows what
  exists, not what is wanted, and a document settled from the code is what "documents first" rules out.

| Option | Gains | Loses |
|---|---|---|
| A. Pair by pair, as rule 8a reads: the general Statement excludes the other's case and references it | No change to the norm | An order is still chosen for each pair, 8 to 33 times here. The work grows with the square: `confirm` alone has 13 requirements and 78 pairs [M a1] |
| B. One decision that orders the steps of a command, reading before the request before writing: the first step that fails gives the status | One item. It is what the tool does in the 4 overlaps measured, so no code changes | Rule 8a must take a stated order for an exclusion: a change to the norm, so for every bundle. Each failure requirement names its step. A caller with a stale token learns of a bad record directory only on the next call |
| C. One decision that orders the statuses: 2 before 1 | The simplest rule for a caller: "Exit 2 is the status every command gives when it cannot do what was asked" [R docs/delivery/delivery.md:651-652] | The tool changes in the 2 overlaps where 1 wins today: it must check where it writes before it compares the token |
| D. Leave it open | Nothing to decide now | Rule 8b then obliges each Statement to state only what holds under every candidate or to exclude the open case, and an Open issues bullet to name the candidates [R format.md:132-135]. A caller cannot rely on the status |

**Recommendation: B.** The typed frame of 2c, row 6, is the form in which the tool itself could check it: an arm
of the trial, not a part of this choice.

### 4.7 Not the owner's: settled, or changing nothing

| Choice of round 4 | Why it is not listed above |
|---|---|
| A "same meaning" stop (Fable 3) | Settled [M]: it would have ended 2 of 476 real part changes. Withdrawn (2a) |
| Equal structure in place of equal bytes (Neon 3) | Settled: all four have it, 5 of 481 real changes [M a5], and nothing is lost if "equal" is the tool's own reading (T3) |
| "Demand unchanged" on the document side (Neon 2, in part) | Changes no guarantee: the scan reads every part whatever that answer is (2a) |
| How far a scan reads (Fable 8) | Settled [M a4]: marks lead to 3 of the 68 parts that judges reported. The whole bundle |
| A restricted language (Codex 1, in part) | Settled [M a1; 2c, row 8]: 115 of 179 requirements name no command; the 84 rules and decisions state sources and choices; rules 2, 4 to 7, 8b and 14 stay judgments |
| Sources kept in the repository, bound by content (Fable 9; Neon 8; Codex 6, in part) | All four agree and nothing is lost. Outside sources: 4.5 |
| `status` and `verified` in the files (Codex 5, Neon 5, Carbon 2, Fable 6) | Follows from 4.1 and adds no new state: "confirmed" and "buildable" are two states already [R docs/trust/trust.md:47-52], and a consumer already reads `status` [R AGENTS.md:9]. Agents go on writing the fields [R docs/trust/trust.md:126-128]: those of the changed document, not 30 |
| Where the evidence is kept, and old text (Neon 7, Carbon 3, Codex 7) | Changes no guarantee when it is tracked like today's records. [E] The owner's rule of deletion [R docs/trust/trust.md:134-136] is kept if an answer is deleted with the text it was about; a past judgment can then be replayed from Git history only |
| Who rules on a split (Codex 4 and Neon 4, in part) | [M] Rare in the pilots: judges split on 1 of 6 rule 8a pairs, 7 to 1, and on none of 150 other closed cases (r4-fable.md:329-333; 2a). The existing rule covers it: a product choice goes to the user and is recorded [R AGENTS.md:17-18]; any other split shows a text that reads two ways, which the writer rewrites. T8 counts how often it happens |
| "setting" in install.md (Codex 3 and Carbon 5, in part) | Settled: 3 of 3 judges read it as the term without its link [M r4-fable.md:334]. One link [R docs/delivery/install.md:381] |
| Scope marks on the 3 decisions that nothing names (Neon 6, in part) | Take them: one line each, and no guarantee changes, since the scan reads every part with or without them. T4 measures the gain |
| A typed frame; code reviewed against Statements only (2c, rows 6 and 7; Carbon 5, in part) | For the trial: the evidence can settle both |
| The trial before the build (Neon 9, in part; Fable 10) | Nobody disputes it, and the pilots bound a miss at 11.7% and 31% only (2a). Its bar is 4.2 |

## 5. How the numbers were made

- **Who ran what.** Every script and every judge ran in Opus 5.5 sub-agents: 11 script sessions and 18 judge
  sessions that answered. One builder session and one judge session were ended by my harness's time limit and
  left nothing; the builder was run again, the judge was not. I designed the runs, fixed the expectations
  before any answer was read, and read the results.
- **Check of this report.** Two more Opus sessions checked the first draft (`data/factcheck-figures.json`,
  `data/factcheck-citations.json`): 48 measured figures, 44 as written and 4 corrected (two citations, two
  sentences on the history); 74 citations, 69 as written and 5 corrected (points 2, 6 and 11 of section 1; two
  entries of the former table of section 4). That check did not reach the citations under "Measured" in 2b and
  in the table of 2c; I read those lines myself in this round. Section 4 was written again after the owner's
  correction and checked by two further Opus sessions (`data/factcheck-section4.json`): 104 claims, 96 as
  written and 8 made exact: three citations, the range of the shards, one sum, the arguable cases, the two ways
  of rule 8b and the Git state of the test copies.
- **Scripts and data**, in `fable-work/r5/`: `census.ts` to `data/census.json` (a1 commands and exit statuses,
  a2 keywords, a3 terms, a4 marks against reported relations, a5 history); `census2.ts` to
  `data/census2.json` (b1 code by depth, b2 parts that nothing names); `carbon-s1.ts` to
  `data/carbon-s1-score.json`; `t2.ts`, `t3.ts`, `t4.ts`, `je.ts` to `data/packets/`; the judges' answers in
  `data/judge-out/`; `score5.ts`, `score6.ts`, `score7.ts` to `data/score5.json`, `score6.json`,
  `score7.json`; `order.sh` to `data/order.json` (4.6).
- **Exit statuses (4.6).** The installed `emberdeck` 0.5.1 as a black box, in copies of my copy under my job
  folder, each with a new, empty Git repository in place of its `.git`: one fresh copy per case, the current
  token read from `emberdeck status`, a wrong token made by changing its first digit. Each case ran twice with
  equal results. `emberdeck confirm` wrote records in those copies only.
- **Carbon's s1 runs** were read, not run: the packet and the five saved verdicts that r4-carbon.md:354 names,
  mapped to parts by item ID and by line. The numbers of fault entries equal Carbon's own, 25, 21, 25 and 15, 14
  [R r4-carbon.md:361,376]. A sixth run has a packet and no verdict.
- **Judges.** Each session got one packet file and nothing else and wrote one JSON file. Tokens per session, as
  the harness counts them (a session that reads a file makes two requests): the 25 edits 42,097 to 43,322, 88 to
  94 s; the history packets 54,097 to 74,595, 101 to 279 s; the 16 pairs 112,364 and 116,241, 544 and 551 s.
- **History.** 40 first-parent commits touch `docs`; 38 were compared part by part, the parts matched by ID,
  label or title. No commit before 2026-11-08 changes, adds or removes a part of these kinds; of the 16 since,
  13 do, and 12 change at least one.
- **Limits.** One bundle. Opus 5.5 judges only in my runs. The 50 word-holders of s1 are a word list, not a list
  of faults. The first comparison of 2b mixes judges and prompts. The bounds assume independent cases.
- **State.** My copy is unchanged: `git status --short` printed nothing after every sub-agent. Nothing was
  committed. The owner's checkout and the other copies were not written to.
