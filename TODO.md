# To do

- Test Gemini 4 Neon and Gemini 4 Carbon as document writers. Give both the same document change, the item-context
  change once its decisions are settled, each run through `agy` in its own git worktree, since `agy` applies edits
  without asking. Compare whether `emberdeck check --bundle docs` passes, the findings of a confirmer's review, how
  closely each follows the decisions and the format, the time taken and the quota used. An earlier trial compared them
  only as reviewers of a design. Whether Claude writes the same change as a baseline is not decided.
- Correct the Consequences of `c26bf4f0` "Scan the bundle's parent" in `docs/code-linkage/code-linkage.md`: it says
  ripgrep's gitignore matcher reads `{a,b}` as alternatives, while the scan has used `gix-ignore` since dc7d65d, which
  reads braces as themselves as git does (`src/linkage/config/tests.rs`, `tests/linkage.rs`). A writer change after
  the item-context pull request, since the edit re-opens the code reviews of that work.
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
  conforms; so a sentence that describes the code, such as the Consequences of `c26bf4f0` on ripgrep's matcher, stays
  after the code changes (dc7d65d). The Open issue of `docs/project.md` on design details in the documents covers how
  such a sentence gets in, not how it is found; the cost of an edit, every document's confirmation ended by one changed
  word, is the Open issue of `docs/trust/trust.md`. Whether this becomes an Open issue of the bundle is not decided.
