# Review of the final proposal on the cost of an edit (Fable, 2026-12-12)

Reviewed: `research/2026-12-09-edit-cost/final-proposal.md`, sha256
`2b9749566bfc3185ad140b883edad83837dc6746d07c94d9a4d67cc6495972f9`, against `docs/` and `src/instructions/norm/` at
7ba61c8, the meeting records and the ideas.

- Marks: [M] measured for this review, [R] read at the file and line given, [E] my judgment.
- Paths without a folder are in `research/2026-12-09-edit-cost/meeting/`.
- Data: `fable-work/r6/review-final/scope.json` (made by `scope.ts` from the saved round 6 key, maps and scores) and
  `hist.json` (made by `hist.ts` from the git log). No LLM session was run. Method and limits: section 8.
- I did not read the other reviews.

## 1. Verdict

**Accept with the listed fixes. Not as is.**

- The root problem is named rightly: one verdict per document over its whole closure, with no record of the single
  judgments and their inputs [R r5-fable.md:51-52]. The core of the mechanism removes it.
- Sound on everything measured: parts; fingerprints of the parsed structure; one record per judgment with the
  fingerprints of its inputs; states computed from the answers; no LLM verdict removes work; the wording "not reopened:
  no recorded dependence".
- Not acceptable as written:
  1. The goal is "exactly the work the change makes necessary". Measured, the gate asks for less and for more: 46 of
     121 keyed dependents stay closed (D1), and 5 of 9 harmless edits reopen 57 to 353 parts (D2).
  2. It drops the one look that finds unlinked dependence, without the figures and without asking the owner (D1).
  3. The scope edge reopens none of the 5 round 6 misses, and its rule is not exact (D2).
  4. How the rest of the tool fits is a table of one-line rows (D5 to D8). `TODO.md:32-36` asks for that review.

## 2. The measurements section 11 asks for [M]

### 2.1 Scope edges on the round 6 misses

The scope edge reopens **0 of the 5** unmarked misses. In all five cases the changed part belongs to a Feature
document, so no scope edge fires.

| Miss | Changed part | Reopened by 3.5 | Where the missed part is |
|---|---|---|---|
| J1 n1 | use case | no | no link, no scope path, not in the changed part's packet |
| J2 n3 | requirement | no | the same; the 0.5.1 whole review named it |
| U10 n3 | requirement | no | the same; the 0.5.1 whole review named it |
| J3 n1 | use case | no | reached from the changed part only through a chain of links |
| U09 n1 | requirement | no | a Project decision above the changed part: in its packet (3.3). Read 10 times in round 6, named once |

- The sixth miss, P4 n3, carries a link and is reopened by it.
- Carbon proposed the edge for b1_u1 and U09 n1 [R ideas/review-derived-carbon.md:140]. It reopens the first. It does
  not reopen the second, where the change lies below the decision.
- Neon's seed b1_u1 changes a Project decision. Its three discriminating parts [R r6-neon.md:65-67] are reopened by
  the scope edge only, together with all 353 parts.

### 2.2 Scope edges on all 121 scored claims

| By 3.5 | All | Link | Shared word | No mark | Source |
|---|---|---|---|---|---|
| Reopened: the changed part, or a part that links to it | 22 | 20 | 0 | 2 | |
| Reopened: by the scope edge only | 50 | 0 | 38 | 12 | |
| Not reopened: cites the changed source (D8) | 3 | | | | 3 |
| Not reopened: in the changed part's packet (it links to them 9, above it 2) | 11 | 9 | 0 | 2 | |
| Not reopened, not in the changed part's packet | 35 | 1 | 10 | 24 | |

- The 50 lie in 7 cases: s1 28, s2 7, U01 6, U05 5, P5 2, s5 1, P4 1. One scan named all 50.
- Of the 46 not reopened, one scan by one judge named 41; of the 35 outside the changed part's packet, 31.

| Reopening rule | Claims reopened, of 121 | Parts per one-part edit: median, mean, max | Mean bytes | Documents holding a reopened part, mean |
|---|---|---|---|---|
| Links, one hop | 22 | 2, 4.5, 96 | 5,204 | 2.0 |
| Links, any depth | 33 | 3, 20.2, 305 | 24,125 | |
| Item context as the tool defines it today | 38 | 28, 41.6, 311 | 50,569 | 6.8 |
| **3.5: links, one hop, and scope** | **72** | **3, 39.3, 353** | **36,242** | **2.6** |
| Links, any depth, and scope | 73 | 3, 48.8, 353 | 47,640 | |
| Item context and scope | 77 | 45, 66.9, 353 | 70,251 | 6.8 |
| Today | every part | 353 | 295,287 | 15 |

