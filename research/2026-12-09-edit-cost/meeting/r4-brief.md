# Round 4: the best algorithm, after the reproduction

Facilitator: Claude (claude-opus-5-5). It takes no side and decides nothing; the owner decides policy.

## 0. The task (the owner's words, 2026-12-10, Korean, with a translation)

> 구현비용과 난이도를 떠나서 가장 효율적이고 정확하고 품질을 보장하며 비용을 최소화하는 최고의 알고리즘

Regardless of the cost and difficulty of building it: the best algorithm, the most efficient and accurate, one that
guarantees quality and minimises cost.

And from 2026-12-09, still in force: the product demands exactly the actions that are necessary and none that are not.
Every design is judged by that, for every kind of action it demands after a change (a whole review, a follow-up review,
a field edit, a record write, a code review re-opened, a flag, a merge conflict, a review at a version switch, anything
else). An action whose result an earlier action already established on identical inputs, norm and scope is excess
unless shown otherwise. Do not reject a design because it is large to build; reject it only if it misses a necessary
action or keeps an unnecessary one. "Quality" includes that a confirmation's verdict can be relied on (section 2.3).

## 1. What must be solved

1. One changed word ends all 15 document confirmations and re-opens code reviews, while the change touches few
   documents (section 2.1).
2. Each re-confirmation costs real work (section 2.2).
3. A confirmation's verdict is not reproducible: the same input gave different verdicts in two runs (section 2.3).
   Any design whose quality rests on reviews must say how its verdicts are made reliable, and how that is checked.

## 2. The situation

### 2.1 The mechanism (measured on main 114b863, agreed by all earlier participants)

- 15 concept documents, 263 items, 66 declaring files. The documents' links form one strongly connected component of
  15 (108 directed edges; still one component with item references alone), so every document's closure is the whole
  bundle.
- The term fingerprint hashes the whole documents its definitions' links reach; it changes on 263 of 263 Statement
  edits although no definition changed. Each of the two channels alone ends all 15 confirmations.
- One word inserted in each of the 263 Statements, alone: documents re-opened 15 always; documents flagged median 3,
  mean 4.9, p90 11, max 13; code files re-opened median 8, mean 11.9, p90 28, max 46 (of 66).
- `status` names the changed documents, not what changed in them. Every re-opened document gets a whole review by the
  printed instructions. 30 `check` findings and 30 field edits per edit; two branches with one edit each conflict in
  30 files. One version number governs both the binding and the flags' baseline.
- An unlinked contradiction raises no flag: in delivery.md de1a6a06 "First agents", dropping Codex contradicts 34
  items in five documents; 0 flags, 0 files.

### 2.2 The reproduction (2026-12-10, new; nobody in the meeting has seen it)

Case: step 3 of the switch to 0.5.0 (PR #26). code-review.md bf185aa7 "Record a code review": its Statement gains two
exclusions (dd46ac72, bf70ea66). The change is a correction and harmless to every other document.

Set-up: two copies of main (baf16be) with the Statement as before the edit and all 15 documents and 66 files
confirmed (actor `process:repro-setup`); then the edit; `status: draft` written where `check` named it. Four
confirmers per copy, by area as in PR #26 (code-linkage 3, delivery 4, trust 4, validation and project 4), Claude
Opus 5.5, fresh sessions, the PR #26 prompt with the PR #26 message: "review what changed and what is flagged".

| | copy 1 | copy 2 |
|---|---|---|
| `check` findings after the edit | 30 | 30 |
| documents not confirmed / flagged | 15 / 10 | 15 / 10 |
| code files re-opened | 21 | 21 |
| tool calls (4 confirmers) | 416 | 394 |
| output tokens | 84,793 | 95,936 |
| cache-read tokens | 6,997,548 | 9,643,367 |
| time per confirmer, s | 152 to 273 | 153 to 309 |
| documents confirmed at the end | 15 | 12 |

- Copy 2 rejected three documents for faults that predate the edit and are unrelated to it: code-review.md and
  declarations.md (rule 8a: on `emberdeck confirm <file>` the exit-1 refusal 23831160 and the exit-2 failures
  cef27c49, dd46ac72, bf70ea66, 552a6ebb apply to the same case and none excludes the other); install.md:379 (rule 2:
  "setting" without its term link). In copy 1 the code-linkage confirmer saw the same exit-1/exit-2 overlap and judged
  it no fault. main, where all 15 are confirmed, holds all three.
- The original step 3, with confirmers that had done two whole rounds before: 36 to 56 s and 38 to 76 tool calls
  each.
- Not tested by the reproduction: a harmful change (whether re-reviews catch it); a whole review without the
  narrowing message.
- Data: /home/revil/projects/zipbul/emberdeck-handoff/edit-cost/repro/ (transcripts/, the final docs/ of both copies). Copies: /tmp/claude-1000/s/261426267347/scratchpad/repro1 and repro2.

### 2.3 What the reproduction adds to the problem

- The cost is real and was reproduced.
- Verdicts on identical input differ between runs, on faults outside the change. A design that keeps, removes or
  narrows reviews cannot assume a review finds what it should; a trial that uses a whole review as the reference
  cannot assume one run of it is the reference.

## 3. Your task

Work independently: do not read the other participants' files of this round. Your own copy: a git worktree of main
(baf16be) at the path given to you. You may build and patch it and run anything there. Do not touch
/home/revil/projects/zipbul/emberdeck, another copy or GitHub; commit nothing; never read credential files.

Write your report, in English, to /home/revil/projects/zipbul/emberdeck-handoff/edit-cost/meeting/r4-<you>.md. Mark every statement [M] measured by you, [R] read at
file:line, or [E] estimated.

1. Necessity. For every kind of action the product demands after a change, state the rule that makes it necessary
   to keep what a confirmation guarantees, and which of today's actions are excess and which are missing. Measure
   where you can.
2. The algorithm. Propose the best one, without regard to the cost of building it: what a confirmation binds, what
   ends it, what each review covers and is told, how verdicts are made reliable (for example several independent
   reviewers, deterministic checks, a structured duty), records and fields, merges, version switches. State what it
   guarantees against today, what it gives up, if anything, and why that is or is not necessary.
3. Its numbers: on the 263 Statement edits and on the reproduced case, the actions it demands, measured with a
   patched build or a script where you can.
4. Its failure cases: the unlinked contradiction (de1a6a06), three statements that conflict only together after a
   merge, an Open issues bullet added from outside the closure, a harmless edit (a paragraph wrapped again), and the
   verdict variance of 2.2.
5. How to show it is right: the experiment, and the result that would refute it.
6. The choices only the owner can make.

The earlier rounds are not given to you in this round, so that your design starts from the problem. You will read
them in the next round and answer them.
