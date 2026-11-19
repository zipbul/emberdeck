# Trust-state debate, round 3 (Fable, 2026-11-17)

**Verdict: F-doc plus Claude's check (D3). The record stays the only authority; the tool still writes no document; `emberdeck check` reports a finding when a document's OKF `status`/`verified` disagree with the record. `draft` stops being a veto.** Claude is right that my round-2 design left OKF's fields false and contradicted a recorded owner note. Codex's round-2 design (D1-T) now agrees with mine on selective invalidation, the term set and the record layout; we still differ on the review token, exact-byte fingerprints and transitive contexts.

Runs: `scratchpad/debate-fable/r3sim.py` → `r3-out.txt` (R1–R5), on top of `r2sim.py` and `simulate.py`. Codex's `conservative.py` was copied to `debate-fable/codex-copy/` and run there. The repository was not edited.

## Section 1. OKF's `status` and `verified`

**1.1 `draft` as a veto. Agree with Claude; I change my design.** OKF §5.4: `draft`: "not yet reviewed; possibly incomplete". Refusing to confirm a `draft` document forces the author to claim "ready for consumption" before any review. `draft` becomes the normal state before confirmation. `deprecated` stays a veto.

**1.2 Fields that carry no information. Agree, and here is the count Claude asked for** (R5, over the 53 document rows of my round-1 simulation; truth is the v14 evaluator, so the split is approximate for the new design):

| What an OKF consumer without emberdeck reads | No document writes (my r2) | D3, once `check` passes | v14 D2 |
|---|---|---|---|
| unconfirmed, yet reads `stable` ("ready for consumption") | 27 | 0 | 40 rows wrong before `sync` (round 1; mix of both kinds) |
| confirmed, yet reads "unverified" (§5.3) | 25 | 0 | 0 after `sync` |
| reads `stable` + `verified`, but is not buildable | 14 | 14 | 14 after `sync` |

- My round-2 design misstates 52 of 53 rows in OKF's own terms: 27 over-claims, 25 under-claims. I named this "D1's real cost" in round 1 and then dismissed it with an inference about who reads the bundle. That was wrong.
- The 14 remaining rows are identical in every design. They are documents that were reviewed and whose foundation is not. OKF has no value for that: `draft` would say "not yet reviewed", which is false for them. No design can fix these with OKF's fields.
- D3 reaches 0/0 only at a point where `check` has passed. Between an edit and the next gate it is as stale as D2 before `sync`. The difference from D2 is that the gate fails, deterministically, until the fields are true.

**1.3 The owner note. Agree.** v14, decision 2026-11-16: "`verified` still records which model confirmed (OKF §5.2)". Dropping `verified` contradicted it. Restored through D3.

**Is D3 better than my round-2 design? Yes. Details, and attacks on D3:**
- *Lying.* An agent that writes `verified` and removes `draft` without a review is caught: there is no entry, so `check` reports it (round-1 situation 21). The only lie that satisfies the check is running `confirm` without reviewing (situation 24). That lie exists in all three designs. D3 adds no new one.
- *`verified.by` and `at` are unverifiable.* The tool cannot know which model ran or when. It can check shape (phase 1 already does) and presence. The record should not store a time: nothing would read it, and it is not reproducible.
- *Derived state kept by hand.* `draft` ⇔ "not confirmed" is computed by the tool and then typed by an agent. After a term change in a 16-document bundle that is 16 frontmatter edits to mark `draft`, and 16 more after re-review. KEP and Spec Kit are not the same case: there the author *decides* the status; here the tool *knows* it. *(inference)* This is busywork that a writer command would remove, at the price of a byte-preserving frontmatter writer; the prototype's writer overwrote `deprecated`. I keep "no document writes" and let the finding print the exact lines. If the owner prefers a writer, D3's check is still what makes it safe.
- *The check must not be part of B0.* If a missing `draft` on one edited feature failed B0, every other document would stop being buildable until an agent fixed one frontmatter line. The findings gate the turn (`emberdeck check` exit status); buildability ignores them.
- *OKF §5.2 allows a stale `verified`* ("content can change without re-confirmation"). Requiring its removal on un-confirmation is stricter than OKF. Label it as emberdeck's reading.