### 2.3 Cost of the scope edge

- 100 of the 353 parts trigger it (28%). The 10 in `project.md` reopen all 353 parts each. The 90 in the four Domain
  documents reopen their domain: trust 54 parts, code-linkage 57, validation 77, delivery 148.
- Trial: 14 of 39 cases fire it, 5 of the 9 harmless controls among them: H3 57 parts, H1 77, c3 149, H5 353, c2 353.
  - Four of these five edit the Rationale of a decision; c2 paraphrases a Statement.
  - Of the 9 harmful cases that fire, 7 edit the Statement of a rule or decision and 2 a term definition.
- Review cost. 3.3 makes every rule, decision and term above a part an input of its answers: 41,399 B above each part
  of the delivery domain. One part's packet (itself, what it links, what is above it): median 19,160 B, max 68,868 B.
  A reopened bundle reviewed part by part reads 9,484,782 B, 32 times its 295,287 B.

### 2.4 The bundle's history since 2026-11-08

First-parent log: 19 commits touch `docs/`; 15 change, add or remove a part; 13 change one. 498 part changes; 6
more are white space only and left out.

| Per part change | Count | Share |
|---|---|---|
| A rule, decision or term of the Project document: the whole bundle | 9 | 1.8% |
| A rule, decision or term of a Domain document: its domain | 96 | 19.3% |
| No scope edge | 393 | 78.9% |

| Per commit with a changed part (13) | Commits firing | Whole bundle | Mean share of parts reopened |
|---|---|---|---|
| Links, one hop | | 0 | 17.8% |
| Scope edge as in 3.5 | 8 | 3 | 42.9% |
| Scope edge, rules and decisions only | 7 | 3 | 39.6% |
| Scope edge, only when the Statement (or term definition) changed | 7 | 2 | 34.0% |
| Scope edge, rules and decisions, only when the Statement changed | 6 | 2 | 29.5% |
| 3.5 in all: links and scope | | 3 | 45.2% |
| Today | 13 | 13 | 100% |

- Of the 105 trigger changes, 28 are terms and 14 leave the Statement as it was (12 Domain, 2 Project decisions).
- One commit, b732dedb (format v16), holds 7 of the 9 Project triggers and 71 of the 96 Domain ones.
- Answer to the warning in section 11: per part the edge fires on 21% of changes and reopens the whole bundle on
  1.8%; per commit it fires in 8 of 13 and reopens the whole bundle in 3. That is not "as often as today", and it is
  most of what the proposal would reopen (45.2% against 17.8% by links).
- The warning counts files. All 15 commits touch `docs/project.md`; in 8 of them only its `status` and `verified`
  lines changed.

### 2.5 What the edge asserts against what is written

- Pairs the edge asserts (a triggering part, a part in its scope): 13,037. Written as a link today: 754 (5.8%).
- Referrers of the rules, decisions and terms of Domain documents: 598. Outside the domain: 117 (19.6%).
- Terms: of the 410 referrers of terms defined in a Domain document, 101 lie outside its domain; of the 39 referrers
  of terms defined in a Feature document, 23 lie in another document.

## 3. Defects

Each with its failing case and its fix. D1 to D4 and D6 change what the product obliges; the rest are gaps to close
when the documents are written.

### D1. The gate looks at less than 0.5.1 does; the proposal neither says so nor asks the owner

- Today [R]: a review "covers the document against everything it depends on, directly or through links, and the
  bundle's term definitions" and attests rule 2 and, for a change, rule 15
  (`src/instructions/norm/confirmation.md:3-15`). Rule 15 covers "any case the change creates that no item covers yet"
  (`format.md:148-153`). Code linkage leans on it: "only the confirmer's review of rule 2 catches the missing link"
  (`docs/code-linkage/code-linkage.md:129-131`).
