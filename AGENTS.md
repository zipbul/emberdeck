<!-- emberdeck:start - written by emberdeck install; text between the markers is overwritten -->
## emberdeck

The product specification of this repository is the emberdeck bundle in `docs/`. Installed by emberdeck 0.6.2;
after an upgrade run `emberdeck install --bundle docs`.

- Documents first: a change to what the product does edits the documents and confirms them before the code.
- Build only from a document that `emberdeck status <document> --bundle docs` shows as buildable. A draft may be
  read to discuss or repair it.
- Use the skill of the task and follow what its `emberdeck instructions <role> --bundle docs` command prints:
  `emberdeck-writer` (write or change a document), `emberdeck-confirmer` (review and confirm one),
  `emberdeck-consumer` (before building from one), `emberdeck-implementer` (code for a requirement),
  `emberdeck-code-reviewer` (review a file that declares requirements).
- Code holds no explanatory comment. What explains the product's behaviour lives in the documents, a design reason worth
  keeping in a record outside them; the declaration of a requirement is the one comment code keeps.
- People discuss before documents are written and answer your questions; nothing waits for a person's approval. When
  a document needs a choice nobody made, ask the user and record the answer as a decision.
- Confirm under your own actor. Confirm as a person only when that person reviewed and asks for it, with
  `emberdeck confirm --by-human <id> <path> --if-match <token> --bundle docs`, `--by-human` first on the command
  line.
- Never write a review record (`docs/.emberdeck/record/`), a code record (`docs/.emberdeck/code/`) or
  `verified` by hand; copy the lines `emberdeck confirm` prints.
- Before a merge, resolve every open review: `emberdeck check --strict --bundle docs` prints one line for each.
<!-- emberdeck:end -->
# emberdeck

## Goal

emberdeck is a tool for writing and maintaining a product's specification as linked documents that AI agents work
from. The documents form a tree: one Project document for the whole product, one per domain,
and one per feature. Each specifies its part:

- how it must behave,
- why it behaves that way,
- how it is used,
- the policies and rules it follows.

Business strategy, revenue and performance goals, and development design or code stay outside the documents.

## Tests

A test asserts only what the requirement it declares specifies, with expected values taken from the requirement and
the input. A mutant that survives is caught by a test of specified behaviour; where no requirement specifies the code,
the documents specify it first or the code is removed. A failure or an unusual case that the format's rule on failures
leaves out of the documents keeps its code: no test covers it, and a mutant that differs only there is excluded in
`.cargo/mutants.toml`.
