# To do

- What the usability change (research/2026-12-16-usability/record.md) leaves open:
  - [ ] Before its release a person runs agy interactively once: whether the `ask` rule prompts, whether "always
    allow" there turns it off later, and what happens beside an entry the person already has.
    `docs/delivery/enforcement.md` then states what holds.
  - [ ] Give the GitHub repository the description of `Cargo.toml`, which the README opens with.
  - [ ] A code review, and since this change `emberdeck new`, leaves `<bundle>/.emberdeck/lock`, an empty file git
    lists as untracked. This repository ignores it by its own `.gitignore`; no document says what a user's repository
    does. Decide whether emberdeck ignores it itself, as by a `.gitignore` beside it.
- What the document format v18 (research/2026-12-27-documents/record.md) leaves open:
  - [ ] Whether `emberdeck check` reports a requirement outside a Feature document, and `emberdeck new` refuses to add
    one there: the Open issue of `docs/validation/format-checks.md`. Then decide what else of the format's rules on what
    belongs in a document, and in which one, a check can decide.
- Runs nobody has made, on which the documents or the installed texts rest:
  - [ ] An interactive Codex session: whether Codex reads the skills, the instruction block and a skill's
    `allowed-tools`, whether its prompt rule asks before `emberdeck confirm --by-human`, and how it splits a command
    given to `bash -lc`.
  - [ ] The installed GitHub workflow on a `merge_group` event.
  - [ ] Windows: no build or run of emberdeck there.
- Whether an agent checks what it confirms: no run shows that a confirmer reads a document before it records the review.
- When `emberdeck instructions` fails, the skill tells the agent to have the user run `emberdeck install`, while the
  command's own message names the command to run without saying who runs it. Decide who does.
- In the `failed` of `emberdeck status <document>` the paths inside a `message` start at the bundle, while `path` and
  every other path start at the working directory. Decide whether they are made alike.
- Discuss removing the `research/` directory and whether to make the discussion record an official feature of emberdeck.
  The writer instructions require the record of each discussion in a file of the repository outside the bundle, cited as
  a source; this repository keeps those records, and the plans that steer its work, under `research/`, which the product
  neither creates, reads nor checks, so working from them is not what a user of emberdeck does.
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
  matcher from dc7d65d until the switch to 0.5.0 corrected it, stays after the code changes. Format v18 keeps such
  sentences out of the documents, but a sentence on the product's behaviour can be wrong in the same way. Whether this
  becomes an Open issue of the bundle is not decided.
- A change of the record format reads every earlier record as no record (`2a51ef9c` "One record schema" in
  `docs/trust/trust.md`), so every document and every declaring file is reviewed again in full, as all 15 documents and
  all 66 files were at the switch to 0.5.0 (#26). Which of those reviews a format change makes necessary is not decided.
- One word added to an item re-opens the code review of a median of 92, a mean of 59.9 and all of the 92 declaring files
  at most, and 184 of 292 items re-open every one (measured on 2026-12-27, before the documents were cleaned), since a
  code review follows the item context of each declared requirement at any depth; on 114b863 it was a median of 8 of 66
  files. Whether each of those re-opens is necessary is not measured. Following direct references only gave a median of
  6 and a mean of 8.1 files, and in the measurement of 2026-12-10 it missed more of the known effects of a change.
- Review the design of the whole tool before the trust model changes. The meeting on the cost of an edit
  (2026-12-09 and 2026-12-10) proposes recording each judgment of a review in place of one confirmation per document,
  which rewrites the record format, the fingerprints and how confirmed and buildable are computed. Nobody has reviewed
  how the rest of the tool, the format checks, `install` and code linkage, would fit such a change, or whether its
  structure is clean.
- A confirmation and a code review record that a review was made, not what it judged. On 2026-12-13 one agent recorded
  the full review of all 15 documents, 281 items in 5,508 lines, in 15 minutes, and four code reviewers recorded 43
  files as without a gap because the files had not changed since their last review; the test audit of 2026-12-14
  (research/2026-12-14-test-audit/findings.md) then found gaps in those documents and tests. On 2026-12-28 the removal
  of four items re-opened 89 of the 92 declaring files; told to judge again only what the change touches, one code
  reviewer recorded 19 files and another 8, of which each had read one whole and the others to 45 percent at most, and
  Claude Code's permission check stopped a third at 10 more. A run that had to read every line then found eight gaps
  in tests and code that the reviews of the day before had passed. A judgment whose input is unchanged stands, so a
  judgment made wrongly stays until its input changes. Whether each judgment records its ground, the item and the part
  of its Statement it rests on, so that another model can check a sample of them, belongs to the design above that
  records each judgment of a review.
- The review the confirmer's instructions print asks whether a requirement states its observable outcome, not whether
  it fixes each value of an output that agents or tools read, and the code review asks whether a declaration sits on
  code that tests its requirement, not whether each value a test asserts follows from the Statement and the input
  (the Open issue of `docs/delivery/instructions.md`). Both reviews passed tests and documents that the test audit of
  2026-12-14 then found wanting. A writer that states what the product does checks it by no run either.
- Make emberdeck the ground of writing and review. A proposed change sits beside the confirmed content, reviewers'
  findings and verdicts are recorded, and an approved change is applied as it stands, in place of writing a proposal
  outside, reviewing it and copying it into the documents. The design that records each judgment of a review must not
  block this flow.
- Splitting the scope of a change set's review into packets is a measure for a scope larger than one reviewer's
  context, never one of cost: it reads about three times as much (r6-fable.md:107, :112) and no packet size found all
  five hidden contradictions (r6-fable.md:47-56). It stays the Open issue of `docs/trust/confirmation.md` until a
  scope no longer fits; at the 344,042 bytes of the 18 concept documents the margin to that limit is not measured.
- Make a change through emberdeck faster from end to end. The stage 2 change of 2026-12-13 took about six hours of
  agent time: about 46 minutes to write the documents, 88 to implement, 20 for the documents the implementation found
  wrong, and more than an hour in `just mutants` alone, run six times at 10 to 11 minutes each, since `just check` runs
  it on every pass. Under 0.5.1 every document edit ended all 15 confirmations, three times that day. Candidates: a
  check without mutants while a change is worked on and the full `just check` once at its end; terms and decisions
  settled before the documents are written; independent steps (writing by document group, reviews, code reviews by
  file group, measurements) run at once. Whether emberdeck, with its checks, can be as quick as a tool that keeps no
  confirmations, such as Spec Kit, is not measured.
- Design research: review only what a change can affect by modules with explicit boundary contracts, so that a change
  inside a module that keeps its contracts reuses the reviews outside it. Sol and Codex Astra 6.3 named it the one
  candidate that raises the ceiling (research/2026-12-09-edit-cost/review-ceiling-sol.md,
  review-ceiling-astra.md); whether this bundle can be split so, without heavier documents and with the guarantee
  kept, is not known.
- `just act-pr` leaves out release.yml: act 0.2.99 rejects the `mime_type` field that upload-artifact v7 sends
  (`protojson.Unmarshal` in strict mode, pkg/artifacts/artifacts_v4.go:289; nektos/act issues 6022 and 6114). Once an
  act release carries the fix (nektos/act pull request 6115), run the release.yml `plan` job in `just act-pr` again;
  until then `dist plan` checks the release configuration and the pull request builds every release target.