- [R] Decision 6cc2f9db, which the proposal replaces, gives as its reason "Strictness and consistency come first,
  lower cost second (owner, 2026-11-17). Whole documents need no rule for what part of a document an item depends on",
  and records item contexts as the alternative it replaced (`docs/trust/trust.md:64-68`). The proposal takes that
  alternative up again and does not answer the reason.
- All four round 4 reports agreed on "the whole prose, read once per change … an empty flag list proves nothing"
  [R r5-fable.md:66-69], and round 5 settled that this look reads the whole bundle [R r5-fable.md:481]. The proposal
  cites points 2 and 5 of that list. 3.8 drops point 6, giving a cost and no figure of what the look finds.
- Failing cases:
  - [M] 46 of the 121 keyed dependents stay closed; 35 of them are not in the changed part's packet either. One scan
    by one judge named 41 and 31 of them.
  - [M r6-fable.md 2.4] J2 n3 and U10 n3: the 0.5.1 whole review named them; nothing in 3.5 reaches them.
  - [M] Section 5's own pair: 105b6ba6 (exit 1) and 552a6ebb (exit 2) reference each other in neither direction, and
    both are requirements of a Feature document. A change to either reopens the other under no rule of 3.5.
  - [R r6-neon.md:32, 79-83; not recomputed] Neon's seed b2_u1 edits a part of a Feature document; 7 of its 9 faulty
    parts are unmarked; every scan and the whole review named 9 of 9. 3.5 reopens the 2 marked ones.
- The contradiction. Section 4 puts the cost "where a part is written and confirmed". 3.7 gives that review a packet
  of links and scope. Rule 2 ("references every item whose change could make it wrong") and rule 15 cannot be attested
  from a packet that holds only what is already linked.
- "A defect of the dependent part" rests on rule 2, which obliges items (`format.md:105-106`). 12 of the 46 are no
  items: 8 use cases, 3 term definitions, 1 Purpose. For those the format asks only that a product step of a use case
  reference its requirement (norm `confirmation.md:11-12`).
- Fix [E]:
  1. State the loss with these figures.
  2. Keep joint point 6 as a step that only adds: one search of the bundle per change set, on its final state,
     recorded against the old and new fingerprints of the changed parts. A finding becomes a reference and reopens the
     part. Silence changes no status and no wording. The merge check requires the record.
  3. Record what each search adds. The owner ends the requirement by a rule on that yield, not by an estimate now.
  4. Or the owner drops the search, knowing the figures. Either way it is an owner's choice (section 7, A).
  5. Say what an answer about a part attests, in place of `confirmation.md:3-15`.
- Cost of the search: about one read of the bundle plus the change set. By bytes, on 16 real commits, a median of 0.149
  of what 15 whole reviews read [M r6-fable.md 2.5]. By tokens about 564,000 [E from medians] against 632,892 and
  854,118 for the two complete whole reviews [M r6-fable.md 2.6]; Neon's arm B, 1.26 to 2.66 times by non-cached tokens
  and 0.37 to 0.70 by cache-read tokens [R r6-neon.md:147-151].
- Consequence [E]. With the search kept, the proposal does not lower the reading cost of a change. It makes the state
  exact (one word no longer ends 15 confirmations) and every answer reusable. Without the search the cost falls to the
  reopened parts, and an unlinked dependent is found only by chance. The proposal must put that decision to the owner.

### D2. The scope edge: rule not exact, costly on harmless edits, no help for the misses

- Failing cases [M]:
  - a. None of the 5 misses (2.1).
  - b. c3 changes one capital letter in the Rationale of a Domain decision (`delivery.md` 73a97e8c): 149 parts,
    145,565 B reopen. c2 paraphrases Project decision 0d3504d9: 353 parts. The table row of section 8, "1 edited part
    and 0 or 1 direct dependent", describes Neon's two controls; it cannot hold for the 100 parts that trigger a scope.
  - c. Terms. `format.md:32-33` places items; a term is not an item and "may be used in any doc" (`format.md:15-17`).
    `finding`, defined in `validation.md`, has 46 of its 95 referrers outside that domain. Items must link each term
    they use (rule 2), so the link edge already reopens them. On the key the term edge adds 2 claims (72 against 70).
    Carbon's alternative names Rules and Decisions only [R ideas/review-derived-carbon.md:143].
  - d. Not stated: whether the scope holds the document itself; nested subdomains (`format.md:3-4`); requirements of a
    Domain document (9 parts, 19 changes in the history), although `format.md:32-33` says "item"; an added, removed or
    moved rule; which fields.
  - e. How a reopened scope is reviewed. Part by part it reads 32 times the bundle (2.3).
  - f. 11.3's fallback, "a whole review when a Project or Domain rule, decision or term changes if scope edges prove
    too costly", costs more than the edge it replaces: the same trigger then reopens the whole bundle in 8 of 13
    commits, a mean of 62% of the parts, in place of 3 of 13 and 43%.
  - g. "No link is needed for this edge: the document tree already holds it." The tree holds where an item lives.
    5.8% of the pairs the edge asserts are written, and 19.6% of the referrers lie outside the scope (2.5).