Rules I adopt (new check, three findings):
1. not confirmed, and `status` is neither `draft` nor `deprecated`;
2. confirmed, and `status` is `draft`;
3. `verified` present ⇔ confirmed.

## Section 2. Points Claude settled alone

**2.1 What `--given` binds. Agree with Claude (my position).** Run R4 on Codex's own `conservative.py`: the token of `refund-payment.md` changed after confirming `refund.md` (`True`); the token of `notices.md` changed after one `log.md` line (`True`). The F-doc token of `notices.md` did not change (`False`). Codex r2 still lists "trust-record state" and "complete bundle input snapshot" in the token. That makes reviews serial and lets a log line reject a finished review. Codex's reason, "broad snapshot for in-progress binding, narrow for reuse", fails on its own terms: an input that may change after confirmation without ending it cannot be an input whose change during review must end it.

**2.2 Incoming references. Agree with Claude; now run, and it decides F-doc.** R1: branch A changes an item of `refund.md` that the feature does not reference; branch B changes the feature; clean merge. F-item: both entries still match. No review saw the pair. F-doc: the feature's entry no longer matches. So binding the referenced document in the referrer's entry covers the pair, and the target's entry need not bind its referrers. Codex's "incoming review inputs" are not needed once the outgoing binding is at document level.

**2.3 Transitive context. Agree with Claude; run.** R2, chain A → B → C under F-doc, an item of C changes:

| Step | A | B | C |
|---|---|---|---|
| y changed | confirmed, **not buildable** | not confirmed | not confirmed |
| C confirmed again | confirmed, not buildable | not confirmed | confirmed |
| B confirmed again, text unchanged | confirmed, buildable | confirmed | confirmed |

A is never used while its chain is open (B2), and B's re-review is the one that checks B against C and against its referrer A (v14 §2). Following contexts transitively, as Codex proposes, would add re-reviews of A that §2 does not ask for.

**2.4 Own-text fingerprint. I change mine; Claude's must change too.**
- `status` and `verified` must be outside it. D3 needs that, and v14 §3 already says so. Claude's "whole file including frontmatter" and Codex's "lifecycle metadata included" both end a confirmation the moment the fields are corrected.
- I drop reference normalisation (`#uuid`). Under F-doc a retitle changes the owner's content, so every referrer is stale anyway; normalising the referrer's link text saves nothing.
- I drop whitespace collapsing. Codex's counter-example (a paragraph plus a code block collapsing to the same string as a plain paragraph) is right in principle; not re-run by me.
- Result: the file's exact bytes, minus the top-level `status` and `verified` keys.

