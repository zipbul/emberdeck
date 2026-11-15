# Fable review of trust proposal v11

Reviewer: Claude Fable 5.1, independent of the proposal's author and of Codex. Date 2026-11-12.
Scope: `proposal-v11.md`, `sim/ember_trust11.py` (with `ember_trust9/7/6/5.py`, `edlink5.py`), `sim/test_trust11.py`,
`review-codex-v11.md`. I ran the suite (60/60 pass, 6 s) and twelve git scenarios of my own
(`scratchpad/fable_scen.py`, output `fable_scen.out`; candidate fixes in `fable_fix.py`). Scenario names F1-F12 below
refer to that script. Every judgement is marked (inference).

## Verdict

The design is sound within its stated trust boundary and no condition can be made to accept an unreviewed change in
the scenarios I ran. It is not final as a design to operate. Four things that are highly likely in practice are
unhandled or handled at a cost that defeats the purpose: (1) B4 makes the whole bundle unbuildable on any edit of a
term-defining document, including a one-word description change (F8: 5 of 5 documents to 0 of 5); (2) O4 withdraws a
valid confirmation when a long-lived branch is merged with a merge commit, the very method Q7 recommends (F1);
(3) no AI coding agent emits the `Agent:` line, so without an enforcement step every commit is "unknown" and nothing is
ever confirmable (F5; this repository's own v2 commits carry only `Co-Authored-By`); (4) the writer set only grows, so
with three model labels two small fixes by reviewers lock a document for good (F3), and a merge whose conflict is in
another file burns a label too (F2). Fixes for (1), (2) and (4) are decidable and small; I verified (2) and (4)
against the prototype. The strongest objection a skeptic will raise is not any of these: the record is unauthenticated,
so a writer can forge a confirmation naming a model that never ran, and the design accepts it (F4). The proposal
admits this boundary but does not say in one sentence what the guarantee is against. Severity: 0 blockers, 5 major,
5 minor.

## 1. Purpose

The two-layer split (own confirmation stored, buildable computed) and the "attestations only, everything else
recomputed" principle serve the goal: an agent can ask one decidable question before building, and no human step
exists (proposal §1, §7). The "whole documents only" rule (Q1) is supported by the content-quality study: 7 of 70
claims wrong and 8 contradictions in output that passed every decidable check (`content-quality/RESULTS.md`, M2).

Where it works against the goal:

- **Blocking granularity (major, finding M1).** B4 ties every document's buildability to the own confirmation of
  every term-defining document. In the trial bundles the term-defining documents are `project.md` and the domain
  document (`template-trial/emberdeck-v13-a/docs`, `grep -rl '^# Terms'`), which also hold the shared rules and
  decisions, so they are edited often. F8 (reproduced): bundle of one domain and four confirmed features; edit the
  domain's `description:` only; result 0 of 5 buildable, reason `B4` on every feature. Nothing a feature references
  changed. The agent working on feature 3 cannot build until a second model reconfirms the whole domain document.
- **Models needed.** Minimum two labels; in practice three, because the branch confirmer becomes a writer under a
  GitHub-default squash (S1b, proposal §4) and because reviewers who fix what they find become writers (F3). The
  proposal says this cost exists (§4 "Cost of the rule") but does not say the pool is consumed monotonically per
  document and never refills (finding M4).
- **Complexity an agent must follow.** Modest: declare `Agent:` on each contributing commit, confirm against the
  integrated commit, keep full history. All of it can sit in tooling. The one item an agent cannot tool away is
  choosing a label that no earlier writer used.

## 2. Proportion

Mechanisms against failures that are highly likely, with evidence:

| Mechanism | Failure | Evidence |
|---|---|---|
| O3 recomputed fingerprints | edits after review | content-quality M2; T2, C1 |
| O6 writers from history, not from the record | hand-edited record | R3 |
| `Agent:` anywhere in the message | GitHub squash default is "pull request title and list of commits" for 2+ commits | verified today on docs.github.com, "configuring commit squashing"; Q1 |
| full-history error | `actions/checkout` `fetch-depth` default `1` | verified today, actions/checkout README; Q3 |
| event files, not one JSON | parallel confirmations conflict | Q4, reproduced by the author |
| O4 add-then-delete | bullet added and removed between reviews | N6b; format v15 rule 8b |

Mechanisms against unlikely failures, kept at low cost: git replacement objects (S5), reserved declaration syntax in
code fences (S4), `verified` naming an event that is not the latest (S3), Agent-Of repair of title-only squashes (Q2b).
None blurs the direction; each is a few lines.

Excessive enough to blur the direction (inference): B4 as written (M1) and the lifetime writer set combined with
over-attribution by merges (M4). Both answer a real risk (a never-reviewed definition; a reviewer confirming its own
words) with a rule whose cost lands on every document and every edit.

Highly likely and unhandled:

- **M3 (major). The provenance invariant is met by no tool by default.** Fact: `git log main..v2 --format=%B` in this
  repository shows every commit ending in `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>` and no `Agent:`
  line. Claude Code's attribution instruction (shown to me in this session) is the same trailer form. F5 (reproduced):
  a commit with that trailer and a content edit; `confirm` is refused with "writers unknown". So on day one every
  contributing commit is unknown and no document can ever be confirmed until someone adds `Agent-Of` lines by hand.
  The proposal lists "how confirmation is started" under detailed policies and never says how the invariant is kept.
  Fix: make it a proposed decision that a contributing commit without a declaration is rejected before it lands
  (commit-msg hook or the same gate in CI; decidable: the check is exactly `contributors() is None`). Add a committed
  registry file mapping known trailer identities and aliases to labels (`Co-Authored-By: Claude Opus 5.5 <...>` ->
  `anthropic/claude-opus-5.5`); an exact-string table is decidable and also answers the alias problem the proposal
  concedes in §4 "Identity".
- **M2 (major). O4 false withdrawal under merge commits.** F1 (reproduced): feature confirmed on main after its open
  issue was resolved; a branch forked before the resolution (so its copy still carries the bullet) makes an unrelated
  change and is merged with a merge commit; the merged text equals the confirmed text. Result: `O4 a bullet was added
  or the document withdrawn since the reviewed commit`. Cause: `ember_trust9.py:224-229` tests every commit in
  `reviewed..rev` for bullets absent at the baseline; a branch commit that inherited an older bullet counts as adding
  it. This is the normal shape of parallel agent work under Q7's recommendation. Fix (verified in `fable_fix.py`):
  a commit adds a bullet only when the bullet is in it and in none of its parents; same for `status: deprecated`.
  F1 then holds and N6b (add-then-delete) still fails.
- **M4 (major). Label depletion.** F3 (reproduced): A writes, B confirms, B fixes one word; now only C can confirm.
  C confirms, C fixes one word; now A, B and C are all refused. Three frontier labels, two edits, document locked for
  good. F2 (reproduced): branch x edits the feature (A) and a notes file; main edits the notes file (C); B resolves the
  notes conflict and declares `Agent: B`; B is now a writer of the feature it never touched, because
  `ember_trust7.py:36-42` treats a merge as contributing to every path when `merge-tree` exits 1 for any path.
  `log.md` is append-only by date (format v15 rule 13), so conflicts in it are routine, and each resolution burns the
  resolver's label on every document changed on either side. Fix for F2 (verified): `git merge-tree --write-tree`
  still writes the tree when it exits 1; the non-conflicting paths in it are git's clean merge (checked: the feature
  in that tree holds branch x's text). Compare the path's view against that tree; only a conflicted path contributes.
  With this, F2's writers are A and C. Fix for F3: the design already has a label-free path for reviewers, since Open
  issues bullets are outside covered content (§3); state as an operating rule that a confirmer records a bullet and
  never edits covered text, and say the pool size the process needs (writers of a document plus one).

## 3. Correctness

I tried to make O1-O6 and B0-B4 accept something unreviewed; none did. Conditions behave as stated for: tampered
`verified` (N10, S3b), deleted record (T3), forged review at an old snapshot (C2), deleted review (C3, D3), moves and
splits (R7, C4, C5), squash (S1), rebase (Q5, F10), shallow clone (Q3), replacement objects (S5). Deviations:

- **M2** above: O4 decides "a bullet exists on some path of history" rather than "a bullet was added", which is what
  §1 says.
- **m1 (minor). O2 wording.** §1 O2: the reviewed commit "is in the history". `ember_trust9.py:26-33` checks only
  that the object exists; ancestry is then reported as O4. F7 (reproduced): after a squash, the local repository still
  holds the branch objects, so the failure reads `O4 history since the reviewed commit unavailable`; a fresh clone
  without the branch reads `O2`. Outcome is the same (fails). Fix: fold `is_ancestor` into O2 or reword O2.
- **m2 (minor, prototype).** `AGENT_OF` requires a 40-hex id (`ember_trust11.py:26`); a SHA-256 repository (64 hex)
  can never repair a commit. State the id form or accept both lengths.
- **m3 (minor, prototype).** §1 says "No state changes during evaluation", but the merge probe writes commit objects
  with `commit-tree` (`ember_trust7.py:42`). Harmless dangling objects; say so or use `merge-tree` output without
  committing.
- **m4 (minor, inference).** "Contribution" of a merge is decided by git's own merge of the parents. The result is
  decidable but depends on the git version's merge algorithm (rename detection, ort vs recursive), so two machines can
  attribute a merge differently. Pin a minimum git version in the proposal (the prototype needs `merge-tree
  --write-tree`, git >= 2.38).
- Not a defect, but worth stating: O3 withdraws every referencing document's own confirmation when a referenced
  item's text changes at all (F12: a Rules statement in the domain gains four words; the feature fails O3). This
  follows v15 rule 2 ("an item references every item whose change could make it wrong"); the lifecycle table row 1
  says it. Fine.

## 4. Fit with the fixed decisions

- Decidability: every condition is computed from git objects and exact strings; no heuristic. B0 delegates the rest of
  the v15 validator; disclosed (proposal "Prototype").
- No human step: none introduced. The confirmer's "ask a person" (§2) matches owner touchpoint 2.
- Policies left to the owner: correctly marked **(proposed decision)** in §4-§5. The proposal invents no command;
  `confirm`, `term_review`, `evaluate` are prototype entry points, not proposed CLI. One policy is decided without
  being marked: §7 "one file per confirmation" fixes the record's layout; mark it (proposed decision).
- Q1-Q7: right questions, recommendations supported, with two gaps. Q7 should be a requirement, not a preference,
  given M4: under squash every branch confirmation is wasted and a third label is consumed per merge (S1b). Missing
  questions: Q8 "may a confirmer edit, and how many labels does the process reserve for review" (M4); Q9 "does B4
  require the whole defining document own-confirmed, or each current definition reviewed" (M1).
- **M1 fix, decidable:** B4' = every current Terms definition has been examined by an independent review: either an
  own confirmation of its document at a commit where the definition's fingerprint equalled the current one, or a valid
  term review whose end fingerprint is the current one. B3 already recomputes those fingerprints; past confirmation
  events are already gathered from history (§7). Then R4 (never-reviewed definition) still fails and F8's description
  edit does not freeze the bundle. Cost: one fingerprint comparison per definition per event; cacheable by commit.

## 5. Persuasiveness

To a skeptical engineer the design reads as careful and mostly reproducible: nine rounds, platform claims I re-verified
today (squash default message, `fetch-depth: 1`, squash drops branch commits, rebase rewrites commits and committer),
60 scenario assertions that run in 6 s.

**Strongest objection (M5, major as an objection, not a defect): the record is self-reported.** F4 (reproduced): writer
A writes two event files naming `google/gemini-3-pro` as confirmer, sets `verified` by hand, commits with
`Agent: anthropic/claude-opus-5.5`. Evaluation: own confirmation holds, buildable holds, for both documents. Nothing
in O1-O6 can tell this from a real review, because O6 only checks that the named label is not a writer's label. The
same holds for `Agent:` lines (any label can be written) and for `Agent-Of` (anyone can add writers; F11 shows A can
block B by declaring B a co-writer). The proposal states the boundary in §4 and §7, and Codex's verdict is explicitly
"under truthful provenance". What is missing is one plain sentence: the guarantee is against mistakes by honest tooling
(forgetting to switch models, confirming the wrong commit, losing history), not against a misconfigured or lying
orchestrator, and in an AI-only process one orchestrator writes everything. Fix, cheap and owner-decidable: the
confirmation event carries the provider's response identifier(s) for the review call (every major API returns one),
so a later audit can match the label to a provider log; and the tool that writes the event, not the agent, fills in the
label from the API it called. This does not change O1-O6.

Second objection: operating cost (M1, M4). An engineer will ask how many documents are buildable on a normal day.
With B4 as written, the answer is "none while any term-defining document is being edited". The proposal should give
that number for the trial bundle and show the B4' alternative.

## Findings by severity

| # | Severity | Finding | Fix |
|---|---|---|---|
| M1 | major | B4 freezes the bundle on any edit of a term-defining document (F8) | B4' per definition (section 4) |
| M2 | major | O4 withdraws a valid confirmation when a long-lived branch is merge-committed (F1) | bullet added = in commit, in no parent (verified) |
| M3 | major | No tool emits `Agent:`; this repo's commits carry `Co-Authored-By` only (F5) | reject undeclared contributing commits; registry of trailer identities and aliases |
| M4 | major | Writer set grows forever; reviewer fixes and unrelated conflicts burn labels (F3, F2) | per-path merge probe (verified); reviewers record bullets, never edit; state the label pool |
| M5 | major (objection) | Record and declarations are self-reported; a forged confirmation passes (F4) | state the guarantee's limit; provider response ids in events |
| m1 | minor | O2 vs O4 reporting when the reviewed commit exists but is not an ancestor (F7) | fold ancestry into O2 |
| m2 | minor | `Agent-Of` accepts 40-hex ids only | state the form or accept 64 |
| m3 | minor | evaluation writes probe commit objects | say so or avoid `commit-tree` |
| m4 | minor | merge attribution depends on git version | pin minimum git |
| m5 | minor | §7 record layout is a decision not marked as proposed | mark it |

Single most important recommendation: before calling v11 operable, add the enforcement step for declarations (M3)
and replace B4 with B4' (M1); without the first nothing is ever confirmable, with the second as written nothing stays
buildable.
