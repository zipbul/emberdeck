# Meeting: the cost of editing a document in an emberdeck bundle

Facilitator: Claude (claude-opus-5-5). Participants: Fable, Codex, Gemini Carbon. The facilitator takes no side and
decides nothing; the owner decides policy.

## The owner's request (2026-12-09, verbatim, Korean, with a translation)

> 다음할거 문서 수정 비용 / 근본 원인 파악 관련 모든 것 모두 파악 / 페이블 코덱스 카본 삼자와 최적의 최고 품질의
> 아이데이션 진행 / 비용 상관없이 오직 품질만 따져라 / 동의하면 리마인드 혹은 피드백 / 오픈이슈나 투두 중 같이 묶어서
> 진행할수있는것 혹은 진행하면 좋은것도 같이 탐색

Next: the cost of editing a document. Find the root cause and everything related to it. Run the best, highest-quality
ideation with Fable, Codex and Carbon. Judge only by quality, whatever the cost. When you agree, restate; otherwise give
feedback. Also look for Open issues or to-dos that can, or would best, be done together with it.

"Quality only, whatever the cost" is about this meeting: spend whatever thinking, reading and measuring gives the best
answer. It does not license a product that trusts less: the owner's standing principle is O1 of trust v15, "The method
must be strict and keep consistency and reliability; lower cost is a bonus, not a trade"
(research/2026-11-08-trust-approval/proposal-v15.md line 23). A proposal states exactly what a confirmation guarantees
before and after it, and shows that nothing it guaranteed is lost, or names what is lost so the owner can decide.

## The repository