**2.5 Update lock. Agree with Claude: not needed.** One file per document, written by atomic rename. An entry is a pure function of the token (no time, no sequence), so two writers of the same document with the same token write identical bytes, and writers of different documents touch different files. *(inference from the entry's definition; no concurrency run)*

**2.6 Record path. Agree with Claude: mirror the document path.** The path is part of what the entry binds, so a record file moved along with its document does not match (v14 K2: "a moved or copied document has none"). Codex's "path stored inside and verified" is the same guarantee. An encoded file name adds nothing: document paths are already file paths.

**2.7 Term foundations. I change mine; neither Claude's nor my r2 rule is enough.** R3: a term-defining document that was never confirmed, and `notices.md` confirmed. With B2 over referenced documents only: `buildable=True`. Nobody ever reviewed the definition the document relies on. v14 closed this with B3, which is gone. With term-defining documents as foundations of every document: `buildable=False`. Codex is right here. Documents holding items that term definitions reference follow through the defining document's own references.

**2.8 Snapshot acquisition and consumer binding.**
- Agree with Codex on acquisition: `confirm` must read the files once and compute the token comparison, the checks and the entry from that one read. Phase 1 already reads the whole bundle into memory before checking.
- Consumer binding is a limit, not a part: a `status` answer describes the bytes it read. An agent that reads later may read other bytes. The hook re-running `status` narrows the window; nothing closes it.

## Section 3. Unanswered points

- **"0 unsafe D1 tool rows" is circular. Conceded.** The truth column was the same evaluator. Situation 27 was the row where that truth was wrong. The round-1 numbers that do not depend on it: the file-reader columns and the real git runs.
- **My scenario 27 did not restore the old definition before branch B confirmed. Conceded.** The code was weaker than its comment. My round-2 run B2 used two separate copies and is the valid version; Codex re-ran it with real branches.
- **Order-free K5 loses obligations when the naming entry is replaced. Conceded in round 2.** Moot: K5 is gone.
- **To Codex, still open:** the token (2.1, run R4); exact bytes including lifecycle fields (2.4, incompatible with any use of OKF's fields); transitive contexts (2.3, run R2).
- **Review volume and review quality.** No primary source that I have read measures agent review quality as the number of reviews grows. A web search on 2026-11-17 returned arXiv 2606.15689 (2026), described there as reporting that review F1 falls sharply from small to large diffs; I did not read it, and it concerns input size per review, not volume. **Not verified. Rubber-stamping remains unmeasured by all three of us.**

## Section 4. Other open points

**D0.** The argument is by construction, and I say so plainly: without a record of what was reviewed, no reader can tell a changed document from a confirmed one, and no agent can know which other documents an edit affects. Evidence that does not use my evaluator:
- real git: a clean merge left `verified` above a changed sentence (round 1, `git-out.txt`); a hand-written field merges the same way;
- the composition merges (round 2 B, round 3 R1), which no per-file instruction can catch;
- instruction compliance near two in three (McMillan, arXiv 2605.10039, May 2026, Sonnet 4.6 and Opus 4.6/4.7; ContextCov, arXiv 2603.00822 v2, May 2026, GPT-5.2), quoted from the repository's notes, measured on other tasks.
No experiment compares agents under D0 with agents under a tool.

**Phase 2 "Done when".** `test_v14.py` no longer fits: A4, A5 (roles), every K4, K5, B3, `--affected` and frontmatter-write scenario. Replacement acceptance set, each with the run that defines it:

| # | Scenario | Source run |
|---|---|---|
| 1 | new documents: not confirmed, not buildable | r1 situation 01 |
| 2 | own text changes; an Open issues bullet added or removed: not confirmed | r1 03, 10, 11 (11 now ends the confirmation) |
| 3 | a referenced document changes, referenced item or not: referrer not confirmed | r1 06, r3 R1 |
| 4 | referenced item retitled: owner and referrers not confirmed until reviewed | r1 07, 08 |
| 5 | a referenced document unconfirmed with its text unchanged: referrer confirmed, not buildable | r1 09 |
| 6 | chain A → B → C | r3 R2 |
| 7 | term added, changed, removed, moved: every entry stale | r1 12–15, r2 per-edit table |
| 8 | term changed on one branch, new use confirmed on another, merge | r2 B |
| 9 | term document never confirmed: nothing buildable | r3 R3 |
| 10 | `deprecated`: veto, dependents not buildable; `draft` document can be confirmed | r1 17; new |
| 11 | move, copy, delete; record file moved with the document | r1 18–20; new |
| 12 | an input changes during the review: `confirm` refuses | r1 05, r2 A |
| 13 | parallel confirmations of different documents do not disturb each other | r3 R4 (F-doc line) |
| 14 | record deleted, stale, hand-written | r1 22, 23 |
| 15 | record layout under git merge | r2 `gitlayout-out.txt` |
| 16 | a failing decidable check: nothing buildable; `confirm` refuses | r1 28 |
| 17 | the three `status`/`verified` findings, and that they do not affect buildability | r1 21; new |
| 18 | per-edit re-review counts on the 16-document bundle | r2 table, F-doc column |

**F-doc versus F-item.** v14 §2: "product choices … contradict no source and no item of this document or of the documents it references or that reference it". The scope is documents. R1 shows the hole in F-item under that text. Codex's "referenced contexts" is F-item plus transitive closure; it is both narrower (misses R1) and wider (re-reviews A in R2) than §2. F-doc matches the text. If the owner narrows §2 to referenced items, F-item becomes exact and R1 is no longer a defect.

## Final design

`*` marks a row changed since round 2.

| Part | Decision | What breaks without it | Changed, and why |
|---|---|---|---|
| `emberdeck status [<doc>]`, read-only; output: confirmed, buildable, failed conditions, review token; exit status for hooks | keep | agents cannot evaluate rule 2 or rule 3 | |
| `emberdeck confirm <doc> --given <token>`, token mandatory | keep | no record; an input changed during review is recorded as reviewed (r2 A) | |
| Token = what the entry binds: path, own text, referenced documents' text, term set, algorithm version; not the record, not `log.md`/`index.md` | keep | serial reviews; a log line rejects a review (R4) | |
| `confirm` computes token, checks and entry from one read of the bundle | keep * | the three could describe different bytes | * from Codex r2 (2.8) |
| `confirm` refuses when `emberdeck check` fails, or the document is `deprecated` | keep * | attests failing checks; re-activates a withdrawn document | * `draft` no longer refused (1.1) |
| `--affected`, `sync`, tool-written `status`/`verified` | remove | nothing | |
| Check: OKF `status`/`verified` agree with the record (three findings), outside B0 | **add** * | 27 documents read `stable` unreviewed and 25 read "unverified" though confirmed (R5); the owner note on `verified` is not met | * Claude's section 1 |
| Record: `<bundle>/.emberdeck/record/<document path>.json`, versioned, atomic rename, no lock | keep | unrelated merge conflicts (r2 git run); nothing buildable in a clone | |
| Entry: own-text fingerprint = exact bytes minus top-level `status` and `verified` | keep * | a changed document stays confirmed | * no `#uuid` normalisation, no whitespace collapse (2.4) |
| Entry: text fingerprint of each referenced document | keep | R1: a pair of documents no review saw together | |
| Entry: term-set fingerprint (label, defining path, definition, cited footnotes, referenced item contexts) | keep | composition through terms (r2 B) | |
| Entry: path and algorithm version | keep * | a record moved with its document matches; old entries reinterpreted after a rule change | * version from Codex r2 |
| Entry: model, time, sequence, sources read, issue list, term table, affected list | remove | nothing reads them | |
| C1: authored `status` is not `deprecated` | keep * | a withdrawn document is buildable | * `draft` removed from the veto (1.1) |
| C2: an entry exists at the document's path | keep | new, moved, copied documents inherit confirmation | |
| C3: every bound fingerprint equals the current one | keep | rule 2 has no mechanism | |
| K4, K5, B3 | remove | covered by C3 and B2 | |
| B0: the bundle passes `emberdeck check`, without the new trust findings | keep * | duplicate IDs or dangling references under "buildable" | * exclusion stated (section 1) |
| B1: the document is confirmed | keep | | |
| B2: every referenced document **and every term-defining document** is buildable (greatest fixed point) | keep * | R3: documents buildable on a definition nobody reviewed | * term-defining documents added (2.7, Codex) |
| Roles, model configuration | remove | decided 2026-11-16 | |

## Not reproduced

- Codex's whitespace counter-example and its 61-document workload: read, not re-run.
- No concurrency run for 2.5.
- arXiv 2606.15689: seen in search results only.
- R5 classifies rows with the v14 evaluator, not with the final design.