- What it does give [M]: 50 keyed dependents no link reaches, all in cases that change a shared rule, decision or
  term. It is a deterministic stand-in for the search in those cases and in no other.
- Fix [E]:
  1. Trigger: a changed Statement of a rule or decision of a Project or Domain document. Links reopen on any field
     as before. Decide and say it for requirements of a Domain document; add, remove and move count as changes.
     [M] On the key this keeps 48 of the 50 and fires on 1 of the 9 harmless controls in place of 5. On the history it
     fires in 6 of 13 commits in place of 8, the whole bundle in 2 in place of 3. Its loss beyond the key: unmeasured.
  2. Scope: every part of the documents under the directory of the changed item's document, that document included.
  3. Review: one obligation per changed shared item and document in scope ("these parts against the new Statement"),
     read once per document.
  4. Drop terms from the edge and drop the fallback of 11.3.
  5. State "0 of the 5 misses" and "28% of the parts trigger it" in the proposal.

### D3. One hop for parts, any depth for code; narrower than today's flags

- [R] Today the flags of `status` and the code reviews follow the item context at any depth
  (`docs/trust/change-impact.md:160-184`; `docs/code-linkage/code-linkage.md:45-50`; norm `code-review.md:8-22`).
  3.5 reopens "every part that links to it". Section 9 reopens "the code of items that reach it".
- Failing cases [M]: 11 keyed dependents reach the changed part only through a chain of links (33 against 22); 16
  through the item context as the tool defines it (38). With the scope edge on: 1 and 5. A requirement two links
  away has its code reopened and its own text not.
- The early cutoff of 3.4 is the precedents' cutoff at bytes to structure. Stopping at a referrer whose text a review
  left unchanged is sound only if every part references directly each item whose change could make it wrong; the 11
  cases show that not every part does.
- 11.2: "mean 8.3 files against 11.9" is not the same rule made cheaper. 8.3 follows item-ID links only and drops
  from the item context the term definitions, the links to whole documents and the `Affects:` bullets
  [M fable-work/r5/data/census2.json; R norm `code-review.md:8-22`]. Its wording, "code that a changed item
  reaches", also reverses the direction of section 9.
- Fix [E]: one closure for parts and code. I recommend the item context as the tool defines it: nothing is lost
  against today's flags, and a requirement and its code reopen together. Cost: median 28, mean 41.6 of 353 parts per
  one-part edit (17% of the bytes). If one hop is chosen for both, state its loss; if 8.3 is wanted, decide it as a
  change of decision 8edd84aa.

### D4. Reopening is stated twice, and the two statements differ

- 3.4: an answer stands while its input fingerprints are equal. 3.5: rules on "a changed part".
- Failing cases:
  - [M fable-work/r6/data/kernel.json] By recomputed keys: 0 missed, 0 needless in 695 scenarios. By rules on the
    change set: 3 scenarios differ (a requirement moved to another document with equal text; a changed code file
    outside the change set of parts; commit bf746f78). The proposal quotes the first figure (2, 8), leaves the
    second out, and states its own rule in the second form (3.5).
  - [M] S7 adds an Open issues bullet that names 3270850d after `Affects:`. No part "changed"; 4 scored claims; 3.5
    reopens none. A removed bullet, a changed frontmatter, Purpose, use case, footnote or link reference definition:
    no rule. Joint point 7 covered removals and incoming bullets [R r5-fable.md:70-72].
  - The 695 scenarios ran the round 5 model, which pairs a change with every other part by a scan question (60,969
    pair keys; a one-part edit opens 355 keys at the median) and has no scope edge. They show that the bookkeeping is
    consistent. They do not show that 3.5 reaches what depends on a change.
