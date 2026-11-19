# Trust-state debate, round 1 (Fable, 2026-11-16)

**Verdict: D1, amended. The tool must support trust state, as a record and a `status` answer; it must not write into documents.** D0 fails rules 2 and 3 in 34 of 53 simulated document states. D2's additions (tool-written `status`/`verified`, `sync`) do not make a direct reader safe: 40 unsafe states before `sync`, 14 after. Those 14 are states the frontmatter cannot express.

Everything I ran is in `scratchpad/debate-fable/`: `simulate.py` (31 situations, three designs, ablation), `sim-out.txt` (53 rows), `condensed.md`, `gitsim.sh` with `git-out.txt` (real git). The v14 prototype was copied there and still passes 29/29 (`python3 -I test_v14.py`). The repository was not edited.

## 1. Why any trust tooling: what the tool computes that nothing else can

v14's rule 2 ("a change ends the confirmation") and rule 3 ("buildable") are functions of fingerprints across documents:
- the context of every referenced item (K3);
- the set of Open issues bullets, asymmetrically (K4);
- the term definitions of the whole bundle (B3, K5);
- the closure over referenced documents (B2).

An agent cannot evaluate these by reading. Git answers only "did this file change since commit X", which is K3 for the document's own text and nothing else.

Evidence that the gate matters:
- **Unreviewed agent documents carry defects a validator does not see.** `research/2026-11-08-content-quality/RESULTS.md` (2026-11-08; Claude and Codex as raters): "90% of their claims about the standards are correct"; the audit found "one violation of an RFC 9110 MUST NOT, six undeclared deviations from the standards and eight contradictions", in documents "written by agents and never reviewed for content". The same bundle's validator reported `errors=0 warnings=0` (v14, Q1).
- **An instruction alone is followed about two times in three.** McMillan, arXiv 2605.10039 (11 May 2026; Claude Code, mainly Sonnet 4.6, with Opus 4.6 and 4.7; 16,050 observations): compliance with one trivial rule was "60.0%, 65.2%, 67.7% and 64.0%". ContextCov, arXiv 2603.00822 v2 (4 May 2026; OpenCode with GPT-5.2; 300 tasks): "88.3% compliance compared to 67.0% (vanilla)" once deterministic checks give feedback. Both are quoted from `research/2026-11-16-dev-coverage/agents-evidence.md`, which records the PDFs as read; I did not re-open them.
- *(inference)* D0 rests entirely on such instructions: "put `status: draft` back when you edit", "do not work from a draft". At roughly 65% compliance per step, D0's best case below is not its expected case.

What no design gives: whether the review was real. See situation 24.

## 2. Simulation

Truth is v14's conditions K1–K5, B0–B3 as a pure function of the documents and a truthful record. Readers: **tool** asks the tool; **file** reads the document only and applies OKF §5.4 ("Absent `status` ⇒ `stable`"; `stable`: "ready for consumption"). `UNSAFE` = the reader would build from a document that is not buildable. `blocked` = the reader is refused a buildable document. D0 is given its best case: the confirming agent writes `verified` by hand, and a compliant writer puts `status: draft` back on the file it edits.

