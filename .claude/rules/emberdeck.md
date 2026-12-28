<!-- Written by emberdeck install; changes are overwritten. -->

## emberdeck

The product specification of this repository is the emberdeck bundle in `docs/`. Installed by emberdeck 0.6.2;
after an upgrade run `emberdeck install --bundle docs`. Start Claude Code at the repository root: from a
subdirectory it loads none of this repository's permission rules.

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