- Fix: define reopening by 3.3 and 3.4 only. Recompute the inputs of every question on the new state; a question
  with no standing answer is open. Give 3.5 as the consequence, with the inputs for added, removed and moved parts.

### D5. Parts and fingerprints against the bundle at 7ba61c8

- [R] `part` is already a term: frontmatter, Purpose, an item, a use case, a term definition, an Open issues bullet, a
  footnote or link reference definition, the skeleton (`docs/trust/change-impact.md:40-43`), with tracked part lists
  (decisions 3796dae9, 399d1e2c, adb9a550; `install.md` 20098c69). 3.1 gives another list, with "the rest of each
  section" as one part.
- [R] Decision 3796dae9 set the structure fingerprint aside as "a second reading of Markdown"
  (`change-impact.md:51-70`).
- 3.2, "white space … change nothing", is too wide: a hard break (335 of 335) and indentation after a blank line
  (312 of 312) change the structure and must reopen [M r6-fable.md 2.5].
- The 2,651 equal verdicts cover the 353 semantic parts and the trial's reader; an independent parser read 6 of those
  variants differently, each a difference between the two parsers [M same]. Frontmatter, footnote and link definitions
  and the skeleton were not tested.
- No version is an input: the reader, the fingerprint function, the norm text, the question list. A new version of
  the tool or of `format.md` must say which answers it reopens.
- Fix: keep the bundle's parts. Fingerprint the structure that the product's own reader yields, in one reading, with
  the managed `status` and `verified` lines left out. Make the versions inputs. Say whether the part lists of #32
  become the index of the store or go.

### D6. Records, states, token and fields are not specified enough to build or to judge

Missing, each needed before the documents can be written:

- The list of questions and the inputs of each. Rule 8a compares two requirements of one command. Rule 15 is about a
  change, not a state: its key needs the old and the new fingerprint.
- "Confirmed" and "buildable" as functions of answers, for a part, a requirement and a document
  (`docs/trust/trust.md:40-54`), and what a consumer may build from while one part of a document is open.
- Two answers with different verdicts on one key. Joint point 8 had "disputed", settled once on record
  [R r5-fable.md:73-75]; 3 of 16 verdicts changed on a repeat, so it will occur.
- `status` and `verified` in the frontmatter (`trust.md` 36f451e2, bfb29356; `trust-conditions.md` 703bf2a0, cf4dcd10).
  Round 5 kept them, for the changed document only [R r5-fable.md:484]. The proposal is silent, and under 3.5 every
  document holding a reopened part goes to draft: [M] a mean of 2.6 documents per one-part edit, all 15 for the 10
  Project triggers.
- The token. "Names the reviewed parts" is not enough: it must bind the question list and every input fingerprint of
  the answers to be written, or 105b6ba6 cannot refuse a stale review.
- The store. One file per answer, named by its content, keeps a Git merge a union and keeps what decision 6a11b3e4
  gives. Say whether answers for earlier inputs are kept: a revert then reopens nothing, as 4313997c gives today.
- Decision 2a51ef9c ("a record of an earlier schema is not read") must change for "a checked migration". How the
  first answers come to exist is an owner's choice missing from 11: deem today's 15 document and 66 file records as
  answers, or one full pass (`TODO.md:26-28`).
- The room for a proposal state and several reviewers (section 6) needs the verdict kinds above; without them
  `TODO.md:37-40` cannot be checked against the format.

### D7. Code linkage

- [R] `emberdeck confirm <file>` refuses while the document of a declared requirement is not buildable (norm
  `code-review.md:23-25, 31-33`). With "buildable" per document, a scope edge in delivery blocks every file that
  declares a delivery requirement, and a Project rule blocks all 66. Fix: buildable per requirement, or say that the
  block stays.
- The item context fingerprints in code records must use the part fingerprint, or a re-wrap reopens code and not
  documents. A new fingerprint reads all 66 code records as none (`TODO.md:26-31`): migrate them too.
- Say that a scope edge does not enter the item context, or that it does.

### D8. Sources and notes (section 6)

