# To do

- What the usability change (research/2026-12-16-usability/record.md) leaves open:
  - [ ] Before its release a person runs agy interactively once: whether the `ask` rule prompts, and whether "always
    allow" there turns it off later. The Open issue of `docs/delivery/delivery.md` then states what holds.
  - [ ] Give the GitHub repository the description of `Cargo.toml`, which the README opens with.
  - [ ] A code review, and since this change `emberdeck new`, leaves `<bundle>/.emberdeck/lock`, an empty file git
    lists as untracked. This repository ignores it by its own `.gitignore`; no document says what a user's repository
    does. Decide whether emberdeck ignores it itself, as by a `.gitignore` beside it.
- Next: make clear what emberdeck's documents hold, and make the rules and the review stricter and more accurate
  (owner, 2026-12-21). Writing the usability change put content in the documents that does not serve their purpose, and
  repeated review rounds added more of it.
  - [ ] What belongs in a document: state in the format, with a test a writer and a reviewer can apply to each sentence,
    what is in (how the product behaves, why, how it is used, its policies and rules) and what is out (business goals,
    development design and code, the course of reviews and discussions, a second statement of another item). The last
    item of this list, on the role of each document file, is part of this.
  - [ ] Exceptions: rule 8a of the format asks every general requirement to exclude each exception and reference it. A
    bundle not yet written is now excluded in 14 items and an invalid `.emberdeck/config.json` in 9. Decide whether a
    shared rule may state once that it goes before the others, or an order of outcomes per command replaces the pairs
    (proposed in research/2026-12-09-edit-cost/meeting/r5-neon.md).
    Carbon's review of 2026-12-21 found the same gap for exit 2: the refusals of `37dd683f`, `f92ca092`, `d03ea936`,
    `c4e9591e`, `dd46ac72` and `bf70ea66` are not excepted in `f175cf47`, `69b0a9d7`, `940b5a1c`, `23831160`,
    `bf185aa7`, `dc29ddad` and `cef27c49`, so each of those reads as giving another outcome. The code review of
    2026-12-22 adds `7f401cac`, `f6f565d5` and `adb9a550`, which except neither `dd46ac72` nor `37dd683f`.
  - [ ] Sentences the code review of 2026-12-22 found inexact, the code being right; correct them with the next change of
    the documents: `b162d20d` has `uninstall` take the answers from `emberdeck.json`, which it only checks and deletes;
    `00491ded-3e0d-4ae9-9e7d-6d427df8bc25` has a term key percent-encoded, though characters outside ASCII stay as
    written; `fd03dfc0` does not say that a definition only an image uses is outside the item context; and `ff184bab`
    does not say that raw HTML is no rendered text.
  - [ ] When a text uses a term: the term item text is linked by no item, though 12 requirements of
    `docs/validation/format-checks.md` read the headings and fields it defines (Carbon, 2026-12-21), so a change of
    its definition flags none of them.
  - [ ] Size of a requirement: 17 Statements are longer than 150 words, the longest 345, since one holds the normal
    outcome, each failure, the output and the exit status. Decide when a requirement is split.
  - [ ] Review: the questions a reviewer answers cover purpose and accuracy as well as form; a finding that asks for
    more text names the decision that requires it; each finding quotes its proof; and the rounds have an end. The items
    below on what a review records, on fixed output values and on text checked against the code belong to this.
  - [ ] What `emberdeck check` can decide of the above, and what stays with the reviewer.
  - [ ] Compare every item of the 16 documents with that test, and delete what fails it with its code and its tests: the
    clean-up of 2026-12-21 and 2026-12-22 read all of them for content that does not serve the documents' purpose or is
    wrong, not with a test the format states. The Statements on the files under `.emberdeck/`, which `31a34cb1` keeps for
    now, are part of it.
- Test Gemini 4 Neon and Gemini 4 Carbon as document writers. Give both the same document change, the item-context
  change once its decisions are settled, each run through `agy` in its own git worktree, since `agy` applies edits
  without asking. Compare whether `emberdeck check --bundle docs` passes, the findings of a confirmer's review, how
  closely each follows the decisions and the format, the time taken and the quota used. An earlier trial compared them
  only as reviewers of a design. Whether Claude writes the same change as a baseline is not decided.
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
  how the rest of the tool, the format checks, `install` and code linkage, would fit such a change, or whether its
  structure is clean.
- A confirmation and a code review record that a review was made, not what it judged. On 2026-12-13 one agent recorded
  the full review of all 15 documents, 281 items in 5,508 lines, in 15 minutes, and four code reviewers recorded 43
  files as without a gap because the files had not changed since their last review; the test audit of 2026-12-14
  (research/2026-12-14-test-audit/findings.md) then found gaps in those documents and tests. A judgment whose input is
  unchanged stands, so a judgment made wrongly stays until its input changes. Whether each judgment records its ground,
  the item and the part of its Statement it rests on, so that another model can check a sample of them, belongs to the
  design above that records each judgment of a review.
- The review the confirmer's instructions print asks whether a requirement states its observable outcome, not whether
  it fixes each value of an output that agents or tools read, and the code review asks whether a declaration sits on
  code that tests its requirement, not whether each value a test asserts follows from the Statement and the input
  (the Open issue of `docs/delivery/instructions.md`). Both reviews passed tests and documents that the test audit of
  2026-12-14 then found wanting. A writer that states what the product does checks it by no run either.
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
- `just act-pr` leaves out release.yml: act 0.2.99 rejects the `mime_type` field that upload-artifact v7 sends
  (`protojson.Unmarshal` in strict mode, pkg/artifacts/artifacts_v4.go:289; nektos/act issues 6022 and 6114). Once an
  act release carries the fix (nektos/act pull request 6115), run the release.yml `plan` job in `just act-pr` again;
  until then `dist plan` checks the release configuration and the pull request builds every release target.
- The document files have vague definitions, so agents do not use them by their roles. The format says only that an
  item "the whole product shares goes in project.md", and it never says what each file is for: the Project document
  (the product's purpose, scope, terms and product-wide principles), a Domain document, a Feature document, `index.md`
  and `log.md`. Writing the 2026-12-16 usability change, Claude read "shared" as "goes in project.md". It moved
  `1234dbff` there from `docs/delivery/delivery.md` and added five command-behaviour requirements (`2af915b3`,
  `85fccd17`, `487e2a12`, `37dd683f`, `f92ca092`) and the Scope line "the rules every command shares, stated
  here", which made the Project document a store for whatever several documents share.
  - [ ] Define the role of every document file in the format and in the writer's instructions (what each holds and
    what it does not), so that an item's place follows from its kind and not from how many documents use it.
  - [ ] Decide what `emberdeck check` can report of an item out of place, and what is left to the confirmer.
  - [ ] Move the command-line behaviour in `docs/project.md` to the document of its role and restore the Project
    document's Scope.