| Situation | Truth (failed conditions) | D0 file | D1 tool | D1 file | D2 tool | D2 file | D2 file after `sync` |
|---|---|---|---|---|---|---|---|
| 01 new documents from the template | no (K2, B3) ×3 | UNSAFE 3/3 | ok | UNSAFE 3/3 | ok | UNSAFE 3/3 | ok |
| 02 all confirmed, unchanged | yes ×3 | ok | ok | ok | ok | ok | ok |
| 03 compliant writer edits a confirmed document | no (K3) | ok | ok | UNSAFE | ok | UNSAFE | ok |
| 04 writer forgets the instruction | no (K3) | UNSAFE | ok | UNSAFE | ok | UNSAFE | ok |
| 05 edit during the review, result then recorded | no (K2); D1, D2 refuse the confirm | UNSAFE | ok | UNSAFE | ok | UNSAFE | ok |
| 06 a referenced item's content changes | no (K3) | UNSAFE | ok | UNSAFE | ok | UNSAFE | ok |
| 07 referenced item retitled, reference text stale | owner no (K3, B0); referrer no (B0) | UNSAFE 1/2 | ok | UNSAFE 2/2 | ok | UNSAFE 2/2 | UNSAFE 1/2 |
| 08 retitle completed and owner confirmed again | yes ×2 | ok | ok | ok | ok | ok | ok |
| 09 referenced document gets a new Open issue | owner no (K4); referrer no (B2) | UNSAFE 1/2 | ok | UNSAFE 2/2 | ok | UNSAFE 2/2 | UNSAFE 1/2 |
| 10 Open issues bullet added | no (K4) | UNSAFE | ok | UNSAFE | ok | UNSAFE | ok |
| 11 Open issues bullet removed | yes | ok | ok | ok | ok | ok | ok |
| 12 term definition changed | definer no (K3, B3); others no (B3) | UNSAFE 2/3 | ok | UNSAFE 3/3 | ok | UNSAFE 3/3 | UNSAFE 2/3 |
| 13 term definition added | same | UNSAFE 2/3 | ok | UNSAFE 3/3 | ok | UNSAFE 3/3 | UNSAFE 2/3 |
| 14 only term definition removed | same | UNSAFE 2/3 | ok | UNSAFE 3/3 | ok | UNSAFE 3/3 | UNSAFE 2/3 |
| 15 term definition moved to another document | no ×3 (K3 or B3) | UNSAFE 2/3 | ok | UNSAFE 3/3 | ok | UNSAFE 3/3 | UNSAFE 1/3 |
| 16 term changed, definer confirmed again naming `notices.md` affected | notices no (K5) | UNSAFE 1/3 | ok | UNSAFE 1/3 | ok | ok | ok |
| 17 referenced document withdrawn (`deprecated`) | owner no (K1); referrer no (B2) | UNSAFE 1/2 | ok | UNSAFE 1/2 | ok | UNSAFE 1/2 | UNSAFE 1/2 |
| 18 confirmed document moved | no (K2) | UNSAFE | ok | UNSAFE | ok | UNSAFE | ok |
| 19 confirmed document copied | no (K2, B0) | UNSAFE | ok | UNSAFE | ok | UNSAFE | ok |
| 20 referenced document deleted | no (K3, B0, B3) | UNSAFE | ok | UNSAFE | ok | UNSAFE | ok |
| 21 agent writes `verified` and removes `status` itself | no (K2) | UNSAFE | ok | UNSAFE | ok | UNSAFE | ok |
| 22 record deleted | no ×3 | UNSAFE 3/3 | ok | UNSAFE 3/3 | ok | UNSAFE 3/3 | ok |
| 23 record stale (restored from before a change) | no (K3) | UNSAFE | ok | UNSAFE | ok | UNSAFE | ok |
| 24 review skipped: an agent runs the confirm step on a wrong document | "yes" in every design | accepted | accepted | accepted | accepted | accepted | accepted |
| 25 merge: branch A edits the body, branch B confirmed the old text | no (K3) | UNSAFE | ok | UNSAFE | ok | UNSAFE | ok |
| 26 edit, `sync`, then the edit is reverted | yes | blocked | ok | ok | blocked | blocked | blocked |
| 27 merge: A re-confirms the term document naming `notices.md`; B confirms `notices.md` against the old definition | should be no; v14 says yes | UNSAFE | **UNSAFE** | UNSAFE | **UNSAFE** | UNSAFE | UNSAFE |
| 28 unrelated new document breaks a decidable check | no (B0) ×3 | UNSAFE 3/3 | ok | UNSAFE 3/3 | ok | UNSAFE 3/3 | UNSAFE 3/3 |
| 29 one trailing space added to a confirmed document | no (K3) | UNSAFE | ok | UNSAFE | ok | UNSAFE | ok |
| 30 document copied into a second bundle without the record | no (K2, B3) | UNSAFE | ok | UNSAFE | ok | UNSAFE | ok |
| 31 term changed; a document that does not use the term | no (B3) | UNSAFE | ok | UNSAFE | ok | UNSAFE | UNSAFE |

Totals over 53 document rows (`sim-out.txt`; row 27 counted as the prototype computes it):