- Your own copy: a git worktree of main at 114b863 (emberdeck 0.5.1; `emberdeck --version` on the path is 0.5.1).
  You may build and patch it (`cargo build --release`, then run `target/release/emberdeck`) to measure a variant. Do
  not touch /home/revil/projects/zipbul/emberdeck (the owner's checkout) or another participant's copy; do not commit, push or open anything on GitHub.
  Never read credential files (`~/.gemini/oauth_creds.json`, `~/.gemini/antigravity-cli/antigravity-oauth-token`,
  any token or key file).
- The bundle: `docs/`, 15 concept documents, 263 items with IDs, 66 files that declare requirements. All 15 confirmed
  and all 66 reviewed at 114b863 (`emberdeck status --bundle docs`).
- The norm the agents follow: `emberdeck instructions <writer|confirmer|consumer|implementer|code-reviewer> --bundle docs`
  (src/instructions/, the format in src/instructions/norm/format.md).
- What governs: docs/trust/trust.md (decision 6cc2f9db "Whole documents and their closure", the term closure, and its
  Open issues bullet), docs/trust/trust-conditions.md (conditions A1/A2, B0-B3, M1-M4), docs/trust/confirmation.md
  (token, record, the confirmer's procedure, its Open issues bullet), docs/trust/change-impact.md (flags),
  docs/code-linkage/*.md (item context, code records), docs/project.md.
- Sources: research/2026-11-08-trust-approval/ (proposal-v15.md and the debate that chose whole documents and closure),
  research/2026-12-04-item-context/record.md (decision 5: "The document layer does not change"),
  research/2026-12-08-item-context-v16/record.md (line 60: re-confirming all 15 documents after one edit was left out of
  scope; C4 and C6, the coupling between term definitions and every document's confirmation),
  research/2026-12-08-other-version-records/, research/2026-11-20-phase3-plan/w5-reopen-cost.md (may be deleted; see git
  history before 7323aa4).
- Code: src/trust.rs, src/trust/graph.rs, src/trust/record.rs, src/trust/terms.rs, src/lib.rs, src/context.rs,
  src/linkage/.

## Facts the facilitator measured (main, 114b863, emberdeck 0.5.1)

One word ("Indeed ") inserted at the start of the Statement of each of the 263 items, alone, then `emberdeck status`:

| | median | mean | p90 | max | min |
|---|---|---|---|---|---|
| Documents re-opened (confirmation ended) | 15 | 15 | 15 | 15 | 15 |
| Documents with a flag (an item, use case, term definition or bullet whose context changed) | 3 | 4.9 | 11 | 13 | 0 |
| Files whose code review re-opened (of 66) | 8 | 11.9 | 28 | 46 | 0 |

Per-item rows: /home/revil/projects/zipbul/emberdeck-handoff/edit-cost/baseline-measure.json. The tool: `bun /home/revil/projects/zipbul/emberdeck-handoff/edit-cost/measure.ts <repo dir> [emberdeck binary] [out.json]`
(it edits and restores each document in the given copy; run it only on your own copy).

What it cost today, switching this repository from 0.4.1 to 0.5.0 (PR #26):
1. All 15 documents were reviewed by four confirmer agents (by area). About 30 defects that the 0.4.1 confirmations had
   passed were found (v16 review rules: term links, rule 8a exclusions, rule 14 Affects, sources), fixed by writers.
2. All 15 re-reviewed: 13 confirmed; one rule 8a gap left in code-review.md "Record a code review".
3. One Statement edit fixed it (two more exceptions named). The 9 documents already confirmed were re-opened and
   reviewed again.
4. Two Open issues bullets were removed once the code closed their gaps. All 15 re-opened again; the confirmers reviewed
   56 flags on the four delivery documents, 15 on the trust documents, 2 on declarations.md; none needed a change.
5. Separately, because the record algorithm changed (2 to 3), every record read as no record: all 15 documents and all
   66 files were reviewed in full.
Each document edit thus cost a full round of 15 confirmations, most of them of documents whose own text and whose
items' contexts did not change.

## Open issues and to-dos to look at for bundling

Open issues bullets per document: delivery.md 7, project.md 5, enforcement.md 3, instructions.md 3, install.md 2,
validation.md 2, code-review.md 1, confirmation.md 1 (A2 names the changed documents, not what changed in them),
trust.md 1 (this topic). Read them in the documents.

TODO.md at main:

# To do

- Test Gemini 4 Neon and Gemini 4 Carbon as document writers. Give both the same document change, the item-context
  change once its decisions are settled, each run through `agy` in its own git worktree, since `agy` applies edits
  without asking. Compare whether `emberdeck check --bundle docs` passes, the findings of a confirmer's review, how
  closely each follows the decisions and the format, the time taken and the quota used. An earlier trial compared them
  only as reviewers of a design. Whether Claude writes the same change as a baseline is not decided.
- Discuss removing the `research/` directory and whether to make the discussion record an official feature of emberdeck.
  The writer instructions require the record of each discussion in a file of the repository outside the bundle, cited as
  a source; this repository keeps those records, and the plans that steer its work, under `research/`, which the product
  neither creates, reads nor checks, so working from them is not what a user of emberdeck does.
- Discuss making review an official feature of emberdeck and extending it, taking OCR, as the owner named it, as a
  reference. Today `emberdeck confirm` records the review of a document or a file that an agent made by the printed
  instructions; the reviews by several models that this repository runs on a change, meeting rounds and reviewer
  subagents, are outside the product.
- Discuss making to-dos or Open issues an official feature of emberdeck and extending it. This repository keeps its
  to-dos in `TODO.md`, outside the bundle, while format v16 keeps a document's known gaps as Open issues bullets that
  end with `Affects:`.
- Nothing checks a document's text against the code. A code change re-opens only that file's code review, which asks
  whether each declaration sits on code that carries out its requirement, and a confirmation leaves out whether code
  conforms; so a sentence that describes the code, as the Consequences of `c26bf4f0` did, which described ripgrep's
  matcher from dc7d65d until the switch to 0.5.0 corrected it, stays after the code changes. The Open issue of
  `docs/project.md` on design details in the documents covers how such a sentence gets in, not how it is found; the cost
  of an edit, every document's confirmation ended by one changed word, is the Open issue of `docs/trust/trust.md`.
  Whether this becomes an Open issue of the bundle is not decided.

## Your task, round 1 (independent: do not read the other participants' files)

Write your report, in English, to /home/revil/projects/zipbul/emberdeck-handoff/edit-cost/meeting/r1-<you>.md. Distinguish what you measured, what you read (file:line) and what
you estimate.

1. Root cause. Find every cause of the cost, layer by layer, not only the first: why a confirmation binds what it binds,
   why the closure holds every document here, what the confirmer must review on a re-opened document with no flag and
   why, what the item context and flags already know, what A2 can and cannot tell the reviewer, the term-definition
   coupling (C4/C6), the record-version cost, and anything else you find. For each, say whether it is inherent to the
   guarantee or an artefact of the design.
2. The guarantee. State precisely what a confirmation guarantees today, and what an agent building from a buildable
   document relies on.
3. Ideas. Generate the candidate designs, including ones that change the decision 6cc2f9db, the confirmer's procedure,
   the item context, the record, or how the bundle is structured. For each: what it guarantees against today, the
   effect on the measured numbers (measure with a patched build where you can), the risks, the documents and code it
   changes.
4. Bundling. Which Open issues bullets and to-dos belong with it, or are best done with it, and why.
5. Your recommendation, and the choices the owner must make.