- "A changed note reopens the parts that cite it, as any source." No source is an input in 3.3, no rule of 3.5 names
  one, and 0.5.1 fingerprints none. The notes decision says only that `check` verifies that cited notes exist and
  that a cited note is not removed (`SKETCHES.md:43-48`).
- Failing cases: [M] s6 changes `research/2026-12-08-item-context-v16/record.md`; 13 parts cite it; all 3 scored
  claims are among them; 3.5 reopens none. [R r6-neon.md:139] A packet without the document's frontmatter sources and
  the norm file missed the edited item itself, in both runs.
- Fix: bind by content every source kept in the repository that a part or its document's frontmatter cites (joint
  point 4, settled in round 5 [R r5-fable.md:60-63, 483]); say it for notes, with `index.md` and `log.md` never
  inputs. State the cost: 251 of 353 parts cite 29 files, among them `AGENTS.md`, `PLAN.md` and `.gitignore`; one plan
  is cited by 48 parts [M kernel.json].

### D9. Section 5, the order of failures

- The citation holds, and the reading is fair: RFC 9110 13.2.1 puts "failures that can be detected before significant
  processing" before the preconditions (section 5 below).
- The reason given does not hold as written. Under B no review is repeated either: in the two measured overlaps, a
  stale token with a path that cannot be written, each order costs two failed calls and one review. A document's
  token "leaves the records out" (`docs/trust/confirmation.md:239-241`), so repairing the path changes no token. What
  C changes is the order in which the agent learns of the two failures.
- "The three round 5 reports recommended option B": only mine names the options and recommends B [R r5-fable.md 4.6].
  Codex asks for a specified staged precedence, starting from the existing order [R r5-codex.md:155]. Neon recommends
  one recorded precedence decision, and its example puts the exit 2 path failure before the stale token
  [R r5-neon.md:111, 184].
- "Every failure the tool can detect before it acts" is not a list, so rule 8a (`format.md:129-131`) stays
  undecidable. Fix: one decision that enumerates the checks made before the token is compared; 105b6ba6 and 552a6ebb
  reference it.
- My judgment [E]: C is acceptable and agrees with `docs/delivery/delivery.md:658-659` (cited as 651-652). I
  recommended B in round 5; the gain I gave was that no code changes, which under the owner's rule is no reason. The
  choice is independent of the rest and can be settled first.
- Joint point 12 named a second dispute to settle before adoption, "setting" in `install.md` [R r5-fable.md:86-89;
  r5-neon.md:184]. It is not in the proposal.

### D10. Section 4

- The advisory list of unmarked term uses reverses a recorded rejection: "a check that reports a label written
  without a link, rejected: a label also occurs as a common word" (`docs/project.md:119-122`, decision d90b643f).
  Reversing it may be right, since the list fails no check and has a baseline [R ideas/review-derived-fable.md:127-132].
  But section 9 says "Format checks: unchanged rules" and lists neither `project.md` nor the baseline store, and the
  list works for English-like languages only (same lines). Make it an owner's choice.
- "The limit no method closes" names 3 of 5 misses. The limit of this gate is wider: every dependence with no link
  and no scope path, 46 of 121 on the key.
- Joint point 4 also had the tool list "exit statuses that overlap on one command" and use-case steps
  [R r5-fable.md:60-62]. Both are gone without a reason; the first is the mechanical finder for section 5's kind of
  fault.

### D11. 11.3, the sampled re-review

- A random sample makes the required work differ between two runs on the same input, against the goal of section 1.
  If kept, draw it from a hash of the merge and the part key.
- It answers old faults in unchanged text [R r5-fable.md 4.5], which is another problem than the cost of an edit, and
  no rate is measured. Decide it apart.

### D12. Section 9, the "Documents" row is incomplete

Also to change [R]: `trust.md` 2a51ef9c, 6a11b3e4, 36f451e2, 3a1a0c5b and the terms record, confirmed, buildable, token
and closure; `trust-conditions.md` (4313997c, 703bf2a0, cf4dcd10, ce5a5dc8, e09dea22, 27b5134e, 00491ded);
`change-impact.md` (3796dae9, 399d1e2c, 1f2949e8, 8b8a9682, adb9a550); `code-linkage.md` 8edd84aa and the term item
context; `project.md` d90b643f; `install.md` 20098c69; the approved texts of `instructions.md` (d5dc5170) and the three
norm files in `src/instructions/norm/`. "Notes lines (6)" rest on a decision that is still a sketch.