| Reader | UNSAFE | blocked | ok |
|---|---|---|---|
| D0 file | 34 | 1 | 18 |
| D1 tool | 0 | 0 | 53 |
| D1 file | 41 | 0 | 12 |
| D2 tool | 0 | 1 | 52 |
| D2 file | 40 | 1 | 12 |
| D2 file after `sync` | 14 | 1 | 38 |

Real git (`git-out.txt`):
- Two branches each confirm a different document: `merge exit=1`, conflict in `.emberdeck/record.json`. The record is one JSON file with a shared `clock`.
- Branch `c` edits a body line, branch `a` had confirmed the old text: `merge exit=0`. The merged file carries `verified: { by: openai/gpt-5.5, … }` above the changed sentence "within 10 working days". The tool says `not confirmed ['K3']`.

### What goes wrong, by design

**D0.**
- Safe only where one compliant writer edits one file (03) and for the files it touched in 07, 09, 12–15.
- Every effect on another document is invisible (06, 09, 12–17, 20, 31), because no agent can know which other files to mark.
- 05, 21, 24, 25: nothing separates a hand-written `verified` from a review.
- Consequence: an agent builds code from a requirement whose rule changed, whose term was redefined, or whose foundation was withdrawn, with a file that says "stable".

**D1.**
- An agent that asks is right in every row except 27.
- An agent or OKF consumer that reads the file is unprotected in every row that is not buildable (41). The tool writes nothing, so an unconfirmed document reads as `stable` under OKF §5.4. This is D1's real cost.
- 27 is a defect inherited from v14 (see 3).

**D2.**
- The tool's answer equals D1's, except 26: after `sync` wrote `status: draft`, reverting the edit leaves the draft mark, K1 fails, and v14 has no rule that restores it. The same document state gives two answers depending on whether `sync` ran in between. D1 is a pure function of documents and record; D2 is not.
- The frontmatter is wrong whenever `sync` has not run since the last change (40 rows), and a clean git merge re-creates that state without any agent acting (25, real git).
- After `sync`, 14 rows stay unsafe: every state that fails only B0, B2 or B3 (07, 09, 12–15, 17, 28, 31). `status`/`verified` describe *confirmed*, per document. *Buildable* depends on other documents. OKF's `draft` means "not yet reviewed" (§5.4); writing it on a reviewed document whose foundation changed would misstate it, and v14 does not.
- So in D2 an agent must still ask the tool to obey rule 3. The fields then serve only readers who do not ask, and serve them partly.
- D2 also writes into documents on every confirmation, on every named affected document, and on every `sync`: more diffs, and two stores (record and frontmatter) that can disagree (21, 23, 25, 26). K1's `verified` comparison exists only to detect that disagreement.

## 3. Defects in v14 that D1 and D2 share

- **K5 depends on a sequence number that does not survive a merge (27).** Branch A re-confirms the term-defining document and names `notices.md` as affected (seq 3). Branch B confirms `notices.md` against the old definition (seq 3). After the merge K5 asks `o.seq > e.seq`, 3 > 3 is false, and `notices.md` is buildable although it was never reviewed against the new definition. Run: note line "sequence numbers: {notices.md: 3, refund-payment.md: 2, refund.md: 3}", truth column "yes".
- **One record file conflicts on every parallel confirmation** (real git above).
- **`confirm` does not run the decidable checks.** `v14.py` `confirm` has no call to `validate`; section 2 says a confirmation attests that they pass. Read from the code, not run.
- **`--given` is optional in the prototype.** Without it, situation 05 is recorded as confirmed.
- **K3 is byte-sensitive** (29): one trailing space ends a confirmation. Safe, but a formatter run un-confirms the bundle.
- **B0 and B3 are bundle-wide** (28, 31): one new broken document, or one term change, blocks every document, including those that use neither. This is as designed; it is the price of not tracking term use.
- **A skipped or shallow review is accepted by every design (24).** With rule 1 and the roles removed, any agent that can run `confirm` can confirm its own unreviewed text. The record proves that someone ran the command on that text, nothing more.

## 4. Verdict by part

Design: **D1**, with the amendments marked *add*. "What breaks" cites the ablation in `sim-out.txt` (rows that turn from not buildable to buildable when the condition is switched off) or the situation number.

