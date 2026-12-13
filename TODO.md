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
  Proposed split (2026-12-14): emberdeck decides what a review covers (the changed parts, the requirements a file
  declares, the scope, the question list) and records the verdicts bound to their fingerprints; the sibling tool
  pyreez, a multi-model deliberation CLI, runs the review with several models (red team, debate, scoring) and also
  covers general bug and design review. emberdeck keeps calling no model and works without pyreez. pyreez's model list
  is older than the models in use.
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
- A change of the record format reads every earlier record as no record (`2a51ef9c` "One record schema" in
  `docs/trust/trust.md`), so every document and every declaring file is reviewed again in full, as all 15 documents and
  all 66 files were at the switch to 0.5.0 (#26). Which of those reviews a format change makes necessary is not decided.
- One word added to the Statement of an item re-opens the code review of a median of 8, a mean of 11.9 and at most 46 of
  the 66 declaring files (measured on 114b863 over all 263 items), since a code review follows the item context of each
  declared requirement at any depth. Whether each of those re-opens is necessary is not measured.
- Review the design of the whole tool before the trust model changes. The meeting on the cost of an edit
  (2026-12-09 and 2026-12-10) proposes recording each judgment of a review in place of one confirmation per document,
  which rewrites the record format, the fingerprints and how confirmed and buildable are computed. Nobody has reviewed
  how the rest of the tool, the format checks, `install`, the hooks and code linkage, would fit such a change, or
  whether its structure is clean.
- Make emberdeck the ground of writing and review. A proposed change sits beside the confirmed content, reviewers'
  findings and verdicts are recorded, and an approved change is applied as it stands, in place of writing a proposal
  outside, reviewing it and copying it into the documents. The design that records each judgment of a review must not
  block this flow.
- Lighten the bundle so the review of a change set reads less: apply format rule C (the course of a discussion stays in
  its record, a design detail in the code) to the items written before format v17, not only to new and changed ones.
  The review of a change set reads its whole scope once, and in this bundle every scope is all 15 documents, since they
  all reach each other (`docs/trust/trust.md` 6cc2f9db Consequences); the 15 concept documents grew from 295,287 bytes
  (research/2026-12-09-edit-cost/meeting/r6-fable.md:12) to 405,712. Do it with the full re-confirmation the first
  baseline needs after 0.6.0, so the bundle is reviewed in full once, not twice.
- Record a baseline only before a build or a merge, not after each edit, so that one review of the scope covers a batch
  of edits; until then the edited documents stay confirmed and only wait to be buildable. This is a change of the
  confirmer's instructions, not of the bundle.
- Splitting the scope of a change set's review into packets is a measure for a scope larger than one reviewer's
  context, never one of cost: it reads about three times as much (r6-fable.md:107, :112) and no packet size found all
  five hidden contradictions (r6-fable.md:47-56). It stays the Open issue of `docs/trust/confirmation.md` until a
  scope no longer fits; at 405,712 bytes the margin to that limit is not measured.
- Make a change through emberdeck faster from end to end. The stage 2 change of 2026-12-13 took about six hours of
  agent time: about 46 minutes to write the documents, 88 to implement, 20 for the documents the implementation found
  wrong, and more than an hour in `just mutants` alone, run six times at 10 to 11 minutes each, since `just check` runs
  it on every pass. Under 0.5.1 every document edit ended all 15 confirmations, three times that day. Candidates: a
  check without mutants while a change is worked on and the full `just check` once at its end; terms and decisions
  settled before the documents are written; independent steps (writing by document group, reviews, code reviews by
  file group, measurements) run at once; the review costs of 0.6.0 and the lighter bundle above. Whether emberdeck,
  with its checks, can be as quick as a tool that keeps no confirmations, such as Spec Kit, is not measured.
- Design research: review only what a change can affect by modules with explicit boundary contracts, so that a change
  inside a module that keeps its contracts reuses the reviews outside it. Sol and Codex Astra 6.3 named it the one
  candidate that raises the ceiling (research/2026-12-09-edit-cost/review-ceiling-sol.md,
  review-ceiling-astra.md); whether this bundle can be split so, without heavier documents and with the guarantee
  kept, is not known.
- Nothing checks that a change is done: that every requirement it adds or changes has code that declares it, and that
  every part of the request was carried out. `emberdeck status <doc>` lists each requirement's declarations, an empty
  list included (`docs/code-linkage/declarations.md` 2a), but no check fails on one, and `check --strict` asks only
  for open reviews. Whether a requirement without a declaration becomes a finding, and where a done check sits in the
  workflow, is not decided.
- Two gaps the code reviews of 2026-12-14 left: `src/instructions/norm/code-review.md` says what a code link is reviewed
  against more briefly than `fd03dfc0` (it leaves out "or to the end of the document" and "each text with its kind"),
  and the test in `tests/linkage.rs` that declares `0af42338` checks the referenced contexts but not the fingerprint
  of the referenced item's own part.
- The `--by-human` help text at `src/main.rs:95` shows only the `<PATH>` form, not `--baseline` (code review of
  2026-12-14; it breaks no requirement).