## 4. Claims checked against their files

| Claim (section) | Result |
|---|---|
| 15 of 15 documents; 263 of 263 edits (1) | holds [R docs/trust/trust.md:61-65, 174-175; r4-fable.md:20] |
| 3 of 16 verdicts changed, "r6-fable.md 2.5" (2, 8) | figure holds; it is section 2.3 |
| No size names all; one claim in none of 11 readings (2) | holds [r6-fable.md 2.2; r6-neon.md:88-91] |
| 0 wrong "equal" in 2,651 (2, 8) | holds for the 353 semantic parts and the trial's reader (D5) |
| 0 missed, 0 needless in 695 (2, 8) | holds for recomputed keys of the round 5 model; not for 3.5 (D4) |
| 5 of 481 changes white space only (3.2) | holds [r5-fable.md:35, 133] |
| "Owner's choice, round 5" (3.3) | not in the cited files; r5-fable.md:76-78 says "the owner must accept that" |
| `format.md:32-33` holds the scope edge (3.5) | the lines say where an item lives (D2 g) |
| Carbon's alternative 3 (3.5) | holds for rules and decisions; terms are added here (D2 c) |
| "Sharded scans" 1.26 to 2.66 times (3.8) | figure holds; it is the whole arm B at three packet sizes, non-cached tokens (D1) |
| Label matching adds 10 to 18% (4) | holds: 9.9, 17.9, 12.3% [ideas/review-derived-fable.md:29-33] |
| "8 in 10 another sense", "measured there" (4, 10) | 18 of 23 sampled hits; a judgment on a sample [same:44-49, 74-75] |
| 3 of the 5 misses need a third part, "r6-fable.md 5" (4) | holds; the fact is the key's (cases J1 to J3) |
| 0.5.1 follows the order of its steps (5) | holds [M fable-work/r5/data/order.json] |
| `--if-match` named after RFC 9110 (5) | holds [docs/delivery/delivery.md:426] |
| `delivery.md:651-652` (5) | the sentence is at 658-659 at 7ba61c8, in a Rationale |
| Three round 5 reports recommended B (5) | does not hold as stated (D9) |
| Link targets 56 kB of 363 kB, "[M 2026-12-12]" (6) | no file; I count 50.1 kB of 361.1 kB, 13.9% [M] |
| "A changed note reopens … as any source" (6) | no such rule exists (D8) |
| Harmless edit: 1 part and 0 or 1 dependent; 8 times fewer tokens (8) | Neon's column "stops after C1", two controls [r6-neon.md:149]; holds only where no scope edge fires (D2 b) |
| 29 of 30; 18 of 23 (8) | hold [r6-fable.md 2.1] |
| Median 26 neighbours (10) | holds [ideas/review-derived-fable.md:58-60] |
| All 16 commits touched `project.md`, "[M 2026-12-12]" (11) | no file; 15 commits, 8 of them in managed lines only (2.4) |
| Mean 8.3 against 11.9 files (11.2) | figures hold; two different rules (D3) |
| `trust.md:150-153` (11.4) | holds |
| Lighter mark saves 6% and 10% (11.5) | "roughly" in the source [ideas/review-derived-fable.md:122-124]; term link targets are 5.5% of the 15 documents [M] |

## 5. Precedents, verified on the published texts [M]

- **Build Systems à la Carte.** Mokhov, Mitchell, Peyton Jones. Proc. ACM Program. Lang. 2, ICFP, article 79, 2018,
  doi 10.1145/3236774. Holds.
  - Early cutoff (2.3): "When it executes a task and the result is unchanged from the previous build, it is
    unnecessary to execute the dependent tasks." Shake and Bazel support it.
  - Verifying traces (4.2.2): "record the values/hashes of dependencies used last time, and if something has changed,
    the key is dirty and must be rebuilt". This is 3.3 and 3.4.
- **Shake.** Mitchell, "Shake before building", ICFP 2012, doi 10.1145/2364527.2364538. Holds.
- **Bazel, Skyframe.** "Bazel uses change pruning: if a node is invalidated, but upon rebuild, it is discovered that
  its new value is the same as its old value, the nodes that were invalidated due to a change in this node are
  'resurrected'." Holds.