| Part | Keep? | What breaks without it |
|---|---|---|
| `emberdeck status` (per document: confirmed, buildable, failed conditions, current fingerprint) | keep | every "tool" column becomes a "file" column: 41 unsafe rows |
| `status` exit status usable by a hook | *add* | phase 4 cannot block on it; asking stays an instruction (about 65% compliance, section 1) |
| `emberdeck confirm <doc>` | keep | no record: nothing is ever buildable |
| `--given <fingerprint>`, mandatory | keep, *make mandatory* | 05: an edit during the review is recorded as reviewed |
| `--affected <doc>` | keep | 16: a document the term change affects becomes buildable without a new review (K5 has no input) |
| `confirm` refuses a document that fails `emberdeck check` | *add* | a confirmation can attest "every decidable check passes" for a document that fails one |
| Record outside the documents, versioned with them | keep | 22: a clone or worktree without it has nothing buildable |
| Record as one file per document | *change* | parallel confirmations conflict in git (real git run) |
| Entry: content fingerprint, referenced contexts | keep | K3: 6 rows (03, 04, 06, 23, 25, 29) |
| Entry: Open issues bullets | keep | K4: 3 rows (09 ×2, 10) |
| Entry: term fingerprints | keep | B3: 4 rows (12, 13, 14, 31) |
| Entry: affected documents | keep, but record them order-free | K5: 1 row (16); and 27 stays wrong while it rests on `seq` |
| Entry: `seq`, `clock`, time `at` | remove once K5 is order-free | nothing reads the time; `seq` is the cause of 27 |
| Entry: model, "was a confirmer" | remove | no condition reads them since rule 1 and the roles went; `verified` is not written in D1 |
| Entry: sources read (resource, time, hash) | remove | no condition reads them (`evaluate` never touches `sources`); the caller supplies them unverified |
| K1 as "authored `status` is not `deprecated` or `draft`" | keep | 2 rows (17 ×2) |
| K1's `verified` equals the entry | remove | exists only to reconcile D2's second store |
| K2 | keep | 3 rows (05, 18, 21) |
| K3 | keep; compare text with whitespace collapsed | 6 rows; 29 is the false block to remove |
| K4 | keep | 3 rows |
| K5 | keep, reworked: the affected document's new entry lists the entries it answers | 1 row, plus 27 |
| B0 | keep | 3 rows (28) |
| B1 | keep | 15 rows |
| B2 | keep | 2 rows (09, 17 referrers) |
| B3 | keep | 4 rows |
| Tool-written `status: draft` and `verified` | remove | nothing for an agent that asks; a direct reader loses a mark that was wrong in 40 rows and still wrong in 14 after `sync` |
| `sync` | remove | nothing once the tool writes no frontmatter |
| `.emberdeck/config.json` roles | remove | already decided 2026-11-16 |

The one thing D1 gives up, stated plainly: **an OKF consumer without emberdeck reads every document as `stable`.** D2 does not close this (14 rows) and adds a second store. *(inference)* No such consumer is in scope: the agents are Claude Code and Codex, and phase 4 delivers emberdeck to both.

## 5. Attacks on my own verdict

- **"D1's safety is only as good as asking."** True. `D1 file` has 41 unsafe rows. D1 is sound only if phase 4 makes asking mechanical (a hook that runs `status` and blocks), not a sentence in AGENTS.md. Whether Codex offers a hook at the moment of reading is not verified by me.
- **"`--affected` and K5 rest on the confirming agent's judgement."** True. A confirmer that names nobody releases the whole bundle after a term change (B3 clears when the defining document is confirmed again). K5 is as strong as the review.
- **"The record proves nothing about the review" (24).** True for all three designs. The tool's real product is rule 2 (staleness) and the closure of rule 3, not review quality.
- **"A hand-kept `status: draft` in the template would cover OKF readers."** It would under-claim forever after confirmation unless someone edits it, which is D2's write again.

## 6. Not reproduced

- The compliance figures (McMillan; ContextCov) are quoted from the repository's evidence notes; I did not re-read the papers.
- Hook behaviour for reads in Claude Code and Codex was not tested.
- The proposed order-free K5 and the per-document record files are designs, not run.
