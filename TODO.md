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