- **Salsa.** "we can backdate the result, meaning that we say that, even though the inputs changed, the output
  didn't." rust-analyzer uses it. Holds.
- **RFC 9110, 13.2.1.** "A server MUST ignore all received preconditions if its response to the same request without
  those conditions, prior to processing the request content, would have been a status code other than a 2xx
  (Successful) or 412 (Precondition Failed). In other words, redirects and failures that can be detected before
  significant processing occurs take precedence over the evaluation of preconditions." Holds.
- Where the analogy ends [E]:
  1. The paper's correctness (Definition 3.1) is relative to the dependencies a task declares. A dependence no link
     marks is an undeclared dependency; no build system is correct with those.
  2. The paper assumes deterministic tasks and says its definition "needs to be adjusted to accommodate
     non-deterministic tasks" (3.6, 6.3). A review is not deterministic: 3 of 16.
  3. A cutoff needs a re-executed task with an equal result. Bytes to structure is one. A referrer that a review left
     unchanged is one only if the next part read nothing of the changed part (D3).

## 6. The design after the fixes [E]

1. Parts as the bundle defines them; the fingerprint is the structure the product's own reader yields.
2. A list of questions; each answer keyed by question, part and input fingerprints; a question without a standing
   answer is open. No second rule.
3. Inputs of a part's answers: its item context as the tool defines it, the same for code; sources kept in the
   repository, by content.
4. Scope edge: a changed Statement of a rule or decision of a Project or Domain document opens one obligation per
   document in its scope.
5. One search per change set that only adds, recorded, required at the merge until its recorded yield ends it.
6. States per part and per requirement; the document's fields derived from them.

Not needed: terms in the scope edge; the whole-review fallback of 11.3; 3.5 as a second statement of 3.4.

## 7. Owner's choices

To add:

- A. The search per change set: keep it as a required step that only adds, or drop it with the stated loss (D1).
  Recommendation: keep, record its yield, end it by a rule on the yield. Reason: "Strictness and consistency come
  first, lower cost second (owner, 2026-11-17)" [R docs/trust/trust.md:64].
- B. The scope edge: its kinds and its trigger (D2). Recommendation: rules and decisions, on a changed Statement.
- C. The closure: one hop or the item context, the same for parts and code (D3). Recommendation: the item context.
- D. Adoption: deem today's records as answers, or one full pass (D6). Recommendation: deem them, by a checked
  migration, since each of today's confirmations covered more than the answers it becomes.
- E. Sources kept in the repository as inputs (D8). Recommendation: yes.
- F. The advisory list of unmarked term uses, which reverses a recorded rejection (D10).

To reword:

- 1 (order of failures): give the real difference between B and C and the enumerated checks (D9).
- 2 (code review): name the two rules behind 8.3 and 11.9 (D3).
- 3 (text no change touches): drop the whole-review fallback; decide the sample apart (D2 f, D11).

## 8. How the numbers were made, and their limits

- Parts: the 353 semantic parts of the round 6 trial at baf16be (295,287 B). The tool's own lists hold 502 parts.
- Links: the written item references, term links and `Affects:` names. Scope by path: `docs/project.md` is the Project
  document, `docs/<d>/<d>.md` a Domain document; the scope of a Domain document is the documents of its directory,
  itself included.
- Item context: computed by my script from the term's definition (`docs/code-linkage/code-linkage.md:45-50`), not by
  the tool.
- A one-part edit: each of the 353 parts changed alone, whatever the change.
- Claims: the 121 claims the round 6 key check scored, in 28 cases; 23 disputed claims left out. The key was built to
  hold unlinked faults, so its shares are no natural rate. One bundle, one key.
- "Named by a scan" is round 1 of the trial: one Opus judge on every packet, Codex on 56 of the 121 claims.
- History: `git log --first-parent` since 2026-11-08 on the owner's checkout, up to 7ba61c8; a part change is a part
  whose text differs after white space is normalised. The bundle starts on 2026-11-20 and its commits are large.
- Token figures come from two harnesses whose counters differ. The 0.5.1 whole reviews of my trial were partly cut
  off: 2 complete cases.
- Precedent texts were fetched on 2026-12-12 from the RFC Editor, the paper's PDF, Crossref, bazel.build, the Salsa
  book and the rust-analyzer repository. They are not kept in the repository.
